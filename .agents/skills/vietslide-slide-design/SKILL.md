---
name: vietslide-slide-design
description: Create, improve, or review slide content and layouts in the VietSlide project using its existing engine. Use for VietSlide decks and its AI assistant, rather than redesigning the application UI.
---

# VietSlide Slide Design

Keep objects editable and preserve the supplied template, language, facts and requested slide count. Work in the existing Rust engine.

## Select the execution mode

- **Coding agent with engine/control access:** read [engine-contract.md](references/engine-contract.md), inspect command capabilities, then use the available commands and renderer. Sibling skills provide optional guidance for PPTX handling, imagery, templates and review. Their Node/Python helpers are external authoring tools, not dependencies to add to the application.
- **In-app chat:** only four plan operations are currently exposed. Use IDs/names from the approved snapshot. Explain unsupported visual changes instead of inventing operations. The runtime uses a compact built-in policy; it does not load arbitrary installed SKILL.md files or run their scripts.

## Design decisions

Start with the material and a useful progression: problem/question, explanation/evidence, result and next step where appropriate. Use one main takeaway per slide; preserve detailed wording when requested. Put optional speaking detail in notes only when notes are included in the approved scope.

Prefer the supplied theme and existing layouts. Vary layout when warranted by comparisons, processes, images or charts, rather than decoratively. Keep labels, units and sources accurate. Keep charts and diagrams editable when possible. Preserve Vietnamese diacritics and check actual glyph coverage when rendering tools exist; never claim to apply a font through a text-only operation.

## Edit and review

For chat plans: `ai.chatContext` → proposal → `ai.chatPreview` → user Apply → `ai.chatApply`. Preserve IDs and revision; regenerate from fresh context if stale. Preserve one-step undo.

When render tools are available, inspect the slide grid and affected slides at full size. Check overflow, overlaps, wrapping, chart labels, font substitution and contrast. Re-render after fixes. A JSON preview alone does not establish visual quality. State what was reviewed and what remains unsupported/unverified.

Use `ppt-template-creator` for reusable template skills, `pptx` for standalone PowerPoint edits, `slide-visual-director` for imagery, and `presentation-qa` for rendered review. The installed `slides` JSON-to-PPTX implementation is a reference, not the VietSlide runtime schema.
