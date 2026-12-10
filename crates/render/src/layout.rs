//! Shared CPU layout engine (`cosmic-text`) producing [`SlideDisplayList`].
//!
//! Both the `screen` (`egui::Painter`) and `pdf` (`krilla`) consumers read the
//! exact same [`SlideDisplayList`] so glyph positions, line breaks, affine
//! transforms, and clip rectangles remain consistent.

use cosmic_text::{Attrs, Buffer, Color as CosmicColor, Family, Metrics, Shaping, Weight, Wrap};
use model::{
    AffineTransform, AssetId, Deck, Element, ElementId, ElementKind, ImageFormat, Rgba8, SlideId,
    TextElement, TextStyle,
};

use crate::RenderError;
use crate::font::FontRegistry;

pub use cosmic_text;

/// Default line-height multiplier applied to font size in logical slide units.
pub const DEFAULT_LINE_HEIGHT_FACTOR: f32 = 1.25;

/// Axis-aligned rectangle in element-local or slide-logical coordinates.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl Rect {
    pub const fn new(x: f64, y: f64, width: f64, height: f64) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    pub const fn from_size(width: f64, height: f64) -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            width,
            height,
        }
    }

    pub fn right(&self) -> f64 {
        self.x + self.width
    }

    pub fn bottom(&self) -> f64 {
        self.y + self.height
    }

    /// Transforms the four corners of this rectangle by `transform` and returns
    /// their axis-aligned bounding box in slide coordinates.
    pub fn transformed_aabb(&self, transform: AffineTransform) -> Rect {
        let corners = [
            transform_point(transform, self.x, self.y),
            transform_point(transform, self.right(), self.y),
            transform_point(transform, self.right(), self.bottom()),
            transform_point(transform, self.x, self.bottom()),
        ];
        let mut min_x = f64::INFINITY;
        let mut min_y = f64::INFINITY;
        let mut max_x = f64::NEG_INFINITY;
        let mut max_y = f64::NEG_INFINITY;
        for (px, py) in corners {
            min_x = min_x.min(px);
            min_y = min_y.min(py);
            max_x = max_x.max(px);
            max_y = max_y.max(py);
        }
        Rect::new(min_x, min_y, max_x - min_x, max_y - min_y)
    }
}

/// Applies an [`AffineTransform`] `[a, b, c, d, tx, ty]` to a 2D point `(x, y)`.
///
/// Convention matches SVG / PDF / tiny-skia:
/// `x' = a * x + c * y + tx`
/// `y' = b * x + d * y + ty`
#[inline]
pub fn transform_point(t: AffineTransform, x: f64, y: f64) -> (f64, f64) {
    let [a, b, c, d, tx, ty] = t.matrix();
    (a * x + c * y + tx, b * x + d * y + ty)
}

/// Concrete resolved text style after walking `Run -> Master -> Theme`.
#[derive(Debug, Clone, PartialEq)]
pub struct ResolvedTextStyle {
    pub font_family: String,
    pub font_size_pt: f64,
    pub bold: bool,
    pub color: Rgba8,
}

/// Concrete resolved stroke style.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedStroke {
    pub color: Rgba8,
    pub width: f64,
}

/// A single shaped glyph with exact logical position in element-local coordinates.
#[derive(Debug, Clone, PartialEq)]
pub struct PositionedGlyph {
    /// OpenType glyph ID in the font face.
    pub glyph_id: u16,
    /// Byte start index into `GlyphRun::line_text`.
    pub text_start: usize,
    /// Byte end index into `GlyphRun::line_text`.
    pub text_end: usize,
    /// Logical X origin of the glyph hitbox in element-local coordinates.
    pub x: f64,
    /// Logical Y baseline of the glyph in element-local coordinates.
    pub y: f64,
    /// Logical horizontal advance width.
    pub x_advance: f64,
    /// Logical X offset (`x_offset_em * font_size`).
    pub x_offset: f64,
    /// Logical Y offset (`y_offset_em * font_size`, positive upward per OpenType).
    pub y_offset: f64,
    /// Normalized em X offset from `cosmic-text` (passed directly to `krilla`).
    pub x_offset_em: f32,
    /// Normalized em Y offset from `cosmic-text` (passed directly to `krilla`).
    pub y_offset_em: f32,
}

