//! Reuse named content slots; keep unmatched imported/user content instead of deleting it.
use super::{Composition, Recipe, Shape, ShapeKind, SlotValue, fail, owned};
use crate::Result;

pub(super) fn map(input: &Composition, recipe: &Recipe, old: &[Shape]) -> Result<(Composition, Vec<Shape>)> {
    let mut locked = false;
    deckcraft_model::walk(old, &mut |s, _| {
        locked |= s.locked;
    });
    if locked {
        return Err(fail("A locked object prevents replacing this slide layout"));
    }
    let mut resolved = input.clone();
    let mut extra = Vec::new();
    let carried: std::collections::HashSet<String> =
        input.slot_values.values().filter_map(|v| if let SlotValue::Text(t) = v { Some(words(t)) } else { None }).flatten().collect();
    for shape in old {
        if super::empty_placeholder(shape) {
            continue;
        }
        if !owned(shape) {
            // Plain text the new layout already carries word for word would only overlap its copy.
            if !carried_over(shape, &carried) {
                extra.push(shape.clone());
            }
            continue;
        }
        let generated =
            shape.tags.iter().find(|(k, _)| k == "vietslide.generatedText").is_some_and(|(_, v)| shape.text.as_ref().is_some_and(|t| t.text() == *v));
        if generated || (shape.decorative && shape.text.as_ref().is_none_or(|t| t.is_empty())) {
            continue;
        }
        let key = shape.tags.iter().find(|(k, _)| k == "vietslide.slot").map(|(_, v)| v.as_str());
        let slot = key.and_then(|k| recipe.slots.iter().find(|s| s.key == k));
        let data = match (&shape.kind, &shape.text) {
            (ShapeKind::Picture { fill }, _) => Some(SlotValue::Image(super::ImageSlot { asset_ref: fill.media })),
            (_, Some(body)) if !body.is_empty() => Some(SlotValue::Text(body.text())),
            _ => None,
        };
        let compatible = matches!((slot,data.as_ref()),(Some(s),Some(SlotValue::Text(_))) if s.kind=="text")
            || matches!((slot,data.as_ref()),(Some(s),Some(SlotValue::Image(_))) if s.kind=="image");
        if compatible {
            if let (Some(slot), Some(data)) = (slot, data) {
                resolved.slot_values.entry(slot.key.into()).or_insert(data);
            }
        } else if data.is_some() || !matches!(shape.kind, ShapeKind::Shape) {
            let mut preserved = shape.clone();
            preserved.tags.retain(|(k, _)| k != "vietslide.design" && k != "vietslide.slot");
            preserved.tags.push(("vietslide.preserved".into(), key.unwrap_or("unbound").into()));
            extra.push(preserved);
        }
    }
    Ok((resolved, extra))
}

fn words(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_alphanumeric()).filter(|word| !word.is_empty()).map(str::to_lowercase).collect()
}

/// A plain unlocked text object whose every word appears in the composed slot text. Words, not
/// whole lines, because a "label: detail" line is often split into an item title and its body.
fn carried_over(shape: &Shape, carried: &std::collections::HashSet<String>) -> bool {
    let Some(body) = shape.text.as_ref().filter(|body| !body.is_empty()) else { return false };
    if !matches!(shape.kind, ShapeKind::Shape) || shape.locked || carried.is_empty() {
        return false;
    }
    let old = words(&body.text());
    !old.is_empty() && old.iter().all(|word| carried.contains(word))
}
