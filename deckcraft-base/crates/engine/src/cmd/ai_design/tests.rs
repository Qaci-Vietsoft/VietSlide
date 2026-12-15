use super::*;
use deckcraft_geom::Xfrm;
use deckcraft_model::text::{Align, LevelStyle, ParaProps, RunProps, TextBody};
use deckcraft_model::{ColorRef, Fill, Shape, ShapeKind};
use std::sync::Arc;

fn snapshot(s: &mut Session, scope: &str, notes: bool) -> Result<Snapshot> {
    serde_json::from_value(s.execute("ai.designContext", &json!({"scope":scope,"notes":notes}))?).map_err(|e| error(e.to_string()))
}

#[test]
fn context_resolves_layout_geometry_and_text_styles_without_editing() -> Result<()> {
    let mut s = Session::with_new();
    s.edit(|doc, _| {
        let layout_id = doc.slides[0].layout;
        let ph = doc.slides[0].shapes[0].ph.clone();
        let master = Arc::make_mut(&mut doc.masters[0]);
        master.theme.fonts.major.latin = "Inter".into();
        let layout = master.layouts.iter_mut().find(|l| l.id == layout_id).ok_or_else(|| error("No fixture layout"))?;
        let placeholder = layout.shapes.iter_mut().find(|o| o.ph == ph).ok_or_else(|| error("No fixture placeholder"))?;
        placeholder.xfrm = Some(Xfrm::new(40., 55., 700., 130.));
        placeholder.fill = Some(Fill::solid(ColorRef::rgb(deckcraft_color::Rgba::rgb(161, 178, 195))));
        let body = placeholder.text.get_or_insert_with(TextBody::default);
        body.list_style.set(
            0,
            LevelStyle {
                run: RunProps {
                    font: Some("+mj-lt".into()),
                    size: Some(41.),
                    bold: Some(true),
                    fill: Some(Fill::solid(ColorRef::rgb(deckcraft_color::Rgba::rgb(17, 34, 51)))),
                    ..Default::default()
                },
                para: ParaProps { align: Some(Align::Right), ..Default::default() },
            },
        );
        let shape = &mut Arc::make_mut(&mut doc.slides[0]).shapes[0];
        shape.xfrm = None;
        shape.fill = None;
        shape.style = None;
        shape.text = Some(TextBody::from_text("Tiêu đề thừa kế"));
        Ok(())
    })?;
    let before = s.doc()?.doc.clone();
    let revision = s.doc()?.revision;
    let undo = s.doc()?.history.undo.len();
    let context = snapshot(&mut s, "slide", false)?;
    let object = &context.slides[0].objects[0];
    assert_eq!(object.local_transform, Xfrm::new(40., 55., 700., 130.));
    assert_eq!(object.fill["color"], json!([161, 178, 195, 255]));
    assert_eq!(object.styles[0].font, "Inter");
    assert_eq!(object.styles[0].size, 41.);
    assert!(object.styles[0].bold);
    assert_eq!(object.styles[0].color, [17, 34, 51, 255]);
    assert_eq!(object.styles[0].align, "right");
    assert!(Arc::ptr_eq(&before, &s.doc()?.doc));
    assert_eq!(revision, s.doc()?.revision);
    assert_eq!(undo, s.doc()?.history.undo.len());
    assert!(s.design.contexts.iter().any(|g| g.context_id == context.context_id));
    Ok(())
}