/// A contiguous run of shaped glyphs sharing font face, size, color, and baseline.
#[derive(Debug, Clone, PartialEq)]
pub struct GlyphRun {
    /// Stable index into [`FontRegistry`].
    pub font_record_index: usize,
    /// Resolved font family name.
    pub font_family: String,
    pub bold: bool,
    /// SHA-256 of the font binary used to shape this run.
    pub font_sha256: String,
    /// Face index inside the font binary.
    pub face_index: u32,
    /// Font size in logical slide units.
    pub font_size: f32,
    /// Resolved sRGBA text color.
    pub color: Rgba8,
    /// Index of the visual wrapped line within the text element.
    pub visual_line_index: usize,
    /// Index of the logical paragraph line.
    pub paragraph_line_index: usize,
    /// Baseline Y in element-local logical coordinates.
    pub line_y: f64,
    /// Top Y of the visual line in element-local logical coordinates.
    pub line_top: f64,
    /// Line height in logical coordinates.
    pub line_height: f64,
    /// Start X of the first glyph in this run.
    pub start_x: f64,
    /// Full text of the paragraph line that `text_start..text_end` index into.
    pub line_text: String,
    /// Shaped glyphs in visual order.
    pub glyphs: Vec<PositionedGlyph>,
}

/// Line break summary for geometry/line-break verification between screen and PDF.
#[derive(Debug, Clone, PartialEq)]
pub struct LineBreakInfo {
    pub visual_line_index: usize,
    pub paragraph_line_index: usize,
    /// Text slice covered by the glyphs on this visual line.
    pub text: String,
    pub line_y: f64,
    pub line_top: f64,
    pub line_height: f64,
    pub line_width: f64,
}

/// A single resolved drawing primitive in a [`SlideDisplayList`].
#[derive(Debug, Clone, PartialEq)]
pub enum DisplayItem {
    Rectangle {
        element_id: ElementId,
        transform: AffineTransform,
        rect: Rect,
        clip_rect: Option<Rect>,
        fill: Option<Rgba8>,
        stroke: Option<ResolvedStroke>,
    },
    Image {
        element_id: ElementId,
        transform: AffineTransform,
        rect: Rect,
        clip_rect: Option<Rect>,
        asset_id: AssetId,
        format: ImageFormat,
    },
    Text {
        element_id: ElementId,
        transform: AffineTransform,
        bounds: Rect,
        clip_rect: Rect,
        runs: Vec<GlyphRun>,
        line_breaks: Vec<LineBreakInfo>,
    },
}

/// Shared CPU display list for one slide.
#[derive(Debug, Clone, PartialEq)]
pub struct SlideDisplayList {
    pub slide_id: Option<SlideId>,
    pub slide_width: f64,
    pub slide_height: f64,
    pub background: Rgba8,
    pub items: Vec<DisplayItem>,
}

impl Default for SlideDisplayList {
    fn default() -> Self {
        Self {
            slide_id: None,
            slide_width: 0.0,
            slide_height: 0.0,
            background: Rgba8::WHITE,
            items: Vec::new(),
        }
    }
}

/// Backward-compatible alias for [`SlideDisplayList`].
pub type DisplayList = SlideDisplayList;

/// Resolves a [`TextStyle`] by walking `run_style -> master_style -> theme`.
pub fn resolve_text_style(
    deck: &Deck,
    master_style: &TextStyle,
    run_style: &TextStyle,
) -> ResolvedTextStyle {
    resolve_text_style_from_theme(&deck.theme, master_style, run_style)
}

pub fn resolve_text_style_from_theme(
    theme: &model::Theme,
    master_style: &TextStyle,
    run_style: &TextStyle,
) -> ResolvedTextStyle {
    let font_token = run_style
        .font_family
        .as_explicit()
        .or_else(|| master_style.font_family.as_explicit());
    let font_family = match font_token {
        Some(tok) => theme.resolve_font(tok).to_string(),
        None => theme.body_font.clone(),
    };

    let font_size_pt = run_style
        .font_size_pt
        .as_explicit()
        .copied()
        .or_else(|| master_style.font_size_pt.as_explicit().copied())
        .unwrap_or(theme.default_font_size_pt);

    let bold = run_style
        .bold
        .as_explicit()
        .copied()
        .or_else(|| master_style.bold.as_explicit().copied())
        .unwrap_or(false);

    let color = run_style
        .color
        .as_explicit()
        .copied()
        .or_else(|| master_style.color.as_explicit().copied())
        .map(|tok| theme.resolve_color(tok))
        .unwrap_or(theme.text_primary);

    ResolvedTextStyle {
        font_family,
        font_size_pt,
        bold,
        color,
    }
}

