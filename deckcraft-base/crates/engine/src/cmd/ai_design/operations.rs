use super::{
    Scope, Snapshot, context, error,
    plan::{Bounds, Operation, Paint, Plan, TextStyle},
};
use crate::{
    DocState, Result, Session,
    slide_design::{Composition, SlotValue},
};
use deckcraft_geom::Xfrm;
use deckcraft_model::{
    ColorRef, Fill, MediaId, Shape, ShapeId, ShapeKind, SlideId,
    resolve::{self, Ctx},
};
use serde_json::{Value, json};
use std::sync::Arc;

fn page(snapshot: &Snapshot, id: SlideId) -> Result<&super::Page> {
    snapshot.slides.iter().find(|p| p.id == id).ok_or_else(|| error("Slide outside approved scope"))
}
fn any_locked(shape: &Shape, depth: usize) -> bool {
    depth > 64 || shape.locked || matches!(&shape.kind,ShapeKind::Group{children,..} if children.iter().any(|s|any_locked(s,depth+1)))
}
fn parent_locked(shapes: &[Shape], id: ShapeId, locked: bool, depth: usize) -> Option<bool> {
    if depth > 64 {
        return Some(true);
    }
    for shape in shapes {
        let locked = locked || shape.locked;
        if shape.id == id {
            return Some(locked || any_locked(shape, depth));
        }
        if let ShapeKind::Group { children, .. } = &shape.kind
            && let Some(value) = parent_locked(children, id, locked, depth + 1)
        {
            return Some(value);
        }
    }
    None
}
fn targets(trial: &mut Session, snapshot: &Snapshot, slide: SlideId, ids: &[ShapeId]) -> Result<usize> {
    let approved = page(snapshot, slide)?;
    if ids.iter().collect::<std::collections::BTreeSet<_>>().len() != ids.len() {
        return Err(error("Duplicate object IDs"));
    }
    if ids.is_empty() || ids.len() > 50 {
        return Err(error("Expected 1–50 object IDs"));
    }
    let st = trial.doc()?;
    let index = st.doc.slides.iter().position(|p| p.id == slide).ok_or_else(|| error("Slide no longer exists"))?;
    for id in ids {
        let object = approved.objects.iter().find(|o| o.id == *id).ok_or_else(|| error("Object outside approved scope"))?;
        if object.locked || parent_locked(&st.doc.slides[index].shapes, *id, false, 0).unwrap_or(true) {
            return Err(error("Object or its group is locked or unavailable"));
        }
    }
    let selection = &mut trial.doc_mut()?.selection;
    selection.slide = index;
    selection.shapes = ids.to_vec();
    selection.text = None;
    Ok(index)
}
fn change_shape(trial: &mut Session, slide: SlideId, id: ShapeId, change: impl FnOnce(&mut Shape, Xfrm) -> Result<()>) -> Result<()> {
    let st = trial.doc()?;
    let index = st.doc.slides.iter().position(|p| p.id == slide).ok_or_else(|| error("Slide unavailable"))?;
    let p = &st.doc.slides[index];
    let shape = p.shape(id).ok_or_else(|| error("Object unavailable"))?;
    let ctx = Ctx::for_slide(&st.doc, p).ok_or_else(|| error("Master unavailable"))?;
    let x = resolve::xfrm(&ctx, shape);
    trial.edit(|doc, _| change(Arc::make_mut(&mut doc.slides[index]).shape_mut(id).ok_or_else(|| error("Object unavailable"))?, x))
}
fn main_text(shape: &Shape) -> bool {
    !shape.tags.iter().any(|(k, v)| k == "vietslide.slot" && matches!(v.as_str(), "footer" | "caption" | "eyebrow" | "attribution"))
        && !shape.ph_type().is_some_and(|p| {
            matches!(
                p,
                deckcraft_model::PhType::Footer | deckcraft_model::PhType::Header | deckcraft_model::PhType::Date | deckcraft_model::PhType::SlideNum
            )
        })
}
fn style(shape: &mut Shape, patch: &TextStyle) -> Result<()> {
    if !matches!(shape.kind, ShapeKind::Shape | ShapeKind::Connector { .. }) {
        return Err(error("Object does not support text styling"));
    }
    patch.validate(main_text(shape))?;
    let body = shape.text.as_mut().ok_or_else(|| error("Object has no editable text"))?;
    if patch.size.is_some() {
        body.body.autofit = Some(deckcraft_model::text::AutoFit::None);
    }
    let apply = |p: &mut deckcraft_model::text::RunProps| {
        if let Some(font) = &patch.font {
            p.font = Some(font.clone());
        }
        if let Some(size) = patch.size {
            p.size = Some(size);
        }
        if let Some(bold) = patch.bold {
            p.bold = Some(bold);
        }
        if let Some(italic) = patch.italic {
            p.italic = Some(italic);
        }
        if let Some(c) = patch.color {
            p.fill = Some(Fill::solid(ColorRef::rgb(deckcraft_color::Rgba::rgba(c[0], c[1], c[2], c[3]))));
        }
    };
    for paragraph in &mut body.paragraphs {
        if let Some(align) = patch.align {
            paragraph.props.align = Some(align.model());
        }
        apply(&mut paragraph.def_props);
        apply(&mut paragraph.end_props);
        for run in &mut paragraph.runs {
            apply(&mut run.props);
        }
    }
    Ok(())
}
fn bounds(shape: &mut Shape, mut x: Xfrm, b: &Bounds) -> Result<()> {
    if !matches!(shape.kind, ShapeKind::Shape | ShapeKind::Connector { .. } | ShapeKind::Picture { .. } | ShapeKind::Group { .. }) {
        return Err(error("Geometry editing is not yet supported for this object kind"));
    }
    b.validate()?;
    x.x = b.x;
    x.y = b.y;
    x.w = b.width;
    x.h = b.height;
    if let Some(rotation) = b.rotation {
        x.rot = rotation;
    }
    shape.xfrm = Some(x);
    Ok(())
}
fn image(trial: &Session, snapshot: &Snapshot, id: MediaId) -> Result<()> {
    if !snapshot.assets.iter().any(|a| a.id == id) {
        return Err(error("Image asset was not approved in this context"));
    }
    let media = trial.doc()?.doc.media(id).ok_or_else(|| error("Image asset is missing"))?;
    if !media.content_type.starts_with("image/") || deckcraft_render::decode_image(&media.data).is_none() {
        return Err(error("Asset is not a supported readable image"));
    }
    Ok(())
}

