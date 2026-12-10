# PoC Evidence — Vietnamese Text & IME Gate (Tasks 3.1, 3.2, 3.4, 3.5)

## Automated Bridge & Engine Tests (Tasks 3.1 & 3.2)
- Implementation: `crates/engine/src/text_bridge.rs` (`TextEditBridge`, `TextCommitKind`, grapheme-cluster helpers) and `crates/engine/src/lib.rs` (`EditorSession::commit_text_edit`, 500ms Undo coalescing).
- Command: `cargo test -p engine --locked`
- Verified automated tests:
  - `task_3_1_nfc_nfd_grapheme_backspace_and_ime_cancel`:
    - IME `preedit` stays strictly in `TextEditBridge`; `cancel_preedit` leaves committed text, `revision`, and history untouched.
    - NFD Vietnamese `"Tie\u{0302}\u{0301}ng"` single Backspace deletes the complete grapheme cluster (`"e\u{0302}\u{0301}"`) with zero orphaned combining marks or invalid UTF-8.
    - NFC fixture (`"Tiếng Việt: ă â đ ê ô ơ ư — à á ả ã ạ"`) copy/paste and Home/End selection verified.
  - `task_3_2_immediate_commit_500ms_coalesce_and_boundaries`:
    - Typing commits immediately to model (incrementing `revision`), coalesces within `500ms` into 1 Undo step.
    - `Paste` breaks the coalesce group and forms a standalone Undo step (1 Undo removes pasted phrase, keeps typed words).
    - `ImeCommit` is applied atomically (never split per character).
    - Selection change and focus loss (`blur`) break coalescing even within `500ms`.
- Status for Tasks 3.1 & 3.2: **PASS** (automated).

## Manual Platform IME Gate Matrix (Tasks 3.4 & 3.5)
Per `specs/vietnamese-text-editing/spec.md`, synthetic bridge tests MUST NOT be counted as passing manual OS IME verification.

| Platform / IME | Input Methods | Target | Status | Notes |
| --- | --- | --- | --- | --- |
| Windows + UniKey | Telex, VNI | Fixture match, caret/clipboard, `p95 <= 25ms` | **UNVERIFIED** | Requires live interactive Windows GUI session with UniKey active (Task 3.4 remains open). |
| Windows + EVKey | Telex, VNI | Fixture match, caret/clipboard, `p95 <= 25ms` | **UNVERIFIED** | Requires live interactive Windows GUI session with EVKey active (Task 3.4 remains open). |
| macOS Native IME | Telex, VNI | Fixture match, caret/clipboard | **UNVERIFIED** | No macOS host available in this environment (Task 3.5 remains open). |
| WASM Browser Smoke | Browser IME / Text | Caret, composition, commit | **UNVERIFIED** | `wasm_poc` compiles cleanly for `wasm32-unknown-unknown`; live browser execution not yet measured (Task 3.5 remains open). |
