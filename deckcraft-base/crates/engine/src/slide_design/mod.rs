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
    text("card3Title", true),
    text("card3", true),
    text("eyebrow", false),
    text("footer", false),
];
const FLOW: &[Slot] = &[
    text("title", true),
    text("step1", true),
    text("step1Body", false),
    text("step2", true),
    text("step2Body", false),
    text("step3", true),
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
    text("value3", true),
    text("label3", true),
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
pub const RECIPES: &[Recipe] = &[
    Recipe { id: "vs.title-body", version: 1, name: "Tiêu đề và nội dung", aspect: "16:9", slots: BODY },
    Recipe { id: "vs.two-column", version: 1, name: "Hai cột nội dung", aspect: "16:9", slots: COMPARE },
    Recipe { id: "vs.cards", version: 1, name: "Ba nhóm ý", aspect: "16:9", slots: CARDS },
    Recipe { id: "vs.flow", version: 1, name: "Quy trình ba bước", aspect: "16:9", slots: FLOW },
    Recipe { id: "vs.stats", version: 1, name: "Ba số liệu nổi bật", aspect: "16:9", slots: STATS },
    Recipe { id: "vs.cover", version: 1, name: "Trang bìa", aspect: "16:9", slots: COVER },
    Recipe { id: "vs.compare", version: 1, name: "So sánh hai phương án", aspect: "16:9", slots: COMPARE },
    Recipe { id: "vs.image-text", version: 1, name: "Chữ và ảnh", aspect: "16:9", slots: IMAGE },
];

#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Theme {
    pub id: &'static str,
    pub name: &'static str,
    pub font: &'static str,
    pub background: u32,
    pub ink: u32,
    pub muted: u32,
    pub accent: u32,
    pub panel: u32,
}
pub const THEMES: &[Theme] = &[
    Theme {
        id: "vs.clean",
        name: "Sáng gọn",
        font: "Inter",
        background: 0xFAFBFE,
        ink: 0x14213D,
        muted: 0x475569,
        accent: 0x155EEF,
        panel: 0xEDF2FA,
    },
    Theme {
        id: "vs.night",
        name: "Tối tương phản",
        font: "Inter",
        background: 0x111827,
        ink: 0xF1F5F9,
        muted: 0xCBD5E1,
        accent: 0x63D5D0,
        panel: 0x202E43,
    },
    Theme {
        id: "vs.editorial",
        name: "Báo cáo trang trọng",
        font: "Inter",
        background: 0xFFFDF7,
        ink: 0x302D28,
        muted: 0x6B5948,
        accent: 0x96552E,
        panel: 0xF3EDE3,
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
    page.background = Some(Background::Fill { fill: fill(theme.background) });
    page.tags.retain(|(key, _)| !key.starts_with("vietslide."));
    page.tags.push(("vietslide.recipe".into(), format!("{}@{}", recipe.id, recipe.version)));
    page.tags.push(("vietslide.theme".into(), theme.id.into()));
    if !preserved.is_empty() {
        page.tags.push(("vietslide.surplus".into(), json!(preserved).to_string()));
    }
    Ok(index)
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
            for run in &mut p.runs {
                run.props.font = Some(self.theme.font.into());
                run.props.size = Some(if size >= 18. { (size * self.scale).max(18.) } else { size * self.scale });
                run.props.bold = Some(bold);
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
