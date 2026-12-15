# Editable slide design (implementation in progress)

The current offline foundation exposes eight original Rust recipes, three token themes and a
local text/geometry evidence collector. This is not yet the complete Agent design workflow.
The full implementation and acceptance scope remains in
`../../openspec/changes/vietslide-agent-slide-design/tasks.md`.

## Offline command contract

`design.catalog {}` returns versioned recipe IDs, required/optional slots, theme tokens,
the supported aspect ratio and the source manifest. IDs are separate from existing
PowerPoint master/layout IDs; choosing a recipe never renames those imported layouts.

`design.previewRecipe` accepts the same input as `design.applyRecipe` and computes native
objects on a document clone. It returns object/background data, without changing live
document identity, dirty state, revision, selection or history.

```json
{
  "recipeId": "vs.compare",
  "recipeVersion": 1,
  "themeId": "vs.clean",
  "slotValues": {
    "title": "Hai cách tổ chức",
    "leftTitle": "Hiện tại",
    "left": "Ghi phiếu thủ công\nTra cứu nhiều sổ",
    "rightTitle": "Đề xuất",
    "right": "Gom lượt mượn\nTìm sách theo từ khóa"
  },
  "append": true
}
```

`design.applyRecipe` commits one undoable edit. `append` adds a blank slide using an existing
blank master layout; otherwise `slideId` targets an existing page (default current).
Unknown recipes/versions/themes/slots and missing required text are errors. An image slot
uses `{"assetRef":123}` pointing to an image already in the document; paths/URLs/raw commands
are not accepted. Text is retained exactly, including overflow. No network is called.

Named slots from an existing recipe are reused when omitted in a request. Unmatched content
and imported objects are retained at their original position, after the generated objects;
preview reports `preservedObjectIds` and `reviewRequired`. This can produce overlaps requiring
manual mapping/design repair; retention is not a claim that imported slide redesign is finished.
Explicit replacement of a matching named slot is allowed. Locked objects (including nested
group children) prevent recipe replacement. Only 16:9 is supported; 4:3 documents are refused,
never stretched. Text is set without autofit shrinking and main text never scales below 18 pt.

Objects carry `vietslide.design` and `vietslide.slot` tags. Slides carry recipe/version and
theme tags. Each text box remains native editable text and supplied images remain native
pictures. Theme tokens are applied to the slide/objects; shared masters are not modified.

## Evidence and reproducibility

The example `design_preview` accepts an explicit output directory and generates original
synthetic Vietnamese slides, PNGs, a PPTX, PDF and JSON evidence. Its assertions exercise
preview isolation, text edit, Apply/Undo/Redo, PPTX text/recipe metadata and editable pictures.
It also creates a diagnostic clone with a rotated group, intentional overflow and an
unsupported Unicode scalar. It does not make provider calls or assert user acceptance.

```powershell
$env:CARGO_TARGET_DIR='D:/VietSlide-reference-deckcraft/target'
$env:CRAFT_FONTS_DIR='D:/VietSlide/craft-fonts'
cargo run -j2 -p deckcraft-engine --example design_preview -- D:/VietSlide/reports/slide-design-poc
```

`slide_design::qa::check` uses the same resolved text layout as CPU/PDF export. It reports
overflow, shaped glyph ID 0, inner text bounds transformed to slide coordinates, outside
canvas object IDs and overlap candidates. Rotated/group bounds are conservative axis-aligned
boxes; intentional overlays are not classified as definite errors. It does not judge image
quality, aesthetics, semantics or font substitution in another viewer. Performance results
must name the configuration/sample; a cold single render is not a p95 benchmark.

Optional Inter input, source revisions, notices and synthetic fixture provenance are in
`slide-design-provenance.json`. Recipe geometry, palettes and procedural art are original.
Nothing in this PoC expands the existing chat v1 operation allowlist. The separate
[design v2 engine API](ai-slide-design-v2.md) now provides scoped geometry/style
context, isolated drafts, CPU renders, local QA and one-step Apply/Undo. Chat UI
routing to that API and model vision are not implemented yet.

## Foundation catalog

Recipes: `vs.cover`, `vs.title-body`, `vs.two-column`, `vs.image-text`, `vs.compare`,
`vs.cards`, `vs.flow`, `vs.stats`. Themes: `vs.clean`, `vs.night`, `vs.editorial`.
Catalog metadata includes source references, typed required/optional slots and theme versions.
Public sample content is authored in `slide_design/demo.rs`; it is not content from a user deck.

`design_catalog` renders the current complete recipe/theme matrix and asserts local overflow,
glyph and canvas checks, editable PPTX round-trip and missing-font fallback. Its explicit output
directory includes the exact metadata and JSON evidence for each PNG. The review helper at
`../../reports/slide-design-foundation-review.py` builds contact sheets and measures token
contrast. These are offline engine checks, not real-model acceptance.

## Offline gallery UI

Open the AI pane, choose **Kho bố cục**, select a style and sample, then **Chèn trang mẫu**.
This adds one editable sample page; it does not rewrite the existing presentation or call
an AI provider. One Undo removes the inserted page. Arrow keys select cards, Tab reaches
the theme/actions, and Escape closes the gallery and restores focus. A 4:3 presentation
disables insertion; changing the active document also disables the old gallery until reopened.

Thumbnails use only original sample content, never the user's document. Visible cards request
320×180 CPU thumbnails lazily. Native uses one worker; WASM computes at most one new thumbnail
per egui frame. The FIFO texture cache keeps at most 32 images (about 7.4 MB of raw RGBA,
excluding graphics/backend overhead). Agent integration and before/after drafts are later
gates; this gallery does not expand the chat v1 tool allowlist.
