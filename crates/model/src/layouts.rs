//! Editable placeholder geometry for built-in and imported slide layouts.
use crate::{AffineTransform, FontToken, LayoutKind, StyleValue, TextStyle};
use serde::{Deserialize, Serialize};
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PlaceholderRole {
    Title,
    Subtitle,
    Content,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct PlaceholderKey {
    pub idx: u32,
    pub role: PlaceholderRole,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlaceholderSpec {
    pub key: PlaceholderKey,
    pub transform: AffineTransform,
    pub width: f64,
    pub height: f64,
    pub style: TextStyle,
}
pub fn built_in(kind: LayoutKind, w: f64, h: f64) -> Vec<PlaceholderSpec> {
    let slot = |idx, role, x, y, width, height, size| PlaceholderSpec {
        key: PlaceholderKey { idx, role },
        transform: AffineTransform::translate(w * x, h * y),
        width: w * width,
        height: h * height,
        style: TextStyle {
            font_family: StyleValue::Explicit(if role == PlaceholderRole::Title {
                FontToken::Heading
            } else {
                FontToken::Body
            }),
            font_size_pt: StyleValue::Explicit(size),
            ..Default::default()
        },
    };
    use PlaceholderRole::*;
    match kind {
        LayoutKind::Blank | LayoutKind::Custom => vec![],
        LayoutKind::Title => vec![
            slot(0, Title, 0.1, 0.26, 0.8, 0.22, 64.0),
            slot(1, Subtitle, 0.1, 0.53, 0.8, 0.18, 36.0),
        ],
        LayoutKind::TitleContent => vec![
            slot(0, Title, 0.06, 0.06, 0.88, 0.16, 56.0),
            slot(1, Content, 0.06, 0.28, 0.88, 0.64, 32.0),
        ],
        LayoutKind::TwoContent => vec![
            slot(0, Title, 0.06, 0.06, 0.88, 0.16, 56.0),
            slot(1, Content, 0.06, 0.28, 0.42, 0.64, 32.0),
            slot(2, Content, 0.52, 0.28, 0.42, 0.64, 32.0),
        ],
    }
}
