//! Original editable VietSlide layout recipes.
//!
//! Public reference: https://github.com/Rich627/slides-skill/tree/db697da83e97c4498e9ea1d2abbab7869308534c/references
//! Only layout concepts are referenced. Geometry, colours, labels and demo content are authored
//! for VietSlide. Source/font records: docs/slide-design-provenance.json.
use crate::{Result, cmd::bad};
use deckcraft_color::Rgba;
use deckcraft_geom::Xfrm;
use deckcraft_model::style::PictureFill;
use deckcraft_model::text::{Anchor, AutoFit, Bullet, Spacing, TextBody};
use deckcraft_model::{Background, ColorRef, Fill, Geom, Line, MediaId, Presentation, Shape, ShapeId, ShapeKind, SlideId};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::BTreeMap;
pub mod demo;
mod layouts;
mod migration;
pub mod qa;

#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Slot {
    pub key: &'static str,
    pub kind: &'static str,
    pub required: bool,
}
#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Recipe {
    pub id: &'static str,
    pub version: u32,
    pub name: &'static str,
    pub aspect: &'static str,
    pub slots: &'static [Slot],
}
const fn text(key: &'static str, required: bool) -> Slot {
    Slot { key, kind: "text", required }
}
const COVER: &[Slot] = &[text("title", true), text("subtitle", false), text("eyebrow", false), text("footer", false)];
const COMPARE: &[Slot] = &[
    text("title", true),
    text("leftTitle", false),
    text("left", true),
    text("rightTitle", false),
    text("right", true),
    text("eyebrow", false),
    text("footer", false),
];
const BODY: &[Slot] = &[text("title", true), text("body", true), text("eyebrow", false), text("footer", false)];
const CARDS: &[Slot] = &[
    text("title", true),
    text("card1Title", true),
    text("card1", true),
    text("card2Title", true),
    text("card2", true),
    text("card3Title", false),
    text("card3", false),
    text("eyebrow", false),
    text("footer", false),
];
const FLOW: &[Slot] = &[
    text("title", true),
    text("step1", true),
    text("step1Body", false),
    text("step2", true),
    text("step2Body", false),
    text("step3", false),
    text("step3Body", false),
    text("eyebrow", false),
    text("footer", false),
];
const STATS: &[Slot] = &[
    text("title", true),
    text("value1", true),
    text("label1", true),
    text("value2", true),
    text("label2", true),
    text("value3", false),
    text("label3", false),
    text("eyebrow", false),
    text("footer", false),
];
const IMAGE: &[Slot] = &[
    text("title", true),
    text("body", true),
    Slot { key: "image", kind: "image", required: false },
    text("caption", false),
    text("eyebrow", false),
    text("footer", false),
];
const SECTION: &[Slot] = &[text("number", false), text("title", true), text("subtitle", false), text("footer", false)];
const AGENDA: &[Slot] = &[
    text("title", true),
    text("item1", true),
    text("item2", true),
    text("item3", false),
    text("item4", false),
    text("item5", false),
    text("item6", false),
    text("eyebrow", false),
    text("footer", false),
];
const QUOTE: &[Slot] = &[text("quote", true), text("author", false), text("role", false), text("footer", false)];
const BIG_NUMBER: &[Slot] =
    &[text("title", false), text("value", true), text("label", true), text("body", false), text("eyebrow", false), text("footer", false)];