/// Builds the CPU [`SlideDisplayList`] for `slide_id` using `cosmic-text` and
/// the provenance-tracked [`FontRegistry`].
pub fn build_slide_display_list(
    deck: &Deck,
    slide_id: SlideId,
    fonts: &mut FontRegistry,
) -> Result<SlideDisplayList, RenderError> {
    deck.validate()?;

    let slide = deck
        .slide(slide_id)
        .ok_or(RenderError::SlideNotFound(slide_id))?;

    let layout = deck
        .layouts
        .iter()
        .find(|l| l.id == slide.layout_id)
        .ok_or(RenderError::Model(model::ModelError::BrokenReference {
            from: "slide.layout_id",
            target: "layout",
            id: slide.layout_id.0,
        }))?;

    let _master = deck
        .masters
        .iter()
        .find(|m| m.id == layout.master_id)
        .ok_or(RenderError::Model(model::ModelError::BrokenReference {
            from: "layout.master_id",
            target: "master",
            id: layout.master_id.0,
        }))?;

    let mut items = Vec::with_capacity(slide.elements.len());
    for element in &slide.elements {
        items.push(build_element_item(
            deck,
            &deck.text_defaults(slide_id, element.id),
            element,
            fonts,
        )?);
    }

    Ok(SlideDisplayList {
        slide_id: Some(slide.id),
        slide_width: deck.slide_width,
        slide_height: deck.slide_height,
        background: deck.theme.background,
        items,
    })
}

fn build_element_item(
    deck: &Deck,
    master_style: &TextStyle,
    element: &Element,
    fonts: &mut FontRegistry,
) -> Result<DisplayItem, RenderError> {
    let bounds = Rect::from_size(element.width, element.height);

    match &element.kind {
        ElementKind::Rectangle(rect_el) => {
            let fill = rect_el.fill.map(|tok| deck.theme.resolve_color(tok));
            let stroke = rect_el.stroke.as_ref().map(|s| ResolvedStroke {
                color: deck.theme.resolve_color(s.color),
                width: s.width,
            });
            Ok(DisplayItem::Rectangle {
                element_id: element.id,
                transform: element.local_transform,
                rect: bounds,
                clip_rect: None,
                fill,
                stroke,
            })
        }
        ElementKind::Image(img_el) => {
            let asset = deck
                .assets
                .get(img_el.asset_id)
                .ok_or(RenderError::MissingAsset(img_el.asset_id))?;
            Ok(DisplayItem::Image {
                element_id: element.id,
                transform: element.local_transform,
                rect: bounds,
                clip_rect: Some(bounds),
                asset_id: img_el.asset_id,
                format: asset.format,
            })
        }
        ElementKind::Text(text_el) => {
            build_text_item(deck, master_style, element, text_el, bounds, fonts)
        }
    }
}

