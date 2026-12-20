//! Offline catalog and explicit recipe actions. Agent design v2 is a separate capability.
use super::{CommandSpec, always, bad, cmd, has_doc};
use crate::{
    Result, Session,
    slide_design::{self, Composition},
};
use serde_json::{Value, json};
pub fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(query "design.catalog","Slide Design Catalog",[],None,"{} → versioned recipes and themes",always,catalog),
        cmd!(query "design.previewRecipe","Preview Slide Recipe",[],None,"{recipeId, recipeVersion?, themeId, slotValues, slideId?, append?} → changes without editing",has_doc,preview),
        cmd!(
            "design.applyRecipe",
            "Apply Slide Recipe",
            [],
            None,
            "{recipeId, recipeVersion?, themeId, slotValues, slideId?, append?} → editable native slide",
            has_doc,
            apply
        ),
    ]
}
fn catalog(_: &mut Session, _: &Value) -> Result<Value> {
    Ok(slide_design::catalog())
}
/// The trial document with the recipe applied; errors name `cmd`, the command the caller ran
/// (BUG-0038: a preview's errors said `design.applyRecipe`).
fn prepare(s: &Session, p: &Value, cmd: &str) -> Result<(deckcraft_model::Presentation, usize)> {
    if p.to_string().len() > 100_000 {
        return Err(bad(cmd, "Recipe input exceeds 100 KB"));
    }
    let input: Composition = serde_json::from_value(p.clone()).map_err(|e| bad(cmd, format!("Invalid recipe input: {e}")))?;
    let st = s.doc()?;
    if st.composition.is_some() || st.interaction.is_some() {
        return Err(bad(cmd, "Finish editing first"));
    }
    let mut doc = (*st.doc).clone();
    let index = slide_design::materialize(&mut doc, st.selection.slide, &input).map_err(|e| match e {
        crate::EngineError::BadParams { msg, .. } => bad(cmd, msg),
        other => other,
    })?;
    Ok((doc, index))
}
fn preview(s: &mut Session, p: &Value) -> Result<Value> {
    let (doc, index) = prepare(s, p, "design.previewRecipe")?;
    let surplus = doc.slides[index].tags.iter().find(|(k, _)| k == "vietslide.surplus").map(|(_, v)| v.as_str());
    Ok(
        json!({"slideId":doc.slides[index].id,"objects":doc.slides[index].shapes,"background":doc.slides[index].background,"preservedObjectIds":surplus.and_then(|v|serde_json::from_str::<Value>(v).ok()).unwrap_or_else(||json!([])),"reviewRequired":surplus.is_some(),"applied":false}),
    )
}
fn apply(s: &mut Session, p: &Value) -> Result<Value> {
    let (trial, index) = prepare(s, p, "design.applyRecipe")?;
    s.edit(|doc, selection| {
        *doc = trial;
        selection.slide = index;
        selection.shapes.clear();
        selection.text = None;
        Ok(json!({"slideId":doc.slides[index].id,"objects":doc.slides[index].shapes.len()}))
    })
}
