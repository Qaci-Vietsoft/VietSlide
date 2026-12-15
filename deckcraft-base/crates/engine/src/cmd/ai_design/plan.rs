//! Strict, data-only plans. No arbitrary command names, URLs, paths or image bytes.
use super::{MAX_BYTES, error};
use crate::{Result, slide_design::SlotValue};
use deckcraft_model::{MediaId, ShapeId, SlideId};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Plan {
    pub version: u32,
    pub summary: String,
    pub operations: Vec<Operation>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct TextStyle {
    pub font: Option<String>,
    pub size: Option<f64>,
    pub bold: Option<bool>,
    pub italic: Option<bool>,
    pub color: Option<[u8; 4]>,
    pub align: Option<TextAlign>,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TextAlign {
    Left,
    Center,
    Right,
    Justify,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Bounds {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub rotation: Option<f64>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Paint {
    None,
    Solid { color: [u8; 4] },
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Edge {
    Left,
    Center,
    Right,
    Top,
    Middle,
    Bottom,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Reference {
    Slide,
    Selection,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", rename_all_fields = "camelCase", deny_unknown_fields)]
pub enum Operation {
    ComposeSlide {
        slide_id: Option<SlideId>,
        #[serde(default)]
        append: bool,
        recipe_id: String,
        recipe_version: u32,
        theme_id: String,
        #[serde(default)]
        slot_values: BTreeMap<String, SlotValue>,
        #[serde(default)]
        slot_styles: BTreeMap<String, TextStyle>,
        #[serde(default)]
        slot_bounds: BTreeMap<String, Bounds>,
        notes: Option<String>,
    },
    SetText {
        slide_id: SlideId,
        shape_id: ShapeId,
        text: String,
    },
    SetNotes {
        slide_id: SlideId,
        text: String,
    },
    SetStyle {
        slide_id: SlideId,
        shape_id: ShapeId,
        style: TextStyle,
    },
    SetBounds {
        slide_id: SlideId,
        shape_id: ShapeId,
        bounds: Bounds,
    },
    SetFill {
        slide_id: SlideId,
        shape_id: ShapeId,
        fill: Paint,
    },
    SetAsset {
        slide_id: SlideId,
        shape_id: ShapeId,
        asset_ref: MediaId,
    },
    AlignObjects {
        slide_id: SlideId,
        shape_ids: Vec<ShapeId>,
        edge: Edge,
        relative_to: Reference,
    },
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(super) struct Request {
    pub context_id: String,
    pub plan: Plan,
}

pub(super) fn decode(value: &Value) -> Result<Request> {
    if value.to_string().len() > MAX_BYTES {
        return Err(error("Plan input exceeds 100 KB"));
    }
    let request: Request = serde_json::from_value(value.clone()).map_err(|e| error(format!("Invalid design plan: {e}")))?;
    if request.plan.version != 2 || request.plan.summary.len() > 4000 || request.plan.operations.is_empty() || request.plan.operations.len() > 50 {
        return Err(error("Design plans require version 2 and 1–50 operations"));
    }
    Ok(request)
}

impl TextStyle {
    pub(super) fn validate(&self, main: bool) -> Result<()> {
        if self.font.is_none() && self.size.is_none() && self.bold.is_none() && self.italic.is_none() && self.color.is_none() && self.align.is_none()
        {
            return Err(error("Text style is empty"));
        }
        if let Some(font) = &self.font
            && (font.trim().is_empty() || font.len() > 128 || font.chars().any(char::is_control))
        {
            return Err(error("Invalid font family"));
        }
        if let Some(size) = self.size
            && (!size.is_finite() || size < if main { 18. } else { 8. } || size > 200.)
        {
            return Err(error("Text size is outside the supported design range; main text cannot shrink below 18 pt"));
        }
        Ok(())
    }
}
impl Bounds {
    pub(super) fn validate(&self) -> Result<()> {
        if ![self.x, self.y, self.width, self.height].iter().all(|v| v.is_finite() && v.abs() <= 50_000.)
            || self.width <= 0.
            || self.height <= 0.
            || self.rotation.is_some_and(|r| !r.is_finite() || r.abs() > 3600.)
        {
            return Err(error("Bounds must be finite, positive-sized and within the design coordinate limit"));
        }
        Ok(())
    }
}
impl TextAlign {
    pub(super) fn model(self) -> deckcraft_model::text::Align {
        match self {
            Self::Left => deckcraft_model::text::Align::Left,
            Self::Center => deckcraft_model::text::Align::Center,
            Self::Right => deckcraft_model::text::Align::Right,
            Self::Justify => deckcraft_model::text::Align::Justify,
        }
    }
}
impl Edge {
    pub(super) fn name(self) -> &'static str {
        match self {
            Self::Left => "left",
            Self::Center => "center",
            Self::Right => "right",
            Self::Top => "top",
            Self::Middle => "middle",
            Self::Bottom => "bottom",
        }
    }
}
