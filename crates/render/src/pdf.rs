//! Headless vector PDF consumer backed by `krilla`.
//!
//! Compiles and runs with zero GPU, window, or display server dependencies,
//! consuming the exact same [`SlideDisplayList`] produced by CPU layout.

use std::collections::HashMap;
use std::fs::File;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use krilla::Document;
use krilla::color::rgb;
use krilla::geom::{Path as KrillaPath, PathBuilder, Point, Size, Transform};
use krilla::image::Image;
use krilla::num::NormalizedF32;
use krilla::page::PageSettings;
use krilla::paint::{Fill, FillRule, Stroke};
use krilla::text::{Font, GlyphId, KrillaGlyph};
use model::{AffineTransform, AssetId, AssetStore, Deck, ImageFormat, Rgba8};

use crate::RenderError;
use crate::font::FontRegistry;
use crate::layout::{DisplayItem, Rect, SlideDisplayList, build_slide_display_list};

pub use krilla;

static TEMP_FILE_COUNTER: AtomicU64 = AtomicU64::new(1);

fn rect_to_krilla_path(rect: Rect) -> Option<KrillaPath> {
    let mut pb = PathBuilder::new();
    let x0 = rect.x as f32;
    let y0 = rect.y as f32;
    let x1 = rect.right() as f32;
    let y1 = rect.bottom() as f32;
    pb.move_to(x0, y0);
    pb.line_to(x1, y0);
    pb.line_to(x1, y1);
    pb.line_to(x0, y1);
    pb.close();
    pb.finish()
}

fn affine_to_krilla_transform(t: AffineTransform) -> Transform {
    let [a, b, c, d, tx, ty] = t.matrix();
    Transform::from_row(a as f32, b as f32, c as f32, d as f32, tx as f32, ty as f32)
}

fn rgba_to_fill(color: Rgba8) -> Fill {
    let opacity = NormalizedF32::new(f32::from(color.a) / 255.0).unwrap_or(NormalizedF32::ONE);
    Fill {
        paint: rgb::Color::new(color.r, color.g, color.b).into(),
        opacity,
        rule: FillRule::NonZero,
    }
}

fn rgba_to_stroke(color: Rgba8, width: f64) -> Stroke {
    let opacity = NormalizedF32::new(f32::from(color.a) / 255.0).unwrap_or(NormalizedF32::ONE);
    Stroke {
        paint: rgb::Color::new(color.r, color.g, color.b).into(),
        width: width as f32,
        opacity,
        ..Default::default()
    }
}