pub(super) fn prepare(s: &Session, snapshot: &Snapshot, plan: &Plan) -> Result<(DocState, Vec<Value>)> {
    let mut trial = Session::new();
    trial.add_document(s.doc()?.clone());
    let mut changes = Vec::new();
    for operation in &plan.operations {
        if let Operation::ComposeSlide { slide_id, append, recipe_id, recipe_version, theme_id, slot_values, slot_styles, slot_bounds, notes } =
            operation
        {
            if snapshot.scope == Scope::Selection {
                return Err(error("Composing a page is outside object scope"));
            }
            if *append && slide_id.is_some() || !*append && slide_id.is_none() {
                return Err(error("Choose append or an explicit existing slide ID"));
            }
            if let Some(id) = slide_id {
                page(snapshot, *id)?;
            }
            for value in slot_values.values() {
                if let SlotValue::Image(asset) = value {
                    image(&trial, snapshot, asset.asset_ref)?;
                }
            }
            let input = Composition {
                recipe_id: recipe_id.clone(),
                recipe_version: *recipe_version,
                theme_id: theme_id.clone(),
                slot_values: slot_values.clone(),
                slide_id: *slide_id,
                append: *append,
            };
            trial.execute("design.applyRecipe", &serde_json::to_value(input).map_err(|e| error(e.to_string()))?)?;
            let index = trial.doc()?.selection.slide;
            let id = trial.doc()?.doc.slides[index].id;
            for (slot, patch) in slot_styles {
                let shape = slot_shape(&trial, index, slot)?;
                change_shape(&mut trial, id, shape, |shape, _| style(shape, patch))?;
            }
            for (slot, patch) in slot_bounds {
                let shape = slot_shape(&trial, index, slot)?;
                change_shape(&mut trial, id, shape, |shape, x| bounds(shape, x, patch))?;
            }
            if let Some(text) = notes {
                if text.len() > 20_000 || !*append && page(snapshot, id)?.notes.is_none() {
                    return Err(error("Notes unavailable or too large"));
                }
                trial.execute("slide.notes", &json!({"index":index,"text":text}))?;
            }
            let p = &trial.doc()?.doc.slides[index];
            let retained = p.tags.iter().find(|(k, _)| k == "vietslide.surplus").map(|(_, v)| v.as_str());
            changes.push(json!({"kind":"compose_slide","slideId":id,"append":append,"recipeId":recipe_id,"themeId":theme_id,"objects":p.shapes.len(),"reviewRequired":retained.is_some(),"preservedObjectIds":retained.and_then(|s|serde_json::from_str::<Value>(s).ok()).unwrap_or_else(||json!([]))}));
            continue;
        }
        micro(&mut trial, snapshot, operation, &mut changes)?;
    }
    Ok((trial.doc()?.clone(), changes))
}
fn slot_shape(trial: &Session, index: usize, slot: &str) -> Result<ShapeId> {
    let page = &trial.doc()?.doc.slides[index];
    // Only generated objects with a declared content slot can be patched by a composition.
    let recipe_id = page.tags.iter().find(|(k, _)| k == "vietslide.recipe").map(|(_, v)| v.as_str()).unwrap_or("");
    let recipe =
        crate::slide_design::RECIPES.iter().find(|r| recipe_id == format!("{}@{}", r.id, r.version)).ok_or_else(|| error("Recipe unavailable"))?;
    if !recipe.slots.iter().any(|s| s.key == slot) {
        return Err(error("Unknown recipe content slot"));
    }
    page.shapes
        .iter()
        .find(|o| o.tags.iter().any(|(k, _)| k == "vietslide.design") && o.tags.iter().any(|(k, v)| k == "vietslide.slot" && v == slot))
        .map(|o| o.id)
        .ok_or_else(|| error("Slot has no materialized object"))
}
fn micro(trial: &mut Session, snapshot: &Snapshot, operation: &Operation, changes: &mut Vec<Value>) -> Result<()> {
    match operation {
        Operation::SetNotes { slide_id, text } => {
            if snapshot.scope == Scope::Selection || page(snapshot, *slide_id)?.notes.is_none() || text.len() > 20_000 {
                return Err(error("Notes are outside scope or too large"));
            }
            let index = trial.doc()?.doc.slides.iter().position(|s| s.id == *slide_id).ok_or_else(|| error("Slide unavailable"))?;
            trial.execute("slide.notes", &json!({"index":index,"text":text}))?;
            changes.push(json!({"kind":"set_notes","slideId":slide_id}));
        }
        Operation::AlignObjects { slide_id, shape_ids, edge, relative_to } => {
            targets(trial, snapshot, *slide_id, shape_ids)?;
            let approved = page(snapshot, *slide_id)?;
            for id in shape_ids {
                let mut parent = approved.objects.iter().find(|o| o.id == *id).and_then(|o| o.parent_id);
                while let Some(id) = parent {
                    if shape_ids.contains(&id) {
                        return Err(error("Do not align a group and its own child together"));
                    }
                    parent = approved.objects.iter().find(|o| o.id == id).and_then(|o| o.parent_id);
                }
            }
            align_world(trial, shape_ids, *edge, *relative_to)?;
            changes.push(json!({"kind":"align_objects","slideId":slide_id,"shapeIds":shape_ids,"edge":edge.name()}));
        }
        Operation::SetText { slide_id, shape_id, text } => {
            targets(trial, snapshot, *slide_id, &[*shape_id])?;
            if !trial
                .doc()?
                .current_slide()
                .and_then(|p| p.shape(*shape_id))
                .is_some_and(|s| matches!(s.kind, ShapeKind::Shape | ShapeKind::Connector { .. }))
            {
                return Err(error("Object does not support text replacement"));
            }
            if text.len() > 20_000 {
                return Err(error("Text exceeds 20 KB"));
            }
            trial.execute("text.set", &json!({"id":shape_id,"text":text}))?;
            changes.push(json!({"kind":"set_text","slideId":slide_id,"shapeId":shape_id,"text":text,"notice":"Replacement retains the first run's formatting"}));
        }
        Operation::SetStyle { slide_id, shape_id, style: patch } => {
            targets(trial, snapshot, *slide_id, &[*shape_id])?;
            change_shape(trial, *slide_id, *shape_id, |shape, _| style(shape, patch))?;
            changes.push(json!({"kind":"set_style","slideId":slide_id,"shapeId":shape_id,"style":patch}));
        }
        Operation::SetBounds { slide_id, shape_id, bounds: patch } => {
            targets(trial, snapshot, *slide_id, &[*shape_id])?;
            change_shape(trial, *slide_id, *shape_id, |shape, x| bounds(shape, x, patch))?;
            changes.push(json!({"kind":"set_bounds","slideId":slide_id,"shapeId":shape_id,"bounds":patch}));
        }
        Operation::SetFill { slide_id, shape_id, fill } => {
            targets(trial, snapshot, *slide_id, &[*shape_id])?;
            change_shape(trial, *slide_id, *shape_id, |shape, _| {
                if !matches!(shape.kind, ShapeKind::Shape | ShapeKind::Connector { .. } | ShapeKind::Group { .. }) {
                    return Err(error("Object does not support this shape fill operation"));
                }
                shape.fill = Some(match fill {
                    Paint::None => Fill::None,
                    Paint::Solid { color: c } => Fill::solid(ColorRef::rgb(deckcraft_color::Rgba::rgba(c[0], c[1], c[2], c[3]))),
                });
                Ok(())
            })?;
            changes.push(json!({"kind":"set_fill","slideId":slide_id,"shapeId":shape_id,"fill":fill}));
        }
        Operation::SetAsset { slide_id, shape_id, asset_ref } => {
            targets(trial, snapshot, *slide_id, &[*shape_id])?;
            image(trial, snapshot, *asset_ref)?;
            change_shape(trial, *slide_id, *shape_id, |shape, _| {
                let ShapeKind::Picture { fill } = &mut shape.kind else {
                    return Err(error("Asset replacement requires a picture"));
                };
                fill.media = *asset_ref;
                Ok(())
            })?;
            changes.push(json!({"kind":"set_asset","slideId":slide_id,"shapeId":shape_id,"assetRef":asset_ref}));
        }
        Operation::ComposeSlide { .. } => return Err(error("Composition routed incorrectly")),
    }
    Ok(())
}