#[test]
fn selected_leaf_has_world_geometry_and_parent_locks_but_not_sibling_text() -> Result<()> {
    let mut s = Session::with_new();
    let (group, leaf) = s.edit(|doc, selection| {
        let group = ShapeId(doc.alloc_id().ok_or_else(|| error("No ID"))?);
        let leaf = ShapeId(doc.alloc_id().ok_or_else(|| error("No ID"))?);
        let sibling = ShapeId(doc.alloc_id().ok_or_else(|| error("No ID"))?);
        let children = vec![
            Shape {
                id: leaf,
                xfrm: Some(Xfrm::new(10., 20., 50., 25.)),
                text: Some(TextBody::from_text("Nội dung được chọn")),
                ..Default::default()
            },
            Shape { id: sibling, text: Some(TextBody::from_text("PRIVATE_SIBLING")), ..Default::default() },
        ];
        Arc::make_mut(&mut doc.slides[0]).shapes = vec![Shape {
            id: group,
            locked: true,
            xfrm: Some(Xfrm { rot: 90., ..Xfrm::new(50., 70., 400., 200.) }),
            text: Some(TextBody::from_text("PRIVATE_PARENT")),
            kind: ShapeKind::Group { children, child: Xfrm::new(0., 0., 200., 100.) },
            ..Default::default()
        }];
        selection.shapes = vec![leaf];
        Ok((group, leaf))
    })?;
    let context = snapshot(&mut s, "selection", false)?;
    assert_eq!(context.slides[0].objects.len(), 1);
    let object = &context.slides[0].objects[0];
    assert_eq!(object.id, leaf);
    assert_eq!(object.parent_id, Some(group));
    assert!(object.locked);
    assert_eq!(object.local_transform, Xfrm::new(10., 20., 50., 25.));
    for (actual, expected) in object.world_bounds.iter().zip([260., -10., 310., 90.]) {
        assert!((actual - expected).abs() < 0.001);
    }
    let serialized = serde_json::to_string(&context).map_err(|e| error(e.to_string()))?;
    assert!(!serialized.contains("PRIVATE_SIBLING"));
    assert!(!serialized.contains("PRIVATE_PARENT"));
    s.doc_mut()?.selection.shapes = vec![group];
    assert_eq!(snapshot(&mut s, "selection", false)?.slides[0].objects.len(), 3);
    assert!(s.execute("ai.designContext", &json!({"scope":"selection","notes":true})).is_err());
    Ok(())
}

#[test]
fn assets_notes_and_paths_never_escape_the_approved_context() -> Result<()> {
    let mut s = Session::with_new();
    s.execute("slide.notes", &json!({"text":"PRIVATE_CURRENT_NOTES"}))?;
    let add_image = |s: &mut Session, name: &str, data: &[u8]| -> Result<MediaId> {
        s.edit(|doc, selection| {
            let asset = doc.add_media(name, "image/png", data.to_vec()).ok_or_else(|| error("No asset ID"))?;
            let id = ShapeId(doc.alloc_id().ok_or_else(|| error("No shape ID"))?);
            Arc::make_mut(&mut doc.slides[selection.slide]).shapes.push(Shape {
                id,
                kind: ShapeKind::Picture { fill: deckcraft_model::style::PictureFill { media: asset, ..Default::default() } },
                ..Default::default()
            });
            Ok(asset)
        })
    };
    let approved = add_image(&mut s, "C:/PRIVATE_PATH/approved.png", b"approved metadata-only fixture")?;
    s.execute("slide.new", &json!({"title":"PRIVATE_OTHER_SLIDE"}))?;
    s.execute("slide.notes", &json!({"text":"PRIVATE_OTHER_NOTES"}))?;
    let other = add_image(&mut s, "C:/PRIVATE_PATH/unapproved.png", b"other metadata-only fixture")?;
    s.execute("slide.go", &json!({"index":0}))?;
    let context = snapshot(&mut s, "slide", false)?;
    assert_eq!(context.assets.len(), 1);
    assert_eq!(context.assets[0].id, approved);
    assert_ne!(context.assets[0].id, other);
    let value = serde_json::to_string(&context).map_err(|e| error(e.to_string()))?;
    for private in ["PRIVATE_OTHER_SLIDE", "PRIVATE_CURRENT_NOTES", "PRIVATE_OTHER_NOTES", "PRIVATE_PATH"] {
        assert!(!value.contains(private));
    }
    let leaf = s.doc()?.doc.slides[0].shapes[0].id;
    s.doc_mut()?.selection.shapes = vec![leaf];
    assert!(snapshot(&mut s, "selection", false)?.assets.is_empty());
    let notes = snapshot(&mut s, "slide", true)?;
    assert_eq!(notes.slides[0].notes.as_deref(), Some("PRIVATE_CURRENT_NOTES"));
    assert_eq!(snapshot(&mut s, "deck", false)?.assets.len(), 2);
    Ok(())
}