fn build_text_item(
    deck: &Deck,
    master_style: &TextStyle,
    element: &Element,
    text_el: &TextElement,
    bounds: Rect,
    fonts: &mut FontRegistry,
) -> Result<DisplayItem, RenderError> {
    // 1. Resolve styles and validate every required font family is registered
    //    before shaping so missing fonts never silently drop glyphs.
    struct ResolvedSpan {
        text: String,
        style: ResolvedTextStyle,
    }

    let mut spans: Vec<ResolvedSpan> = Vec::new();
    let mut base_font_size = deck.theme.default_font_size_pt as f32;
    let mut first_size_captured = false;

    for (p_idx, para) in text_el.paragraphs.iter().enumerate() {
        if p_idx > 0 {
            let newline_style = para
                .runs
                .first()
                .map(|r| resolve_text_style(deck, master_style, &r.style))
                .unwrap_or_else(|| resolve_text_style(deck, master_style, &TextStyle::default()));
            fonts.resolve_family(&newline_style.font_family, newline_style.bold)?;
            spans.push(ResolvedSpan {
                text: "\n".to_string(),
                style: newline_style,
            });
        }
        for run in &para.runs {
            let resolved = resolve_text_style(deck, master_style, &run.style);
            fonts.resolve_family(&resolved.font_family, resolved.bold)?;
            if !first_size_captured {
                base_font_size = resolved.font_size_pt as f32;
                first_size_captured = true;
            }
            spans.push(ResolvedSpan {
                text: run.text.clone(),
                style: resolved,
            });
        }
    }

    let default_style = resolve_text_style(deck, master_style, &TextStyle::default());
    // Validate default font even when text is empty so missing theme fonts are caught.
    fonts.resolve_family(&default_style.font_family, default_style.bold)?;

    // 2. Shape with cosmic-text on CPU.
    let base_metrics = Metrics::new(base_font_size, base_font_size * DEFAULT_LINE_HEIGHT_FACTOR);
    let mut buffer = Buffer::new(fonts.font_system_mut(), base_metrics);
    buffer.set_wrap(Wrap::WordOrGlyph);
    buffer.set_size(Some(element.width as f32), Some(element.height as f32));

    let default_attrs = Attrs::new()
        .family(Family::Name(&default_style.font_family))
        .weight(if default_style.bold {
            Weight::BOLD
        } else {
            Weight::NORMAL
        })
        .color(CosmicColor::rgba(
            default_style.color.r,
            default_style.color.g,
            default_style.color.b,
            default_style.color.a,
        ));

    let rich_spans: Vec<(&str, Attrs<'_>)> = spans
        .iter()
        .map(|s| {
            let fs = s.style.font_size_pt as f32;
            let attrs = Attrs::new()
                .family(Family::Name(&s.style.font_family))
                .weight(if s.style.bold {
                    Weight::BOLD
                } else {
                    Weight::NORMAL
                })
                .color(CosmicColor::rgba(
                    s.style.color.r,
                    s.style.color.g,
                    s.style.color.b,
                    s.style.color.a,
                ))
                .metrics(Metrics::new(fs, fs * DEFAULT_LINE_HEIGHT_FACTOR));
            (s.text.as_str(), attrs)
        })
        .collect();

    buffer.set_rich_text(rich_spans, &default_attrs, Shaping::Advanced, None);
    for (line, paragraph) in buffer.lines.iter_mut().zip(&text_el.paragraphs) {
        line.set_align(Some(match paragraph.alignment {
            model::TextAlignment::Left => cosmic_text::Align::Left,
            model::TextAlignment::Center => cosmic_text::Align::Center,
            model::TextAlignment::Right => cosmic_text::Align::Right,
            model::TextAlignment::Justify => cosmic_text::Align::Justified,
        }));
    }
    buffer.shape_until_scroll(fonts.font_system_mut(), false);

    // 3. Extract GlyphRuns and LineBreakInfo from cosmic-text layout runs.
    let mut runs: Vec<GlyphRun> = Vec::new();
    let mut line_breaks: Vec<LineBreakInfo> = Vec::new();

    for (visual_line_index, layout_run) in buffer.layout_runs().enumerate() {
        let line_text = layout_run.text;
        let mut min_start = usize::MAX;
        let mut max_end = 0usize;
        for g in layout_run.glyphs {
            min_start = min_start.min(g.start);
            max_end = max_end.max(g.end);
        }
        let visual_slice = if min_start <= max_end && max_end <= line_text.len() {
            line_text[min_start..max_end].to_string()
        } else {
            String::new()
        };

        line_breaks.push(LineBreakInfo {
            visual_line_index,
            paragraph_line_index: layout_run.line_i,
            text: visual_slice,
            line_y: layout_run.line_y as f64,
            line_top: layout_run.line_top as f64,
            line_height: layout_run.line_height as f64,
            line_width: layout_run.line_w as f64,
        });

        let mut current_run: Option<GlyphRun> = None;

        for glyph in layout_run.glyphs {
            let record =
                fonts
                    .get_by_fontdb_id(glyph.font_id)
                    .ok_or_else(|| RenderError::MissingFont {
                        family: default_style.font_family.clone(),
                    })?;

            let color = glyph
                .color_opt
                .map(|c| Rgba8::rgba(c.r(), c.g(), c.b(), c.a()))
                .unwrap_or(default_style.color);

            let positioned = PositionedGlyph {
                glyph_id: glyph.glyph_id,
                text_start: glyph.start,
                text_end: glyph.end,
                x: glyph.x as f64,
                y: (layout_run.line_y + glyph.y) as f64,
                x_advance: glyph.w as f64,
                x_offset: (glyph.font_size * glyph.x_offset) as f64,
                y_offset: (glyph.font_size * glyph.y_offset) as f64,
                x_offset_em: glyph.x_offset,
                y_offset_em: glyph.y_offset,
            };

            let can_append = current_run.as_ref().is_some_and(|r| {
                r.font_record_index == record.index
                    && (r.font_size - glyph.font_size).abs() < 1e-4
                    && r.color == color
            });

            if can_append {
                if let Some(r) = current_run.as_mut() {
                    r.glyphs.push(positioned);
                }
            } else {
                if let Some(finished) = current_run.take() {
                    runs.push(finished);
                }
                current_run = Some(GlyphRun {
                    font_record_index: record.index,
                    font_family: record.family.clone(),
                    bold: record.weight >= 600,
                    font_sha256: record.provenance.sha256.clone(),
                    face_index: record.face_index,
                    font_size: glyph.font_size,
                    color,
                    visual_line_index,
                    paragraph_line_index: layout_run.line_i,
                    line_y: layout_run.line_y as f64,
                    line_top: layout_run.line_top as f64,
                    line_height: layout_run.line_height as f64,
                    start_x: glyph.x as f64,
                    line_text: line_text.to_string(),
                    glyphs: vec![positioned],
                });
            }
        }

        if let Some(finished) = current_run.take() {
            runs.push(finished);
        }
    }

    Ok(DisplayItem::Text {
        element_id: element.id,
        transform: element.local_transform,
        bounds,
        clip_rect: bounds,
        runs,
        line_breaks,
    })
}