/// Renders one or more pre-built [`SlideDisplayList`]s into a PDF byte vector.
///
/// Reuses parsed [`krilla::text::Font`] and [`krilla::image::Image`] handles
/// across slides for fast multi-slide export and minimal font embedding overhead.
pub fn render_display_lists_to_pdf_bytes(
    display_lists: &[SlideDisplayList],
    assets: &AssetStore,
    fonts: &FontRegistry,
) -> Result<Vec<u8>, RenderError> {
    if display_lists.is_empty() {
        return Err(RenderError::PdfGeneration(
            "cannot export PDF with zero slides".to_string(),
        ));
    }

    let mut font_cache: HashMap<usize, Font> = HashMap::new();
    let mut image_cache: HashMap<AssetId, Image> = HashMap::new();

    // Pre-validate and prepare all fonts and images before constructing pages
    // so errors never produce partial output.
    for dl in display_lists {
        for item in &dl.items {
            match item {
                DisplayItem::Text { runs, .. } => {
                    for run in runs {
                        if let std::collections::hash_map::Entry::Vacant(e) =
                            font_cache.entry(run.font_record_index)
                        {
                            let record = fonts.get(run.font_record_index).ok_or_else(|| {
                                RenderError::MissingFont {
                                    family: run.font_family.clone(),
                                }
                            })?;
                            let krilla_font =
                                Font::new(record.bytes.clone().into(), record.face_index)
                                    .ok_or_else(|| RenderError::InvalidFont {
                                        source_name: record.provenance.source.clone(),
                                        reason: "krilla failed to parse font face".to_string(),
                                    })?;
                            e.insert(krilla_font);
                        }
                    }
                }
                DisplayItem::Image {
                    asset_id, format, ..
                } => {
                    if let std::collections::hash_map::Entry::Vacant(e) =
                        image_cache.entry(*asset_id)
                    {
                        let asset = assets
                            .get(*asset_id)
                            .ok_or(RenderError::MissingAsset(*asset_id))?;
                        let data: krilla::Data = asset.bytes.clone().into();
                        let img = match format {
                            ImageFormat::Png => Image::from_png(data, true),
                            ImageFormat::Jpeg => Image::from_jpeg(data, true),
                        }
                        .map_err(|reason| RenderError::InvalidImage {
                            asset_id: *asset_id,
                            reason,
                        })?;
                        e.insert(img);
                    }
                }
                DisplayItem::Rectangle { .. } => {}
            }
        }
    }

    let mut document = Document::new();

    for dl in display_lists {
        let settings = PageSettings::from_wh(dl.slide_width as f32, dl.slide_height as f32)
            .ok_or_else(|| {
                RenderError::PdfGeneration(format!(
                    "invalid slide dimensions: {}x{}",
                    dl.slide_width, dl.slide_height
                ))
            })?;
        let mut page = document.start_page_with(settings);
        let mut surface = page.surface();

        // Draw slide background.
        if let Some(bg_path) = rect_to_krilla_path(Rect::from_size(dl.slide_width, dl.slide_height))
        {
            surface.set_fill(Some(rgba_to_fill(dl.background)));
            surface.set_stroke(None);
            surface.draw_path(&bg_path);
        }

        for item in &dl.items {
            match item {
                DisplayItem::Rectangle {
                    transform,
                    rect,
                    clip_rect,
                    fill,
                    stroke,
                    ..
                } => {
                    let t = affine_to_krilla_transform(*transform);
                    surface.push_transform(&t);

                    let mut clipped = false;
                    if let Some(cr) = clip_rect
                        && let Some(clip_path) = rect_to_krilla_path(*cr)
                    {
                        surface.push_clip_path(&clip_path, &FillRule::NonZero);
                        clipped = true;
                    }

                    if (fill.is_some() || stroke.is_some())
                        && let Some(path) = rect_to_krilla_path(*rect)
                    {
                        surface.set_fill(fill.map(rgba_to_fill));
                        surface.set_stroke(stroke.map(|s| rgba_to_stroke(s.color, s.width)));
                        surface.draw_path(&path);
                    }

                    if clipped {
                        surface.pop();
                    }
                    surface.pop();
                }
                DisplayItem::Image {
                    transform,
                    rect,
                    clip_rect,
                    asset_id,
                    ..
                } => {
                    let t = affine_to_krilla_transform(*transform);
                    surface.push_transform(&t);

                    let mut clipped = false;
                    if let Some(cr) = clip_rect
                        && let Some(clip_path) = rect_to_krilla_path(*cr)
                    {
                        surface.push_clip_path(&clip_path, &FillRule::NonZero);
                        clipped = true;
                    }

                    if let (Some(img), Some(size)) = (
                        image_cache.get(asset_id),
                        Size::from_wh(rect.width as f32, rect.height as f32),
                    ) {
                        if rect.x != 0.0 || rect.y != 0.0 {
                            surface.push_transform(&Transform::from_translate(
                                rect.x as f32,
                                rect.y as f32,
                            ));
                            surface.draw_image(img.clone(), size);
                            surface.pop();
                        } else {
                            surface.draw_image(img.clone(), size);
                        }
                    }

                    if clipped {
                        surface.pop();
                    }
                    surface.pop();
                }
                DisplayItem::Text {
                    transform,
                    clip_rect,
                    runs,
                    ..
                } => {
                    let t = affine_to_krilla_transform(*transform);
                    surface.push_transform(&t);

                    let mut clipped = false;
                    if let Some(clip_path) = rect_to_krilla_path(*clip_rect) {
                        surface.push_clip_path(&clip_path, &FillRule::NonZero);
                        clipped = true;
                    }

                    surface.set_stroke(None);
                    for run in runs {
                        let Some(krilla_font) = font_cache.get(&run.font_record_index) else {
                            continue;
                        };
                        if run.glyphs.is_empty() {
                            continue;
                        }

                        surface.set_fill(Some(rgba_to_fill(run.color)));

                        let krilla_glyphs: Vec<KrillaGlyph> = run
                            .glyphs
                            .iter()
                            .map(|g| KrillaGlyph {
                                glyph_id: GlyphId::new(u32::from(g.glyph_id)),
                                text_range: g.text_start..g.text_end,
                                x_advance: if run.font_size > 0.0 {
                                    (g.x_advance as f32) / run.font_size
                                } else {
                                    0.0
                                },
                                x_offset: g.x_offset_em,
                                y_offset: g.y_offset_em,
                                y_advance: 0.0,
                                location: None,
                            })
                            .collect();

                        surface.draw_glyphs(
                            Point::from_xy(run.start_x as f32, run.line_y as f32),
                            &krilla_glyphs,
                            krilla_font.clone(),
                            &run.line_text,
                            run.font_size,
                            false,
                        );
                    }

                    if clipped {
                        surface.pop();
                    }
                    surface.pop();
                }
            }
        }

        surface.finish();
        page.finish();
    }

    document
        .finish()
        .map_err(|err| RenderError::PdfGeneration(format!("{err:?}")))
}

