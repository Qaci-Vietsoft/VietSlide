use crate::{EditorSession, EngineError};
use model::{ElementId, ElementKind, SlideId, TextElement, TextParagraph, TextRun, TextStyle};

/// Reason for a text commit, determining Undo coalescing boundaries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextCommitKind {
    /// Direct typing (`Event::Text` or key input). Coalesces within 500ms.
    Typing,
    /// Atomic IME commit (`Event::Ime(Commit)`). Never split per character; coalesces within 500ms.
    ImeCommit,
    /// Grapheme-aware Backspace/Delete. Coalesces within 500ms.
    Backspace,
    /// Clipboard paste. Always breaks any prior coalesce group and forms its own Undo step.
    Paste,
    /// Style or formatting change. Always breaks coalesce group.
    FormatChange,
}

impl TextCommitKind {
    pub fn is_coalescable(self) -> bool {
        matches!(self, Self::Typing | Self::ImeCommit | Self::Backspace)
    }
}

/// Byte-offset selection inside a UTF-8 string, always aligned to grapheme boundaries.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TextSelection {
    pub anchor: usize,
    pub cursor: usize,
}

impl TextSelection {
    pub fn collapsed(pos: usize) -> Self {
        Self {
            anchor: pos,
            cursor: pos,
        }
    }

    pub fn range(&self) -> (usize, usize) {
        if self.anchor <= self.cursor {
            (self.anchor, self.cursor)
        } else {
            (self.cursor, self.anchor)
        }
    }

    pub fn is_collapsed(&self) -> bool {
        self.anchor == self.cursor
    }
}

/// Returns true if `ch` is a Unicode combining mark / grapheme extender relevant
/// to Vietnamese NFD text and general Latin/combining sequences.
fn is_grapheme_extender(ch: char) -> bool {
    let cp = ch as u32;
    matches!(
        cp,
        0x0300..=0x036F // Combining Diacritical Marks (Vietnamese NFD tone/vowel marks)
        | 0x1AB0..=0x1AFF // Combining Diacritical Marks Extended
        | 0x1DC0..=0x1DFF // Combining Diacritical Marks Supplement
        | 0x20D0..=0x20FF // Combining Diacritical Marks for Symbols
        | 0xFE20..=0xFE2F // Combining Half Marks
        | 0xFE00..=0xFE0F // Variation Selectors
        | 0x200D // Zero Width Joiner
    )
}

/// Returns the byte index of the previous grapheme cluster boundary before `byte_pos`.
pub fn prev_grapheme_boundary(s: &str, byte_pos: usize) -> usize {
    let clamped = byte_pos.min(s.len());
    if clamped == 0 {
        return 0;
    }
    let prefix = &s[..clamped];
    for (idx, ch) in prefix.char_indices().rev() {
        if !is_grapheme_extender(ch) {
            return idx;
        }
    }
    0
}

/// Returns the byte index of the next grapheme cluster boundary after `byte_pos`.
pub fn next_grapheme_boundary(s: &str, byte_pos: usize) -> usize {
    let clamped = byte_pos.min(s.len());
    if clamped >= s.len() {
        return s.len();
    }
    let suffix = &s[clamped..];
    let mut chars = suffix.char_indices();
    let Some((_, first)) = chars.next() else {
        return s.len();
    };
    let mut end = clamped + first.len_utf8();
    for (rel_idx, ch) in chars {
        if is_grapheme_extender(ch) {
            end = clamped + rel_idx + ch.len_utf8();
        } else {
            break;
        }
    }
    end
}

/// Snaps an arbitrary byte offset to a valid UTF-8 and grapheme cluster boundary.
pub fn snap_to_grapheme_boundary(s: &str, byte_pos: usize) -> usize {
    let mut pos = byte_pos.min(s.len());
    while pos > 0 && !s.is_char_boundary(pos) {
        pos -= 1;
    }
    while pos > 0 {
        let Some(ch) = s[pos..].chars().next() else {
            break;
        };
        if is_grapheme_extender(ch) {
            pos = prev_grapheme_boundary(s, pos);
        } else {
            break;
        }
    }
    pos
}

/// Flattens a [`TextElement`] into plain text (paragraphs joined by `\n`).
pub fn flatten_text_element(el: &TextElement) -> String {
    let mut out = String::new();
    for (p_idx, para) in el.paragraphs.iter().enumerate() {
        if p_idx > 0 {
            out.push('\n');
        }
        for run in &para.runs {
            out.push_str(&run.text);
        }
    }
    out
}

