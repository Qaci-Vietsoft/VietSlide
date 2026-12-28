use super::*;
use crate::Session;
use std::sync::Arc;

fn request(recipe: &str) -> Value {
    let slots = match recipe {
        "vs.compare" => json!({"title":"Hai cách tổ chức","left":"Giữ nguyên 42 phút","right":"Đo lại 31 phút"}),
        "vs.image-text" => json!({"title":"Chữ và ảnh","body":"Tiếng Việt: ấ, ≤, ≥, 1.250.000 ₫."}),
        _ => json!({"title":"Thư viện xanh","subtitle":"Giữ nguyên văn tiếng Việt."}),
    };
    json!({"recipeId":recipe,"themeId":"vs.clean","slotValues":slots})
}

#[test]
fn preview_does_not_edit_and_apply_has_one_undo_boundary() -> Result<()> {
    let mut s = Session::with_new();
    let before = s.doc()?.doc.clone();
    let revision = s.doc()?.revision;
    let undo = s.doc()?.history.undo.len();
    let p = request("vs.compare");
    let preview = s.execute("design.previewRecipe", &p)?;
    assert!(!preview["objects"].as_array().is_none_or(Vec::is_empty));
    assert!(Arc::ptr_eq(&before, &s.doc()?.doc));
    assert_eq!(revision, s.doc()?.revision);
    assert_eq!(undo, s.doc()?.history.undo.len());
    s.execute("design.applyRecipe", &p)?;
    let after = s.doc()?.doc.clone();
    assert!(after.slides[0].shapes.iter().any(|o| o.text.as_ref().is_some_and(|t| t.text().contains("42 phút"))));
    assert_eq!(undo + 1, s.doc()?.history.undo.len());
    s.execute("edit.undo", &json!({}))?;
    assert!(Arc::ptr_eq(&before, &s.doc()?.doc));
    s.execute("edit.redo", &json!({}))?;
    assert!(Arc::ptr_eq(&after, &s.doc()?.doc));
    Ok(())
}

#[test]
fn synthetic_briefs_keep_long_and_verbatim_text_across_themes() -> Result<()> {
    let fixtures: Value = serde_json::from_str(include_str!("../../tests/fixtures/design-briefs.json")).map_err(|e| fail(e.to_string()))?;
    for brief in fixtures["briefs"].as_array().ok_or_else(|| fail("missing briefs"))? {
        let mut s = Session::with_new();
        let mut p = request("vs.cover");
        p["slotValues"]["title"] = brief["title"].clone();
        p["slotValues"]["subtitle"] = brief["long"].clone();
        p["slotValues"]["footer"] = brief["verbatim"].clone();
        for theme in THEMES {
            p["themeId"] = json!(theme.id);
            s.execute("design.applyRecipe", &p)?;
            let page = &s.doc()?.doc.slides[0];
            for key in ["long", "verbatim"] {
                assert!(page.shapes.iter().any(|o| o.text.as_ref().is_some_and(|t| Some(t.text().as_str()) == brief[key].as_str())));
            }
        }
    }
    Ok(())
}

#[test]
fn invalid_inputs_and_locked_targets_preserve_document_and_history() -> Result<()> {
    let mut s = Session::with_new();
    let before = s.doc()?.doc.clone();
    let undo = s.doc()?.history.undo.len();
    let mut invalid = Vec::new();
    for (key, value) in [
        ("recipeId", json!("unknown")),
        ("themeId", json!("unknown")),
        ("recipeVersion", json!(999)),
        ("slideId", json!(999999)),
        ("extra", json!(true)),
    ] {
        let mut p = request("vs.cover");
        p[key] = value;
        invalid.push(p);
    }
    let mut p = request("vs.cover");
    p["slotValues"]["title"] = json!("");
    invalid.push(p);
    let mut p = request("vs.cover");
    p["slotValues"]["invented"] = json!("lost content");
    invalid.push(p);
    let mut p = request("vs.image-text");
    p["slotValues"]["image"] = json!({"assetRef":999999});
    invalid.push(p);
    for p in invalid {
        assert!(s.execute("design.applyRecipe", &p).is_err());
        assert!(Arc::ptr_eq(&before, &s.doc()?.doc));
        assert_eq!(undo, s.doc()?.history.undo.len());
    }
    s.execute("design.applyRecipe", &request("vs.cover"))?;
    s.edit(|doc, _| {
        Arc::make_mut(&mut doc.slides[0]).shapes[0].locked = true;
        Ok(())
    })?;
    let locked = s.doc()?.doc.clone();
    assert!(s.execute("design.applyRecipe", &request("vs.compare")).is_err());
    assert!(Arc::ptr_eq(&locked, &s.doc()?.doc));
    Ok(())
}