fn proposal(context: &Snapshot, ops: Value) -> Value {
    json!({"contextId":context.context_id,"plan":{"version":2,"summary":"Bản nháp thiết kế","operations":ops}})
}
fn cover() -> Value {
    json!({"kind":"compose_slide","append":true,"recipeId":"vs.cover","recipeVersion":1,"themeId":"vs.clean","slotValues":{"title":"Đồ án tiếng Việt","subtitle":"Giữ nguyên dữ liệu đã duyệt"}})
}

#[test]
fn recipe_draft_is_isolated_and_applies_with_one_undo_boundary() -> Result<()> {
    let mut s = Session::with_new();
    let context = snapshot(&mut s, "slide", false)?;
    let before = s.doc()?.doc.clone();
    let revision = s.doc()?.revision;
    let undo = s.doc()?.history.undo.len();
    let dirty = s.execute("file.info", &json!({}))?["dirty"].clone();
    let draft = s.execute("ai.designPreview", &proposal(&context, json!([cover()])))?;
    assert_eq!(draft["applied"], false);
    assert!(draft["planHash"].as_str().is_some_and(|s| s.len() == 64));
    assert!(Arc::ptr_eq(&before, &s.doc()?.doc));
    assert_eq!(revision, s.doc()?.revision);
    assert_eq!(undo, s.doc()?.history.undo.len());
    assert_eq!(s.execute("file.info", &json!({}))?["dirty"], dirty);
    let trial = &s.design.drafts.back().ok_or_else(|| error("No draft"))?.doc;
    assert_eq!(trial.slides.len(), 2);
    assert_eq!(before.slides.len(), 1);
    assert!(Arc::ptr_eq(&before.slides[0], &trial.slides[0]));
    s.execute("ai.designApply", &json!({"draftId":draft["draftId"]}))?;
    let after = s.doc()?.doc.clone();
    assert_eq!(after.slides.len(), 2);
    assert_eq!(s.doc()?.history.undo.len(), undo + 1);
    assert!(s.execute("ai.designApply", &json!({"draftId":draft["draftId"]})).is_err());
    s.execute("edit.undo", &json!({}))?;
    assert!(Arc::ptr_eq(&before, &s.doc()?.doc));
    s.execute("edit.redo", &json!({}))?;
    assert!(Arc::ptr_eq(&after, &s.doc()?.doc));
    Ok(())
}