const TIMELINE: &[Slot] = &[
    text("title", true),
    text("m1", true),
    text("m1Body", false),
    text("m2", true),
    text("m2Body", false),
    text("m3", false),
    text("m3Body", false),
    text("m4", false),
    text("m4Body", false),
    text("eyebrow", false),
    text("footer", false),
];
const GRID: &[Slot] = &[
    text("title", true),
    text("item1Title", true),
    text("item1", false),
    text("item2Title", true),
    text("item2", false),
    text("item3Title", true),
    text("item3", false),
    text("item4Title", true),
    text("item4", false),
    text("eyebrow", false),
    text("footer", false),
];
const CLOSING: &[Slot] = &[text("title", true), text("subtitle", false), text("contact", false), text("footer", false)];
pub const RECIPES: &[Recipe] = &[
    Recipe { id: "vs.title-body", version: 1, name: "Title and content", aspect: "16:9", slots: BODY },
    Recipe { id: "vs.two-column", version: 1, name: "Two content columns", aspect: "16:9", slots: COMPARE },
    Recipe { id: "vs.cards", version: 1, name: "Three idea groups", aspect: "16:9", slots: CARDS },
    Recipe { id: "vs.flow", version: 1, name: "Three-step process", aspect: "16:9", slots: FLOW },
    Recipe { id: "vs.stats", version: 1, name: "Three key figures", aspect: "16:9", slots: STATS },
    Recipe { id: "vs.cover", version: 1, name: "Cover page", aspect: "16:9", slots: COVER },
    Recipe { id: "vs.compare", version: 1, name: "Compare two options", aspect: "16:9", slots: COMPARE },
    Recipe { id: "vs.image-text", version: 1, name: "Text and picture", aspect: "16:9", slots: IMAGE },
    Recipe { id: "vs.section", version: 1, name: "Section divider", aspect: "16:9", slots: SECTION },
    Recipe { id: "vs.agenda", version: 1, name: "Agenda", aspect: "16:9", slots: AGENDA },
    Recipe { id: "vs.quote", version: 1, name: "Quote", aspect: "16:9", slots: QUOTE },
    Recipe { id: "vs.big-number", version: 1, name: "One big number", aspect: "16:9", slots: BIG_NUMBER },
    Recipe { id: "vs.timeline", version: 1, name: "Timeline", aspect: "16:9", slots: TIMELINE },
    Recipe { id: "vs.grid", version: 1, name: "Four-idea grid", aspect: "16:9", slots: GRID },
    Recipe { id: "vs.closing", version: 1, name: "Closing page", aspect: "16:9", slots: CLOSING },
];

