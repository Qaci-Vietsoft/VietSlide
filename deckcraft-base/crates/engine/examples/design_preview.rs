//! Reproducible editable-slide PoC. Run with an explicit output directory.
use deckcraft_engine::{Session, cmd::file::render_png};
use deckcraft_model::ShapeKind;
use serde_json::{Value, json};
use std::{error::Error, fs, io::Cursor, path::PathBuf, time::Instant};

fn main() -> Result<(), Box<dyn Error>> {
    let out = PathBuf::from(std::env::args().nth(1).ok_or("Pass an output directory")?);
    fs::create_dir_all(&out)?;
    // Original procedural illustration, not a product screenshot or an external asset.
    let art = image::RgbImage::from_fn(600, 396, |x, y| {
        let card = (70..530).contains(&x) && (70..326).contains(&y);
        let bar = (110..(220 + (y / 60) * 40)).contains(&x) && (100..290).contains(&y) && y % 60 < 26;
        image::Rgb(if bar {
            [21, 94, 239]
        } else if card {
            [255, 255, 255]
        } else {
            [237, 242, 250]
        })
    });
    let mut encoded = Cursor::new(Vec::new());
    art.write_to(&mut encoded, image::ImageFormat::Png)?;
    fs::write(out.join("original-illustration.png"), encoded.get_ref())?;
    let mut s = Session::with_new();
    let asset = s.edit(|doc, _| {
        doc.add_media("original-illustration.png", "image/png", encoded.into_inner())
            .ok_or_else(|| deckcraft_engine::EngineError::BadParams { cmd: "design.preview".into(), msg: "Could not register art".into() })
    })?;
    let fixtures: Value = serde_json::from_str(include_str!("../tests/fixtures/design-briefs.json"))?;
    let mut measures = Vec::new();
    for (i, recipe) in ["vs.cover", "vs.compare", "vs.image-text"].into_iter().enumerate() {
        let b = &fixtures["briefs"][i];
        let slots = match i {
            0 => json!({"title":b["title"],"subtitle":b["short"],"eyebrow":"ĐỒ ÁN · NỘI DUNG GIẢ LẬP","footer":"VietSlide · Bộ kiểm tra bố cục"}),
            1 => {
                json!({"title":b["title"],"leftTitle":"Trước thử nghiệm","left":b["left"],"rightTitle":"Sau thử nghiệm","right":b["right"],"eyebrow":"ĐỐI CHIẾU · DỮ LIỆU GIẢ LẬP","footer":"42 phút → 31 phút là dữ liệu minh họa, chưa phải kết quả thực tế."})
            }
            _ => {
                json!({"title":b["title"],"body":b["short"],"image":{"assetRef":asset},"caption":"Minh họa do VietSlide tạo cho bộ kiểm tra","eyebrow":"Ý TƯỞNG SẢN PHẨM · GIẢ ĐỊNH","footer":b["verbatim"]})
            }
        };
        let theme = ["vs.clean", "vs.editorial", "vs.night"][i];
        let params = json!({"recipeId":recipe,"themeId":theme,"slotValues":slots,"append":i>0});
        let before = s.doc()?.doc.clone();
        s.execute("design.previewRecipe", &params)?;
        if !std::sync::Arc::ptr_eq(&before, &s.doc()?.doc) {
            return Err("Preview changed the document".into());
        }
        s.execute("design.applyRecipe", &params)?;
        let after = s.doc()?.doc.clone();
        s.execute("edit.undo", &json!({}))?;
        if !std::sync::Arc::ptr_eq(&before, &s.doc()?.doc) {
            return Err("Apply did not undo atomically".into());
        }
        s.execute("edit.redo", &json!({}))?;
        if !std::sync::Arc::ptr_eq(&after, &s.doc()?.doc) {
            return Err("Redo changed the applied design".into());
        }
        let shape = s.doc()?.doc.slides[i]
            .shapes
            .iter()
            .find(|o| o.tags.iter().any(|(k, v)| k == "vietslide.slot" && v == "title"))
            .ok_or("No editable title")?
            .id;
        s.execute("text.set", &json!({"id":shape,"text":format!("{} · đã sửa", b["title"].as_str().ok_or("Missing title")?)}))?;
        s.execute("edit.undo", &json!({}))?;
        let start = Instant::now();
        let (png, w, h) = render_png(&s.doc()?.doc, i, 1280.0 / s.doc()?.doc.slide_size.width, false);
        fs::write(out.join(format!("0{}-{}.png", i + 1, recipe.replace("vs.", ""))), png)?;
        let placed = deckcraft_render::place_slide(&s.doc()?.doc, i);
        measures.push(json!({"recipe":recipe,"width":w,"height":h,"milliseconds":start.elapsed().as_millis(),"objects":s.doc()?.doc.slides[i].shapes.len(),"textBlocks":placed.texts.len(),"overflowBlocks":placed.texts.iter().filter(|t|t.layout.overflow).count(),"missingGlyphs":placed.texts.iter().flat_map(|t|&t.layout.runs).flat_map(|r|&r.glyphs).filter(|g|g.0==0).count(),"qa":deckcraft_engine::slide_design::qa::check(&s.doc()?.doc,i)}));
    }
    let doc = s.doc()?.doc.clone();
    let pptx = deckcraft_pptx::export(&doc)?;
    fs::write(out.join("editable-poc.pptx"), &pptx)?;
    let reopened = deckcraft_pptx::import(&pptx)?;
    for (index, (a, b)) in doc.slides.iter().zip(&reopened.slides).enumerate() {
        let texts = |page: &deckcraft_model::Slide| page.shapes.iter().filter_map(|o| o.text.as_ref().map(|t| t.text())).collect::<Vec<_>>();
        if texts(a) != texts(b) {
            return Err(format!("PPTX text changed on slide {index}").into());
        }
        if a.shapes.len() != b.shapes.len() {
            return Err("PPTX objects changed".into());
        }
        if a.tags != b.tags {
            return Err("PPTX recipe metadata changed".into());
        }
        if a.shapes.iter().map(|s| &s.tags).collect::<Vec<_>>() != b.shapes.iter().map(|s| &s.tags).collect::<Vec<_>>() {
            return Err("PPTX slot bindings changed".into());
        }
        let (png, _, _) = render_png(&reopened, index, 1280.0 / reopened.slide_size.width, false);
        fs::write(out.join(format!("reopened-{}.png", index + 1)), png)?;
    }
    if !reopened.slides[2].shapes.iter().any(|o| matches!(o.kind, ShapeKind::Picture { .. })) {
        return Err("Picture flattened or lost".into());
    }
    s.execute("file.export", &json!({"path":out.join("editable-poc.pdf").to_string_lossy(),"format":"pdf"}))?;
    // A separate diagnostic clone deliberately overflows, misses a glyph and rotates a group.
    let mut edge = (*doc).clone();
    let group_id = edge.alloc_id().ok_or("No group id")?;
    let page = std::sync::Arc::make_mut(&mut edge.slides[2]);
    let mut child = page.shapes.iter().find(|o| o.tags.iter().any(|(k, v)| k == "vietslide.slot" && v == "body")).ok_or("Missing body")?.clone();
    if let Some(body) = &mut child.text {
        let props = body.paragraphs[0].runs[0].props.clone();
        *body = deckcraft_model::text::TextBody::from_text(&format!(
            "{}\u{10ffff}",
            fixtures["briefs"][2]["long"].as_str().ok_or("Missing long input")?.repeat(5)
        ));
        for p in &mut body.paragraphs {
            for r in &mut p.runs {
                r.props = props.clone();
            }
        }
    }
    child.xfrm = Some(deckcraft_geom::Xfrm::new(0., 0., 260., 70.));
    page.shapes.clear();
    page.shapes.push(deckcraft_model::Shape {
        id: deckcraft_model::ShapeId(group_id),
        xfrm: Some(deckcraft_geom::Xfrm { rot: 30., ..deckcraft_geom::Xfrm::new(620., 430., 260., 70.) }),
        kind: ShapeKind::Group { children: vec![child], child: deckcraft_geom::Xfrm::new(0., 0., 260., 70.) },
        ..Default::default()
    });
    let evidence = deckcraft_engine::slide_design::qa::check(&edge, 2);
    let (png, _, _) = render_png(&edge, 2, 1280.0 / edge.slide_size.width, false);
    fs::write(out.join("diagnostic-rotated-overflow.png"), png)?;
    fs::write(out.join("diagnostic-rotated-overflow.json"), serde_json::to_vec_pretty(&evidence)?)?;
    if !evidence.text.iter().any(|t| t.overflow && t.missing_glyphs > 0) {
        return Err("Diagnostic overflow/missing glyph was not measured".into());
    }
    let mut warm_ms = Vec::new();
    for _ in 0..5 {
        for index in 0..doc.slides.len() {
            let start = Instant::now();
            let _ = render_png(&doc, index, 1280.0 / doc.slide_size.width, false);
            warm_ms.push(start.elapsed().as_secs_f64() * 1000.);
        }
    }
    warm_ms.sort_by(f64::total_cmp);
    let p95 = warm_ms[(warm_ms.len() * 95).div_ceil(100) - 1];
    fs::write(
        out.join("result.json"),
        serde_json::to_vec_pretty(
            &json!({"slides":measures,"previewIsolated":true,"applyUndoRedo":true,"directTextEditUndo":true,"pptxRoundTripText":true,"pptxRoundTripRecipeTags":true,"pptxRoundTripSlotBindings":true,"pictureEditable":true,"warmRender":{"width":1280,"height":720,"samplesMs":warm_ms,"p95Ms":p95,"threads":std::thread::available_parallelism().map(|p|p.get()).unwrap_or(1),"os":std::env::consts::OS,"arch":std::env::consts::ARCH},"limits":["Three recipes only; not the completed catalog","No real model calls or user aesthetic acceptance","PoC benchmark uses three slides, not the final ten-slide acceptance fixture"]}),
        )?,
    )?;
    println!("PoC artifacts: {}", out.display());
    Ok(())
}