#[test]
fn malformed_plans_and_a_late_invalid_operation_never_commit_partial_changes() -> Result<()> {
    let mut s = Session::with_new();
    let context = snapshot(&mut s, "slide", false)?;
    let before = s.doc()?.doc.clone();
    let history = s.doc()?.history.undo.len();
    let page = context.slides[0].id;
    let object = context.slides[0].objects[0].id;
    let mut bad = Vec::new();
    let mut wrong = proposal(&context, json!([cover()]));
    wrong["plan"]["version"] = json!(1);
    bad.push(wrong);
    bad.push(proposal(&context, json!([{"kind":"file.export","path":"C:/PRIVATE"}])));
    for (key, value) in [("recipeId", json!("unknown")), ("recipeVersion", json!(20)), ("themeId", json!("unknown")), ("append", json!(false))] {
        let mut op = cover();
        op[key] = value;
        bad.push(proposal(&context, json!([op])));
    }
    let mut op = cover();
    op["slotValues"]["unknown"] = json!("data");
    bad.push(proposal(&context, json!([op])));
    let mut op = cover();
    op["slotValues"] = json!({});
    bad.push(proposal(&context, json!([op])));
    let mut op = cover();
    op["slotValues"]["title"] = json!("ấ".repeat(40_000));
    bad.push(proposal(&context, json!([op])));
    bad.push(proposal(&context, json!(vec![cover(); 51])));
    bad.push(proposal(&context, json!([{"kind":"set_bounds","slideId":page,"shapeId":object,"bounds":{"x":null,"y":0,"width":40,"height":40}}])));
    bad.push(proposal(&context, json!([{"kind":"set_style","slideId":page,"shapeId":object,"style":{"size":12}}])));
    bad.push(proposal(&context, json!([{"kind":"set_style","slideId":page,"shapeId":object,"style":{"unknown":true}}])));
    bad.push(proposal(&context,json!([{"kind":"set_text","slideId":page,"shapeId":object,"text":"MUST_NOT_COMMIT"},{"kind":"set_bounds","slideId":page,"shapeId":9999999,"bounds":{"x":0,"y":0,"width":10,"height":10}}])));
    let mut forged = proposal(&context, json!([cover()]));
    forged["snapshot"] = json!({"scope":"deck"});
    bad.push(forged);
    for value in bad {
        assert!(s.execute("ai.designPreview", &value).is_err(), "invalid plan accepted");
        assert!(Arc::ptr_eq(&before, &s.doc()?.doc));
        assert_eq!(history, s.doc()?.history.undo.len());
        assert!(s.design.drafts.is_empty());
    }
    Ok(())
}

#[test]
fn local_styles_bounds_and_alignment_keep_shared_masters_and_other_pages_intact() -> Result<()> {
    let mut s = Session::with_new();
    s.execute("slide.new", &json!({"title":"Other page"}))?;
    s.execute("slide.go", &json!({"index":0}))?;
    let context = snapshot(&mut s, "slide", false)?;
    let page = context.slides[0].id;
    let object = context.slides[0].objects[0].id;
    let master = s.doc()?.doc.masters[0].clone();
    let other = s.doc()?.doc.slides[1].clone();
    let ids: Vec<_> = context.slides[0].objects.iter().map(|o| o.id).collect();
    let draft=s.execute("ai.designPreview",&proposal(&context,json!([
        {"kind":"set_text","slideId":page,"shapeId":object,"text":"Nội dung được duyệt"},
        {"kind":"set_style","slideId":page,"shapeId":object,"style":{"font":"Inter","size":32,"bold":true,"color":[20,40,60,255],"align":"center"}},
        {"kind":"set_bounds","slideId":page,"shapeId":object,"bounds":{"x":70,"y":90,"width":600,"height":120}},
        {"kind":"set_fill","slideId":page,"shapeId":object,"fill":{"kind":"solid","color":[240,245,250,255]}},
        {"kind":"align_objects","slideId":page,"shapeIds":ids,"edge":"left","relativeTo":"slide"}
    ])))?;
    s.execute("ai.designApply", &json!({"draftId":draft["draftId"]}))?;
    assert!(Arc::ptr_eq(&master, &s.doc()?.doc.masters[0]));
    assert!(Arc::ptr_eq(&other, &s.doc()?.doc.slides[1]));
    let updated = snapshot(&mut s, "slide", false)?;
    let shape = &updated.slides[0].objects[0];
    assert_eq!(shape.text.as_deref(), Some("Nội dung được duyệt"));
    assert_eq!(shape.styles[0].size, 32.);
    assert!(shape.styles[0].bold);
    assert_eq!(shape.styles[0].align, "center");
    assert!((shape.world_bounds[0]).abs() < 0.001);
    assert_eq!(shape.fill["color"], json!([240, 245, 250, 255]));
    Ok(())
}