/// Builds a [`TextElement`] from plain text while preserving a base [`TextStyle`].
pub fn build_text_element(text: &str, base_style: TextStyle) -> TextElement {
    let paragraphs = if text.is_empty() {
        vec![TextParagraph {
            alignment: Default::default(),
            runs: vec![TextRun {
                text: String::new(),
                style: base_style,
            }],
        }]
    } else {
        text.split('\n')
            .map(|line| TextParagraph {
                alignment: Default::default(),
                runs: vec![TextRun {
                    text: line.to_string(),
                    style: base_style.clone(),
                }],
            })
            .collect()
    };
    TextElement { paragraphs }
}

/// Bridge between platform/UI text & IME events and [`EditorSession`].
///
/// Guarantees:
/// - `preedit` stays strictly inside the bridge and is NEVER written to the model or recovery snapshots.
/// - Committed text is written to [`EditorSession`] immediately on commit (independent of Undo coalescing).
/// - Grapheme-aware Backspace/cursor movement never splits Vietnamese NFD combining marks.
#[derive(Debug, Clone)]
pub struct TextEditBridge {
    slide_id: SlideId,
    element_id: ElementId,
    committed_text: String,
    preedit: Option<String>,
    selection: TextSelection,
    focused: bool,
}

impl TextEditBridge {
    /// Opens an editing bridge for an existing text element in `session`.
    pub fn open(
        session: &EditorSession,
        slide_id: SlideId,
        element_id: ElementId,
    ) -> Result<Self, EngineError> {
        let slide = session
            .deck()
            .slide(slide_id)
            .ok_or(EngineError::SlideNotFound(slide_id))?;
        let element = slide
            .elements
            .iter()
            .find(|e| e.id == element_id)
            .ok_or(EngineError::ElementNotFound(element_id, slide_id))?;

        let ElementKind::Text(text_el) = &element.kind else {
            return Err(EngineError::ElementKindMismatch(element_id, "Text"));
        };

        let committed_text = flatten_text_element(text_el);
        let len = committed_text.len();

        Ok(Self {
            slide_id,
            element_id,
            committed_text,
            preedit: None,
            selection: TextSelection::collapsed(len),
            focused: true,
        })
    }

    pub fn slide_id(&self) -> SlideId {
        self.slide_id
    }

    pub fn element_id(&self) -> ElementId {
        self.element_id
    }

    pub fn is_focused(&self) -> bool {
        self.focused
    }

    pub fn committed_text(&self) -> &str {
        &self.committed_text
    }

    pub fn preedit(&self) -> Option<&str> {
        self.preedit.as_deref()
    }

    pub fn selection(&self) -> TextSelection {
        self.selection
    }

    /// Returns the combined text shown on screen (committed + transient preedit at cursor).
    pub fn display_text(&self) -> String {
        let Some(pre) = &self.preedit else {
            return self.committed_text.clone();
        };
        let (start, end) = self.selection.range();
        let mut out = String::with_capacity(self.committed_text.len() + pre.len());
        out.push_str(&self.committed_text[..start]);
        out.push_str(pre);
        out.push_str(&self.committed_text[end..]);
        out
    }

    /// Updates transient IME preedit without touching the committed model or revision.
    pub fn set_preedit(&mut self, preedit: impl Into<String>) {
        let text = preedit.into();
        if text.is_empty() {
            self.preedit = None;
        } else {
            self.preedit = Some(text);
        }
    }

    /// Cancels IME composition, discarding `preedit` without modifying committed text or history.
    pub fn cancel_preedit(&mut self) {
        self.preedit = None;
    }

    /// Commits an IME string atomically as a single transaction (never split per character).
    pub fn commit_ime(
        &mut self,
        session: &mut EditorSession,
        committed: &str,
        timestamp_ms: u64,
    ) -> Result<(), EngineError> {
        self.preedit = None;
        if committed.is_empty() {
            return Ok(());
        }
        self.replace_selection_and_commit(
            session,
            committed,
            TextCommitKind::ImeCommit,
            timestamp_ms,
        )
    }

    /// Inserts direct text input (`Event::Text`).
    pub fn insert_text(
        &mut self,
        session: &mut EditorSession,
        text: &str,
        timestamp_ms: u64,
    ) -> Result<(), EngineError> {
        self.preedit = None;
        if text.is_empty() {
            return Ok(());
        }
        self.replace_selection_and_commit(session, text, TextCommitKind::Typing, timestamp_ms)
    }