#[test]
fn append_keeps_previous_slide_and_four_by_three_is_not_stretched() -> Result<()> {
    let mut s = Session::with_new();
    s.execute("design.applyRecipe", &request("vs.cover"))?;
    let old = s.doc()?.doc.slides[0].clone();
    let mut p = request("vs.compare");
    p["append"] = json!(true);
    s.execute("design.applyRecipe", &p)?;
    assert!(Arc::ptr_eq(&old, &s.doc()?.doc.slides[0]));
    s.execute("file.new", &json!({"size":[720,540],"blank":true}))?;
    let before = s.doc()?.doc.clone();
    assert!(s.execute("design.applyRecipe", &request("vs.cover")).is_err());
    assert!(Arc::ptr_eq(&before, &s.doc()?.doc));
    Ok(())
}

#[test]
fn local_evidence_measures_overflow_without_changing_or_shortening_text() -> Result<()> {
    let mut s = Session::with_new();
    let mut p = request("vs.image-text");
    s.execute("design.applyRecipe", &p)?;
    let short = qa::check(&s.doc()?.doc, 0);
    assert!(short.text.iter().all(|t| !t.overflow));
    let long = "Giữ nguyên văn toàn bộ nội dung tiếng Việt. ".repeat(100);
    p["slotValues"]["body"] = json!(long);
    s.execute("design.applyRecipe", &p)?;
    let before = s.doc()?.doc.clone();
    let report = qa::check(&before, 0);
    assert!(report.text.iter().any(|t| t.overflow && t.content_height > t.available_height));
    assert!(Arc::ptr_eq(&before, &s.doc()?.doc));
    assert!(before.slides[0].shapes.iter().any(|o| o.text.as_ref().is_some_and(|t| t.text() == long)));
    assert!(report.text.iter().all(|t| t.font_scale == 1.0));
    // The image panel deliberately contains its hint text: it is a candidate, not an error.
    assert!(!report.overlap_candidates.is_empty());
    Ok(())
}

#[test]
fn changing_recipe_reuses_shared_slots_and_retains_unmapped_content() -> Result<()> {
    let mut s = Session::with_new();
    s.execute("design.applyRecipe", &request("vs.compare"))?;
    let original = s.doc()?.doc.slides[0].clone();
    let p = json!({"recipeId":"vs.cover","themeId":"vs.night","slotValues":{}});
    let preview = s.execute("design.previewRecipe", &p)?;
    assert_eq!(preview["reviewRequired"], true);
    s.execute("design.applyRecipe", &p)?;
    let page = &s.doc()?.doc.slides[0];
    for old in original.shapes.iter().filter(|o| o.text.as_ref().is_some_and(|t| !t.is_empty())) {
        assert!(page.shapes.iter().any(|o| o.text.as_ref().is_some_and(|t| old.text.as_ref().is_some_and(|b| t.text() == b.text()))));
    }
    let preserved_ids = preview["preservedObjectIds"].as_array().ok_or_else(|| fail("missing retained IDs"))?;
    for id in preserved_ids {
        let old = original.shapes.iter().find(|o| json!(o.id) == *id).ok_or_else(|| fail("Retained object was not in the old slide"))?;
        let new = page.shapes.iter().find(|o| o.id == old.id).ok_or_else(|| fail("Retained object was lost"))?;
        assert_eq!(new.xfrm, old.xfrm);
        assert_eq!(new.text, old.text);
    }
    Ok(())
}