#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Theme {
    pub id: &'static str,
    pub name: &'static str,
    pub font: &'static str,
    /// Family for large bold text: a heavier or lighter Inter instance gives each theme its voice.
    pub heading_font: &'static str,
    pub background: u32,
    /// Bottom colour of a soft vertical background gradient; equal to `background` for a flat page.
    pub background2: u32,
    pub ink: u32,
    pub muted: u32,
    pub accent: u32,
    /// Second accent for decorative marks only, never for text.
    pub accent2: u32,
    pub panel: u32,
}
pub const THEMES: &[Theme] = &[
    Theme {
        id: "vs.clean",
        name: "Clean light",
        font: "Inter",
        heading_font: "Inter ExtraBold",
        background: 0xFAFBFE,
        background2: 0xEEF3FC,
        ink: 0x14213D,
        muted: 0x475569,
        accent: 0x155EEF,
        accent2: 0x0D9488,
        panel: 0xEDF2FA,
    },
    Theme {
        id: "vs.night",
        name: "High-contrast dark",
        font: "Inter",
        heading_font: "Inter ExtraBold",
        background: 0x111827,
        background2: 0x0B1220,
        ink: 0xF1F5F9,
        muted: 0xCBD5E1,
        accent: 0x63D5D0,
        accent2: 0xF59E8B,
        panel: 0x202E43,
    },
    Theme {
        id: "vs.editorial",
        name: "Formal report",
        font: "Inter",
        heading_font: "Inter SemiBold",
        background: 0xFFFDF7,
        background2: 0xFFFDF7,
        ink: 0x302D28,
        muted: 0x6B5948,
        accent: 0x96552E,
        accent2: 0x3F6E5B,
        panel: 0xF3EDE3,
    },
    Theme {
        id: "vs.forest",
        name: "Natural green",
        font: "Inter",
        heading_font: "Inter",
        background: 0xF5FAF6,
        background2: 0xE6F2E9,
        ink: 0x12312A,
        muted: 0x45604F,
        accent: 0x18704B,
        accent2: 0xB7791F,
        panel: 0xE1EFE4,
    },
    Theme {
        id: "vs.sunset",
        name: "Warm orange",
        font: "Inter",
        heading_font: "Inter Black",
        background: 0xFFF8F1,
        background2: 0xFFE8D4,
        ink: 0x3A2215,
        muted: 0x6E4A37,
        accent: 0xB23A0A,
        accent2: 0xBE185D,
        panel: 0xFDE7D5,
    },
    Theme {
        id: "vs.violet",
        name: "Tech purple",
        font: "Inter",
        heading_font: "Inter ExtraBold",
        background: 0x1A1033,
        background2: 0x2A1550,
        ink: 0xF5F3FF,
        muted: 0xD4C9FB,
        accent: 0xB79CFF,
        accent2: 0x5EEAD4,
        panel: 0x2D1F58,
    },
    Theme {
        id: "vs.mono",
        name: "Minimal white",
        font: "Inter",
        heading_font: "Inter Black",
        background: 0xFFFFFF,
        background2: 0xFFFFFF,
        ink: 0x111111,
        muted: 0x525252,
        accent: 0x111111,
        accent2: 0xE11D48,
        panel: 0xF1F1F1,
    },
    Theme {
        id: "vs.luxe",
        name: "Elegant black",
        font: "Inter",
        heading_font: "Inter Light",
        background: 0x0D0C0B,
        background2: 0x1D1A16,
        ink: 0xF6F0E6,
        muted: 0xC9BFAF,
        accent: 0xD4AF6A,
        accent2: 0xF6F0E6,
        panel: 0x25211B,
    },
    Theme {
        id: "vs.ocean",
        name: "Ocean blue",
        font: "Inter",
        heading_font: "Inter",
        background: 0xF0F8FF,
        background2: 0xDCEEFE,
        ink: 0x0B2545,
        muted: 0x3B5575,
        accent: 0x0369A1,
        accent2: 0x0D8F8A,
        panel: 0xDDEDFB,
    },
];
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct ImageSlot {
    pub asset_ref: MediaId,
}
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(untagged)]
pub enum SlotValue {
    Text(String),
    Image(ImageSlot),
}
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Composition {
    pub recipe_id: String,
    #[serde(default = "version_one")]
    pub recipe_version: u32,
    pub theme_id: String,
    pub slot_values: BTreeMap<String, SlotValue>,
    #[serde(default)]
    pub slide_id: Option<SlideId>,
    #[serde(default)]
    pub append: bool,
}
fn version_one() -> u32 {
    1
}
pub fn catalog() -> Value {
    let recipes:Vec<Value>=RECIPES.iter().map(|r|json!({"id":r.id,"version":r.version,"name":r.name,"aspect":r.aspect,"slots":r.slots,"sourceRef":"vietslide-original-recipes-v1","nativeObjects":true,"contentPolicy":"Named slots reused; unmatched content retained and reported; locked slides refused"})).collect();
    let themes:Vec<Value>=THEMES.iter().map(|t|json!({"id":t.id,"version":1,"tokens":t,"sourceRef":"vietslide-original-palettes-v1","mainTextFloorPt":18,"fontSourceRef":"inter-google-fonts-pinned"})).collect();
    json!({"version":1,"recipes":recipes,"themes":themes,"font":"Inter","aspect":"16:9","sourceManifest":"docs/slide-design-provenance.json","slotTextLimitBytes":20000,"previewCommand":"design.previewRecipe","applyCommand":"design.applyRecipe"})
}
fn fail(message: impl Into<String>) -> crate::EngineError {
    bad("design.applyRecipe", message)
}
fn color(n: u32) -> ColorRef {
    ColorRef::rgb(Rgba::rgb((n >> 16) as u8, (n >> 8) as u8, n as u8))
}
fn fill(n: u32) -> Fill {
    Fill::Solid { color: color(n) }
}
fn background(theme: &Theme) -> Fill {
    if theme.background == theme.background2 {
        return fill(theme.background);
    }
    let stop = |pos: f64, n: u32| deckcraft_model::style::GradientStop { pos, color: color(n) };
    Fill::Gradient(deckcraft_model::style::Gradient {
        stops: vec![stop(0., theme.background), stop(1., theme.background2)],
        shape: deckcraft_model::style::GradientShape::Linear { angle: 90., scaled: false },
        flip: None,
        rotate_with_shape: true,
        tile: [0.; 4],
    })
}
fn owned(shape: &Shape) -> bool {
    shape.tags.iter().any(|(key, _)| key == "vietslide.design")
}
fn empty_placeholder(shape: &Shape) -> bool {
    shape.ph.is_some() && shape.text.as_ref().is_none_or(TextBody::is_empty) && !shape.locked
}

