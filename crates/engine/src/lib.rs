//! Editor session, transactional commands, undo/redo history, and asset GC roots.

pub mod clipboard;
pub mod command;
pub mod history;
pub mod presentation;
pub mod recovery;
mod sections;
mod slide_design;
pub mod text_bridge;

use std::collections::HashSet;
use thiserror::Error;

pub use command::{Command, CommandOutcome};
pub use history::{HistoryEntry, HistoryStack, SessionSnapshot};
pub use model::SCHEMA_VERSION;
pub use presentation::{PresentationSession, PresentationSyncMessage, PresenterWindowMode};
pub use recovery::{RecoveryError, RecoverySnapshot};
pub use text_bridge::{TextCommitKind, TextEditBridge, TextSelection};

/// Undo coalescing window for consecutive text edits in the same editor (milliseconds).
pub const TEXT_COALESCE_WINDOW_MS: u64 = 500;

use model::{
    AffineTransform, AssetId, Deck, Element, ElementId, ElementKind, ModelError, Slide, SlideId,
    validate_non_negative_finite, validate_positive_finite,
};

#[derive(Debug, Error, Clone, PartialEq)]
pub enum EngineError {
    #[error("clipboard image exceeds the 32 MB limit")]
    ClipboardTooLarge,
    #[error("search text must not be empty")]
    EmptySearch,

    #[error("slide {0:?} not found")]
    SlideNotFound(SlideId),

    #[error("element {0:?} not found on slide {1:?}")]
    ElementNotFound(ElementId, SlideId),

    #[error("cannot delete the last remaining slide")]
    CannotDeleteLastSlide,

    #[error("invalid insert index {index} for slide count {len}")]
    InvalidInsertIndex { index: usize, len: usize },

