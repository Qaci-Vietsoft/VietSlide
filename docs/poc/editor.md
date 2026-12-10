# PoC Evidence — Interactive Editor Canvas (Task 2.4)

## Scope
- Phase 0 interactive canvas (`apps/vietslide-desktop/src/canvas.rs` + `apps/vietslide-desktop/src/app.rs`) supporting selection, drag, and bottom-right resize of `Text`, `Image` (PNG/JPEG), and `Rectangle` elements on a 16:9 (`1920x1080`) logical slide.
- Commit semantics: transient drag/resize updates preview state only; `PointerUp` commits 1 atomic `UpdateElementGeometry` command (1 Undo step, monotonic `revision += 1`); `Escape` cancels pending drag with zero revision or history mutation.

## Automated Verification
- Command: `cargo test -p vietslide-desktop --locked`
- Test: `tests::task_2_4_canvas_select_drag_resize_commit_and_escape_cancel`
  - Inserts Text, PNG Image, and Rectangle.
  - Verifies Rectangle drag + `Escape` reverts transform with unchanged `revision` and `undo_len`.
  - Verifies Image drag + `PointerUp` commits exactly 1 Undo step and increments `revision` by 1.
  - Verifies bottom-right handle resize clamps minimum size (`>= 16.0`) and commits cleanly.
  - Verifies Text selection and cancel behavior.
- Status: **PASS** (automated state-machine & UI compile verification).

## Performance & Live GUI Evidence
- Target per `specs/editor-session/spec.md`: `p95 frame time <= 16.7ms/frame` on release build with fixed fixture (`>= 200` drag/resize frames).
- Status: **UNVERIFIED** (release-mode live GUI drag/resize frame-time telemetry has not yet been captured on a display session).