/// Build on a clone, then commit through a command. Unmapped content is retained and reported.
pub fn materialize(doc: &mut Presentation, current: usize, input: &Composition) -> Result<usize> {
    let recipe = RECIPES
        .iter()
        .find(|r| r.id == input.recipe_id && r.version == input.recipe_version)
        .ok_or_else(|| fail("Unknown recipe or recipe version"))?;
    let theme = THEMES.iter().find(|t| t.id == input.theme_id).ok_or_else(|| fail("Unknown theme"))?;
    let size = doc.slide_size;
    if !size.width.is_finite()
        || !size.height.is_finite()
        || size.width <= 0.
        || size.height <= 0.
        || (size.width / size.height - 16.0 / 9.0).abs() > 0.005
    {
        return Err(fail("This recipe supports 16:9; keep the document aspect ratio or select a compatible recipe"));
    }
    let index = target(doc, current, input)?;
    let page = doc.slides.get(index).ok_or_else(|| fail("No slide"))?;
    let (resolved, extras) = migration::map(input, recipe, &page.shapes)?;
    validate_slots(doc, recipe, &resolved)?;
    let preserved: Vec<u32> = extras.iter().map(|s| s.id.0).collect();
    let mut b = Builder { doc, theme: *theme, scale: size.width / 960., shapes: Vec::new(), recipe: recipe.id };
    layouts::compose(&mut b, &resolved)?;
    let mut shapes = b.shapes;
    shapes.extend(extras);
    let page = std::sync::Arc::make_mut(&mut b.doc.slides[index]);
    page.shapes = shapes;
    page.background = Some(Background::Fill { fill: background(theme) });
    page.tags.retain(|(key, _)| !key.starts_with("vietslide."));
    page.tags.push(("vietslide.recipe".into(), format!("{}@{}", recipe.id, recipe.version)));
    page.tags.push(("vietslide.theme".into(), theme.id.into()));
    if !preserved.is_empty() {
        page.tags.push(("vietslide.surplus".into(), json!(preserved).to_string()));
    }
    Ok(index)
}
/// The designed slides on master `mi`, each with the design theme its fixed colours came from.
fn designed(doc: &mut Presentation, mi: usize) -> impl Iterator<Item = (&'static Theme, &mut deckcraft_model::Slide)> {
    let layouts: Vec<_> = doc.masters.get(mi).into_iter().flat_map(|m| m.layouts.iter().map(|l| l.id)).collect();
    doc.slides.iter_mut().filter(move |s| layouts.contains(&s.layout)).filter_map(|slide| {
        let id = slide.tags.iter().find(|(key, _)| key == "vietslide.theme")?.1.clone();
        Some((THEMES.iter().find(|t| t.id == id)?, std::sync::Arc::make_mut(slide)))
    })
}