#[test]
fn every_native_recipe_roundtrips_and_theme_change_keeps_slot_values() -> Result<()> {
    for recipe in RECIPES {
        let mut s = Session::with_new();
        let slots: serde_json::Map<String, Value> = recipe
            .slots
            .iter()
            .filter(|slot| slot.kind == "text")
            .map(|slot| (slot.key.into(), json!(format!("Tiếng Việt · {}", slot.key))))
            .collect();
        let mut p = json!({"recipeId":recipe.id,"recipeVersion":recipe.version,"themeId":"vs.clean","slotValues":slots});
        s.execute("design.applyRecipe", &p)?;
        let before = s.doc()?.doc.slides[0].clone();
        p["themeId"] = json!("vs.night");
        p["slotValues"] = json!({});
        s.execute("design.applyRecipe", &p)?;
        let doc = &s.doc()?.doc;
        for old in before.shapes.iter().filter(|o| !o.decorative && o.text.is_some()) {
            let binding = old.tags.iter().find(|(k, _)| k == "vietslide.slot");
            let found = doc.slides[0]
                .shapes
                .iter()
                .find(|o| o.tags.iter().find(|(k, _)| k == "vietslide.slot") == binding)
                .ok_or_else(|| fail("Theme lost a content binding"))?;
            assert_eq!(found.text.as_ref().map(TextBody::text), old.text.as_ref().map(TextBody::text));
        }
        let bytes = deckcraft_pptx::export(doc).map_err(|e| fail(e.to_string()))?;
        let reopened = deckcraft_pptx::import(&bytes).map_err(|e| fail(e.to_string()))?;
        assert_eq!(doc.slides[0].shapes.len(), reopened.slides[0].shapes.len());
        for (a, b) in doc.slides[0].shapes.iter().zip(&reopened.slides[0].shapes) {
            assert_eq!(a.text.as_ref().map(TextBody::text), b.text.as_ref().map(TextBody::text));
            assert_eq!(a.tags, b.tags);
        }
    }
    Ok(())
}

#[test]
fn small_wide_slides_keep_main_type_above_the_readability_floor() -> Result<()> {
    let mut s = Session::with_new();
    s.execute("file.new", &json!({"size":[480,270]}))?;
    s.execute("design.applyRecipe", &request("vs.image-text"))?;
    let page = &s.doc()?.doc.slides[0];
    for shape in page.shapes.iter().filter(|s| s.tags.iter().any(|(k, v)| k == "vietslide.slot" && (v == "body" || v == "title"))) {
        let body = shape.text.as_ref().ok_or_else(|| fail("missing text"))?;
        assert!(body.paragraphs.iter().flat_map(|p| &p.runs).all(|r| r.props.size.is_some_and(|pt| pt >= 18.)));
    }
    Ok(())
}

#[test]
fn imported_content_and_nested_locks_are_protected_during_recipe_changes() -> Result<()> {
    let mut s = Session::with_new();
    let original = s.edit(|doc, _| {
        let id = ShapeId(doc.alloc_id().ok_or_else(|| fail("No ID"))?);
        let object = Shape {
            id,
            text: Some(TextBody::from_text("Nội dung nhập vào cần giữ")),
            xfrm: Some(Xfrm::new(70., 210., 320., 80.)),
            ..Default::default()
        };
        Arc::make_mut(&mut doc.slides[0]).shapes.push(object.clone());
        Ok(object)
    })?;
    s.execute("design.applyRecipe", &request("vs.cover"))?;
    let found = s.doc()?.doc.slides[0].shapes.iter().find(|o| o.id == original.id).ok_or_else(|| fail("Imported object lost"))?;
    assert_eq!(found.text, original.text);
    assert_eq!(found.xfrm, original.xfrm);
    s.edit(|doc, _| {
        let mut child = original.clone();
        child.id = ShapeId(doc.alloc_id().ok_or_else(|| fail("No child ID"))?);
        child.locked = true;
        let id = ShapeId(doc.alloc_id().ok_or_else(|| fail("No group ID"))?);
        Arc::make_mut(&mut doc.slides[0]).shapes.push(Shape {
            id,
            kind: ShapeKind::Group { children: vec![child], child: Xfrm::new(0., 0., 320., 80.) },
            xfrm: Some(Xfrm::new(70., 210., 320., 80.)),
            ..Default::default()
        });
        Ok(())
    })?;
    let before = s.doc()?.doc.clone();
    assert!(s.execute("design.applyRecipe", &request("vs.compare")).is_err());
    assert!(Arc::ptr_eq(&before, &s.doc()?.doc));
    Ok(())
}

