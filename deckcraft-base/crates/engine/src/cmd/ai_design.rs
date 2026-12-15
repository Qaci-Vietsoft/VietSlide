//! Design v2: engine-owned scoped grants; provider data never becomes command strings.
use super::{CommandSpec, always, bad, cmd, has_doc};
use crate::{Result, Session, Target};
use deckcraft_model::{MediaId, ShapeId, SlideId};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::collections::VecDeque;

#[cfg(not(target_arch = "wasm32"))]
pub mod agent;
mod context;
mod drafts;
mod operations;
mod plan;
pub use plan::{Operation, Plan};
#[cfg(test)]
mod tests;
pub use super::ai_chat::Scope;
pub const MAX_BYTES: usize = 100_000;
const CONTEXT_LIMIT: usize = 8;
impl Store {
    pub(crate) fn clear(&mut self) {
        self.contexts.clear();
        self.drafts.clear();
    }
    pub(crate) fn prune(&mut self, anchor: Option<(u64, u64)>) {
        if self.contexts.is_empty() && self.drafts.is_empty() {
            return;
        }
        let fonts = deckcraft_fonts::FontDb::global().user_revision();
        self.contexts.retain(|g| Some((g.uid, g.revision)) == anchor && g.font_revision == fonts);
        self.drafts.retain(|d| Some((d.snapshot.uid, d.snapshot.revision)) == anchor && d.snapshot.font_revision == fonts);
    }
}

#[derive(Default)]
pub(crate) struct Store {
    next: u64,
    contexts: VecDeque<Snapshot>,
    drafts: VecDeque<drafts::Draft>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Asset {
    pub id: MediaId,
    pub media_type: String,
    pub size_bytes: usize,
    pub digest: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct RunStyle {
    pub paragraph: usize,
    pub range: [usize; 2],
    pub font: String,
    pub size: f64,
    pub bold: bool,
    pub italic: bool,
    pub color: [u8; 4],
    pub align: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct TextBoxStyle {
    pub insets: [f64; 4],
    pub wrap: bool,
    pub anchor: String,
    pub autofit: String,
    pub rotation: f64,
    pub columns: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Object {
    pub id: ShapeId,
    pub parent_id: Option<ShapeId>,
    pub kind: String,
    pub role: Option<String>,
    pub local_transform: deckcraft_geom::Xfrm,
    pub world_transform: [f64; 6],
    pub world_bounds: [f64; 4],
    pub z_order: usize,
    pub locked: bool,
    pub hidden: bool,
    pub slot: Option<String>,
    pub text: Option<String>,
    pub styles: Vec<RunStyle>,
    pub text_box: Option<TextBoxStyle>,
    pub fill: Value,
    pub stroke: Value,
    pub asset_ref: Option<MediaId>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Page {
    pub id: SlideId,
    pub layout_id: u32,
    pub background: Option<Value>,
    pub objects: Vec<Object>,
    pub notes: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Snapshot {
    pub version: u32,
    pub context_id: String,
    pub uid: u64,
    pub revision: u64,
    pub scope: Scope,
    pub size: [f64; 2],
    pub slides: Vec<Page>,
    pub assets: Vec<Asset>,
    pub asset_digest: String,
    pub font_revision: u64,
    pub capabilities: Value,
}

#[derive(Default, Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
struct ContextRequest {
    scope: Scope,
    notes: bool,
}

pub fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(query "ai.designCapabilities","AI Design Capabilities",[],None,"{} → design version and implemented capabilities",always,capabilities),
        cmd!(query "ai.designContext","AI Design Context",[],None,"{scope?: slide|selection|deck, notes?: bool} → engine-owned design context",has_doc,read_context),
        cmd!(query "ai.designPreview","Preview AI Design",[],None,"{contextId, plan: version 2} → isolated draft and changes",has_doc,drafts::preview),
        cmd!("ai.designApply", "Apply AI Design", [], None, "{draftId} → one undoable transaction after revalidation", has_doc, drafts::apply),
        cmd!(query "ai.designCancel","Discard AI Design",[],None,"{draftId?} → discard one draft, or all drafts/contexts",always,drafts::cancel),
        cmd!(query "ai.designRender","Render AI Design Draft",[],None,"{draftId, slideId, stage?: before|after, width?: 160..1280} → local PNG; selection images unavailable",has_doc,drafts::render),
        cmd!(query "ai.designCheck","Check AI Design Draft",[],None,"{draftId} → scoped local layout evidence and suggestions",has_doc,drafts::check),
    ]
}

pub fn capability_data() -> Value {
    json!({"version":2,"status":"engine-design-v2","operations":["compose_slide","set_text","set_notes","set_style","set_bounds","set_fill","set_asset","align_objects"],"maxContextBytes":MAX_BYTES,"maxPlanBytes":MAX_BYTES,"maxOperations":50,"requiresUserApply":true,"legacyPlanVersion":1,
        "notesOptIn":true,"selectionIncludesGroupDescendants":true,"sharedMasterEditing":false,
        "boundsSpace":"parent-local","worldBounds":"conservative-axis-aligned",
        "draftRenderScopes":["slide","deck"],"localQa":true,"automaticProviderCalls":false,
        "geometryKinds":["shape","picture","connector","group"],"editableTextKinds":["shape","connector"],"complexTableChartContent":false,
        "textFields":"stored text; dynamic field display and complex table/chart content require rendering",
        "recipes":crate::slide_design::RECIPES,"themes":crate::slide_design::THEMES})
}
fn capabilities(_: &mut Session, _: &Value) -> Result<Value> {
    Ok(capability_data())
}
fn error(message: impl Into<String>) -> crate::EngineError {
    bad("ai.design", message)
}
pub(super) fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn ready(s: &Session) -> Result<&crate::DocState> {
    let st = s.doc()?;
    if st.selection.target != Target::Slides || st.composition.is_some() || st.interaction.is_some() {
        return Err(error("Finish editing and select a slide first"));
    }
    Ok(st)
}

fn read_context(s: &mut Session, p: &Value) -> Result<Value> {
    let request: ContextRequest = serde_json::from_value(p.clone()).map_err(|e| error(format!("Invalid context request: {e}")))?;
    let st = ready(s)?;
    if request.scope == Scope::Selection && (st.selection.shapes.is_empty() || request.notes) {
        return Err(error("Select objects; notes are unavailable in object scope"));
    }
    let mut snapshot = context::build(st, request.scope, request.notes)?;
    let next = s.design.next.checked_add(1).ok_or_else(|| error("Context IDs exhausted"))?;
    snapshot.context_id = format!("design-context-{}-{next}", snapshot.uid);
    let value = serde_json::to_value(&snapshot).map_err(|e| error(e.to_string()))?;
    if value.to_string().len() > MAX_BYTES {
        return Err(error("Context exceeds 100 KB; choose a smaller scope"));
    }
    s.design.next = next;
    s.design.contexts.retain(|g| g.uid == snapshot.uid && g.revision == snapshot.revision);
    if s.design.contexts.len() >= CONTEXT_LIMIT {
        s.design.contexts.pop_front();
    }
    s.design.contexts.push_back(snapshot);
    Ok(value)
}
