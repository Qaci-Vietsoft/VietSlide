//! Scoped, data-only AI plans. Provider output never dispatches arbitrary commands.
use super::{CommandSpec, bad, cmd, has_doc};
use crate::{Result, Session, Target};
use deckcraft_model::{ShapeId, SlideId};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

pub mod cli;
#[cfg(test)]
mod tests;
pub mod transport;

pub const MAX_BYTES: usize = 100_000;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Scope {
    Selection,
    #[default]
    Slide,
    Deck,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Object {
    pub id: ShapeId,
    pub text: Option<String>,
    pub locked: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Page {
    pub id: SlideId,
    pub layout: u32,
    pub objects: Vec<Object>,
    pub notes: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Snapshot {
    pub uid: u64,
    pub revision: u64,
    pub scope: Scope,
    pub slides: Vec<Page>,
    pub layouts: Vec<(u32, String)>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Operation {
    SetText {
        #[serde(rename = "slideId")]
        slide: SlideId,
        #[serde(rename = "shapeId")]
        shape: ShapeId,
        text: String,
    },
    SetNotes {
        #[serde(rename = "slideId")]
        slide: SlideId,
        text: String,
    },
    SetLayout {
        #[serde(rename = "slideId")]
        slide: SlideId,
        layout: u32,
    },
    AddSlide {
        title: String,
        body: String,
        #[serde(default)]
        notes: String,
        layout: u32,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Plan {
    pub version: u32,
    pub summary: String,
    pub operations: Vec<Operation>,
}

pub fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(query "ai.chatContext", "Read AI Chat Context", [], None, "{scope?: selection|slide|deck, notes?: bool} → bounded snapshot", has_doc, context),
        cmd!(query "ai.chatPreview", "Preview AI Chat Plan", [], None, "{snapshot, plan} → before/after; no edits", has_doc, preview),
        cmd!("ai.chatApply", "Apply AI Chat Plan", [], None, "{snapshot, plan} → atomic undoable edits", has_doc, apply),
    ]
}

fn context(s: &mut Session, p: &Value) -> Result<Value> {
    let scope: Scope =
        serde_json::from_value(p.get("scope").cloned().unwrap_or(json!("slide"))).map_err(|_| bad("ai.chatContext", "Invalid scope"))?;
    let st = s.doc()?;
    if st.selection.target != Target::Slides || st.composition.is_some() || st.interaction.is_some() {
        return Err(bad("ai.chatContext", "Finish editing and select a slide first"));
    }
    if scope == Scope::Selection && st.selection.shapes.is_empty() {
        return Err(bad("ai.chatContext", "Select at least one object"));
    }
    let mut slides = Vec::new();
    for (index, slide) in st.doc.slides.iter().enumerate() {
        if scope != Scope::Deck && index != st.selection.slide {
            continue;
        }
        let mut objects = Vec::new();
        deckcraft_model::walk(&slide.shapes, &mut |shape, _| {
            if scope != Scope::Selection || st.selection.shapes.contains(&shape.id) {
                objects.push(Object { id: shape.id, text: shape.text.as_ref().map(|text| text.text()), locked: shape.locked });
            }
        });
        if scope == Scope::Selection && objects.is_empty() {
            return Err(bad("ai.chatContext", "Selected objects are unavailable"));
        }
        slides.push(Page {
            id: slide.id,
            layout: slide.layout.0,
            objects,
            notes: (p["notes"] == true && scope != Scope::Selection).then(|| slide.notes_text()),
        });
    }
    if slides.is_empty() {
        return Err(bad("ai.chatContext", "No slides in this scope"));
    }
    let snapshot = Snapshot {
        uid: st.uid,
        revision: st.revision,
        scope,
        slides,
        layouts: st.doc.masters.iter().flat_map(|m| m.layouts.iter().map(|l| (l.id.0, l.name.clone()))).collect(),
    };
    let value = serde_json::to_value(snapshot).map_err(|_| bad("ai.chatContext", "Could not read context"))?;
    if value.to_string().len() > MAX_BYTES {
        return Err(bad("ai.chatContext", "Context exceeds 100 KB; choose a smaller scope"));
    }
    Ok(value)
}

fn decode(p: &Value) -> Result<(Snapshot, Plan)> {
    if p.to_string().len() > MAX_BYTES * 2 {
        return Err(bad("ai.chatPreview", "Oversized plan"));
    }
    let snapshot = serde_json::from_value(p["snapshot"].clone()).map_err(|_| bad("ai.chatPreview", "Invalid snapshot"))?;
    let plan: Plan = serde_json::from_value(p["plan"].clone()).map_err(|_| bad("ai.chatPreview", "Invalid plan schema"))?;
    if plan.version != 1 || plan.summary.len() > 4000 || plan.operations.is_empty() || plan.operations.len() > 50 {
        return Err(bad("ai.chatPreview", "Plan must have version 1 and 1–50 operations"));
    }
    Ok((snapshot, plan))
}

pub(crate) fn preflight(s: &Session, p: &Value) -> Result<()> {
    let (snapshot, _) = decode(p)?;
    let current = s.doc()?;
    if current.uid != snapshot.uid || current.revision != snapshot.revision || current.composition.is_some() || current.interaction.is_some() {
        return Err(bad("ai.chatApply", "The document changed. Generate a fresh proposal"));
    }
    Ok(())
}

fn prepare(s: &Session, snapshot: &Snapshot, plan: &Plan) -> Result<(crate::DocState, Vec<Value>)> {
    let current = s.doc()?;
    if current.uid != snapshot.uid || current.revision != snapshot.revision || current.composition.is_some() || current.interaction.is_some() {
        return Err(bad("ai.chatPreview", "The document changed. Generate a fresh proposal"));
    }
    let mut trial = Session::new();
    trial.add_document(current.clone());
    let mut changes = Vec::new();
    for op in &plan.operations {
        if let Operation::AddSlide { title, body, notes, layout } = op {
            if snapshot.scope == Scope::Selection {
                return Err(bad("ai.chatPreview", "Slide creation is outside object scope"));
            }
            if !snapshot.layouts.iter().any(|(id, _)| id == layout) {
                return Err(bad("ai.chatPreview", "Unknown layout"));
            }
            let at = trial.doc()?.doc.slides.len();
            trial.execute("slide.new", &json!({"layout":layout,"at":at,"title":title,"body":body}))?;
            trial.execute("slide.notes", &json!({"text":notes,"index":at}))?;
            changes.push(json!({"kind":"add_slide","before":null,"after":{"title":title,"body":body,"notes":notes,"layout":layout}}));
            continue;
        }
        let slide_id = match op {
            Operation::SetText { slide, .. } | Operation::SetNotes { slide, .. } | Operation::SetLayout { slide, .. } => *slide,
            Operation::AddSlide { .. } => continue,
        };
        let page = snapshot.slides.iter().find(|page| page.id == slide_id).ok_or_else(|| bad("ai.chatPreview", "Slide outside approved scope"))?;
        let index = trial.doc()?.doc.slides.iter().position(|slide| slide.id == slide_id).ok_or_else(|| bad("ai.chatPreview", "Slide is gone"))?;
        trial.execute("slide.go", &json!({"index":index}))?;
        match op {
            Operation::SetText { shape, text, .. } => {
                let object =
                    page.objects.iter().find(|obj| obj.id == *shape).ok_or_else(|| bad("ai.chatPreview", "Object outside approved scope"))?;
                let live = current
                    .doc
                    .slides
                    .iter()
                    .find(|slide| slide.id == slide_id)
                    .and_then(|slide| slide.shape(*shape))
                    .ok_or_else(|| bad("ai.chatPreview", "Object is gone"))?;
                if object.locked || live.locked || object.text.is_none() || live.text.as_ref().map(|t| t.text()) != object.text {
                    return Err(bad("ai.chatPreview", "Text changed, unavailable or locked"));
                }
                trial.execute("text.set", &json!({"id":shape,"text":text}))?;
                changes.push(json!({"kind":"set_text","slideId":slide_id,"shapeId":shape,"before":object.text,"after":text,"notice":"Mixed text formatting may be simplified"}));
            }
            Operation::SetNotes { text, .. } => {
                if snapshot.scope == Scope::Selection || page.notes.is_none() {
                    return Err(bad("ai.chatPreview", "Include notes in approved scope before editing them"));
                }
                if current.doc.slides[index].notes_text() != page.notes.as_deref().unwrap_or("") {
                    return Err(bad("ai.chatPreview", "Notes changed"));
                }
                trial.execute("slide.notes", &json!({"index":index,"text":text}))?;
                changes.push(json!({"kind":"set_notes","slideId":slide_id,"before":page.notes,"after":text}));
            }
            Operation::SetLayout { layout, .. } => {
                if snapshot.scope == Scope::Selection || !snapshot.layouts.iter().any(|(id, _)| id == layout) {
                    return Err(bad("ai.chatPreview", "Layout outside approved scope"));
                }
                trial.execute("slide.layout", &json!({"index":index,"layout":layout}))?;
                changes.push(json!({"kind":"set_layout","slideId":slide_id,"before":page.layout,"after":layout}));
            }
            Operation::AddSlide { .. } => {}
        }
    }
    Ok((trial.doc()?.clone(), changes))
}

fn preview(s: &mut Session, p: &Value) -> Result<Value> {
    let (snapshot, plan) = decode(p)?;
    let (_, changes) = prepare(s, &snapshot, &plan)?;
    Ok(json!({"summary":plan.summary,"changes":changes}))
}

fn apply(s: &mut Session, p: &Value) -> Result<Value> {
    let (snapshot, plan) = decode(p)?;
    let (trial, changes) = prepare(s, &snapshot, &plan)?;
    s.edit(|doc, _| {
        *doc = (*trial.doc).clone();
        Ok(json!({"applied":changes.len()}))
    })
}
