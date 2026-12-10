use crate::EngineError;
use model::{Deck, ModelError, Section, SectionId, SlideId};
use std::collections::HashMap;

fn error(message: &str) -> EngineError {
    ModelError::InvalidSections(message.into()).into()
}
fn name(value: String) -> Result<String, EngineError> {
    let value = value.trim().to_owned();
    if value.is_empty() || value.chars().count() > 256 {
        return Err(error("section name must contain 1–256 characters"));
    }
    Ok(value)
}
pub(super) fn add(deck: &mut Deck, slide_id: SlideId, value: String) -> Result<(), EngineError> {
    let name = name(value)?;
    if deck.slide(slide_id).is_none() {
        return Err(EngineError::SlideNotFound(slide_id));
    }
    if deck.sections.is_empty() {
        let id = deck.alloc_section_id();
        deck.sections.push(Section {
            id,
            name: "Default Section".into(),
            slides: deck.slides.iter().map(|s| s.id).collect(),
        });
    }
    let index = deck
        .sections
        .iter()
        .position(|s| s.slides.contains(&slide_id))
        .ok_or_else(|| error("slide has no section"))?;
    let offset = deck.sections[index]
        .slides
        .iter()
        .position(|id| *id == slide_id)
        .unwrap();
    let slides = deck.sections[index].slides.split_off(offset);
    let id = deck.alloc_section_id();
    deck.sections
        .insert(index + 1, Section { id, name, slides });
    Ok(())
}
pub(super) fn rename(deck: &mut Deck, id: SectionId, value: String) -> Result<(), EngineError> {
    let name = name(value)?;
    deck.sections
        .iter_mut()
        .find(|s| s.id == id)
        .ok_or_else(|| error("section not found"))?
        .name = name;
    Ok(())
}
pub(super) fn remove(deck: &mut Deck, id: SectionId) -> Result<(), EngineError> {
    let index = deck
        .sections
        .iter()
        .position(|s| s.id == id)
        .ok_or_else(|| error("section not found"))?;
    let removed = deck.sections.remove(index);
    if index > 0 {
        deck.sections[index - 1].slides.extend(removed.slides);
    } else if let Some(next) = deck.sections.first_mut() {
        next.slides.splice(0..0, removed.slides);
    }
    Ok(())
}

/// Keep membership valid after slide insertion/deletion/movement. New slides join
/// their preceding neighbour's section (the next neighbour at the start).
pub(super) fn normalize(deck: &mut Deck) {
    if deck.sections.is_empty() {
        return;
    }
    let mut owner: HashMap<_, _> = deck
        .sections
        .iter()
        .enumerate()
        .flat_map(|(index, s)| s.slides.iter().map(move |id| (*id, index)))
        .collect();
    for (index, slide) in deck.slides.iter().enumerate() {
        if owner.contains_key(&slide.id) {
            continue;
        }
        let group = deck.slides[..index]
            .iter()
            .rev()
            .find_map(|s| owner.get(&s.id).copied())
            .or_else(|| {
                deck.slides[index + 1..]
                    .iter()
                    .find_map(|s| owner.get(&s.id).copied())
            })
            .unwrap_or(0);
        owner.insert(slide.id, group);
    }
    for section in &mut deck.sections {
        section.slides.clear();
    }
    for slide in &deck.slides {
        deck.sections[owner[&slide.id]].slides.push(slide.id);
    }
}
