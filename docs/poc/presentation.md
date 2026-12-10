# PoC Evidence — Dual-Window Presentation Gate (Tasks 6.1 & 6.2)

## Implementation
- Shared state machine: `crates/engine/src/presentation.rs` (`PresentationSession`, `PresentationSyncMessage`, `PresenterWindowMode`).
- **Native two-viewport harness (Task 6.1):** `apps/vietslide-desktop/src/app.rs` opens a secondary Audience OS window via `egui::Context::show_viewport_immediate("vietslide_audience_viewport", ...)` sharing the exact same `EditorSession` and `PresentationSession`, with `Prev`/`Next` controls and clean close detection (`viewport().close_requested()`).
- **WASM dual-window harness (Task 6.2):** `apps/vietslide-desktop/examples/wasm_poc.rs` exercises shared `EditorSession`, `CanvasController`, JSON-serialized `PresentationSyncMessage` (monotonic `sequence` + `deck_revision` for `BroadcastChannel`/`postMessage`), stale-message rejection, and explicit `PresenterWindowMode::FallbackOverlay` when a browser blocks secondary window popups.

## Verification Matrix

| Check | Target | Status | Details |
| --- | --- | --- | --- |
| Automated sync & fallback unit test (`task_6_1_and_6_2_presentation_sync_and_fallback_overlay`) | Sequence-ordered sync, stale rejection, blocked-popup fallback | **PASS** | `cargo test -p engine --locked` |
| WASM harness compile (`wasm_poc`) | `wasm32-unknown-unknown --locked` | **PASS** | `cargo check -p vietslide-desktop --example wasm_poc --target wasm32-unknown-unknown --locked` |
| Native live two-viewport latency measurement (Task 6.1) | `p95 sync <= 33ms` on active windows | **UNVERIFIED** | Requires interactive desktop session to measure real frame-to-frame sync latency across two OS windows. |
| WASM live browser dual-window & background-tab test (Task 6.2) | `p95 active-window sync <= 100ms`, popup-block overlay UX | **UNVERIFIED** | Requires live browser run (Chrome/Edge/Firefox) with `trunk serve` and background-tab throttling audit. |
