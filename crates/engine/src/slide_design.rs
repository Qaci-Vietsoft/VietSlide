//! Layout application follows DeckCraft's key-matching approach; unmatched
//! placeholders become free objects, preserving content. See THIRD_PARTY_NOTICES.md.
use crate::EngineError;
use model::{Deck, Element, ElementKind, LayoutKind, SlideId, TextElement, TextStyle};
pub(crate) fn apply_builtin_layout(
    deck: &mut Deck,
    slide_id: SlideId,
    kind: LayoutKind,
) -> Result<(), EngineError> {
    if kind == LayoutKind::Custom {
        return Err(EngineError::Model(model::ModelError::Serialization(
            "choose a built-in layout kind".into(),
        )));
    }
    let slide = deck
        .slide(slide_id)
        .ok_or(EngineError::SlideNotFound(slide_id))?;
    let current = deck
        .layouts
        .iter()
        .find(|l| l.id == slide.layout_id)
        .ok_or({
            EngineError::Model(model::ModelError::BrokenReference {
                from: "slide.layout",
                target: "layout",
                id: slide.layout_id.0,
            })
        })?;
    let master_id = current.master_id;
    let layout = if let Some(layout) = deck
        .layouts
        .iter()
        .find(|l| l.master_id == master_id && l.kind == kind)
    {
        layout.clone()
    } else {
        let layout = model::SlideLayout {
            id: deck.alloc_layout_id(),
            master_id,
            kind,
            name: match kind {
                LayoutKind::Blank => "Trống",
                LayoutKind::Title => "Tiêu đề",
                LayoutKind::TitleContent => "Tiêu đề và nội dung",
                LayoutKind::TwoContent => "Hai cột nội dung",
                LayoutKind::Custom => "Bố cục nhập",
            }
            .into(),
            placeholders: model::layouts::built_in(kind, deck.slide_width, deck.slide_height),
        };
        deck.layouts.push(layout.clone());
        layout
    };
    apply(deck, slide_id, &layout)
}
pub(crate) fn apply(
    deck: &mut Deck,
    slide_id: SlideId,
    layout: &model::SlideLayout,
) -> Result<(), EngineError> {
    let mut elements = deck.slide(slide_id).unwrap().elements.clone();
    let mut occupied = std::collections::HashSet::new();
    for element in &mut elements {
        if let Some(key) = element.placeholder {
            if let Some(slot) = layout.placeholders.iter().find(|p| p.key == key) {
                element.local_transform = slot.transform;
                element.width = slot.width;
                element.height = slot.height;
                occupied.insert(key);
            } else {
                element.placeholder = None;
            }
        }
    }
    for slot in &layout.placeholders {
        if occupied.insert(slot.key) {
            elements.push(Element {
                id: deck.alloc_element_id(),
                placeholder: Some(slot.key),
                local_transform: slot.transform,
                width: slot.width,
                height: slot.height,
                kind: ElementKind::Text(TextElement::from_plain_text("")),
            });
        }
    }
    let slide = deck.slide_mut(slide_id).unwrap();
    slide.layout_id = layout.id;
    slide.elements = elements;
    Ok(())
}
pub(crate) fn reset(deck: &mut Deck, slide_id: SlideId) -> Result<(), EngineError> {
    let slide = deck
        .slide(slide_id)
        .ok_or(EngineError::SlideNotFound(slide_id))?;
    let layout = deck
        .layouts
        .iter()
        .find(|l| l.id == slide.layout_id)
        .cloned()
        .ok_or(EngineError::SlideNotFound(slide_id))?;
    // Applying the existing kind preserves a custom imported layout when it is already current.
    apply(deck, slide_id, &layout)?;
    for element in &mut deck.slide_mut(slide_id).unwrap().elements {
        if element.placeholder.is_some()
            && let ElementKind::Text(text) = &mut element.kind
        {
            for p in &mut text.paragraphs {
                p.alignment = Default::default();
                for r in &mut p.runs {
                    r.style = TextStyle::default();
                }
            }
        }
    }
    Ok(())
}
