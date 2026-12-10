//! Screen consumer (`egui::Painter`) consuming [`SlideDisplayList`].
//!
//! Translates the shared CPU [`SlideDisplayList`] into deterministic
//! screen-space draw commands and paints them onto an [`egui::Painter`].

use std::collections::HashMap;

use egui::{
    Align2, Color32, CornerRadius, FontId, Pos2, Rect as EguiRect, Stroke, StrokeKind, TextureId,
    Vec2,
};
use model::{AffineTransform, AssetId, ElementId, Rgba8};

use crate::layout::{DisplayItem, Rect, SlideDisplayList, transform_point};

pub use egui;
pub use wgpu;

/// Maps logical slide coordinates (`1920x1080`) into screen viewport coordinates.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ViewportTransform {
    pub origin_x: f32,
    pub origin_y: f32,
    pub scale: f32,
}

impl ViewportTransform {
    pub const fn identity() -> Self {
        Self {
            origin_x: 0.0,
            origin_y: 0.0,
            scale: 1.0,
        }
    }

    pub const fn new(origin_x: f32, origin_y: f32, scale: f32) -> Self {
        Self {
            origin_x,
            origin_y,
            scale,
        }
    }

    /// Transforms a logical slide point `(x, y)` into screen coordinates.
    #[inline]
    pub fn to_screen_pos(&self, x: f64, y: f64) -> Pos2 {
        Pos2::new(
            self.origin_x + (x as f32) * self.scale,
            self.origin_y + (y as f32) * self.scale,
        )
    }

    /// Transforms a logical rectangle into a screen-space [`egui::Rect`].
    #[inline]
    pub fn to_screen_rect(&self, rect: Rect) -> EguiRect {
        let min = self.to_screen_pos(rect.x, rect.y);
        let max = self.to_screen_pos(rect.right(), rect.bottom());
        EguiRect::from_min_max(min, max)
    }

    /// Transforms an element-local point through `element_transform` and then into screen space.
    #[inline]
    pub fn element_point_to_screen(
        &self,
        element_transform: AffineTransform,
        x: f64,
        y: f64,
    ) -> Pos2 {
        let (sx, sy) = transform_point(element_transform, x, y);
        self.to_screen_pos(sx, sy)
    }
}

/// Screen-space positioned glyph emitted by the screen consumer.
#[derive(Debug, Clone, PartialEq)]
pub struct ScreenGlyphDraw {
    pub glyph_id: u16,
    pub text: String,
    pub pos: Pos2,
    pub advance: f32,
    pub font_size: f32,
    pub color: Color32,
}

/// Concrete screen draw command derived from a [`SlideDisplayList`].
///
/// Used both to drive [`egui::Painter`] and to assert exact glyph/transform/clip
/// parity against [`SlideDisplayList`] in unit tests.
#[derive(Debug, Clone, PartialEq)]
pub enum ScreenDrawCommand {
    Background {
        rect: EguiRect,
        color: Color32,
    },
    Rectangle {
        element_id: ElementId,
        quad: [Pos2; 4],
        aabb: EguiRect,
        clip_rect: Option<EguiRect>,
        fill: Option<Color32>,
        stroke_color: Option<Color32>,
        stroke_width: f32,
    },
    Image {
        element_id: ElementId,
        asset_id: AssetId,
        aabb: EguiRect,
        clip_rect: Option<EguiRect>,
    },
    TextRun {
        element_id: ElementId,
        clip_rect: EguiRect,
        baseline_start: Pos2,
        font_family: String,
        bold: bool,
        font_size: f32,
        color: Color32,
        glyphs: Vec<ScreenGlyphDraw>,
    },
}

#[inline]
fn rgba_to_color32(c: Rgba8) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r, c.g, c.b, c.a)
}