fn align_world(trial: &mut Session, ids: &[ShapeId], edge: super::plan::Edge, reference: super::plan::Reference) -> Result<()> {
    let st = trial.doc()?;
    let snapshot = context::build(st, Scope::Selection, false)?;
    let objects = &snapshot.slides[0].objects;
    let mut boxes = Vec::new();
    for id in ids {
        let o = objects.iter().find(|o| o.id == *id).ok_or_else(|| error("Alignment target unavailable"))?;
        if !matches!(o.kind.as_str(), "shape" | "picture" | "connector" | "group") {
            return Err(error("Alignment is not yet supported for this object kind"));
        }
        boxes.push(o);
    }
    let first = boxes.first().ok_or_else(|| error("No alignment target"))?;
    let r = first.world_bounds;
    let reference = match reference {
        super::plan::Reference::Slide => deckcraft_geom::Rect::new(0., 0., st.doc.slide_size.width, st.doc.slide_size.height),
        super::plan::Reference::Selection => boxes.iter().fold(deckcraft_geom::Rect::new(r[0], r[1], r[2], r[3]), |r, o| {
            let b = o.world_bounds;
            r.union(deckcraft_geom::Rect::new(b[0], b[1], b[2], b[3]))
        }),
    };
    let mut updates = Vec::new();
    for object in boxes {
        let b = object.world_bounds;
        let b = deckcraft_geom::Rect::new(b[0], b[1], b[2], b[3]);
        let (dx, dy) = match edge {
            super::plan::Edge::Left => (reference.x0 - b.x0, 0.),
            super::plan::Edge::Center => (reference.center().x - b.center().x, 0.),
            super::plan::Edge::Right => (reference.x1 - b.x1, 0.),
            super::plan::Edge::Top => (0., reference.y0 - b.y0),
            super::plan::Edge::Middle => (0., reference.center().y - b.center().y),
            super::plan::Edge::Bottom => (0., reference.y1 - b.y1),
        };
        let parent = deckcraft_geom::Affine::new(object.world_transform) * object.local_transform.affine().inverse();
        let c = parent.as_coeffs();
        let determinant = c[0] * c[3] - c[1] * c[2];
        if !determinant.is_finite() || determinant.abs() < 1e-12 {
            return Err(error("Group transform cannot be inverted for alignment"));
        }
        let mut x = object.local_transform;
        x.x += (c[3] * dx - c[2] * dy) / determinant;
        x.y += (-c[1] * dx + c[0] * dy) / determinant;
        updates.push((object.id, x));
    }
    let index = st.selection.slide;
    trial.edit(|doc, _| {
        let page = Arc::make_mut(&mut doc.slides[index]);
        for (id, x) in updates {
            page.shape_mut(id).ok_or_else(|| error("Alignment target vanished"))?.xfrm = Some(x);
        }
        Ok(())
    })
}