#[test]
fn composition_slot_patches_use_declared_bindings_and_keep_verbatim_text() -> Result<()> {
    let mut s = Session::with_new();
    let context = snapshot(&mut s, "slide", false)?;
    let mut op = cover();
    let verbatim = "Nguyên văn: 42 → 31 phút; ấ, ≤, ≥.";
    op["slotValues"]["subtitle"] = json!(verbatim);
    op["slotStyles"] = json!({"subtitle":{"size":25,"italic":true}});
    op["slotBounds"] = json!({"subtitle":{"x":60,"y":315,"width":530,"height":130}});
    let draft = s.execute("ai.designPreview", &proposal(&context, json!([op.clone()])))?;
    let trial = &s.design.drafts.back().ok_or_else(|| error("No draft"))?.doc;
    let text = trial.slides[1]
        .shapes
        .iter()
        .find(|o| o.tags.iter().any(|(k, v)| k == "vietslide.slot" && v == "subtitle"))
        .ok_or_else(|| error("No subtitle"))?;
    assert_eq!(text.text.as_ref().map(|t| t.text()).as_deref(), Some(verbatim));
    assert_eq!(text.xfrm.map(|x| x.y), Some(315.));
    s.execute("ai.designCancel", &json!({"draftId":draft["draftId"]}))?;
    assert!(s.design.drafts.is_empty());
    assert_eq!(s.doc()?.doc.slides.len(), 1);
    op["slotStyles"] = json!({"unknown":{"bold":true}});
    assert!(s.execute("ai.designPreview", &proposal(&context, json!([op]))).is_err());
    Ok(())
}

#[test]
fn selection_and_locked_groups_cannot_be_escalated_by_a_plan() -> Result<()> {
    let mut s = Session::with_new();
    let id = s.doc()?.doc.slides[0].shapes[0].id;
    s.doc_mut()?.selection.shapes = vec![id];
    let context = snapshot(&mut s, "selection", false)?;
    let page = context.slides[0].id;
    let other = s.doc()?.doc.slides[0].shapes[1].id;
    for op in [
        cover(),
        json!({"kind":"set_notes","slideId":page,"text":"unapproved"}),
        json!({"kind":"set_style","slideId":page,"shapeId":other,"style":{"bold":true}}),
    ] {
        assert!(s.execute("ai.designPreview", &proposal(&context, json!([op]))).is_err());
    }
    s.edit(|doc, _| {
        Arc::make_mut(&mut doc.slides[0]).shape_mut(id).ok_or_else(|| error("No object"))?.locked = true;
        Ok(())
    })?;
    let locked = snapshot(&mut s, "slide", false)?;
    assert!(
        s.execute(
            "ai.designPreview",
            &proposal(&locked, json!([{"kind":"set_bounds","slideId":page,"shapeId":id,"bounds":{"x":50,"y":50,"width":300,"height":80}}]))
        )
        .is_err()
    );
    Ok(())
}

#[test]
fn edits_switches_cancel_and_expired_ids_release_drafts_without_touching_history() -> Result<()> {
    let mut s = Session::with_new();
    let context = snapshot(&mut s, "slide", false)?;
    let before = s.doc()?.doc.clone();
    let draft = s.execute("ai.designPreview", &proposal(&context, json!([cover()])))?;
    s.execute("ai.designCancel", &json!({}))?;
    assert!(s.design.drafts.is_empty());
    assert!(s.design.contexts.is_empty());
    assert!(Arc::ptr_eq(&before, &s.doc()?.doc));
    assert!(s.execute("ai.designApply", &json!({"draftId":draft["draftId"]})).is_err());
    let context = snapshot(&mut s, "slide", false)?;
    let draft = s.execute("ai.designPreview", &proposal(&context, json!([cover()])))?;
    s.execute("slide.notes", &json!({"text":"Sửa tay khi đang chờ"}))?;
    let edited = s.doc()?.doc.clone();
    assert!(s.design.drafts.is_empty());
    assert!(s.execute("ai.designApply", &json!({"draftId":draft["draftId"]})).is_err());
    assert!(Arc::ptr_eq(&edited, &s.doc()?.doc));
    let context = snapshot(&mut s, "slide", false)?;
    let draft = s.execute("ai.designPreview", &proposal(&context, json!([cover()])))?;
    s.execute("file.new", &json!({}))?;
    assert!(s.design.drafts.is_empty());
    s.set_active(0);
    assert!(s.execute("ai.designApply", &json!({"draftId":draft["draftId"]})).is_err());
    assert!(Arc::ptr_eq(&edited, &s.doc()?.doc));
    Ok(())
}