/// Converts a [`SlideDisplayList`] into deterministic [`ScreenDrawCommand`]s
/// for the given [`ViewportTransform`].
pub fn build_screen_draw_commands(
    display_list: &SlideDisplayList,
    viewport: ViewportTransform,
) -> Vec<ScreenDrawCommand> {
    let mut commands = Vec::with_capacity(display_list.items.len() + 1);

    let slide_rect = viewport.to_screen_rect(Rect::from_size(
        display_list.slide_width,
        display_list.slide_height,
    ));
    commands.push(ScreenDrawCommand::Background {
        rect: slide_rect,
        color: rgba_to_color32(display_list.background),
    });

    for item in &display_list.items {
        match item {
            DisplayItem::Rectangle {
                element_id,
                transform,
                rect,
                clip_rect,
                fill,
                stroke,
            } => {
                let quad = [
                    viewport.element_point_to_screen(*transform, rect.x, rect.y),
                    viewport.element_point_to_screen(*transform, rect.right(), rect.y),
                    viewport.element_point_to_screen(*transform, rect.right(), rect.bottom()),
                    viewport.element_point_to_screen(*transform, rect.x, rect.bottom()),
                ];
                let aabb = viewport.to_screen_rect(rect.transformed_aabb(*transform));
                let screen_clip =
                    clip_rect.map(|c| viewport.to_screen_rect(c.transformed_aabb(*transform)));
                commands.push(ScreenDrawCommand::Rectangle {
                    element_id: *element_id,
                    quad,
                    aabb,
                    clip_rect: screen_clip,
                    fill: fill.map(rgba_to_color32),
                    stroke_color: stroke.map(|s| rgba_to_color32(s.color)),
                    stroke_width: stroke
                        .map(|s| (s.width as f32) * viewport.scale)
                        .unwrap_or(0.0),
                });
            }
            DisplayItem::Image {
                element_id,
                transform,
                rect,
                clip_rect,
                asset_id,
                ..
            } => {
                let aabb = viewport.to_screen_rect(rect.transformed_aabb(*transform));
                let screen_clip =
                    clip_rect.map(|c| viewport.to_screen_rect(c.transformed_aabb(*transform)));
                commands.push(ScreenDrawCommand::Image {
                    element_id: *element_id,
                    asset_id: *asset_id,
                    aabb,
                    clip_rect: screen_clip,
                });
            }
            DisplayItem::Text {
                element_id,
                transform,
                clip_rect,
                runs,
                ..
            } => {
                let screen_clip = viewport.to_screen_rect(clip_rect.transformed_aabb(*transform));
                for run in runs {
                    let baseline_start =
                        viewport.element_point_to_screen(*transform, run.start_x, run.line_y);
                    let color = rgba_to_color32(run.color);
                    let glyphs = run
                        .glyphs
                        .iter()
                        .map(|g| {
                            let gx = g.x + g.x_offset;
                            let gy = g.y - g.y_offset;
                            let pos = viewport.element_point_to_screen(*transform, gx, gy);
                            let cluster = run
                                .line_text
                                .get(g.text_start..g.text_end)
                                .unwrap_or("")
                                .to_string();
                            ScreenGlyphDraw {
                                glyph_id: g.glyph_id,
                                text: cluster,
                                pos,
                                advance: (g.x_advance as f32) * viewport.scale,
                                font_size: run.font_size * viewport.scale,
                                color,
                            }
                        })
                        .collect();

                    commands.push(ScreenDrawCommand::TextRun {
                        element_id: *element_id,
                        clip_rect: screen_clip,
                        baseline_start,
                        font_family: run.font_family.clone(),
                        bold: run.bold,
                        font_size: run.font_size * viewport.scale,
                        color,
                        glyphs,
                    });
                }
            }
        }
    }

    commands
}

/// Paints a [`SlideDisplayList`] onto an [`egui::Painter`] using the shared
/// screen draw commands and an optional map of uploaded [`TextureId`]s.
pub fn paint_display_list(
    painter: &egui::Painter,
    display_list: &SlideDisplayList,
    viewport: ViewportTransform,
    textures: &HashMap<AssetId, TextureId>,
) -> Vec<ScreenDrawCommand> {
    let commands = build_screen_draw_commands(display_list, viewport);
    let uv = EguiRect::from_min_max(Pos2::new(0.0, 0.0), Pos2::new(1.0, 1.0));

    for cmd in &commands {
        match cmd {
            ScreenDrawCommand::Background { rect, color } => {
                painter.rect_filled(*rect, CornerRadius::ZERO, *color);
            }
            ScreenDrawCommand::Rectangle {
                quad,
                clip_rect,
                fill,
                stroke_color,
                stroke_width,
                ..
            } => {
                let p = clip_rect
                    .map(|c| painter.with_clip_rect(c))
                    .unwrap_or_else(|| painter.clone());
                let stroke = match (stroke_color, *stroke_width > 0.0) {
                    (Some(c), true) => Stroke::new(*stroke_width, *c),
                    _ => Stroke::NONE,
                };
                if let Some(fill_color) = fill {
                    p.add(egui::Shape::convex_polygon(
                        quad.to_vec(),
                        *fill_color,
                        stroke,
                    ));
                } else if stroke != Stroke::NONE {
                    p.add(egui::Shape::closed_line(quad.to_vec(), stroke));
                }
            }
            ScreenDrawCommand::Image {
                asset_id,
                aabb,
                clip_rect,
                ..
            } => {
                let p = clip_rect
                    .map(|c| painter.with_clip_rect(c))
                    .unwrap_or_else(|| painter.clone());
                if let Some(tex_id) = textures.get(asset_id) {
                    p.image(*tex_id, *aabb, uv, Color32::WHITE);
                } else {
                    p.rect_stroke(
                        *aabb,
                        CornerRadius::ZERO,
                        Stroke::new(1.0, Color32::GRAY),
                        StrokeKind::Inside,
                    );
                }
            }
            ScreenDrawCommand::TextRun {
                clip_rect,
                font_size,
                color,
                glyphs,
                font_family,
                bold,
                ..
            } => {
                let p = painter.with_clip_rect(*clip_rect);
                let family = egui::FontFamily::Name(format!("{}:{}", font_family, bold).into());
                let family = if painter.ctx().fonts(|f| f.families().contains(&family)) {
                    family
                } else {
                    egui::FontFamily::Proportional
                };
                let font_id = FontId::new(*font_size, family);
                for g in glyphs {
                    if !g.text.is_empty() {
                        // Draw each shaped cluster at its exact DisplayList baseline position.
                        let top_left = Pos2::new(g.pos.x, g.pos.y - g.font_size * 0.8);
                        p.text(top_left, Align2::LEFT_TOP, &g.text, font_id.clone(), *color);
                    }
                }
            }
        }
    }

    let _ = Vec2::ZERO;
    commands
}