/// Colours and faces of designed slides on master `mi` after its theme changed.
pub fn follow_theme(doc: &mut Presentation, mi: usize) {
    follow_colors(doc, mi);
    follow_fonts(doc, mi);
}

/// Hands the colours of designed slides to the presentation's theme. A recipe paints its own
/// palette; once the user picks a theme or a colour scheme, that choice has to show on these
/// slides too, now and at every later change. Colours the user set on them are left alone.
pub(crate) fn follow_colors(doc: &mut Presentation, mi: usize) {
    use deckcraft_color::SchemeSlot::{Accent1, Accent2, Bg1, Bg2, Tx1, Tx2};
    for (theme, slide) in designed(doc, mi) {
        let follow = |c: &mut ColorRef| {
            let tokens = [
                (theme.background, Bg1),
                (theme.ink, Tx1),
                (theme.accent, Accent1),
                (theme.accent2, Accent2),
                (theme.muted, Tx2),
                (theme.background2, Bg2),
                (theme.panel, Bg2),
            ];
            if let Some((_, slot)) = tokens.iter().find(|(n, _)| *c == color(*n)) {
                *c = ColorRef::scheme(*slot);
            }
        };
        let follow_fill = |fill: &mut Fill| match fill {
            Fill::Solid { color } => follow(color),
            Fill::Gradient(g) => g.stops.iter_mut().for_each(|stop| follow(&mut stop.color)),
            _ => {}
        };
        if let Some(Background::Fill { fill }) = &mut slide.background {
            follow_fill(fill);
        }
        for shape in slide.shapes.iter_mut().filter(|s| owned(s)) {
            if let Some(fill) = &mut shape.fill {
                follow_fill(fill);
            }
            for run in shape.text.iter_mut().flat_map(|t| &mut t.paragraphs).flat_map(|p| &mut p.runs) {
                if let Some(fill) = &mut run.props.fill {
                    follow_fill(fill);
                }
            }
        }
    }
}

/// Hands the faces of designed slides to the presentation's theme fonts, as [`follow_colors`] does colours.
pub(crate) fn follow_fonts(doc: &mut Presentation, mi: usize) {
    for (theme, slide) in designed(doc, mi) {
        for shape in slide.shapes.iter_mut().filter(|s| owned(s)) {
            for run in shape.text.iter_mut().flat_map(|t| &mut t.paragraphs).flat_map(|p| &mut p.runs) {
                match run.props.font.as_deref() {
                    Some(font) if font == theme.font => run.props.font = Some("+mn-lt".into()),
                    Some(font) if font == theme.heading_font => {
                        run.props.font = Some("+mj-lt".into());
                        // The heading face carried its weight in its name.
                        run.props.bold = Some(!theme.heading_font.ends_with("Light"));
                    }
                    _ => {}
                }
            }
        }
    }
}
fn target(doc: &mut Presentation, current: usize, input: &Composition) -> Result<usize> {
    if input.append {
        if input.slide_id.is_some() {
            return Err(fail("Append cannot also name an existing slide"));
        }
        let layout = crate::cmd::slide::find_layout(doc, &json!("blank"), current).ok_or_else(|| fail("No blank layout in this document"))?;
        let page = deckcraft_model::defaults::new_slide(doc, layout).ok_or_else(|| fail("No slide IDs available"))?;
        doc.slides.push(std::sync::Arc::new(page));
        Ok(doc.slides.len() - 1)
    } else if let Some(id) = input.slide_id {
        doc.slides.iter().position(|s| s.id == id).ok_or_else(|| fail("Slide no longer exists"))
    } else {
        Ok(current)
    }
}
fn validate_slots(doc: &Presentation, recipe: &Recipe, input: &Composition) -> Result<()> {
    for (key, value) in &input.slot_values {
        let slot = recipe.slots.iter().find(|s| s.key == key).ok_or_else(|| fail(format!("Unknown slot: {key}")))?;
        match value {
            SlotValue::Text(value) if slot.kind == "text" && value.len() <= 20_000 => {}
            SlotValue::Image(value) if slot.kind == "image" => {
                let asset = doc.media(value.asset_ref).ok_or_else(|| fail("Unknown image asset"))?;
                if !asset.content_type.starts_with("image/") {
                    return Err(fail("Asset is not an image"));
                }
            }
            _ => return Err(fail(format!("Invalid slot value: {key}"))),
        }
    }
    for slot in recipe.slots.iter().filter(|s| s.required) {
        if !matches!(input.slot_values.get(slot.key),Some(SlotValue::Text(v)) if !v.trim().is_empty()) {
            return Err(fail(format!("Required text slot: {}", slot.key)));
        }
    }
    Ok(())
}

