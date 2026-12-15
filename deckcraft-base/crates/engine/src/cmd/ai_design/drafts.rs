//! Ephemeral drafts retain their assets via the immutable document, never via live edits.
use super::{Plan, Result, Session, Snapshot, Value, context, digest, error, json, operations, plan, ready};
use deckcraft_model::Presentation;
use serde::Deserialize;
use std::sync::Arc;

pub(super) const LIMIT: usize = 4;
#[derive(Clone)]
pub(super) struct Draft {
    pub id: String,
    pub snapshot: Snapshot,
    pub plan: Plan,
    pub hash: String,
    pub doc: Arc<Presentation>,
    pub before: Arc<Presentation>,
    pub changes: Vec<Value>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct DraftRequest {
    draft_id: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct CancelRequest {
    draft_id: Option<String>,
}

pub(super) fn verify(s: &Session, grant: &Snapshot) -> Result<()> {
    let st = ready(s)?;
    if st.uid != grant.uid || st.revision != grant.revision {
        return Err(error("The document changed. Generate a fresh design"));
    }
    let mut scoped = st.clone();
    if grant.scope != super::Scope::Deck {
        let page = grant.slides.first().ok_or_else(|| error("Context has no slide"))?;
        scoped.selection.slide = st.doc.slides.iter().position(|p| p.id == page.id).ok_or_else(|| error("Context slide no longer exists"))?;
        scoped.selection.shapes = page.objects.iter().map(|o| o.id).collect();
    }
    let current = context::build(&scoped, grant.scope, grant.slides.iter().any(|p| p.notes.is_some()))?;
    let fingerprint = |snapshot: &Snapshot| -> Result<String> {
        Ok(digest(
            &serde_json::to_vec(&(snapshot.size, &snapshot.slides, &snapshot.assets, snapshot.font_revision)).map_err(|e| error(e.to_string()))?,
        ))
    };
    if fingerprint(&current)? != fingerprint(grant)? {
        return Err(error("Scoped content, geometry or assets changed. Generate a fresh design"));
    }
    Ok(())
}
fn request(p: &Value) -> Result<DraftRequest> {
    serde_json::from_value(p.clone()).map_err(|e| error(format!("Invalid draft request: {e}")))
}
pub(super) fn preview(s: &mut Session, p: &Value) -> Result<Value> {
    let request = plan::decode(p)?;
    let snapshot =
        s.design.contexts.iter().find(|g| g.context_id == request.context_id).cloned().ok_or_else(|| error("Context expired or unavailable"))?;
    verify(s, &snapshot)?;
    let (trial, changes) = operations::prepare(s, &snapshot, &request.plan)?;
    let hash = digest(
        &serde_json::to_vec(&(&snapshot.context_id, snapshot.revision, &snapshot.asset_digest, &request.plan)).map_err(|e| error(e.to_string()))?,
    );
    let next = s.design.next.checked_add(1).ok_or_else(|| error("Draft IDs exhausted"))?;
    let id = format!("design-draft-{}-{next}", snapshot.uid);
    let pages: Vec<_> = trial.doc.slides.iter().filter(|page| changes.iter().any(|c| c["slideId"] == json!(page.id))).map(|page| page.id).collect();
    let result = json!({"version":2,"draftId":id,"contextId":snapshot.context_id,"uid":snapshot.uid,"revision":snapshot.revision,"assetDigest":snapshot.asset_digest,"planHash":hash,"summary":request.plan.summary,"changes":changes,"slideIds":pages,"applied":false});
    s.design.next = next;
    s.design.drafts.retain(|d| d.snapshot.uid == snapshot.uid && d.snapshot.revision == snapshot.revision);
    if s.design.drafts.len() >= LIMIT {
        s.design.drafts.pop_front();
    }
    let before = s.doc()?.doc.clone();
    s.design.drafts.push_back(Draft { id, snapshot, plan: request.plan, hash, doc: trial.doc, before, changes });
    Ok(result)
}
pub(super) fn apply(s: &mut Session, p: &Value) -> Result<Value> {
    let request = request(p)?;
    let draft = s.design.drafts.iter().find(|d| d.id == request.draft_id).cloned().ok_or_else(|| error("Draft expired or unavailable"))?;
    verify(s, &draft.snapshot)?;
    // Rebase on the current document so unrelated non-content metadata is retained too.
    let (trial, changes) = operations::prepare(s, &draft.snapshot, &draft.plan)?;
    let value = s.edit(|doc, selection| {
        *doc = (*trial.doc).clone();
        *selection = trial.selection.clone();
        Ok(json!({"applied":changes.len(),"planHash":draft.hash}))
    })?;
    s.design.drafts.clear();
    s.design.contexts.clear();
    Ok(value)
}
pub(super) fn cancel(s: &mut Session, p: &Value) -> Result<Value> {
    let request: CancelRequest = serde_json::from_value(p.clone()).map_err(|e| error(format!("Invalid cancel request: {e}")))?;
    let before = s.design.drafts.len();
    if let Some(id) = request.draft_id {
        s.design.drafts.retain(|d| d.id != id);
    } else {
        s.design.drafts.clear();
        s.design.contexts.clear();
    }
    Ok(json!({"discarded":before-s.design.drafts.len(),"applied":false}))
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Stage {
    Before,
    #[default]
    After,
}
fn default_width() -> u32 {
    1024
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct RenderRequest {
    draft_id: String,
    slide_id: deckcraft_model::SlideId,
    #[serde(default)]
    stage: Stage,
    #[serde(default = "default_width")]
    width: u32,
}
fn live_draft<'a>(s: &'a Session, id: &str) -> Result<&'a Draft> {
    let draft = s.design.drafts.iter().find(|d| d.id == id).ok_or_else(|| error("Draft expired or unavailable"))?;
    verify(s, &draft.snapshot)?;
    Ok(draft)
}
pub(super) fn render(s: &mut Session, p: &Value) -> Result<Value> {
    let request: RenderRequest = serde_json::from_value(p.clone()).map_err(|e| error(e.to_string()))?;
    if !(160..=1280).contains(&request.width) {
        return Err(error("Preview width must be 160–1280 pixels"));
    }
    let draft = live_draft(s, &request.draft_id)?;
    if draft.snapshot.scope == super::Scope::Selection {
        return Err(error("Selection scope has no full-slide image; use scoped text/geometry evidence"));
    }
    if !draft.changes.iter().any(|c| c["slideId"] == json!(request.slide_id)) {
        return Err(error("Slide is not changed by this draft"));
    }
    let (doc, stage) = match request.stage {
        Stage::Before => (&draft.before, "before"),
        Stage::After => (&draft.doc, "after"),
    };
    let Some(index) = doc.slides.iter().position(|p| p.id == request.slide_id) else {
        return Ok(json!({"exists":false,"reason":"new_slide","stage":stage,"slideId":request.slide_id}));
    };
    let (png, width, height) = crate::cmd::file::render_png(doc, index, f64::from(request.width) / doc.slide_size.width, false);
    Ok(
        json!({"exists":true,"draftId":draft.id,"planHash":draft.hash,"slideId":request.slide_id,"stage":stage,"png":crate::cmd::base64_encode(&png),"width":width,"height":height}),
    )
}
pub(super) fn check(s: &mut Session, p: &Value) -> Result<Value> {
    let request = request(p)?;
    let draft = live_draft(s, &request.draft_id)?;
    let mut reports = Vec::new();
    for (index, page) in draft.doc.slides.iter().enumerate() {
        if !draft.changes.iter().any(|c| c["slideId"] == json!(page.id)) {
            continue;
        }
        let mut report = crate::slide_design::qa::check(&draft.doc, index);
        if draft.snapshot.scope == super::Scope::Selection {
            let ids: Vec<u32> = draft.snapshot.slides.iter().find(|p| p.id == page.id).into_iter().flat_map(|p| &p.objects).map(|o| o.id.0).collect();
            report.text.retain(|t| ids.contains(&t.shape_id));
            report.outside_canvas.retain(|id| ids.contains(id));
            report.overlap_candidates.retain(|pair| ids.contains(&pair[0]) && ids.contains(&pair[1]));
        }
        let overflow:Vec<_>=report.text.iter().filter(|t|t.overflow).map(|t|json!({"shapeId":t.shape_id,"code":"text_overflow","bounds":t.bounds,"suggestions":["Choose a wider layout","Split the content across pages"],"contentRetained":true})).collect();
        let glyphs:Vec<_>=report.text.iter().filter(|t|t.missing_glyphs>0).map(|t|json!({"shapeId":t.shape_id,"code":"missing_glyphs","bounds":t.bounds,"count":t.missing_glyphs,"suggestions":["Choose a font covering the original text"]})).collect();
        reports.push(json!({"slideId":page.id,"evidence":report,"overflow":overflow,"glyphs":glyphs}));
    }
    Ok(
        json!({"draftId":draft.id,"planHash":draft.hash,"scope":draft.snapshot.scope,"reports":reports,"selectionRestriction":"Only approved objects are checked in selection scope; surrounding unapproved objects are excluded","overlapsAreCandidates":true,"applied":false}),
    )
}