#[test]
fn draft_render_and_local_evidence_use_actual_text_layout_without_committing() -> Result<()> {
    let mut s = Session::with_new();
    s.execute(
        "design.applyRecipe",
        &json!({"recipeId":"vs.title-body","themeId":"vs.clean","slotValues":{"title":"Bài gốc","body":"Nội dung gốc ngắn."}}),
    )?;
    let context = snapshot(&mut s, "slide", false)?;
    let page = context.slides[0].id;
    let before = s.doc()?.doc.clone();
    let long = "Giữ nguyên văn tiếng Việt và các số 42, 31. ".repeat(100);
    let draft=s.execute("ai.designPreview",&proposal(&context,json!([{"kind":"compose_slide","slideId":page,"recipeId":"vs.title-body","recipeVersion":1,"themeId":"vs.night","slotValues":{"title":"Bản nháp mới","body":long}}])))?;
    let a = s.execute("ai.designRender", &json!({"draftId":draft["draftId"],"slideId":page,"stage":"before","width":640}))?;
    let b = s.execute("ai.designRender", &json!({"draftId":draft["draftId"],"slideId":page,"stage":"after","width":640}))?;
    let (expected, _, _) = crate::cmd::file::render_png(&before, 0, 640.0 / before.slide_size.width, false);
    assert_eq!(a["png"], json!(crate::cmd::base64_encode(&expected)));
    assert_ne!(a["png"], b["png"]);
    let report = s.execute("ai.designCheck", &json!({"draftId":draft["draftId"]}))?;
    assert!(!report["reports"][0]["overflow"].as_array().is_none_or(Vec::is_empty));
    assert_eq!(report["overlapsAreCandidates"], true);
    assert!(Arc::ptr_eq(&before, &s.doc()?.doc));
    let stored = &s.design.drafts.back().ok_or_else(|| error("No draft"))?.doc;
    assert!(stored.slides[0].shapes.iter().any(|o| o.text.as_ref().is_some_and(|t| t.text() == long)));
    Ok(())
}

#[test]
fn selection_checks_exclude_unapproved_objects_and_full_slide_images() -> Result<()> {
    let mut s = Session::with_new();
    let id = s.doc()?.doc.slides[0].shapes[0].id;
    s.doc_mut()?.selection.shapes = vec![id];
    let context = snapshot(&mut s, "selection", false)?;
    let page = context.slides[0].id;
    let draft =
        s.execute("ai.designPreview", &proposal(&context, json!([{"kind":"set_text","slideId":page,"shapeId":id,"text":"Nội dung được chọn"}])))?;
    assert!(s.execute("ai.designRender", &json!({"draftId":draft["draftId"],"slideId":page})).is_err());
    let report = s.execute("ai.designCheck", &json!({"draftId":draft["draftId"]}))?;
    for text in report["reports"][0]["evidence"]["text"].as_array().ok_or_else(|| error("No text evidence"))? {
        assert_eq!(text["shapeId"], json!(id));
    }
    Ok(())
}

