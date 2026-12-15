# Existing VietSlide engine contract

Paths are relative to the project root. Recheck source when extending capabilities.

## In-app Agent

Source: `deckcraft-base/crates/engine/src/cmd/ai_chat.rs` and `ai_chat/transport.rs`.

| Command | Input / behavior |
|---|---|
| `ai.chatContext` | `{scope: "selection" | "slide" | "deck", notes: bool}`; bounded snapshot with UID/revision, slide/object IDs, text, lock state and numeric layout IDs/names |
| `ai.chatPreview` | `{snapshot, plan}`; validates and returns before/after data without changing the document |
| `ai.chatApply` | `{snapshot, plan}`; checks document/revision and applies an atomic undoable edit |
| `edit.undo` | Existing undo command |

Reply envelopes: `final` with `text`, `read` with `slideIds`, or `propose` with `text` and `plan`. A plan has `version: 1`, `summary`, and 1–50 operations:

| Operation kind | Fields |
|---|---|
| `set_text` | `slideId`, `shapeId`, `text` |
| `set_notes` | `slideId`, `text` |
| `set_layout` | `slideId`, `layout` |
| `add_slide` | `title`, `body`, `notes`, `layout` |

IDs/layouts come from the approved snapshot. Notes must be included to edit them. Selection scope cannot add slides or change layouts/notes. Locks and revision checks remain enforced. Text replacement may simplify mixed formatting; preserve that preview warning.

The chat snapshot contains no images, geometry, theme/font settings or chart data. It cannot assess placement, change colors/fonts/coordinates, insert images/charts or invoke rendering through the current reply schema. Do not infer unseen geometry from layout names. Explain limitations when they affect the request.

## Coding agents with broader engine access

`file.render` is an existing engine query (`cmd/file.rs`): `{slide?: index, scale?, edit?, transparentBackground?}` → base64 PNG plus dimensions. `file.export` exports supported formats to an output path. These commands are **not** exposed as in-app chat operations. Use them only through an available authenticated control/MCP/headless interface and its permitted paths. Do not dispatch shell commands from model output.

The runtime policy is `deckcraft-base/crates/engine/src/cmd/ai_chat/slide_design.md`, included in the system prompt. Third-party skills are for host agents and are not automatically injected into Gemini/Ollama/OpenAI requests.
