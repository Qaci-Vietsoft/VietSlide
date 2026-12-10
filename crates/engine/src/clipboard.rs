//! Clipboard semantics adapted from DeckCraft's edit commands: snapshot media and
//! source formatting, then allocate/remap IDs when pasting. See THIRD_PARTY_NOTICES.md.
use crate::EngineError;
use model::{
    AssetRecord, ColorToken, Deck, Element, ElementId, ElementKind, FontToken, SlideId, StyleValue,
    TextStyle,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ClipboardElement {
    pub element: Element,
    pub image: Option<AssetRecord>,
}
impl ClipboardElement {
    pub fn copy(
        deck: &Deck,
        slide_id: SlideId,
        element_id: ElementId,
    ) -> Result<Self, EngineError> {
        let slide = deck
            .slide(slide_id)
            .ok_or(EngineError::SlideNotFound(slide_id))?;
        let mut element = slide
            .elements
            .iter()
            .find(|e| e.id == element_id)
            .cloned()
            .ok_or(EngineError::ElementNotFound(element_id, slide_id))?;
        element.placeholder = None;
        let image = match &mut element.kind {
            ElementKind::Image(image) => deck.assets.get(image.asset_id).cloned(),
            ElementKind::Rectangle(rect) => {
                rect.fill = rect
                    .fill
                    .map(|c| ColorToken::Rgba(deck.theme.resolve_color(c)));
                if let Some(stroke) = &mut rect.stroke {
                    stroke.color = ColorToken::Rgba(deck.theme.resolve_color(stroke.color));
                }
                None
            }
            ElementKind::Text(text) => {
                let inherited = deck.text_defaults(slide_id, element_id);
                for paragraph in &mut text.paragraphs {
                    for run in &mut paragraph.runs {
                        let style = &run.style;
                        let font = style
                            .font_family
                            .as_explicit()
                            .or(inherited.font_family.as_explicit())
                            .map(|f| deck.theme.resolve_font(f).to_owned())
                            .unwrap_or_else(|| deck.theme.body_font.clone());
                        let size = style
                            .font_size_pt
                            .as_explicit()
                            .or(inherited.font_size_pt.as_explicit())
                            .copied()
                            .unwrap_or(deck.theme.default_font_size_pt);
                        let bold = style
                            .bold
                            .as_explicit()
                            .or(inherited.bold.as_explicit())
                            .copied()
                            .unwrap_or(false);
                        let color = style
                            .color
                            .as_explicit()
                            .or(inherited.color.as_explicit())
                            .copied()
                            .map(|c| deck.theme.resolve_color(c))
                            .unwrap_or(deck.theme.text_primary);
                        run.style = TextStyle {
                            font_family: StyleValue::Explicit(FontToken::Custom(font)),
                            font_size_pt: StyleValue::Explicit(size),
                            bold: StyleValue::Explicit(bold),
                            color: StyleValue::Explicit(ColorToken::Rgba(color)),
                        };
                    }
                }
                None
            }
        };
        Ok(Self { element, image })
    }
    pub(crate) fn prepare(&self, deck: &mut Deck, offset: f64) -> Result<Element, EngineError> {
        let mut element = self.element.clone();
        element.placeholder = None;
        if let ElementKind::Image(image) = &mut element.kind {
            let asset = self.image.as_ref().ok_or(EngineError::Model(
                model::ModelError::BrokenReference {
                    from: "clipboard.image",
                    target: "asset",
                    id: image.asset_id.0,
                },
            ))?;
            if asset.bytes.len() > 32 * 1024 * 1024 {
                return Err(EngineError::ClipboardTooLarge);
            }
            image.asset_id = deck.assets.insert_image(asset.format, asset.bytes.clone());
        }
        element.id = deck.alloc_element_id();
        element.local_transform = element.local_transform.translated_by(offset, offset);
        deck.validate_element(&element)?;
        Ok(element)
    }
}