#[test]
fn plain_text_carried_into_slots_is_not_duplicated_but_other_text_stays() -> Result<()> {
    let mut s = Session::with_new();
    let (carried, kept) = s.edit(|doc, _| {
        let mut make = |text: &str, y: f64| -> Result<Shape> {
            let id = ShapeId(doc.alloc_id().ok_or_else(|| fail("No ID"))?);
            Ok(Shape { id, text: Some(TextBody::from_text(text)), xfrm: Some(Xfrm::new(60., y, 600., 60.)), ..Default::default() })
        };
        let carried = make("Kế hoạch: ra mắt", 40.)?;
        let kept = make("Ghi chú riêng không có trong bố cục", 300.)?;
        let page = Arc::make_mut(&mut doc.slides[0]);
        page.shapes.push(carried.clone());
        page.shapes.push(kept.clone());
        Ok((carried, kept))
    })?;
    let p = json!({"recipeId":"vs.cover","recipeVersion":1,"themeId":"vs.clean","slotValues":{"title":"Kế hoạch","subtitle":"Ra mắt"}});
    s.execute("design.applyRecipe", &p)?;
    let page = &s.doc()?.doc.slides[0];
    assert!(page.shapes.iter().all(|o| o.id != carried.id), "carried text should not stay under its new copy");
    assert!(page.shapes.iter().any(|o| o.id == kept.id), "text the layout does not carry must stay");
    Ok(())
}

#[test]
fn two_stats_fill_the_width_without_an_empty_third_panel() -> Result<()> {
    let mut s = Session::with_new();
    let p = json!({"recipeId":"vs.stats","themeId":"vs.clean","slotValues":{"title":"Kết quả beta","value1":"26%","label1":"thời gian soạn bài giảm","value2":"9/10","label2":"muốn dùng tiếp"}});
    s.execute("design.applyRecipe", &p)?;
    let page = &s.doc()?.doc.slides[0];
    let panels: Vec<_> = page.shapes.iter().filter(|o| o.name.contains("stat") && o.name.ends_with("-panel")).collect();
    assert_eq!(panels.len(), 2, "no empty panel for a missing third value");
    let right = panels.iter().filter_map(|o| o.xfrm.map(|x| x.x + x.w)).fold(0., f64::max);
    assert!(right > s.doc()?.doc.slide_size.width * 0.85, "two panels still span the content width");
    Ok(())
}

/// A designed slide paints fixed colours; choosing a theme afterwards must show on it too.
#[test]
fn a_new_theme_recolours_designed_slides_and_keeps_colours_the_user_set() -> Result<()> {
    use deckcraft_color::SchemeSlot::{Accent1, Accent2, Bg1, Bg2, Tx1, Tx2};
    let mut s = Session::with_new();
    s.execute("design.applyRecipe", &request("vs.cover"))?;
    let mine = Rgba::rgb(1, 2, 3);
    s.edit(|doc, _| {
        let shape = Arc::make_mut(&mut doc.slides[0]).shapes.iter_mut().find(|x| x.name.ends_with("cover-dot")).ok_or_else(|| fail("no dot"))?;
        shape.fill = Some(Fill::solid(ColorRef::rgb(mine)));
        Ok(())
    })?;
    let used = |s: &Session| -> Vec<Rgba> {
        let doc = &s.active().unwrap().doc;
        let ctx = deckcraft_model::resolve::Ctx::for_slide(doc, &doc.slides[0]).unwrap();
        doc.slides[0]
            .shapes
            .iter()
            .flat_map(|x| {
                let run = x.text.iter().flat_map(|t| &t.paragraphs).flat_map(|p| &p.runs).filter_map(|r| r.props.fill.as_ref());
                x.fill.iter().chain(run).filter_map(|f| if let Fill::Solid { color } = f { Some(ctx.color(color, None)) } else { None })
            })
            .collect()
    };
    for theme in ["Ember", "Nocturne"] {
        s.execute("design.theme", &json!({"name": theme}))?;
        let scheme = s.doc()?.doc.masters[0].scheme();
        let colors = used(&s);
        assert!(colors.contains(&mine), "{theme}: a colour the user chose stays");
        assert!(colors.contains(&scheme.get(Accent1)) && colors.contains(&scheme.get(Tx1)));
        let ours = |c: &Rgba| *c == mine || [Bg1, Bg2, Tx1, Tx2, Accent1, Accent2].iter().any(|slot| scheme.get(*slot) == *c);
        assert!(colors.iter().all(ours), "{theme}: {colors:?}");
    }
    Ok(())
}
