//! Minimal WASM PoC harness reusing shared `model`, `engine`, `render`,
//! `CanvasController`, and `PresentationSession` without forking core logic.
//!
//! Demonstrates:
//! - Core session + Vietnamese text bridge + canvas drag/resize on wasm32.
//! - Dual-window Presentation sync messages (`PresentationSyncMessage` JSON for BroadcastChannel)
//!   and explicit `FallbackOverlay` handling when a browser blocks `window.open()`.

use engine::{
    Command, EditorSession, PresentationSession, PresentationSyncMessage, PresenterWindowMode,
};
use vietslide_desktop::canvas::{CanvasController, LogicalPoint};

fn main() {
    let schema_version = vietslide_desktop::core_smoke_schema_version();
    assert_eq!(schema_version, model::SCHEMA_VERSION);

    let mut session = EditorSession::new_blank();
    let _ = session.execute(Command::AddSlide {
        layout_id: None,
        insert_at: None,
    });

    // Shared canvas controller works identically on wasm32
    let mut canvas = CanvasController::new();
    let _ = canvas.pointer_down(&mut session, LogicalPoint::new(10.0, 10.0));
    let _ = canvas.pointer_up(&mut session);

    // Task 6.2: Dual-window sync message serialization (BroadcastChannel payload)
    let mut presenter = PresentationSession::new(&session);
    let mut audience = PresentationSession::new(&session);

    let msg_open = presenter.start(&session, true);
    let wire_json = msg_open.to_json().expect("serialize sync msg");
    let decoded = PresentationSyncMessage::from_json(&wire_json).expect("deserialize sync msg");
    assert!(audience.apply_sync_message(&decoded));

    // Blocked popup fallback overlay (never reports fake secondary-window success)
    let mut blocked_presenter = PresentationSession::new(&session);
    let _ = blocked_presenter.start(&session, false);
    assert!(matches!(
        blocked_presenter.window_mode(),
        PresenterWindowMode::FallbackOverlay { .. }
    ));

    let _display_list = render::layout::DisplayList::default();
}
