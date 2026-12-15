//! Local geometric/text evidence, using the export renderer's resolved text layout.
//! Overlaps and rotated AABBs are review candidates, never proof of a design error.
use deckcraft_model::Presentation;
use serde::Serialize;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TextEvidence {
    pub shape_id: u32,
    pub text_index: usize,
    pub bounds: [f64; 4],
    pub overflow: bool,
    pub missing_glyphs: usize,
    pub content_height: f64,
    pub available_height: f64,
    pub font_scale: f64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Report {
    pub slide_index: usize,
    pub text: Vec<TextEvidence>,
    pub outside_canvas: Vec<u32>,
    pub overlap_candidates: Vec<[u32; 2]>,
    pub limitations: &'static str,
}

pub fn check(doc: &Presentation, index: usize) -> Report {
    let placed = deckcraft_render::place_slide(doc, index);
    let text = placed
        .texts
        .iter()
        .enumerate()
        .map(|(i, t)| {
            let rect = t.transform.transform_rect_bbox(t.layout.inner);
            TextEvidence {
                shape_id: t.shape.0,
                text_index: i,
                bounds: [rect.x0, rect.y0, rect.x1, rect.y1],
                overflow: t.layout.overflow,
                missing_glyphs: t.layout.runs.iter().flat_map(|r| &r.glyphs).filter(|g| g.0 == 0).count(),
                content_height: t.layout.content_height,
                available_height: t.layout.inner.height(),
                font_scale: t.layout.font_scale,
            }
        })
        .collect();
    let mut outside_canvas = Vec::new();
    let mut overlap_candidates = Vec::new();
    for (i, a) in placed.shapes.iter().enumerate() {
        if a.rect.x0 < -0.5 || a.rect.y0 < -0.5 || a.rect.x1 > doc.slide_size.width + 0.5 || a.rect.y1 > doc.slide_size.height + 0.5 {
            outside_canvas.push(a.id.0);
        }
        if a.is_group {
            continue;
        }
        for b in &placed.shapes[i + 1..] {
            if !b.is_group && a.rect.intersect(b.rect).area() > 1.0 {
                overlap_candidates.push([a.id.0, b.id.0]);
            }
        }
    }
    Report {
        slide_index: index,
        text,
        outside_canvas,
        overlap_candidates,
        limitations: "Uses renderer text overflow and shaped glyph 0; rotated/group bounds are conservative AABBs. Intentional overlays are candidates, not errors. Does not judge aesthetics, semantics, image crop or PDF-reader font substitution.",
    }
}
