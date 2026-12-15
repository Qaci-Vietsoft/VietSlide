//! Render every current recipe/theme combination as native editable slides.
use deckcraft_engine::{
    Session,
    cmd::file::render_png,
    slide_design::{RECIPES, THEMES, demo, qa},
};
use serde_json::json;
use std::{error::Error, fs, path::PathBuf, time::Instant};

fn main() -> Result<(), Box<dyn Error>> {
    let out = PathBuf::from(std::env::args().nth(1).ok_or("Pass an output directory")?);
    fs::create_dir_all(&out)?;
    let mut session = Session::with_new();
    let mut results = Vec::new();
    for recipe in RECIPES {
        for theme in THEMES {
            let mut input = demo::composition(recipe.id, theme.id)?;
            input.append = !results.is_empty();
            let preview = session.execute("design.previewRecipe", &serde_json::to_value(&input)?)?;
            if preview["reviewRequired"] != false {
                return Err("Fresh demo has unexpected retained content".into());
            }
            session.execute("design.applyRecipe", &serde_json::to_value(input)?)?;
            let doc = &session.doc()?.doc;
            let index = doc.slides.len() - 1;
            let evidence = qa::check(doc, index);
            if evidence.text.iter().any(|t| t.overflow || t.missing_glyphs > 0) || !evidence.outside_canvas.is_empty() {
                return Err(format!("Catalog layout needs correction: {} / {}: {}", recipe.id, theme.id, serde_json::to_string(&evidence)?).into());
            }
            let start = Instant::now();
            let (png, w, h) = render_png(doc, index, 1280.0 / doc.slide_size.width, false);
            let filename = format!("{}--{}.png", recipe.id, theme.id);
            fs::write(out.join(&filename), png)?;
            results.push(json!({"recipeId":recipe.id,"themeId":theme.id,"file":filename,"width":w,"height":h,"milliseconds":start.elapsed().as_secs_f64()*1000.,"qa":evidence}));
        }
    }
    let doc = &session.doc()?.doc;
    let pptx = deckcraft_pptx::export(doc)?;
    let reopened = deckcraft_pptx::import(&pptx)?;
    if doc.slides.len() != reopened.slides.len() {
        return Err("Catalog PPTX lost slides".into());
    }
    for (a, b) in doc.slides.iter().zip(&reopened.slides) {
        let texts = |slide: &deckcraft_model::Slide| slide.shapes.iter().filter_map(|s| s.text.as_ref().map(|t| t.text())).collect::<Vec<_>>();
        if texts(a) != texts(b) || a.shapes.len() != b.shapes.len() {
            return Err("Catalog PPTX lost editable content".into());
        }
    }
    fs::write(out.join("editable-catalog.pptx"), pptx)?;
    let mut fallback = doc.as_ref().clone();
    let slide = std::sync::Arc::make_mut(&mut fallback.slides[0]);
    for shape in &mut slide.shapes {
        if let Some(body) = &mut shape.text {
            for paragraph in &mut body.paragraphs {
                for run in &mut paragraph.runs {
                    run.props.font = Some("VietSlide Missing Fixture Family".into());
                }
            }
        }
    }
    let placed = deckcraft_render::place_slide(&fallback, 0);
    let families: std::collections::BTreeSet<_> = placed.texts.iter().flat_map(|t| &t.layout.runs).map(|r| r.face.family.as_str()).collect();
    let fallback_evidence = qa::check(&fallback, 0);
    if fallback_evidence.text.iter().any(|t| t.missing_glyphs > 0) || families.contains("VietSlide Missing Fixture Family") {
        return Err("Missing font did not resolve to a working fallback".into());
    }
    let (png, _, _) = render_png(&fallback, 0, 1280.0 / fallback.slide_size.width, false);
    fs::write(out.join("missing-font-fallback.png"), png)?;
    fs::write(
        out.join("missing-font-fallback.json"),
        serde_json::to_vec_pretty(&json!({"requested":"VietSlide Missing Fixture Family","actualFamilies":families,"qa":fallback_evidence}))?,
    )?;
    fs::write(out.join("catalog.json"), serde_json::to_vec_pretty(&session.execute("design.catalog", &json!({}))?)?)?;
    fs::write(
        out.join("renders.json"),
        serde_json::to_vec_pretty(
            &json!({"combinations":results,"pptxRoundTripTextAndObjects":true,"mode":"Offline synthetic fixture; no model calls or user aesthetic approval"}),
        )?,
    )?;
    println!("Rendered {} combinations to {}", results.len(), out.display());
    Ok(())
}