    #[error("element {0:?} does not match expected kind {1}")]
    ElementKindMismatch(ElementId, &'static str),

    #[error("no active pending drag interaction")]
    NoPendingInteraction,

    #[error("another pending drag interaction is already active")]
    InteractionAlreadyActive,

    #[error("model validation failed: {0}")]
    Model(#[from] ModelError),
}

/// Transient drag/resize preview that does NOT mutate the committed model until committed.
#[derive(Debug, Clone, PartialEq)]
pub struct PendingGeometryEdit {
    pub slide_id: SlideId,
    pub element_id: ElementId,
    pub original_transform: AffineTransform,
    pub original_width: f64,
    pub original_height: f64,
    pub preview_transform: AffineTransform,
    pub preview_width: f64,
    pub preview_height: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct TextCoalesceState {
    slide_id: SlideId,
    element_id: ElementId,
    last_commit_ms: u64,
}

/// In-memory document editing session with monotonic revisions and transactional commands.
#[derive(Debug, Clone)]
pub struct EditorSession {
    deck: Deck,
    active_slide: SlideId,
    selection: Option<ElementId>,
    revision: u64,
    saved_revision: Option<u64>,
    history: HistoryStack,
    pending_edit: Option<PendingGeometryEdit>,
    text_coalesce: Option<TextCoalesceState>,
}

impl EditorSession {
    /// Creates a new session with a default 16:9 Blank deck.
    pub fn new_blank() -> Self {
        let deck = Deck::new_default();
        let active_slide = deck.slides[0].id;
        Self {
            deck,
            active_slide,
            selection: None,
            revision: 0,
            saved_revision: None,
            history: HistoryStack::new(),
            pending_edit: None,
            text_coalesce: None,
        }
    }

    /// Loads an existing deck after validating all model invariants.
    pub fn from_deck(deck: Deck) -> Result<Self, EngineError> {
        deck.validate()?;
        let active_slide = deck.slides[0].id;
        Ok(Self {
            deck,
            active_slide,
            selection: None,
            revision: 0,
            saved_revision: Some(0),
            history: HistoryStack::new(),
            pending_edit: None,
            text_coalesce: None,
        })
    }

    pub fn deck(&self) -> &Deck {
        &self.deck
    }

    pub fn deck_mut_assets(&mut self) -> &mut model::AssetStore {
        &mut self.deck.assets
    }

    pub fn active_slide(&self) -> SlideId {
        self.active_slide
    }

    pub fn set_active_slide(&mut self, slide_id: SlideId) -> Result<(), EngineError> {
        if self.deck.slide(slide_id).is_none() {
            return Err(EngineError::SlideNotFound(slide_id));
        }
        self.active_slide = slide_id;
        self.selection = None;
        self.pending_edit = None;
        self.text_coalesce = None;
        Ok(())
    }

    pub fn selection(&self) -> Option<ElementId> {
        self.selection
    }

    pub fn select_element(
        &mut self,
        slide_id: SlideId,
        element_id: Option<ElementId>,
    ) -> Result<(), EngineError> {
        let slide = self
            .deck
            .slide(slide_id)
            .ok_or(EngineError::SlideNotFound(slide_id))?;
        if let Some(eid) = element_id
            && !slide.elements.iter().any(|e| e.id == eid)
        {
            return Err(EngineError::ElementNotFound(eid, slide_id));
        }
        self.active_slide = slide_id;
        self.selection = element_id;
        self.text_coalesce = None;
        Ok(())
    }

    /// Explicitly closes the active text Undo coalescing group (e.g. on selection/focus change).
    pub fn break_text_coalesce(&mut self) {
        self.text_coalesce = None;
    }

    /// Commits text directly into the model immediately, with 500ms Undo coalescing rules.
    ///
    /// - Updates `deck` and increments `revision` immediately so recovery snapshots see committed text
    ///   even while the text box remains focused.
    /// - Coalesces consecutive Typing/ImeCommit/Backspace commits in the same editor within 500ms.
    /// - Paste and FormatChange always break the coalesce group and form standalone Undo entries.
    pub fn commit_text_edit(
        &mut self,
        slide_id: SlideId,
        element_id: ElementId,
        text: model::TextElement,
        kind: TextCommitKind,
        timestamp_ms: u64,
    ) -> Result<(), EngineError> {
        let cmd = Command::UpdateTextElement {
            slide_id,
            element_id,
            text,
        };
        self.validate_command(&cmd)?;

        let before = self.capture_snapshot();
        let mut staged_deck = self.deck.clone();
        let mut staged_active = self.active_slide;
        let mut staged_selection = self.selection;

        Self::apply_to_staged(
            &mut staged_deck,
            &mut staged_active,
            &mut staged_selection,
            cmd,
        )?;
        sections::normalize(&mut staged_deck);
        staged_deck.validate()?;

        self.deck = staged_deck;
        self.active_slide = slide_id;
        self.selection = Some(element_id);
        self.pending_edit = None;

        let after = self.capture_snapshot();
        let should_coalesce = kind.is_coalescable()
            && self.text_coalesce.is_some_and(|c| {
                c.slide_id == slide_id
                    && c.element_id == element_id
                    && timestamp_ms.saturating_sub(c.last_commit_ms) <= TEXT_COALESCE_WINDOW_MS
            });

        if should_coalesce && self.history.replace_last_after(after.clone()) {
            self.text_coalesce = Some(TextCoalesceState {
                slide_id,
                element_id,
                last_commit_ms: timestamp_ms,
            });
        } else {
            let label = match kind {
                TextCommitKind::Paste => "PasteText",
                TextCommitKind::FormatChange => "FormatText",
                TextCommitKind::ImeCommit => "ImeCommit",
                TextCommitKind::Backspace => "DeleteText",
                TextCommitKind::Typing => "TypeText",
            };
            self.history.push(HistoryEntry {
                label,
                before,
                after,
            });
            self.text_coalesce = if kind.is_coalescable() {
                Some(TextCoalesceState {
                    slide_id,
                    element_id,
                    last_commit_ms: timestamp_ms,
                })
            } else {
                None
            };
        }

        self.revision += 1;
        Ok(())
    }

    pub fn revision(&self) -> u64 {
        self.revision
    }

    pub fn saved_revision(&self) -> Option<u64> {
        self.saved_revision
    }

    pub fn is_dirty(&self) -> bool {
        self.saved_revision != Some(self.revision)
    }

    /// Marks a specific snapshot revision as successfully saved.
    ///
    /// Completing a save of an older revision never clears dirty state for a newer revision.
    pub fn mark_saved(&mut self, snapshot_revision: u64) {
        if snapshot_revision <= self.revision
            && self
                .saved_revision
                .is_none_or(|prev| snapshot_revision > prev)
        {
            self.saved_revision = Some(snapshot_revision);
        }
    }

    pub fn can_undo(&self) -> bool {
        self.history.can_undo()
    }

    pub fn can_redo(&self) -> bool {
        self.history.can_redo()
    }

    pub fn undo_len(&self) -> usize {
        self.history.undo_len()
    }

    pub fn redo_len(&self) -> usize {
        self.history.redo_len()
    }

    pub fn pending_edit(&self) -> Option<&PendingGeometryEdit> {
        self.pending_edit.as_ref()
    }

    /// Starts a transient drag/resize preview on an existing element.
    pub fn begin_geometry_edit(
        &mut self,
        slide_id: SlideId,
        element_id: ElementId,
    ) -> Result<(), EngineError> {
        if self.pending_edit.is_some() {
            return Err(EngineError::InteractionAlreadyActive);
        }
        let slide = self
            .deck
            .slide(slide_id)
            .ok_or(EngineError::SlideNotFound(slide_id))?;
        let element = slide
            .elements
            .iter()
            .find(|e| e.id == element_id)
            .ok_or(EngineError::ElementNotFound(element_id, slide_id))?;

        self.active_slide = slide_id;
        self.selection = Some(element_id);
        self.pending_edit = Some(PendingGeometryEdit {
            slide_id,
            element_id,
            original_transform: element.local_transform,
            original_width: element.width,
            original_height: element.height,
            preview_transform: element.local_transform,
            preview_width: element.width,
            preview_height: element.height,
        });
        Ok(())
    }

    /// Updates the transient preview without mutating the committed model or revision.
    pub fn update_geometry_preview(
        &mut self,
        local_transform: AffineTransform,
        width: f64,
        height: f64,
    ) -> Result<(), EngineError> {
        if !local_transform.is_finite() {
            return Err(EngineError::Model(ModelError::NonFiniteNumber {
                field: "preview.local_transform".to_string(),
            }));
        }
        validate_positive_finite("preview.width", width)?;
        validate_positive_finite("preview.height", height)?;

        let pending = self
            .pending_edit
            .as_mut()
            .ok_or(EngineError::NoPendingInteraction)?;
        pending.preview_transform = local_transform;
        pending.preview_width = width;
        pending.preview_height = height;
        Ok(())
    }

    /// Cancels the active drag/resize preview (e.g. on Escape) without incrementing revision or history.
    pub fn cancel_geometry_edit(&mut self) -> bool {
        self.pending_edit.take().is_some()
    }

    /// Commits the active drag/resize preview as a single atomic Undo step.
    ///
    /// Returns `Ok(true)` if a command was committed, or `Ok(false)` if geometry was unchanged.
    pub fn commit_geometry_edit(&mut self) -> Result<bool, EngineError> {
        let pending = self
            .pending_edit
            .take()
            .ok_or(EngineError::NoPendingInteraction)?;

        if pending.preview_transform == pending.original_transform
            && pending.preview_width == pending.original_width
            && pending.preview_height == pending.original_height
        {
            return Ok(false);
        }

        self.execute(Command::UpdateElementGeometry {
            slide_id: pending.slide_id,
            element_id: pending.element_id,
            local_transform: pending.preview_transform,
            width: pending.preview_width,
            height: pending.preview_height,
        })?;
        Ok(true)
    }

    /// Validates and executes a transactional [`Command`].
    ///
    /// If validation fails, the deck, selection, revision, dirty state, and history remain unchanged.
    pub fn execute(&mut self, cmd: Command) -> Result<CommandOutcome, EngineError> {
        self.validate_command(&cmd)?;

        let before = self.capture_snapshot();
        let mut staged_deck = self.deck.clone();
        let mut staged_active = self.active_slide;
        let mut staged_selection = self.selection;

        let (label, outcome) = Self::apply_to_staged(
            &mut staged_deck,
            &mut staged_active,
            &mut staged_selection,
            cmd,
        )?;

        // Final invariant check before committing.
        sections::normalize(&mut staged_deck);
        staged_deck.validate()?;

        if staged_deck == self.deck {
            self.active_slide = staged_active;
            self.selection = staged_selection;
            self.pending_edit = None;
            return Ok(outcome);
        }
        self.deck = staged_deck;
        self.active_slide = staged_active;
        self.selection = staged_selection;
        self.pending_edit = None;
        self.text_coalesce = None;

        let after = self.capture_snapshot();
        self.history.push(HistoryEntry {
            label,
            before,
            after,
        });
        self.revision += 1;

        Ok(outcome)
    }

    /// Reverts the most recent committed command and increments the monotonic revision.
    pub fn undo(&mut self) -> bool {
        let Some(entry) = self.history.pop_undo() else {
            return false;
        };
        self.restore_snapshot(entry.before);
        self.pending_edit = None;
        self.text_coalesce = None;
        self.revision += 1;
        true
    }

    /// Re-applies the most recently undone command and increments the monotonic revision.
    pub fn redo(&mut self) -> bool {
        let Some(entry) = self.history.pop_redo() else {
            return false;
        };
        self.restore_snapshot(entry.after);
        self.pending_edit = None;
        self.text_coalesce = None;
        self.revision += 1;
        true
    }

    /// Computes all live asset GC roots across the current deck, undo/redo history,
    /// and any caller-supplied external roots (e.g. passthrough parts or in-flight snapshots).
    pub fn live_asset_roots(&self, extra_roots: &[AssetId]) -> HashSet<AssetId> {
        let mut roots = self.deck.referenced_asset_ids();
        self.history.collect_asset_ids(&mut roots);
        roots.extend(extra_roots.iter().copied());
        roots
    }

    /// Runs asset garbage collection while preserving assets referenced by model,
    /// undo/redo history, and `extra_roots`. Returns the number of collected assets.
    pub fn collect_unused_assets(&mut self, extra_roots: &[AssetId]) -> usize {
        let roots = self.live_asset_roots(extra_roots);
        self.deck.assets.retain_roots(&roots)
    }

    fn capture_snapshot(&self) -> SessionSnapshot {
        SessionSnapshot {
            sections: self.deck.sections.clone(),
            layouts: self.deck.layouts.clone(),
            slides: self.deck.slides.clone(),
            active_slide: self.active_slide,
            selection: self.selection,
        }
    }

    fn restore_snapshot(&mut self, snapshot: SessionSnapshot) {
        self.deck.sections = snapshot.sections;
        self.deck.layouts = snapshot.layouts;
        self.deck.slides = snapshot.slides;
        self.active_slide = snapshot.active_slide;
        self.selection = snapshot.selection;
    }

    fn validate_command(&self, cmd: &Command) -> Result<(), EngineError> {
        match cmd {
            Command::AddSection { .. }
            | Command::RenameSection { .. }
            | Command::RemoveSection { .. } => {}
            Command::SetSlideHidden { slide_id, .. }
            | Command::ApplyLayout { slide_id, .. }
            | Command::ResetLayout { slide_id } => {
                if self.deck.slide(*slide_id).is_none() {
                    return Err(EngineError::SlideNotFound(*slide_id));
                }
            }
            Command::PasteElement {
                slide_id,
                payload,
                offset,
            } => {
                if self.deck.slide(*slide_id).is_none() {
                    return Err(EngineError::SlideNotFound(*slide_id));
                }
                let mut probe = self.deck.clone();
                payload.prepare(&mut probe, *offset)?;
            }
            Command::ReplaceAllText { find, .. } => {
                if find.is_empty() {
                    return Err(EngineError::EmptySearch);
                }
            }
            Command::AddSlide {
                layout_id,
                insert_at,
            } => {
                if let Some(lid) = layout_id
                    && !self.deck.layouts.iter().any(|l| l.id == *lid)
                {
                    return Err(EngineError::Model(ModelError::BrokenReference {
                        from: "command.layout_id",
                        target: "layout",
                        id: lid.0,
                    }));
                }
                if let Some(idx) = insert_at
                    && *idx > self.deck.slides.len()
                {
                    return Err(EngineError::InvalidInsertIndex {
                        index: *idx,
                        len: self.deck.slides.len(),
                    });
                }
            }
            Command::DuplicateSlide { slide_id } => {
                if self.deck.slide(*slide_id).is_none() {
                    return Err(EngineError::SlideNotFound(*slide_id));
                }
            }
            Command::DeleteSlide { slide_id } => {
                if self.deck.slide(*slide_id).is_none() {
                    return Err(EngineError::SlideNotFound(*slide_id));
                }
                if self.deck.slides.len() <= 1 {
                    return Err(EngineError::CannotDeleteLastSlide);
                }
            }
            Command::MoveSlide { slide_id, to_index } => {
                if self.deck.slide(*slide_id).is_none() {
                    return Err(EngineError::SlideNotFound(*slide_id));
                }
                if *to_index >= self.deck.slides.len() {
                    return Err(EngineError::InvalidInsertIndex {
                        index: *to_index,
                        len: self.deck.slides.len(),
                    });
                }
            }
            Command::MoveElement {
                slide_id,
                element_id,
                to_index,
            } => {
                let slide = self
                    .deck
                    .slide(*slide_id)
                    .ok_or(EngineError::SlideNotFound(*slide_id))?;
                if !slide.elements.iter().any(|e| e.id == *element_id) {
                    return Err(EngineError::ElementNotFound(*element_id, *slide_id));
                }
                if *to_index >= slide.elements.len() {
                    return Err(EngineError::InvalidInsertIndex {
                        index: *to_index,
                        len: slide.elements.len(),
                    });
                }
            }
            Command::DuplicateElement {
                slide_id,
                element_id,
            } => {
                let slide = self
                    .deck
                    .slide(*slide_id)
                    .ok_or(EngineError::SlideNotFound(*slide_id))?;
                if !slide.elements.iter().any(|e| e.id == *element_id) {
                    return Err(EngineError::ElementNotFound(*element_id, *slide_id));
                }
            }
            Command::DeleteSlides { slide_ids } => {
                let mut unique = HashSet::new();
                for sid in slide_ids {
                    if self.deck.slide(*sid).is_none() {
                        return Err(EngineError::SlideNotFound(*sid));
                    }
                    unique.insert(*sid);
                }
                if unique.len() >= self.deck.slides.len() {
                    return Err(EngineError::CannotDeleteLastSlide);
                }
            }
            Command::InsertElement {
                slide_id,
                local_transform,
                width,
                height,
                kind,
            } => {
                if self.deck.slide(*slide_id).is_none() {
                    return Err(EngineError::SlideNotFound(*slide_id));
                }
                let probe = Element {
                    placeholder: None,
                    id: ElementId(0),
                    local_transform: *local_transform,
                    width: *width,
                    height: *height,
                    kind: kind.clone(),
                };
                self.deck.validate_element(&probe)?;
            }
            Command::UpdateElementGeometry {
                slide_id,
                element_id,
                local_transform,
                width,
                height,
            } => {
                let slide = self
                    .deck
                    .slide(*slide_id)
                    .ok_or(EngineError::SlideNotFound(*slide_id))?;
                if !slide.elements.iter().any(|e| e.id == *element_id) {
                    return Err(EngineError::ElementNotFound(*element_id, *slide_id));
                }
                if !local_transform.is_finite() {
                    return Err(EngineError::Model(ModelError::NonFiniteNumber {
                        field: format!("element({}).local_transform", element_id.0),
                    }));
                }
                validate_positive_finite(&format!("element({}).width", element_id.0), *width)?;
                validate_positive_finite(&format!("element({}).height", element_id.0), *height)?;
            }
            Command::UpdateTextElement {
                slide_id,
                element_id,
                text,
            } => {
                let slide = self
                    .deck
                    .slide(*slide_id)
                    .ok_or(EngineError::SlideNotFound(*slide_id))?;
                let existing = slide
                    .elements
                    .iter()
                    .find(|e| e.id == *element_id)
                    .ok_or(EngineError::ElementNotFound(*element_id, *slide_id))?;
                if !matches!(existing.kind, ElementKind::Text(_)) {
                    return Err(EngineError::ElementKindMismatch(*element_id, "Text"));
                }
                let probe = Element {
                    placeholder: None,
                    id: *element_id,
                    local_transform: existing.local_transform,
                    width: existing.width,
                    height: existing.height,
                    kind: ElementKind::Text(text.clone()),
                };
                self.deck.validate_element(&probe)?;
            }
            Command::UpdateRectangleStyle {
                slide_id,
                element_id,
                stroke,
                ..
            } => {
                let slide = self
                    .deck
                    .slide(*slide_id)
                    .ok_or(EngineError::SlideNotFound(*slide_id))?;
                let existing = slide
                    .elements
                    .iter()
                    .find(|e| e.id == *element_id)
                    .ok_or(EngineError::ElementNotFound(*element_id, *slide_id))?;
                if !matches!(existing.kind, ElementKind::Rectangle(_)) {
                    return Err(EngineError::ElementKindMismatch(*element_id, "Rectangle"));
                }
                if let Some(s) = stroke {
                    validate_non_negative_finite(
                        &format!("element({}).stroke.width", element_id.0),
                        s.width,
                    )?;
                }
            }
            Command::DeleteElement {
                slide_id,
                element_id,
            } => {
                let slide = self
                    .deck
                    .slide(*slide_id)
                    .ok_or(EngineError::SlideNotFound(*slide_id))?;
                if !slide.elements.iter().any(|e| e.id == *element_id) {
                    return Err(EngineError::ElementNotFound(*element_id, *slide_id));
                }
            }
        }
        Ok(())
    }

    fn apply_to_staged(
        deck: &mut Deck,
        active_slide: &mut SlideId,
        selection: &mut Option<ElementId>,
        cmd: Command,
    ) -> Result<(&'static str, CommandOutcome), EngineError> {
        match cmd {
            Command::AddSection { slide_id, name } => {
                sections::add(deck, slide_id, name)?;
                Ok(("AddSection", CommandOutcome::SlideUpdated(slide_id)))
            }
            Command::RenameSection { section_id, name } => {
                sections::rename(deck, section_id, name)?;
                Ok(("RenameSection", CommandOutcome::SlideUpdated(*active_slide)))
            }
            Command::RemoveSection { section_id } => {
                sections::remove(deck, section_id)?;
                Ok(("RemoveSection", CommandOutcome::SlideUpdated(*active_slide)))
            }
            Command::SetSlideHidden { slide_id, hidden } => {
                deck.slides
                    .iter_mut()
                    .find(|s| s.id == slide_id)
                    .ok_or(EngineError::SlideNotFound(slide_id))?
                    .hidden = hidden;
                Ok(("SetSlideHidden", CommandOutcome::SlideUpdated(slide_id)))
            }
            Command::ApplyLayout { slide_id, kind } => {
                slide_design::apply_builtin_layout(deck, slide_id, kind)?;
                *active_slide = slide_id;
                *selection = None;
                Ok(("ApplyLayout", CommandOutcome::SlideUpdated(slide_id)))
            }
            Command::ResetLayout { slide_id } => {
                slide_design::reset(deck, slide_id)?;
                *active_slide = slide_id;
                *selection = None;
                Ok(("ResetLayout", CommandOutcome::SlideUpdated(slide_id)))
            }
            Command::PasteElement {
                slide_id,
                payload,
                offset,
            } => {
                let element = payload.prepare(deck, offset)?;
                let id = element.id;
                deck.slide_mut(slide_id)
                    .ok_or(EngineError::SlideNotFound(slide_id))?
                    .elements
                    .push(element);
                *active_slide = slide_id;
                *selection = Some(id);
                Ok(("PasteElement", CommandOutcome::ElementInserted(id)))
            }
            Command::ReplaceAllText { find, replace } => {
                let mut count = 0;
                for slide in &mut deck.slides {
                    for element in &mut slide.elements {
                        if let ElementKind::Text(text) = &mut element.kind {
                            let mut plain = text_bridge::flatten_text_element(text);
                            let matches: Vec<_> =
                                plain.match_indices(&find).map(|(i, _)| i).collect();
                            count += matches.len();
                            for index in matches.into_iter().rev() {
                                plain.replace_range(index..index + find.len(), &replace);
                                *text = text_bridge::reconcile_plain_text(text, &plain);
                            }
                        }
                    }
                }
                Ok(("ReplaceAllText", CommandOutcome::TextReplaced(count)))
            }
            Command::AddSlide {
                layout_id,
                insert_at,
            } => {
                let lid = layout_id.unwrap_or_else(|| deck.default_layout_id());
                let new_id = deck.alloc_slide_id();
                let slide = Slide {
                    hidden: false,
                    id: new_id,
                    layout_id: lid,
                    elements: Vec::new(),
                };
                let idx = insert_at.unwrap_or(deck.slides.len());
                deck.slides.insert(idx, slide);
                let layout = deck
                    .layouts
                    .iter()
                    .find(|l| l.id == lid)
                    .cloned()
                    .ok_or(EngineError::SlideNotFound(new_id))?;
                slide_design::apply(deck, new_id, &layout)?;
                *active_slide = new_id;
                *selection = None;
                Ok(("AddSlide", CommandOutcome::SlideAdded(new_id)))
            }
            Command::DuplicateSlide { slide_id } => {
                let idx = deck
                    .slide_index(slide_id)
                    .ok_or(EngineError::SlideNotFound(slide_id))?;
                let source = deck.slides[idx].clone();
                let new_slide_id = deck.alloc_slide_id();
                let mut cloned_elements = Vec::with_capacity(source.elements.len());
                for mut el in source.elements {
                    // Fresh element ID, shared AssetId references inside ImageElement.
                    el.id = deck.alloc_element_id();
                    cloned_elements.push(el);
                }
                let duplicated = Slide {
                    hidden: source.hidden,
                    id: new_slide_id,
                    layout_id: source.layout_id,
                    elements: cloned_elements,
                };
                deck.slides.insert(idx + 1, duplicated);
                *active_slide = new_slide_id;
                *selection = None;
                Ok((
                    "DuplicateSlide",
                    CommandOutcome::SlideDuplicated(new_slide_id),
                ))
            }
            Command::DeleteSlide { slide_id } => {
                let idx = deck
                    .slide_index(slide_id)
                    .ok_or(EngineError::SlideNotFound(slide_id))?;
                deck.slides.remove(idx);
                if *active_slide == slide_id {
                    let next_idx = idx.min(deck.slides.len() - 1);
                    *active_slide = deck.slides[next_idx].id;
                    *selection = None;
                }
                Ok(("DeleteSlide", CommandOutcome::SlidesDeleted(vec![slide_id])))
            }
            Command::MoveSlide { slide_id, to_index } => {
                let from = deck
                    .slide_index(slide_id)
                    .ok_or(EngineError::SlideNotFound(slide_id))?;
                if from == to_index {
                    return Ok(("MoveSlide", CommandOutcome::SlideMoved(slide_id)));
                }
                for section in &mut deck.sections {
                    section.slides.retain(|id| *id != slide_id);
                }
                let slide = deck.slides.remove(from);
                deck.slides.insert(to_index, slide);
                Ok(("MoveSlide", CommandOutcome::SlideMoved(slide_id)))
            }
            Command::MoveElement {
                slide_id,
                element_id,
                to_index,
            } => {
                let slide = deck
                    .slide_mut(slide_id)
                    .ok_or(EngineError::SlideNotFound(slide_id))?;
                let from = slide
                    .elements
                    .iter()
                    .position(|e| e.id == element_id)
                    .ok_or(EngineError::ElementNotFound(element_id, slide_id))?;
                let element = slide.elements.remove(from);
                slide.elements.insert(to_index, element);
                *active_slide = slide_id;
                *selection = Some(element_id);
                Ok(("MoveElement", CommandOutcome::ElementUpdated(element_id)))
            }
            Command::DuplicateElement {
                slide_id,
                element_id,
            } => {
                let mut copy = deck
                    .slide(slide_id)
                    .and_then(|s| s.elements.iter().find(|e| e.id == element_id))
                    .cloned()
                    .ok_or(EngineError::ElementNotFound(element_id, slide_id))?;
                let defaults = deck.text_defaults(slide_id, element_id);
                if copy.placeholder.take().is_some()
                    && let ElementKind::Text(text) = &mut copy.kind
                {
                    for p in &mut text.paragraphs {
                        for r in &mut p.runs {
                            if matches!(r.style.font_family, model::StyleValue::Inherit) {
                                r.style.font_family = defaults.font_family.clone();
                            }
                            if matches!(r.style.font_size_pt, model::StyleValue::Inherit) {
                                r.style.font_size_pt = defaults.font_size_pt.clone();
                            }
                            if matches!(r.style.bold, model::StyleValue::Inherit) {
                                r.style.bold = defaults.bold.clone();
                            }
                            if matches!(r.style.color, model::StyleValue::Inherit) {
                                r.style.color = defaults.color.clone();
                            }
                        }
                    }
                }
                copy.id = deck.alloc_element_id();
                copy.local_transform = copy.local_transform.translated_by(24.0, 24.0);
                let id = copy.id;
                deck.slide_mut(slide_id)
                    .ok_or(EngineError::SlideNotFound(slide_id))?
                    .elements
                    .push(copy);
                *active_slide = slide_id;
                *selection = Some(id);
                Ok(("DuplicateElement", CommandOutcome::ElementInserted(id)))
            }
            Command::DeleteSlides { slide_ids } => {
                let to_remove: HashSet<SlideId> = slide_ids.iter().copied().collect();
                let mut removed = Vec::new();
                deck.slides.retain(|s| {
                    if to_remove.contains(&s.id) {
                        removed.push(s.id);
                        false
                    } else {
                        true
                    }
                });
                if to_remove.contains(active_slide) {
                    *active_slide = deck.slides[0].id;
                    *selection = None;
                }
                Ok(("DeleteSlides", CommandOutcome::SlidesDeleted(removed)))
            }
            Command::InsertElement {
                slide_id,
                local_transform,
                width,
                height,
                kind,
            } => {
                let new_el_id = deck.alloc_element_id();
                let slide = deck
                    .slide_mut(slide_id)
                    .ok_or(EngineError::SlideNotFound(slide_id))?;
                slide.elements.push(Element {
                    placeholder: None,
                    id: new_el_id,
                    local_transform,
                    width,
                    height,
                    kind,
                });
                *active_slide = slide_id;
                *selection = Some(new_el_id);
                Ok(("InsertElement", CommandOutcome::ElementInserted(new_el_id)))
            }
            Command::UpdateElementGeometry {
                slide_id,
                element_id,
                local_transform,
                width,
                height,
            } => {
                let slide = deck
                    .slide_mut(slide_id)
                    .ok_or(EngineError::SlideNotFound(slide_id))?;
                let el = slide
                    .elements
                    .iter_mut()
                    .find(|e| e.id == element_id)
                    .ok_or(EngineError::ElementNotFound(element_id, slide_id))?;
                el.local_transform = local_transform;
                el.width = width;
                el.height = height;
                *active_slide = slide_id;
                *selection = Some(element_id);
                Ok((
                    "UpdateElementGeometry",
                    CommandOutcome::ElementUpdated(element_id),
                ))
            }
            Command::UpdateTextElement {
                slide_id,
                element_id,
                text,
            } => {
                let slide = deck
                    .slide_mut(slide_id)
                    .ok_or(EngineError::SlideNotFound(slide_id))?;
                let el = slide
                    .elements
                    .iter_mut()
                    .find(|e| e.id == element_id)
                    .ok_or(EngineError::ElementNotFound(element_id, slide_id))?;
                el.kind = ElementKind::Text(text);
                Ok((
                    "UpdateTextElement",
                    CommandOutcome::ElementUpdated(element_id),
                ))
            }
            Command::UpdateRectangleStyle {
                slide_id,
                element_id,
                fill,
                stroke,
            } => {
                let slide = deck
                    .slide_mut(slide_id)
                    .ok_or(EngineError::SlideNotFound(slide_id))?;
                let el = slide
                    .elements
                    .iter_mut()
                    .find(|e| e.id == element_id)
                    .ok_or(EngineError::ElementNotFound(element_id, slide_id))?;
                el.kind = ElementKind::Rectangle(model::RectangleElement { fill, stroke });
                Ok((
                    "UpdateRectangleStyle",
                    CommandOutcome::ElementUpdated(element_id),
                ))
            }
            Command::DeleteElement {
                slide_id,
                element_id,
            } => {
                let slide = deck
                    .slide_mut(slide_id)
                    .ok_or(EngineError::SlideNotFound(slide_id))?;
                let pos = slide
                    .elements
                    .iter()
                    .position(|e| e.id == element_id)
                    .ok_or(EngineError::ElementNotFound(element_id, slide_id))?;
                slide.elements.remove(pos);
                if *selection == Some(element_id) {
                    *selection = None;
                }
                Ok(("DeleteElement", CommandOutcome::ElementDeleted(element_id)))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use model::{
        ColorToken, ImageElement, ImageFormat, RectangleElement, TextElement, ThemeColorSlot,
    };

    #[test]
    fn add_duplicate_and_delete_slides_with_fresh_ids_and_shared_assets() {
        let mut session = EditorSession::new_blank();
        let slide1 = session.active_slide();

        let asset_id = session
            .deck_mut_assets()
            .insert_image(ImageFormat::Png, vec![1, 2, 3, 4]);

        let img_el = match session
            .execute(Command::InsertElement {
                slide_id: slide1,
                local_transform: AffineTransform::translate(50.0, 60.0),
                width: 300.0,
                height: 200.0,
                kind: ElementKind::Image(ImageElement { asset_id }),
            })
            .unwrap()
        {
            CommandOutcome::ElementInserted(id) => id,
            _ => unreachable!(),
        };

        let slide2 = match session
            .execute(Command::DuplicateSlide { slide_id: slide1 })
            .unwrap()
        {
            CommandOutcome::SlideDuplicated(id) => id,
            _ => unreachable!(),
        };

        assert_ne!(slide1, slide2);
        assert_eq!(session.deck().slides.len(), 2);

        let orig_el = &session.deck().slide(slide1).unwrap().elements[0];
        let dup_el = &session.deck().slide(slide2).unwrap().elements[0];
        assert_eq!(orig_el.id, img_el);
        assert_ne!(orig_el.id, dup_el.id);
        assert_eq!(orig_el.local_transform, dup_el.local_transform);
        assert_eq!(orig_el.width, dup_el.width);
        assert_eq!(orig_el.height, dup_el.height);
        assert_eq!(orig_el.kind, dup_el.kind); // Shared AssetId!
        assert_eq!(session.deck().assets.len(), 1);

        // Add third slide and delete second slide
        let slide3 = match session
            .execute(Command::AddSlide {
                layout_id: None,
                insert_at: None,
            })
            .unwrap()
        {
            CommandOutcome::SlideAdded(id) => id,
            _ => unreachable!(),
        };
        assert_eq!(session.deck().slides.len(), 3);

        session
            .execute(Command::DeleteSlide { slide_id: slide2 })
            .unwrap();
        assert_eq!(session.deck().slides.len(), 2);
        assert!(session.deck().slide(slide3).is_some());
    }

    #[test]
    fn deleting_last_or_all_slides_is_rejected_without_mutating_state() {
        let mut session = EditorSession::new_blank();
        let slide1 = session.active_slide();
        let rev_before = session.revision();
        let deck_before = session.deck().clone();

        let err = session
            .execute(Command::DeleteSlide { slide_id: slide1 })
            .unwrap_err();
        assert_eq!(err, EngineError::CannotDeleteLastSlide);
        assert_eq!(session.revision(), rev_before);
        assert_eq!(session.deck(), &deck_before);
        assert_eq!(session.undo_len(), 0);

        // Add a second slide, then try deleting ALL slides at once
        let slide2 = match session
            .execute(Command::AddSlide {
                layout_id: None,
                insert_at: None,
            })
            .unwrap()
        {
            CommandOutcome::SlideAdded(id) => id,
            _ => unreachable!(),
        };
        let rev_before_batch = session.revision();
        let deck_before_batch = session.deck().clone();
        let active_before_batch = session.active_slide();

        let err = session
            .execute(Command::DeleteSlides {
                slide_ids: vec![slide1, slide2],
            })
            .unwrap_err();
        assert_eq!(err, EngineError::CannotDeleteLastSlide);
        assert_eq!(session.revision(), rev_before_batch);
        assert_eq!(session.deck(), &deck_before_batch);
        assert_eq!(session.active_slide(), active_before_batch);
        assert_eq!(session.undo_len(), 1);
    }

    #[test]
    fn failed_command_leaves_model_revision_dirty_and_history_unchanged() {
        let mut session = EditorSession::new_blank();
        let slide1 = session.active_slide();
        let rect_id = match session
            .execute(Command::InsertElement {
                slide_id: slide1,
                local_transform: AffineTransform::translate(10.0, 20.0),
                width: 100.0,
                height: 50.0,
                kind: ElementKind::Rectangle(RectangleElement {
                    fill: Some(ColorToken::Theme(ThemeColorSlot::Accent1)),
                    stroke: None,
                }),
            })
            .unwrap()
        {
            CommandOutcome::ElementInserted(id) => id,
            _ => unreachable!(),
        };
        session.mark_saved(session.revision());
        assert!(!session.is_dirty());

        let rev_before = session.revision();
        let deck_before = session.deck().clone();
        let undo_before = session.undo_len();

        // Width == 0 must fail
        let err = session
            .execute(Command::UpdateElementGeometry {
                slide_id: slide1,
                element_id: rect_id,
                local_transform: AffineTransform::translate(30.0, 40.0),
                width: 0.0,
                height: 50.0,
            })
            .unwrap_err();
        assert!(matches!(
            err,
            EngineError::Model(ModelError::NonPositiveGeometry { .. })
        ));
        assert_eq!(session.revision(), rev_before);
        assert_eq!(session.deck(), &deck_before);
        assert_eq!(session.undo_len(), undo_before);
        assert!(!session.is_dirty());

        // Non-existent element ID must fail
        let err = session
            .execute(Command::UpdateElementGeometry {
                slide_id: slide1,
                element_id: ElementId(9999),
                local_transform: AffineTransform::identity(),
                width: 50.0,
                height: 50.0,
            })
            .unwrap_err();
        assert_eq!(err, EngineError::ElementNotFound(ElementId(9999), slide1));
        assert_eq!(session.revision(), rev_before);
        assert_eq!(session.deck(), &deck_before);
        assert!(!session.is_dirty());
    }

    #[test]
    fn saving_older_revision_does_not_clear_dirty_for_newer_revision() {
        let mut session = EditorSession::new_blank();
        let slide1 = session.active_slide();

        for i in 1..=5 {
            session
                .execute(Command::InsertElement {
                    slide_id: slide1,
                    local_transform: AffineTransform::translate(f64::from(i) * 10.0, 0.0),
                    width: 100.0,
                    height: 40.0,
                    kind: ElementKind::Text(TextElement::from_plain_text("Xin chào")),
                })
                .unwrap();
        }
        assert_eq!(session.revision(), 5);
        assert!(session.is_dirty());

        // Snapshot rev 5 starts saving; user creates rev 6 before save finishes.
        let in_flight_rev = session.revision();
        session
            .execute(Command::AddSlide {
                layout_id: None,
                insert_at: None,
            })
            .unwrap();
        assert_eq!(session.revision(), 6);

        // Save for rev 5 completes: dirty must remain true for rev 6!
        session.mark_saved(in_flight_rev);
        assert_eq!(session.saved_revision(), Some(5));
        assert!(session.is_dirty());

        // Save for rev 6 completes: dirty becomes false.
        session.mark_saved(6);
        assert_eq!(session.saved_revision(), Some(6));
        assert!(!session.is_dirty());
    }

    #[test]
    fn drag_preview_escape_cancels_and_commit_creates_one_undo_step() {
        let mut session = EditorSession::new_blank();
        let slide1 = session.active_slide();
        let el_id = match session
            .execute(Command::InsertElement {
                slide_id: slide1,
                local_transform: AffineTransform::translate(100.0, 100.0),
                width: 200.0,
                height: 150.0,
                kind: ElementKind::Rectangle(RectangleElement {
                    fill: None,
                    stroke: None,
                }),
            })
            .unwrap()
        {
            CommandOutcome::ElementInserted(id) => id,
            _ => unreachable!(),
        };

        let rev_after_insert = session.revision();
        let undo_after_insert = session.undo_len();

        // Drag preview + Escape (cancel) -> no revision increment, no undo step
        session.begin_geometry_edit(slide1, el_id).unwrap();
        session
            .update_geometry_preview(AffineTransform::translate(150.0, 180.0), 220.0, 160.0)
            .unwrap();
        assert!(session.cancel_geometry_edit());
        assert_eq!(session.revision(), rev_after_insert);
        assert_eq!(session.undo_len(), undo_after_insert);
        assert_eq!(
            session.deck().slide(slide1).unwrap().elements[0].local_transform,
            AffineTransform::translate(100.0, 100.0)
        );

        // Multi-frame drag + commit -> 1 undo step, 1 revision increment
        session.begin_geometry_edit(slide1, el_id).unwrap();
        for step in 1..=10 {
            let delta = f64::from(step) * 5.0;
            session
                .update_geometry_preview(
                    AffineTransform::translate(100.0 + delta, 100.0 + delta),
                    200.0,
                    150.0,
                )
                .unwrap();
        }
        assert!(session.commit_geometry_edit().unwrap());
        assert_eq!(session.revision(), rev_after_insert + 1);
        assert_eq!(session.undo_len(), undo_after_insert + 1);
        assert_eq!(
            session.deck().slide(slide1).unwrap().elements[0].local_transform,
            AffineTransform::translate(150.0, 150.0)
        );

        // Undo restores pre-drag geometry and increments revision monotonically
        let rev_before_undo = session.revision();
        assert!(session.undo());
        assert_eq!(session.revision(), rev_before_undo + 1);
        assert_eq!(
            session.deck().slide(slide1).unwrap().elements[0].local_transform,
            AffineTransform::translate(100.0, 100.0)
        );

        // Redo restores post-drag geometry and increments revision monotonically
        let rev_before_redo = session.revision();
        assert!(session.redo());
        assert_eq!(session.revision(), rev_before_redo + 1);
        assert_eq!(
            session.deck().slide(slide1).unwrap().elements[0].local_transform,
            AffineTransform::translate(150.0, 150.0)
        );
    }

    #[test]
    fn new_command_clears_redo_branch_and_gc_preserves_history_assets() {
        let mut session = EditorSession::new_blank();
        let slide1 = session.active_slide();
        let asset_id = session
            .deck_mut_assets()
            .insert_image(ImageFormat::Jpeg, vec![0xFF, 0xD8, 0xFF, 0xD9]);

        let img_id = match session
            .execute(Command::InsertElement {
                slide_id: slide1,
                local_transform: AffineTransform::translate(20.0, 20.0),
                width: 400.0,
                height: 300.0,
                kind: ElementKind::Image(ImageElement { asset_id }),
            })
            .unwrap()
        {
            CommandOutcome::ElementInserted(id) => id,
            _ => unreachable!(),
        };

        // Delete image from slide -> no longer in current deck, but still in Undo stack!
        session
            .execute(Command::DeleteElement {
                slide_id: slide1,
                element_id: img_id,
            })
            .unwrap();
        assert!(!session.deck().referenced_asset_ids().contains(&asset_id));

        // GC must preserve asset because Undo history references it.
        assert_eq!(session.collect_unused_assets(&[]), 0);
        assert!(session.deck().assets.contains(asset_id));

        // Undo restores image and validates cleanly.
        assert!(session.undo());
        assert!(session.deck().validate().is_ok());
        assert!(session.deck().referenced_asset_ids().contains(&asset_id));
        assert_eq!(session.redo_len(), 1);

        // New command clears redo branch.
        session
            .execute(Command::AddSlide {
                layout_id: None,
                insert_at: None,
            })
            .unwrap();
        assert_eq!(session.redo_len(), 0);
        assert!(!session.redo());

        // Insert a second unreferenced asset directly and confirm GC collects ONLY the unused one.
        let orphan_asset = session
            .deck_mut_assets()
            .insert_image(ImageFormat::Png, vec![9, 9, 9]);
        assert_eq!(session.collect_unused_assets(&[]), 1);
        assert!(!session.deck().assets.contains(orphan_asset));
        assert!(session.deck().assets.contains(asset_id));
    }
}
