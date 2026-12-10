use serde::{Deserialize, Serialize};

/// Inheritance-aware style token wrapper.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub enum StyleValue<T> {
    #[default]
    Inherit,
    Explicit(T),
}

impl<T> StyleValue<T> {
    pub fn as_explicit(&self) -> Option<&T> {
        match self {
            Self::Inherit => None,
            Self::Explicit(v) => Some(v),
        }
    }
}

/// 8-bit sRGBA color value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Rgba8 {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Rgba8 {
    pub const BLACK: Self = Self::rgb(0, 0, 0);
    pub const WHITE: Self = Self::rgb(255, 255, 255);

    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b, a: 255 }
    }

    pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }
}

/// Semantic color slots defined by a [`crate::Theme`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ThemeColorSlot {
    Background,
    TextPrimary,
    Accent1,
    Accent2,
}

/// Color token resolving either through the deck theme or an explicit sRGBA value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ColorToken {
    Theme(ThemeColorSlot),
    Rgba(Rgba8),
}

/// Font token resolving either through the deck theme or an explicit font family name.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum FontToken {
    Heading,
    Body,
    Custom(String),
}

/// Phase 0 minimal text style with explicit inheritance semantics.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct TextStyle {
    pub font_family: StyleValue<FontToken>,
    pub font_size_pt: StyleValue<f64>,
    pub bold: StyleValue<bool>,
    pub color: StyleValue<ColorToken>,
}

/// Stroke configuration for vector primitives such as rectangles.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StrokeStyle {
    pub color: ColorToken,
    pub width: f64,
}
