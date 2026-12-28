//! The graphics of the starter presentations: shapes on the layouts behind the placeholders.
//!
//! Everything is painted in theme colours and belongs to the layouts, so slides added later get
//! it too and another theme recolours the whole deck.
use deckcraft_color::{ColorTransform, SchemeSlot};
use deckcraft_geom::Xfrm;
use deckcraft_model::style::ColorRef;
use deckcraft_model::text::{Align, Anchor, TextBody};
use deckcraft_model::{Background, Fill, Geom, Layout, LayoutType, Line, Master, PhType, Presentation, Shape, ShapeId};
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Look {
    /// A dark opening slide with a colour block, a colour edge on the others.
    Edge,
    /// Titles in a dark band across the top.
    Band,
    /// Light slides with large circles in a corner.
    Orbs,
    /// For dark themes: soft glows and a two-colour foot line.
    Glow,
}

/// A graphic: preset geometry, box in 960 × 540 units, colour and opacity in percent.
type Graphic = (&'static str, [f64; 4], SchemeSlot, i32);

use SchemeSlot::{Accent1, Accent2, Accent3, Bg1, Bg2, Tx1, Tx2};

struct Plan {
    /// Fill of the opening and section slides' background.
    hero_background: Option<SchemeSlot>,
    hero: &'static [Graphic],
    hero_title: [f64; 4],
    hero_subtitle: [f64; 4],
    hero_ink: (SchemeSlot, SchemeSlot),
    page: &'static [Graphic],
    page_title: [f64; 4],
    page_ink: SchemeSlot,
}

fn plan(look: Look) -> Plan {
    match look {
        Look::Edge => Plan {
            hero_background: Some(Tx2),
            hero: &[
                ("rect", [740., 0., 220., 540.], Accent1, 100),
                ("ellipse", [655., 330., 170., 170.], Accent2, 100),
                ("rect", [60., 104., 72., 6.], Accent2, 100),
            ],
            hero_title: [60., 122., 570., 176.],
            hero_subtitle: [60., 312., 570., 118.],
            hero_ink: (Bg1, Bg1),
            page: &[("rect", [0., 0., 16., 540.], Accent1, 100), ("rect", [55., 112., 72., 5.], Accent2, 100)],
            page_title: [48., 26., 864., 80.],
            page_ink: Tx1,
        },
        Look::Band => Plan {
            hero_background: None,
            hero: &[
                ("rect", [0., 0., 960., 330.], Tx2, 100),
                ("rect", [0., 330., 960., 10.], Accent1, 100),
                ("rect", [810., 40., 90., 14.], Accent1, 100),
                ("rect", [860., 62., 40., 14.], Accent2, 100),
            ],
            hero_title: [60., 96., 840., 200.],
            hero_subtitle: [60., 362., 840., 104.],
            hero_ink: (Bg1, Tx1),
            page: &[("rect", [0., 0., 960., 104.], Tx2, 100), ("rect", [0., 104., 960., 7.], Accent1, 100)],
            page_title: [48., 12., 864., 80.],
            page_ink: Bg1,
        },
        Look::Orbs => Plan {
            hero_background: Some(Bg2),
            hero: &[
                ("ellipse", [620., 40., 320., 320.], Accent1, 100),
                ("ellipse", [570., 300., 170., 170.], Accent2, 100),
                ("ellipse", [830., 380., 84., 84.], Accent3, 100),
                ("rect", [60., 104., 72., 6.], Accent1, 100),
            ],
            hero_title: [60., 122., 500., 186.],
            hero_subtitle: [60., 322., 490., 118.],
            hero_ink: (Tx1, Tx1),
            page: &[
                ("ellipse", [866., 18., 72., 72.], Accent1, 100),
                ("ellipse", [838., 70., 40., 40.], Accent2, 100),
                ("rect", [55., 112., 72., 5.], Accent1, 100),
            ],
            page_title: [48., 26., 776., 80.],
            page_ink: Tx1,
        },
        Look::Glow => Plan {
            hero_background: None,
            hero: &[
                ("ellipse", [600., 30., 340., 340.], Accent1, 55),
                ("ellipse", [560., 280., 220., 220.], Accent2, 45),
                ("rect", [60., 104., 72., 6.], Accent2, 100),
                ("rect", [0., 532., 960., 8.], Accent1, 100),
            ],
            hero_title: [60., 122., 510., 186.],
            hero_subtitle: [60., 322., 490., 118.],
            hero_ink: (Tx1, Tx1),
            page: &[
                ("rect", [0., 532., 960., 8.], Accent1, 100),
                ("rect", [0., 532., 300., 8.], Accent2, 100),
                ("rect", [55., 112., 72., 5.], Accent2, 100),
            ],
            page_title: [48., 26., 864., 80.],
            page_ink: Tx1,
        },
    }
}

/// Puts `look` on the first master of `doc`. `None` when the deck has no object ids left.
pub(crate) fn dress(doc: &mut Presentation, look: Look) -> Option<()> {
    let plan = plan(look);
    let scale = [doc.slide_size.width / 960.0, doc.slide_size.height / 540.0];
    let mut master = Master::clone(doc.masters.first()?);
    if let Some(level) = master.title_style.levels.iter_mut().flatten().next() {
        level.run.size = Some(34.0);
        level.run.bold = Some(true);
    }
    for level in master.body_style.levels.iter_mut().flatten() {
        level.para.bullet_color = Some(ColorRef::scheme(Accent1));
    }
    for layout in &mut master.layouts {
        let mut graphics = Vec::new();
        match layout.kind {
            LayoutType::Title | LayoutType::SectionHeader => {
                if let Some(slot) = plan.hero_background {
                    layout.background = Some(Background::Fill { fill: Fill::solid(ColorRef::scheme(slot)) });
                }
                hero(layout, &plan, scale);
                graphics.extend_from_slice(plan.hero);
            }
            LayoutType::TitleAndContent | LayoutType::TwoContent | LayoutType::Comparison | LayoutType::TitleOnly => {
                graphics.extend_from_slice(plan.page);
                for shape in &mut layout.shapes {
                    if shape.ph_type().is_some_and(PhType::is_title) {
                        shape.xfrm = Some(scaled(plan.page_title, scale));
                        ink(shape, plan.page_ink, None);
                    }
                }
            }
            _ => continue,
        }
        let mut behind = Vec::new();
        for (preset, frame, slot, opacity) in graphics {
            let color = ColorRef::scheme(slot);
            let color = if opacity < 100 { color.with(ColorTransform::Alpha(opacity * 1000)) } else { color };
            behind.push(graphic(doc.alloc_id()?, preset, scaled(frame, scale), color));
        }
        for shape in layout.shapes.iter().filter(|s| s.ph_type() == Some(PhType::Obj)) {
            let Some(x) = shape.xfrm else { continue };
            let (dx, dy) = (5.0 * scale[0], 8.0 * scale[1]);
            let mut card =
                graphic(doc.alloc_id()?, "roundRect", Xfrm::new(x.x - dx, x.y - dy, x.w + 2.0 * dx, x.h + 2.0 * dy), ColorRef::scheme(Bg2));
            card.geom = Geom::Preset { name: "roundRect".into(), adj: vec![4000.0] };
            behind.push(card);
        }
        behind.append(&mut layout.shapes);
        layout.shapes = behind;
    }
    *doc.masters.first_mut()? = Arc::new(master);
    Some(())
}

fn scaled([x, y, w, h]: [f64; 4], [sx, sy]: [f64; 2]) -> Xfrm {
    Xfrm::new(x * sx, y * sy, w * sx, h * sy)
}

fn hero(layout: &mut Layout, plan: &Plan, scale: [f64; 2]) {
    for shape in &mut layout.shapes {
        let Some(kind) = shape.ph_type() else { continue };
        let (frame, slot, size, anchor) = if kind.is_title() {
            (plan.hero_title, plan.hero_ink.0, 46.0, Anchor::Bottom)
        } else if matches!(kind, PhType::SubTitle | PhType::Body) {
            (plan.hero_subtitle, plan.hero_ink.1, 22.0, Anchor::Top)
        } else {
            continue;
        };
        shape.xfrm = Some(scaled(frame, scale));
        ink(shape, slot, Some(size));
        if let Some(text) = &mut shape.text {
            text.body.anchor = Some(anchor);
        }
    }
}

/// The placeholder's first-level text colour, and on opening slides its size, aligned left.
fn ink(shape: &mut Shape, slot: SchemeSlot, size: Option<f64>) {
    let text = shape.text.get_or_insert_with(TextBody::default);
    let mut level = text.list_style.level(0).cloned().unwrap_or_default();
    level.run.fill = Some(Fill::solid(ColorRef::scheme(slot)));
    if size.is_some() {
        level.run.size = size;
        level.para.align = Some(Align::Left);
    }
    text.list_style.set(0, level);
}

fn graphic(id: u32, preset: &str, xfrm: Xfrm, color: ColorRef) -> Shape {
    Shape {
        id: ShapeId(id),
        name: format!("Graphic {id}"),
        xfrm: Some(xfrm),
        geom: Geom::preset(preset),
        fill: Some(Fill::solid(color)),
        line: Some(Line::none()),
        decorative: true,
        ..Default::default()
    }
}
