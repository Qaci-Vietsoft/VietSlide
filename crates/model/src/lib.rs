//! Core document model for VietSlide (UI/OS independent).

pub mod asset;
pub mod layouts;
pub mod style;

use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use thiserror::Error;

pub use asset::{AssetId, AssetRecord, AssetStore, ImageFormat};
pub use style::{ColorToken, FontToken, Rgba8, StrokeStyle, StyleValue, TextStyle, ThemeColorSlot};

/// Current document / recovery schema version.
pub const SCHEMA_VERSION: u32 = 1;

/// Logical 16:9 slide width in layout units.
pub const DEFAULT_SLIDE_WIDTH: f64 = 1920.0;
/// Logical 16:9 slide height in layout units.
pub const DEFAULT_SLIDE_HEIGHT: f64 = 1080.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct ThemeId(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct MasterId(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct LayoutId(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct SlideId(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct ElementId(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct SectionId(pub u64);

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Section {
    pub id: SectionId,
    pub name: String,
    pub slides: Vec<SlideId>,
}

/// 2D affine transform matrix `[a, b, c, d, tx, ty]`.
///
/// This is the sole source of truth for element placement/orientation;
/// duplicate `x`, `y`, or `rotation` fields are intentionally not stored.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct AffineTransform(pub [f64; 6]);

impl AffineTransform {
    pub const fn identity() -> Self {
        Self([1.0, 0.0, 0.0, 1.0, 0.0, 0.0])
    }

    pub const fn translate(tx: f64, ty: f64) -> Self {
        Self([1.0, 0.0, 0.0, 1.0, tx, ty])
    }

    pub const fn matrix(&self) -> [f64; 6] {
        self.0
    }

    pub const fn tx(&self) -> f64 {
        self.0[4]
    }

    pub const fn ty(&self) -> f64 {
        self.0[5]
    }

    pub fn translated_by(mut self, dx: f64, dy: f64) -> Self {
        self.0[4] += dx;
        self.0[5] += dy;
        self
    }

    pub fn is_finite(&self) -> bool {
        self.0.iter().all(|v| v.is_finite())
    }
}

impl Default for AffineTransform {
    fn default() -> Self {
        Self::identity()
    }
}

/// Phase 0 single-theme token table.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Theme {
    pub id: ThemeId,
    pub name: String,
    pub heading_font: String,
    pub body_font: String,
    pub default_font_size_pt: f64,
    pub background: Rgba8,
    pub text_primary: Rgba8,
    pub accent1: Rgba8,
    pub accent2: Rgba8,
}

impl Theme {
    pub fn default_phase0(id: ThemeId) -> Self {
        Self {
            id,
            name: "Default".to_string(),
            heading_font: "Noto Sans".to_string(),
            body_font: "Noto Sans".to_string(),
            default_font_size_pt: 24.0,
            background: Rgba8::WHITE,
            text_primary: Rgba8::rgb(24, 24, 27),
            accent1: Rgba8::rgb(37, 99, 235),
            accent2: Rgba8::rgb(16, 185, 129),
        }
    }

    pub fn resolve_color(&self, token: ColorToken) -> Rgba8 {
        match token {
            ColorToken::Rgba(c) => c,
            ColorToken::Theme(slot) => match slot {
                ThemeColorSlot::Background => self.background,
                ThemeColorSlot::TextPrimary => self.text_primary,
                ThemeColorSlot::Accent1 => self.accent1,
                ThemeColorSlot::Accent2 => self.accent2,
            },
        }
    }

    pub fn resolve_font<'a>(&'a self, token: &'a FontToken) -> &'a str {
        match token {
            FontToken::Heading => &self.heading_font,
            FontToken::Body => &self.body_font,
            FontToken::Custom(name) => name.as_str(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SlideMaster {
    pub id: MasterId,
    pub name: String,
    pub theme_id: ThemeId,
    pub default_text_style: TextStyle,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum LayoutKind {
    Blank,
    Title,
    TitleContent,
    TwoContent,
    Custom,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SlideLayout {
    pub id: LayoutId,
    pub name: String,
    pub master_id: MasterId,
    pub kind: LayoutKind,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub placeholders: Vec<layouts::PlaceholderSpec>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TextRun {
    pub text: String,
    pub style: TextStyle,
}

impl TextRun {
    pub fn plain(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            style: TextStyle::default(),
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum TextAlignment {
    #[default]
    Left,
    Center,
    Right,
    Justify,
}
impl TextAlignment {
    pub fn is_left(&self) -> bool {
        *self == Self::Left
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TextParagraph {
    #[serde(default, skip_serializing_if = "TextAlignment::is_left")]
    pub alignment: TextAlignment,
    pub runs: Vec<TextRun>,
}

impl TextParagraph {
    pub fn from_text(text: impl Into<String>) -> Self {
        Self {
            alignment: TextAlignment::Left,
            runs: vec![TextRun::plain(text)],
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TextElement {
    pub paragraphs: Vec<TextParagraph>,
}

impl TextElement {
    pub fn from_plain_text(text: impl Into<String>) -> Self {
        let s = text.into();
        let paragraphs = if s.is_empty() {
            vec![TextParagraph::from_text("")]
        } else {
            s.split('\n').map(TextParagraph::from_text).collect()
        };
        Self { paragraphs }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImageElement {
    pub asset_id: AssetId,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RectangleElement {
    pub fill: Option<ColorToken>,
    pub stroke: Option<StrokeStyle>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ElementKind {
    Text(TextElement),
    Image(ImageElement),
    Rectangle(RectangleElement),
}

/// Visual element on a slide.
///
/// Intrinsic geometry (`width`, `height`) is strictly positive and finite,
/// separated from placement/orientation in `local_transform`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Element {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub placeholder: Option<layouts::PlaceholderKey>,
    pub id: ElementId,
    pub local_transform: AffineTransform,
    pub width: f64,
    pub height: f64,
    pub kind: ElementKind,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Slide {
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub hidden: bool,
    pub id: SlideId,
    pub layout_id: LayoutId,
    pub elements: Vec<Element>,
}

/// Top-level presentation document.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Deck {
    pub schema_version: u32,
    pub slide_width: f64,
    pub slide_height: f64,
    pub theme: Theme,
    pub masters: Vec<SlideMaster>,
    pub layouts: Vec<SlideLayout>,
    pub slides: Vec<Slide>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sections: Vec<Section>,
    pub assets: AssetStore,
    next_id: u64,
}

#[derive(Debug, Error, Clone, PartialEq)]
pub enum ModelError {
    #[error("unsupported schema_version {found} (supported: {supported})")]
    UnsupportedSchemaVersion { found: u32, supported: u32 },

    #[error("deck must contain at least one slide")]
    EmptyDeck,

    #[error("non-finite number in {field}")]
    NonFiniteNumber { field: String },

    #[error("invalid geometry in {field}: value {value} must be > 0")]
    NonPositiveGeometry { field: String, value: f64 },

    #[error("invalid negative value in {field}: value {value} must be >= 0")]
    NegativeValue { field: String, value: f64 },

    #[error("duplicate {entity} id: {id}")]
    DuplicateId { entity: &'static str, id: u64 },

    #[error("broken reference from {from} to missing {target} id {id}")]
    BrokenReference {
        from: &'static str,
        target: &'static str,
        id: u64,
    },

    #[error("json serialization error: {0}")]
    Serialization(String),

    #[error("invalid sections: {0}")]
    InvalidSections(String),
}

impl Deck {
    /// Creates a new valid 16:9 deck with one Theme, one Master, one Blank layout,
    /// and one empty Blank slide.
    pub fn new_default() -> Self {
        let theme_id = ThemeId(1);
        let master_id = MasterId(2);
        let layout_id = LayoutId(3);
        let slide_id = SlideId(4);

        let theme = Theme::default_phase0(theme_id);
        let master = SlideMaster {
            id: master_id,
            name: "Master 1".to_string(),
            theme_id,
            default_text_style: TextStyle {
                font_family: StyleValue::Explicit(FontToken::Body),
                font_size_pt: StyleValue::Explicit(theme.default_font_size_pt),
                bold: StyleValue::Explicit(false),
                color: StyleValue::Explicit(ColorToken::Theme(ThemeColorSlot::TextPrimary)),
            },
        };
        let layout = SlideLayout {
            id: layout_id,
            name: "Blank".to_string(),
            master_id,
            kind: LayoutKind::Blank,
            placeholders: Vec::new(),
        };
        let slide = Slide {
            hidden: false,
            id: slide_id,
            layout_id,
            elements: Vec::new(),
        };

        Self {
            schema_version: SCHEMA_VERSION,
            slide_width: DEFAULT_SLIDE_WIDTH,
            slide_height: DEFAULT_SLIDE_HEIGHT,
            theme,
            masters: vec![master],
            layouts: vec![layout],
            slides: vec![slide],
            assets: AssetStore::new(),
            sections: Vec::new(),
            next_id: 5,
        }
    }

    pub fn text_defaults(&self, slide_id: SlideId, element_id: ElementId) -> TextStyle {
        let Some(slide) = self.slide(slide_id) else {
            return TextStyle::default();
        };
        let layout = self.layouts.iter().find(|l| l.id == slide.layout_id);
        let mut style = layout
            .and_then(|l| self.masters.iter().find(|m| m.id == l.master_id))
            .map(|m| m.default_text_style.clone())
            .unwrap_or_default();
        if let Some(key) = slide
            .elements
            .iter()
            .find(|e| e.id == element_id)
            .and_then(|e| e.placeholder)
            && let Some(slot) = layout.and_then(|l| l.placeholders.iter().find(|p| p.key == key))
        {
            if let StyleValue::Explicit(_) = slot.style.font_family {
                style.font_family = slot.style.font_family.clone();
            }
            if let StyleValue::Explicit(_) = slot.style.font_size_pt {
                style.font_size_pt = slot.style.font_size_pt.clone();
            }
            if let StyleValue::Explicit(_) = slot.style.bold {
                style.bold = slot.style.bold.clone();
            }
            if let StyleValue::Explicit(_) = slot.style.color {
                style.color = slot.style.color.clone();
            }
        }
        style
    }
    pub fn alloc_layout_id(&mut self) -> LayoutId {
        let id = LayoutId(self.next_id);
        self.next_id += 1;
        id
    }
    pub fn alloc_section_id(&mut self) -> SectionId {
        let id = SectionId(self.next_id);
        self.next_id += 1;
        id
    }

    pub fn alloc_slide_id(&mut self) -> SlideId {
        let id = SlideId(self.next_id);
        self.next_id += 1;
        id
    }

    pub fn alloc_element_id(&mut self) -> ElementId {
        let id = ElementId(self.next_id);
        self.next_id += 1;
        id
    }

    pub fn default_layout_id(&self) -> LayoutId {
        self.layouts[0].id
    }

    pub fn slide(&self, id: SlideId) -> Option<&Slide> {
        self.slides.iter().find(|s| s.id == id)
    }

    pub fn slide_mut(&mut self, id: SlideId) -> Option<&mut Slide> {
        self.slides.iter_mut().find(|s| s.id == id)
    }

    pub fn slide_index(&self, id: SlideId) -> Option<usize> {
        self.slides.iter().position(|s| s.id == id)
    }

    /// Collects every [`AssetId`] currently referenced by elements in this deck.
    pub fn referenced_asset_ids(&self) -> HashSet<AssetId> {
        let mut ids = HashSet::new();
        for slide in &self.slides {
            for element in &slide.elements {
                if let ElementKind::Image(img) = &element.kind {
                    ids.insert(img.asset_id);
                }
            }
        }
        ids
    }

    /// Validates all structural, referential, and geometric invariants of the deck.
    pub fn validate(&self) -> Result<(), ModelError> {
        if !self.sections.is_empty() {
            let mut ids = HashSet::new();
            for section in &self.sections {
                if !ids.insert(section.id)
                    || section.name.trim().is_empty()
                    || section.name.chars().count() > 256
                {
                    return Err(ModelError::InvalidSections(
                        "duplicate ID or invalid name".into(),
                    ));
                }
            }
            if self
                .sections
                .iter()
                .flat_map(|s| s.slides.iter().copied())
                .collect::<Vec<_>>()
                != self.slides.iter().map(|s| s.id).collect::<Vec<_>>()
            {
                return Err(ModelError::InvalidSections(
                    "sections must partition slides in document order".into(),
                ));
            }
        }
        if self.schema_version != SCHEMA_VERSION {
            return Err(ModelError::UnsupportedSchemaVersion {
                found: self.schema_version,
                supported: SCHEMA_VERSION,
            });
        }

        validate_positive_finite("deck.slide_width", self.slide_width)?;
        validate_positive_finite("deck.slide_height", self.slide_height)?;
        validate_positive_finite(
            "theme.default_font_size_pt",
            self.theme.default_font_size_pt,
        )?;

        if self.slides.is_empty() {
            return Err(ModelError::EmptyDeck);
        }

        let mut master_ids = HashSet::new();
        for master in &self.masters {
            if !master_ids.insert(master.id) {
                return Err(ModelError::DuplicateId {
                    entity: "master",
                    id: master.id.0,
                });
            }
            if master.theme_id != self.theme.id {
                return Err(ModelError::BrokenReference {
                    from: "master.theme_id",
                    target: "theme",
                    id: master.theme_id.0,
                });
            }
            validate_text_style("master.default_text_style", &master.default_text_style)?;
        }

        for layout in &self.layouts {
            let mut keys = HashSet::new();
            for slot in &layout.placeholders {
                if !keys.insert(slot.key) {
                    return Err(ModelError::Serialization(
                        "duplicate layout placeholder key".into(),
                    ));
                }
                validate_positive_finite("layout.placeholder.width", slot.width)?;
                validate_positive_finite("layout.placeholder.height", slot.height)?;
                if !slot.transform.is_finite() {
                    return Err(ModelError::NonFiniteNumber {
                        field: "layout.placeholder.transform".into(),
                    });
                }
                validate_text_style("layout.placeholder.style", &slot.style)?;
            }
        }
        let mut layout_ids = HashSet::new();
        for layout in &self.layouts {
            if !layout_ids.insert(layout.id) {
                return Err(ModelError::DuplicateId {
                    entity: "layout",
                    id: layout.id.0,
                });
            }
            if !master_ids.contains(&layout.master_id) {
                return Err(ModelError::BrokenReference {
                    from: "layout.master_id",
                    target: "master",
                    id: layout.master_id.0,
                });
            }
        }

        let mut slide_ids = HashSet::new();
        let mut element_ids = HashSet::new();
        for slide in &self.slides {
            if !slide_ids.insert(slide.id) {
                return Err(ModelError::DuplicateId {
                    entity: "slide",
                    id: slide.id.0,
                });
            }
            if !layout_ids.contains(&slide.layout_id) {
                return Err(ModelError::BrokenReference {
                    from: "slide.layout_id",
                    target: "layout",
                    id: slide.layout_id.0,
                });
            }
            for element in &slide.elements {
                if !element_ids.insert(element.id) {
                    return Err(ModelError::DuplicateId {
                        entity: "element",
                        id: element.id.0,
                    });
                }
                self.validate_element(element)?;
            }
        }

        Ok(())
    }

    pub fn validate_element(&self, element: &Element) -> Result<(), ModelError> {
        if !element.local_transform.is_finite() {
            return Err(ModelError::NonFiniteNumber {
                field: format!("element({}).local_transform", element.id.0),
            });
        }
        validate_positive_finite(&format!("element({}).width", element.id.0), element.width)?;
        validate_positive_finite(&format!("element({}).height", element.id.0), element.height)?;

        match &element.kind {
            ElementKind::Text(text) => {
                for (p_idx, para) in text.paragraphs.iter().enumerate() {
                    for (r_idx, run) in para.runs.iter().enumerate() {
                        validate_text_style(
                            &format!("element({}).p{}.r{}.style", element.id.0, p_idx, r_idx),
                            &run.style,
                        )?;
                    }
                }
            }
            ElementKind::Image(img) => {
                if !self.assets.contains(img.asset_id) {
                    return Err(ModelError::BrokenReference {
                        from: "image.asset_id",
                        target: "asset",
                        id: img.asset_id.0,
                    });
                }
            }
            ElementKind::Rectangle(rect) => {
                if let Some(stroke) = &rect.stroke {
                    validate_non_negative_finite(
                        &format!("element({}).stroke.width", element.id.0),
                        stroke.width,
                    )?;
                }
            }
        }

        Ok(())
    }

    pub fn to_json(&self) -> Result<String, ModelError> {
        self.validate()?;
        serde_json::to_string(self).map_err(|e| ModelError::Serialization(e.to_string()))
    }

    pub fn from_json(json: &str) -> Result<Self, ModelError> {
        let deck: Self =
            serde_json::from_str(json).map_err(|e| ModelError::Serialization(e.to_string()))?;
        deck.validate()?;
        Ok(deck)
    }
}

pub fn validate_positive_finite(field: &str, value: f64) -> Result<(), ModelError> {
    if !value.is_finite() {
        return Err(ModelError::NonFiniteNumber {
            field: field.to_string(),
        });
    }
    if value <= 0.0 {
        return Err(ModelError::NonPositiveGeometry {
            field: field.to_string(),
            value,
        });
    }
    Ok(())
}

pub fn validate_non_negative_finite(field: &str, value: f64) -> Result<(), ModelError> {
    if !value.is_finite() {
        return Err(ModelError::NonFiniteNumber {
            field: field.to_string(),
        });
    }
    if value < 0.0 {
        return Err(ModelError::NegativeValue {
            field: field.to_string(),
            value,
        });
    }
    Ok(())
}

fn validate_text_style(prefix: &str, style: &TextStyle) -> Result<(), ModelError> {
    if let StyleValue::Explicit(size) = style.font_size_pt {
        validate_positive_finite(&format!("{prefix}.font_size_pt"), size)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_deck_is_16_by_9_and_valid() {
        let deck = Deck::new_default();
        assert_eq!(deck.schema_version, SCHEMA_VERSION);
        assert_eq!(deck.slide_width, 1920.0);
        assert_eq!(deck.slide_height, 1080.0);
        assert_eq!(deck.masters.len(), 1);
        assert_eq!(deck.layouts.len(), 1);
        assert_eq!(deck.layouts[0].kind, LayoutKind::Blank);
        assert_eq!(deck.slides.len(), 1);
        assert!(deck.validate().is_ok());
    }

    #[test]
    fn rejects_broken_references() {
        // Broken slide.layout_id
        let mut deck = Deck::new_default();
        deck.slides[0].layout_id = LayoutId(999);
        assert!(matches!(
            deck.validate(),
            Err(ModelError::BrokenReference {
                from: "slide.layout_id",
                target: "layout",
                id: 999
            })
        ));

        // Broken layout.master_id
        let mut deck = Deck::new_default();
        deck.layouts[0].master_id = MasterId(888);
        assert!(matches!(
            deck.validate(),
            Err(ModelError::BrokenReference {
                from: "layout.master_id",
                target: "master",
                id: 888
            })
        ));

        // Broken master.theme_id
        let mut deck = Deck::new_default();
        deck.masters[0].theme_id = ThemeId(777);
        assert!(matches!(
            deck.validate(),
            Err(ModelError::BrokenReference {
                from: "master.theme_id",
                target: "theme",
                id: 777
            })
        ));

        // Broken image.asset_id
        let mut deck = Deck::new_default();
        let el_id = deck.alloc_element_id();
        deck.slides[0].elements.push(Element {
            placeholder: None,
            id: el_id,
            local_transform: AffineTransform::translate(10.0, 20.0),
            width: 100.0,
            height: 80.0,
            kind: ElementKind::Image(ImageElement {
                asset_id: AssetId(404),
            }),
        });
        assert!(matches!(
            deck.validate(),
            Err(ModelError::BrokenReference {
                from: "image.asset_id",
                target: "asset",
                id: 404
            })
        ));
    }

    #[test]
    fn rejects_nan_and_infinite_numbers() {
        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            let mut deck = Deck::new_default();
            let el_id = deck.alloc_element_id();
            deck.slides[0].elements.push(Element {
                placeholder: None,
                id: el_id,
                local_transform: AffineTransform([1.0, 0.0, 0.0, 1.0, bad, 0.0]),
                width: 100.0,
                height: 50.0,
                kind: ElementKind::Rectangle(RectangleElement {
                    fill: Some(ColorToken::Theme(ThemeColorSlot::Accent1)),
                    stroke: None,
                }),
            });
            assert!(matches!(
                deck.validate(),
                Err(ModelError::NonFiniteNumber { .. })
            ));

            let mut deck2 = Deck::new_default();
            deck2.slide_width = bad;
            assert!(matches!(
                deck2.validate(),
                Err(ModelError::NonFiniteNumber { .. })
            ));
        }
    }

    #[test]
    fn rejects_non_positive_geometry() {
        for bad in [0.0, -0.001, -100.0] {
            let mut deck = Deck::new_default();
            let el_id = deck.alloc_element_id();
            deck.slides[0].elements.push(Element {
                placeholder: None,
                id: el_id,
                local_transform: AffineTransform::identity(),
                width: bad,
                height: 50.0,
                kind: ElementKind::Rectangle(RectangleElement {
                    fill: None,
                    stroke: None,
                }),
            });
            assert!(matches!(
                deck.validate(),
                Err(ModelError::NonPositiveGeometry { .. })
            ));

            let mut deck_font = Deck::new_default();
            let text_id = deck_font.alloc_element_id();
            deck_font.slides[0].elements.push(Element {
                placeholder: None,
                id: text_id,
                local_transform: AffineTransform::identity(),
                width: 200.0,
                height: 60.0,
                kind: ElementKind::Text(TextElement {
                    paragraphs: vec![TextParagraph {
                        alignment: Default::default(),
                        runs: vec![TextRun {
                            text: "Xin chào".to_string(),
                            style: TextStyle {
                                font_size_pt: StyleValue::Explicit(bad),
                                ..TextStyle::default()
                            },
                        }],
                    }],
                }),
            });
            assert!(matches!(
                deck_font.validate(),
                Err(ModelError::NonPositiveGeometry { .. })
            ));
        }
    }

    #[test]
    fn rejects_unsupported_future_schema_version() {
        let mut deck = Deck::new_default();
        deck.schema_version = SCHEMA_VERSION + 1;
        assert!(matches!(
            deck.validate(),
            Err(ModelError::UnsupportedSchemaVersion {
                found: 2,
                supported: 1
            })
        ));
    }

    #[test]
    fn vietnamese_unicode_and_tokens_serde_roundtrip() {
        let mut deck = Deck::new_default();
        let asset_id = deck
            .assets
            .insert_image(ImageFormat::Png, vec![0x89, b'P', b'N', b'G']);

        let nfc_text = "Tiếng Việt chuẩn NFC: ă, â, đ, ê, ô, ơ, ư, ệ, ử, ẫ, ự";
        let nfd_text = "Tie\u{0302}\u{0301}ng Vie\u{0323}\u{0302}t NFD";

        let t_id = deck.alloc_element_id();
        deck.slides[0].elements.push(Element {
            placeholder: None,
            id: t_id,
            local_transform: AffineTransform::translate(120.5, 88.25),
            width: 800.0,
            height: 200.0,
            kind: ElementKind::Text(TextElement {
                paragraphs: vec![
                    TextParagraph {
                        alignment: Default::default(),
                        runs: vec![TextRun {
                            text: nfc_text.to_string(),
                            style: TextStyle {
                                font_family: StyleValue::Inherit,
                                font_size_pt: StyleValue::Explicit(32.0),
                                bold: StyleValue::Explicit(true),
                                color: StyleValue::Explicit(ColorToken::Theme(
                                    ThemeColorSlot::Accent1,
                                )),
                            },
                        }],
                    },
                    TextParagraph {
                        alignment: Default::default(),
                        runs: vec![TextRun {
                            text: nfd_text.to_string(),
                            style: TextStyle::default(),
                        }],
                    },
                ],
            }),
        });

        let img_id = deck.alloc_element_id();
        deck.slides[0].elements.push(Element {
            placeholder: None,
            id: img_id,
            local_transform: AffineTransform([1.0, 0.0, 0.0, 1.0, 400.0, 300.0]),
            width: 320.0,
            height: 240.0,
            kind: ElementKind::Image(ImageElement { asset_id }),
        });

        let json = deck.to_json().expect("serialize valid deck");
        let restored = Deck::from_json(&json).expect("deserialize valid deck");
        assert_eq!(restored, deck);

        if let ElementKind::Text(t) = &restored.slides[0].elements[0].kind {
            assert_eq!(t.paragraphs[0].runs[0].text, nfc_text);
            assert_eq!(t.paragraphs[1].runs[0].text, nfd_text);
            assert_eq!(
                t.paragraphs[0].runs[0].style.font_family,
                StyleValue::Inherit
            );
        } else {
            panic!("expected text element");
        }
    }
}
