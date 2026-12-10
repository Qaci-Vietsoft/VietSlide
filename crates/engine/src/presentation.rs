use crate::EditorSession;
use model::SlideId;
use serde::{Deserialize, Serialize};

/// Mode of the secondary presenter view on Native or WASM.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum PresenterWindowMode {
    SecondaryWindow,
    FallbackOverlay { reason: String },
}

/// Wire message used to synchronize Audience and Presenter windows
/// (in-process on Native, BroadcastChannel / postMessage on WASM).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PresentationSyncMessage {
    pub sequence: u64,
    pub deck_revision: u64,
    pub slide_index: usize,
    pub slide_id: SlideId,
    pub active: bool,
}

impl PresentationSyncMessage {
    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string(self)
    }

    pub fn from_json(json: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(json)
    }
}

/// Shared presentation state machine for Native multi-viewport and WASM dual-window harnesses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PresentationSession {
    active: bool,
    sync_sequence: u64,
    deck_revision: u64,
    slide_index: usize,
    slide_id: SlideId,
    window_mode: PresenterWindowMode,
}

impl PresentationSession {
    pub fn new(session: &EditorSession) -> Self {
        let slide_id = session.active_slide();
        let slide_index = session.deck().slide_index(slide_id).unwrap_or(0);
        Self {
            active: false,
            sync_sequence: 0,
            deck_revision: session.revision(),
            slide_index,
            slide_id,
            window_mode: PresenterWindowMode::SecondaryWindow,
        }
    }

    pub fn is_active(&self) -> bool {
        self.active
    }

    pub fn sync_sequence(&self) -> u64 {
        self.sync_sequence
    }

    pub fn slide_index(&self) -> usize {
        self.slide_index
    }

    pub fn slide_id(&self) -> SlideId {
        self.slide_id
    }

    pub fn window_mode(&self) -> &PresenterWindowMode {
        &self.window_mode
    }

    pub fn start(
        &mut self,
        session: &EditorSession,
        secondary_window_opened: bool,
    ) -> PresentationSyncMessage {
        self.active = true;
        self.deck_revision = session.revision();
        self.slide_id = session.active_slide();
        self.slide_index = session.deck().slide_index(self.slide_id).unwrap_or(0);
        self.window_mode = if secondary_window_opened {
            PresenterWindowMode::SecondaryWindow
        } else {
            PresenterWindowMode::FallbackOverlay {
                reason: "Browser blocked secondary Presenter window; using in-window overlay."
                    .to_string(),
            }
        };
        self.bump_and_snapshot()
    }

    pub fn stop(&mut self) -> PresentationSyncMessage {
        self.active = false;
        self.bump_and_snapshot()
    }

    pub fn next_slide(&mut self, session: &EditorSession) -> PresentationSyncMessage {
        let next_idx = session
            .deck()
            .slides
            .iter()
            .enumerate()
            .skip(self.slide_index + 1)
            .find(|(_, s)| !s.hidden)
            .map(|(i, _)| i)
            .unwrap_or(self.slide_index);
        self.goto_slide(session, next_idx)
    }

    pub fn prev_slide(&mut self, session: &EditorSession) -> PresentationSyncMessage {
        let prev_idx = session
            .deck()
            .slides
            .iter()
            .enumerate()
            .take(self.slide_index)
            .rev()
            .find(|(_, s)| !s.hidden)
            .map(|(i, _)| i)
            .unwrap_or(self.slide_index);
        self.goto_slide(session, prev_idx)
    }

    pub fn goto_slide(&mut self, session: &EditorSession, index: usize) -> PresentationSyncMessage {
        let slides = &session.deck().slides;
        let clamped = index.min(slides.len().saturating_sub(1));
        self.slide_index = clamped;
        self.slide_id = slides[clamped].id;
        self.deck_revision = session.revision();
        self.bump_and_snapshot()
    }

    /// Applies an incoming sync message, rejecting out-of-order/stale sequences.
    pub fn apply_sync_message(&mut self, msg: &PresentationSyncMessage) -> bool {
        if msg.sequence <= self.sync_sequence {
            return false;
        }
        self.sync_sequence = msg.sequence;
        self.deck_revision = msg.deck_revision;
        self.slide_index = msg.slide_index;
        self.slide_id = msg.slide_id;
        self.active = msg.active;
        true
    }

    fn bump_and_snapshot(&mut self) -> PresentationSyncMessage {
        self.sync_sequence += 1;
        PresentationSyncMessage {
            sequence: self.sync_sequence,
            deck_revision: self.deck_revision,
            slide_index: self.slide_index,
            slide_id: self.slide_id,
            active: self.active,
        }
    }
}
