# Third-party notices

## DeckCraft

Source: https://github.com/storytold/deckcraft
Revision: 27dd4570b7e34c4479d46fe5371df72c17aa83a7
Copyright (c) 2026 ArtCraft Team and the DeckCraft contributors.
Used under the MIT option; complete licence: [LICENSE-MIT](licenses/deckcraft/LICENSE-MIT).

VietSlide adapts the Home ribbon group organization, clipboard media/source-style snapshot and paste-ID-remapping approach, and Arrange action semantics from `crates/ui-egui/src/ribbon/home.rs`, `crates/ui-egui/src/ribbon/arrange.rs` and `crates/engine/src/cmd/edit.rs`. Adaptations use VietSlide's model and transactional commands. This is not the full DeckCraft application or its dependency tree. Source files in `D:/VietSlide-reference-deckcraft` are a local reference checkout, not a runtime dependency.

The layout key matching and preservation of unmatched content in `crates/engine/src/slide_design.rs` also follow the approach in DeckCraft `crates/engine/src/cmd/slide.rs` at the same pinned revision. VietSlide's built-in layout geometry is defined locally in `crates/model/src/layouts.rs`.


## Fluent UI System Icons
Ribbon SVG icons from Microsoft Fluent UI System Icons, https://github.com/microsoft/fluentui-system-icons. MIT license, copyright Microsoft Corporation. License retained at `licenses/fluentui/LICENSE`.
