# PoC Evidence — Revisioned Recovery Snapshot (Task 3.3)

## Scope
- Implementation: `crates/engine/src/recovery.rs` (`RecoverySnapshot`, `write_recovery_snapshot_atomic`, `read_recovery_snapshot`).
- Format: JSON envelope with `schema_version = 1`, `revision`, `saved_revision`, `active_slide`, `selection`, `deck`, and `passthrough_parts`.
- Write protocol: rejects overwriting any existing file whose `schema_version > 1`; writes to a unique temp file in the target directory, calls `flush()` + `sync_all()`, and atomically replaces the destination.

## Automated Verification
- Command: `cargo test -p engine --locked`
- Test: `task_3_3_recovery_snapshot_while_focused_excludes_preedit_and_protects_future_schema`
  - Commits `"Báo cáo quý 4"` into `EditorSession` while `TextEditBridge` remains focused and holds an uncommitted `preedit` (`" dang go"`).
  - Captures `RecoverySnapshot` while focused and verifies the active 500ms Undo coalescing group is NOT closed by snapshotting.
  - Writes atomically to disk and reloads (`restore_session()`): confirms `"Báo cáo quý 4"` is preserved and `" dang go"` (`preedit`) is absent.
  - Writes a future-version file (`schema_version = 99`) and verifies both `read_recovery_snapshot` and `write_recovery_snapshot_atomic` return `RecoveryError::UnsupportedFutureSchema { found: 99, supported: 1 }` without overwriting the file.
- Status: **PASS** (automated verification on Windows host).
