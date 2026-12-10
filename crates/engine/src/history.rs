use model::{AssetId, ElementId, ElementKind, Slide, SlideId};
use std::collections::HashSet;

/// Snapshot of slide content and selection state for transactional undo/redo.
///
/// Binary asset payloads remain in `Deck::assets`; snapshots only hold lightweight
/// `AssetId` references, and GC roots include all snapshots in the undo/redo stacks.
#[derive(Debug, Clone, PartialEq)]
pub struct SessionSnapshot {
    pub sections: Vec<model::Section>,
    pub layouts: Vec<model::SlideLayout>,
    pub slides: Vec<Slide>,
    pub active_slide: SlideId,
    pub selection: Option<ElementId>,
}

impl SessionSnapshot {
    pub fn collect_asset_ids(&self, out: &mut HashSet<AssetId>) {
        for slide in &self.slides {
            for element in &slide.elements {
                if let ElementKind::Image(img) = &element.kind {
                    out.insert(img.asset_id);
                }
            }
        }
    }
}

/// One atomic Undo/Redo transaction step.
#[derive(Debug, Clone, PartialEq)]
pub struct HistoryEntry {
    pub label: &'static str,
    pub before: SessionSnapshot,
    pub after: SessionSnapshot,
}

/// Undo/Redo stack with branch truncation on new commands and GC root inspection.
#[derive(Debug, Default, Clone)]
pub struct HistoryStack {
    undo: Vec<HistoryEntry>,
    redo: Vec<HistoryEntry>,
}

impl HistoryStack {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn push(&mut self, entry: HistoryEntry) {
        self.undo.push(entry);
        self.redo.clear();
    }

    pub fn replace_last_after(&mut self, after: SessionSnapshot) -> bool {
        if let Some(last) = self.undo.last_mut() {
            last.after = after;
            self.redo.clear();
            true
        } else {
            false
        }
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    pub fn undo_len(&self) -> usize {
        self.undo.len()
    }

    pub fn redo_len(&self) -> usize {
        self.redo.len()
    }

    pub fn pop_undo(&mut self) -> Option<HistoryEntry> {
        let entry = self.undo.pop()?;
        self.redo.push(entry.clone());
        Some(entry)
    }

    pub fn pop_redo(&mut self) -> Option<HistoryEntry> {
        let entry = self.redo.pop()?;
        self.undo.push(entry.clone());
        Some(entry)
    }

    /// Collects all [`AssetId`]s still referenced anywhere in undo or redo history.
    pub fn collect_asset_ids(&self, out: &mut HashSet<AssetId>) {
        for entry in self.undo.iter().chain(self.redo.iter()) {
            entry.before.collect_asset_ids(out);
            entry.after.collect_asset_ids(out);
        }
    }
}