#[test]
fn alignment_uses_world_coordinates_for_a_rotated_group_without_moving_its_sibling() -> Result<()> {
    let mut s = Session::with_new();
    let leaf = s.edit(|doc, selection| {
        let group = ShapeId(doc.alloc_id().ok_or_else(|| error("No ID"))?);
        let leaf = ShapeId(doc.alloc_id().ok_or_else(|| error("No ID"))?);
        let other = ShapeId(doc.alloc_id().ok_or_else(|| error("No ID"))?);
        let children = vec![
            Shape { id: leaf, xfrm: Some(Xfrm::new(10., 20., 50., 25.)), text: Some(TextBody::from_text("Chọn")), ..Default::default() },
            Shape {
                id: other, xfrm: Some(Xfrm::new(100., 50., 20., 20.)), text: Some(TextBody::from_text("Không di chuyển")), ..Default::default()
            },
        ];
        Arc::make_mut(&mut doc.slides[0]).shapes = vec![Shape {
            id: group,
            xfrm: Some(Xfrm { rot: 90., ..Xfrm::new(50., 70., 400., 200.) }),
            kind: ShapeKind::Group { children, child: Xfrm::new(0., 0., 200., 100.) },
            ..Default::default()
        }];
        selection.shapes = vec![leaf];
        Ok(leaf)
    })?;
    let original = snapshot(&mut s, "slide", false)?;
    let context = snapshot(&mut s, "selection", false)?;
    let page = context.slides[0].id;
    let draft = s.execute(
        "ai.designPreview",
        &proposal(&context, json!([{"kind":"align_objects","slideId":page,"shapeIds":[leaf],"edge":"left","relativeTo":"slide"}])),
    )?;
    s.execute("ai.designApply", &json!({"draftId":draft["draftId"]}))?;
    let after = snapshot(&mut s, "slide", false)?;
    let target = after.slides[0].objects.iter().find(|o| o.id == leaf).ok_or_else(|| error("No leaf"))?;
    assert!(target.world_bounds[0].abs() < 0.001);
    let untouched = original.slides[0].objects.iter().find(|o| o.text.as_deref() == Some("Không di chuyển")).ok_or_else(|| error("No sibling"))?;
    let actual = after.slides[0].objects.iter().find(|o| o.id == untouched.id).ok_or_else(|| error("Sibling lost"))?;
    assert_eq!(actual.text, untouched.text);
    for (a, b) in actual.world_bounds.iter().zip(untouched.world_bounds) {
        assert!((a - b).abs() < 0.001);
    }
    Ok(())
}

#[test]
fn approved_image_replacement_roundtrips_undo_and_missing_assets_invalidate_a_draft() -> Result<()> {
    let mut s = Session::with_new();
    let (picture, approved, unapproved) = s.edit(|doc, _| {
        let mut result = Vec::new();
        for (i, color) in [[240, 10, 20, 255], [20, 230, 30, 255], [30, 40, 220, 255]].into_iter().enumerate() {
            let mut png = std::io::Cursor::new(Vec::new());
            image::RgbaImage::from_pixel(8, 8, image::Rgba(color)).write_to(&mut png, image::ImageFormat::Png).map_err(|e| error(e.to_string()))?;
            let id = doc.add_media("synthetic-test.png", "image/png", png.into_inner()).ok_or_else(|| error("No asset"))?;
            let shape = ShapeId(doc.alloc_id().ok_or_else(|| error("No ID"))?);
            if i < 2 {
                Arc::make_mut(&mut doc.slides[0]).shapes.push(Shape {
                    id: shape,
                    xfrm: Some(Xfrm::new(80. + i as f64 * 200., 200., 120., 100.)),
                    kind: ShapeKind::Picture { fill: deckcraft_model::style::PictureFill { media: id, ..Default::default() } },
                    ..Default::default()
                });
            }
            result.push((shape, id));
        }
        Ok((result[0].0, result[1].1, result[2].1))
    })?;
    let context = snapshot(&mut s, "slide", false)?;
    let page = context.slides[0].id;
    assert!(s.doc()?.doc.media(unapproved).is_some());
    assert!(!context.assets.iter().any(|a| a.id == unapproved));
    let op = |asset| json!({"kind":"set_asset","slideId":page,"shapeId":picture,"assetRef":asset});
    assert!(s.execute("ai.designPreview", &proposal(&context, json!([op(unapproved)]))).is_err());
    let before = s.doc()?.doc.clone();
    let draft = s.execute("ai.designPreview", &proposal(&context, json!([op(approved)])))?;
    s.execute("ai.designApply", &json!({"draftId":draft["draftId"]}))?;
    assert!(matches!(s.doc()?.doc.slides[0].shape(picture).map(|s|&s.kind),Some(ShapeKind::Picture{fill}) if fill.media==approved));
    s.execute("edit.undo", &json!({}))?;
    assert!(Arc::ptr_eq(&before, &s.doc()?.doc));
    let context = snapshot(&mut s, "slide", false)?;
    let draft = s.execute("ai.designPreview", &proposal(&context, json!([op(approved)])))?;
    // Deliberately bypass the revision counter to exercise the asset fingerprint too.
    Arc::make_mut(&mut s.doc_mut()?.doc).media.retain(|m| m.id != approved);
    assert!(s.execute("ai.designApply", &json!({"draftId":draft["draftId"]})).is_err());
    s.execute("ai.designCancel", &json!({}))?;
    assert!(s.design.drafts.is_empty());
    assert!(before.media(approved).is_some());
    Ok(())
}