/// Builds [`SlideDisplayList`] for every slide in `deck` and renders them into
/// a PDF byte vector.
pub fn export_deck_to_pdf_bytes(
    deck: &Deck,
    fonts: &mut FontRegistry,
) -> Result<Vec<u8>, RenderError> {
    deck.validate()?;
    let mut display_lists = Vec::with_capacity(deck.slides.len());
    for slide in &deck.slides {
        display_lists.push(build_slide_display_list(deck, slide.id, fonts)?);
    }
    render_display_lists_to_pdf_bytes(&display_lists, &deck.assets, fonts)
}

/// Atomically exports `deck` to `output_path` using write-to-temp, `sync_all`,
/// and rename-replace.
///
/// If layout, font loading, image decoding, or PDF serialization fails,
/// `output_path` is NOT created or overwritten.
pub fn export_deck_to_pdf_file(
    deck: &Deck,
    fonts: &mut FontRegistry,
    output_path: impl AsRef<Path>,
) -> Result<usize, RenderError> {
    let output_path = output_path.as_ref();

    // Generate full PDF in memory first; any font/model/asset error aborts
    // before touching the filesystem.
    let pdf_bytes = export_deck_to_pdf_bytes(deck, fonts)?;

    let parent = output_path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let file_name = output_path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("output.pdf");
    let seq = TEMP_FILE_COUNTER.fetch_add(1, Ordering::Relaxed);
    let temp_path: PathBuf = parent.join(format!(".{file_name}.tmp.{}.{seq}", std::process::id()));

    let write_res = (|| -> std::io::Result<()> {
        let mut file = File::create(&temp_path)?;
        file.write_all(&pdf_bytes)?;
        file.sync_all()?;
        Ok(())
    })();

    if let Err(err) = write_res {
        let _ = std::fs::remove_file(&temp_path);
        return Err(RenderError::Io(err));
    }

    if let Err(err) = std::fs::rename(&temp_path, output_path) {
        let _ = std::fs::remove_file(&temp_path);
        return Err(RenderError::Io(err));
    }

    Ok(pdf_bytes.len())
}