    /// Pastes clipboard text as an independent Undo step (closes any prior coalesce group).
    pub fn paste(
        &mut self,
        session: &mut EditorSession,
        clipboard_text: &str,
        timestamp_ms: u64,
    ) -> Result<(), EngineError> {
        self.preedit = None;
        if clipboard_text.is_empty() {
            return Ok(());
        }
        self.replace_selection_and_commit(
            session,
            clipboard_text,
            TextCommitKind::Paste,
            timestamp_ms,
        )
    }

    /// Returns currently selected committed text for clipboard copy.
    pub fn copy_selected(&self) -> Option<String> {
        let (start, end) = self.selection.range();
        if start == end {
            None
        } else {
            Some(self.committed_text[start..end].to_string())
        }
    }

    /// Cuts currently selected text (returns cut string and commits removal as a standalone Undo step).
    pub fn cut_selected(
        &mut self,
        session: &mut EditorSession,
        timestamp_ms: u64,
    ) -> Result<Option<String>, EngineError> {
        self.preedit = None;
        let Some(copied) = self.copy_selected() else {
            return Ok(None);
        };
        self.replace_selection_and_commit(session, "", TextCommitKind::Paste, timestamp_ms)?;
        Ok(Some(copied))
    }

    /// Deletes the active selection or one complete grapheme cluster before the cursor.
    pub fn backspace(
        &mut self,
        session: &mut EditorSession,
        timestamp_ms: u64,
    ) -> Result<bool, EngineError> {
        self.preedit = None;
        let (start, end) = self.selection.range();
        let (del_start, del_end) = if start != end {
            (start, end)
        } else {
            if start == 0 {
                return Ok(false);
            }
            (prev_grapheme_boundary(&self.committed_text, start), start)
        };

        self.committed_text.replace_range(del_start..del_end, "");
        self.selection = TextSelection::collapsed(del_start);
        self.push_to_session(session, TextCommitKind::Backspace, timestamp_ms)?;
        Ok(true)
    }

    /// Sets selection and breaks Undo coalescing.
    pub fn set_selection(&mut self, session: &mut EditorSession, anchor: usize, cursor: usize) {
        self.preedit = None;
        self.selection = TextSelection {
            anchor: snap_to_grapheme_boundary(&self.committed_text, anchor),
            cursor: snap_to_grapheme_boundary(&self.committed_text, cursor),
        };
        session.break_text_coalesce();
    }

    pub fn move_left(&mut self, session: &mut EditorSession, extend: bool) {
        self.preedit = None;
        let next_cursor = prev_grapheme_boundary(&self.committed_text, self.selection.cursor);
        self.selection = if extend {
            TextSelection {
                anchor: self.selection.anchor,
                cursor: next_cursor,
            }
        } else {
            TextSelection::collapsed(next_cursor)
        };
        session.break_text_coalesce();
    }

    pub fn move_right(&mut self, session: &mut EditorSession, extend: bool) {
        self.preedit = None;
        let next_cursor = next_grapheme_boundary(&self.committed_text, self.selection.cursor);
        self.selection = if extend {
            TextSelection {
                anchor: self.selection.anchor,
                cursor: next_cursor,
            }
        } else {
            TextSelection::collapsed(next_cursor)
        };
        session.break_text_coalesce();
    }

    pub fn move_home(&mut self, session: &mut EditorSession, extend: bool) {
        self.preedit = None;
        self.selection = if extend {
            TextSelection {
                anchor: self.selection.anchor,
                cursor: 0,
            }
        } else {
            TextSelection::collapsed(0)
        };
        session.break_text_coalesce();
    }

    pub fn move_end(&mut self, session: &mut EditorSession, extend: bool) {
        self.preedit = None;
        let end = self.committed_text.len();
        self.selection = if extend {
            TextSelection {
                anchor: self.selection.anchor,
                cursor: end,
            }
        } else {
            TextSelection::collapsed(end)
        };
        session.break_text_coalesce();
    }

    /// Leaves focus, discards transient preedit, and breaks Undo coalescing.
    pub fn blur(&mut self, session: &mut EditorSession) {
        self.preedit = None;
        self.focused = false;
        session.break_text_coalesce();
    }

    /// Refreshes bridge text from `session` (e.g. after Undo/Redo).
    pub fn sync_from_session(&mut self, session: &EditorSession) -> Result<(), EngineError> {
        let slide = session
            .deck()
            .slide(self.slide_id)
            .ok_or(EngineError::SlideNotFound(self.slide_id))?;
        let element = slide
            .elements
            .iter()
            .find(|e| e.id == self.element_id)
            .ok_or(EngineError::ElementNotFound(self.element_id, self.slide_id))?;
        let ElementKind::Text(text_el) = &element.kind else {
            return Err(EngineError::ElementKindMismatch(self.element_id, "Text"));
        };
        self.committed_text = flatten_text_element(text_el);
        self.preedit = None;
        let clamped = snap_to_grapheme_boundary(&self.committed_text, self.selection.cursor);
        self.selection = TextSelection::collapsed(clamped);
        Ok(())
    }