struct Builder<'a> {
    doc: &'a mut Presentation,
    theme: Theme,
    scale: f64,
    shapes: Vec<Shape>,
    recipe: &'static str,
}
impl Builder<'_> {
    fn shape(&mut self, key: &str, r: [f64; 4], fill: Fill, preset: &str) -> Result<Shape> {
        let id = self.doc.alloc_id().ok_or_else(|| fail("No object IDs available"))?;
        Ok(Shape {
            id: ShapeId(id),
            name: format!("VietSlide · {key}"),
            xfrm: Some(Xfrm::new(r[0] * self.scale, r[1] * self.scale, r[2] * self.scale, r[3] * self.scale)),
            geom: Geom::preset(preset),
            fill: Some(fill),
            line: Some(Line { fill: Some(Fill::None), ..Default::default() }),
            tags: vec![("vietslide.design".into(), self.recipe.into()), ("vietslide.slot".into(), key.into())],
            ..Default::default()
        })
    }
    fn rect(&mut self, key: &str, r: [f64; 4], n: u32, preset: &str) -> Result<()> {
        let mut shape = self.shape(key, r, fill(n), preset)?;
        shape.decorative = true;
        self.shapes.push(shape);
        Ok(())
    }
    fn text(&mut self, key: &str, value: &str, r: [f64; 4], size: f64, bold: bool, n: u32) -> Result<()> {
        if value.is_empty() {
            return Ok(());
        }
        let mut body = TextBody::from_text(value);
        body.body.inset_l = Some(0.);
        body.body.inset_r = Some(0.);
        body.body.inset_t = Some(0.);
        body.body.inset_b = Some(0.);
        body.body.anchor = Some(Anchor::Top);
        body.body.wrap = Some(true);
        body.body.autofit = Some(AutoFit::None);
        for p in &mut body.paragraphs {
            p.props.bullet = Some(Bullet::None);
            p.props.space_after = Some(Spacing::Pts(if size >= 18. { 10. * self.scale } else { 0. }));
            // Large bold text uses the theme's heading instance, already at its own weight.
            let heading = bold && size >= 22. && self.theme.heading_font != self.theme.font;
            for run in &mut p.runs {
                run.props.font = Some(if heading { self.theme.heading_font } else { self.theme.font }.into());
                run.props.size = Some(if size >= 18. { (size * self.scale).max(18.) } else { size * self.scale });
                run.props.bold = Some(bold && !heading);
                run.props.fill = Some(fill(n));
                run.props.lang = Some("vi-VN".into());
            }
        }
        let mut shape = self.shape(key, r, Fill::None, "rect")?;
        if RECIPES.iter().find(|r| r.id == self.recipe).is_some_and(|r| !r.slots.iter().any(|s| s.key == key)) {
            shape.decorative = true;
            shape.tags.push(("vietslide.generatedText".into(), value.into()));
        }
        shape.text = Some(body);
        shape.text_box = true;
        self.shapes.push(shape);
        Ok(())
    }
}

#[cfg(test)]
mod tests;