#[test]
fn changed_font_revision_invalidates_the_render_environment_of_a_pending_draft() -> Result<()> {
    let mut s = Session::with_new();
    let context = snapshot(&mut s, "slide", false)?;
    let before = s.doc()?.doc.clone();
    let draft = s.execute("ai.designPreview", &proposal(&context, json!([cover()])))?;
    // Simulate an older captured epoch without refreshing the process-global font DB
    // while other tests may be rendering. Isolated FontDb tests cover epoch updates.
    for grant in &mut s.design.contexts {
        grant.font_revision = grant.font_revision.wrapping_add(1);
    }
    for cached in &mut s.design.drafts {
        cached.snapshot.font_revision = cached.snapshot.font_revision.wrapping_add(1);
    }
    assert!(s.execute("ai.designApply", &json!({"draftId":draft["draftId"]})).is_err());
    assert!(s.design.drafts.is_empty());
    assert!(Arc::ptr_eq(&before, &s.doc()?.doc));
    Ok(())
}

#[test]
fn bounded_draft_eviction_releases_trial_documents_without_dirtying_the_live_document() -> Result<()> {
    let mut s = Session::with_new();
    let context = snapshot(&mut s, "slide", false)?;
    let before = s.doc()?.doc.clone();
    let revision = s.doc()?.revision;
    let history = s.doc()?.history.undo.len();
    let dirty = s.execute("file.info", &json!({}))?["dirty"].clone();
    let first = s.execute("ai.designPreview", &proposal(&context, json!([cover()])))?;
    let weak = Arc::downgrade(&s.design.drafts.back().ok_or_else(|| error("No draft"))?.doc);
    for _ in 0..drafts::LIMIT {
        s.execute("ai.designPreview", &proposal(&context, json!([cover()])))?;
    }
    assert!(weak.upgrade().is_none(), "eviction must release the isolated document");
    assert!(s.execute("ai.designApply", &json!({"draftId":first["draftId"]})).is_err());
    for _ in 0..=CONTEXT_LIMIT {
        snapshot(&mut s, "slide", false)?;
    }
    assert!(s.execute("ai.designPreview", &proposal(&context, json!([cover()]))).is_err());
    s.execute("ai.designCancel", &json!({}))?;
    assert!(s.design.drafts.is_empty() && s.design.contexts.is_empty());
    assert!(Arc::ptr_eq(&before, &s.doc()?.doc));
    assert_eq!(s.doc()?.revision, revision);
    assert_eq!(s.doc()?.history.undo.len(), history);
    assert_eq!(s.execute("file.info", &json!({}))?["dirty"], dirty);
    Ok(())
}