    fn replace_selection_and_commit(
        &mut self,
        session: &mut EditorSession,
        replacement: &str,
        kind: TextCommitKind,
        timestamp_ms: u64,
    ) -> Result<(), EngineError> {
        let (start, end) = self.selection.range();
        self.committed_text.replace_range(start..end, replacement);
        let new_cursor = start + replacement.len();
        self.selection = TextSelection::collapsed(new_cursor);
        self.push_to_session(session, kind, timestamp_ms)
    }

    fn push_to_session(
        &self,
        session: &mut EditorSession,
        kind: TextCommitKind,
        timestamp_ms: u64,
    ) -> Result<(), EngineError> {
        let original = session
            .deck()
            .slide(self.slide_id)
            .and_then(|s| s.elements.iter().find(|e| e.id == self.element_id))
            .ok_or(EngineError::ElementNotFound(self.element_id, self.slide_id))?;
        let ElementKind::Text(original) = &original.kind else {
            return Err(EngineError::ElementKindMismatch(self.element_id, "Text"));
        };
        let text_el = reconcile_plain_text(original, &self.committed_text);
        session.commit_text_edit(self.slide_id, self.element_id, text_el, kind, timestamp_ms)
    }
}

/// Applies a plain-text widget edit while retaining styles outside its changed range.
/// Prefix/suffix comparisons use Unicode scalars, never UTF-8 byte slicing.
pub fn reconcile_plain_text(original: &TextElement, value: &str) -> TextElement {
    if flatten_text_element(original) == value {
        return original.clone();
    }
    let mut old: Vec<(char, TextStyle)> = Vec::new();
    let mut fallback = TextStyle::default();
    for (index, paragraph) in original.paragraphs.iter().enumerate() {
        if index > 0 {
            old.push(('\n', fallback.clone()));
        }
        for run in &paragraph.runs {
            fallback = run.style.clone();
            old.extend(run.text.chars().map(|ch| (ch, run.style.clone())));
        }
    }
    let new: Vec<char> = value.chars().collect();
    let prefix = old
        .iter()
        .map(|x| x.0)
        .zip(new.iter().copied())
        .take_while(|(a, b)| a == b)
        .count();
    let suffix = old[prefix..]
        .iter()
        .rev()
        .map(|x| x.0)
        .zip(new[prefix..].iter().rev().copied())
        .take_while(|(a, b)| a == b)
        .count();
    let style = old
        .get(prefix)
        .or_else(|| prefix.checked_sub(1).and_then(|i| old.get(i)))
        .map(|x| x.1.clone())
        .unwrap_or_else(|| {
            original
                .paragraphs
                .first()
                .and_then(|p| p.runs.first())
                .map(|r| r.style.clone())
                .unwrap_or_default()
        });
    let mut chars = old[..prefix].to_vec();
    chars.extend(
        new[prefix..new.len() - suffix]
            .iter()
            .map(|ch| (*ch, style.clone())),
    );
    chars.extend_from_slice(&old[old.len() - suffix..]);
    let mut paragraphs = Vec::new();
    let mut runs: Vec<TextRun> = Vec::new();
    for (ch, style) in chars {
        if ch == '\n' {
            if runs.is_empty() {
                runs.push(TextRun {
                    text: String::new(),
                    style: style.clone(),
                });
            }
            paragraphs.push(TextParagraph {
                alignment: Default::default(),
                runs: std::mem::take(&mut runs),
            });
        } else if let Some(last) = runs.last_mut().filter(|r| r.style == style) {
            last.text.push(ch);
        } else {
            runs.push(TextRun {
                text: ch.to_string(),
                style,
            });
        }
    }
    if runs.is_empty() {
        runs.push(TextRun {
            text: String::new(),
            style,
        });
    }
    paragraphs.push(TextParagraph {
        alignment: Default::default(),
        runs,
    });
    for (index, paragraph) in paragraphs.iter_mut().enumerate() {
        paragraph.alignment = original
            .paragraphs
            .get(index)
            .or_else(|| original.paragraphs.last())
            .map(|p| p.alignment)
            .unwrap_or_default();
    }
    TextElement { paragraphs }
}
