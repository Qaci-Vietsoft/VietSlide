# VietSlide — DeckCraft-based development fork

Upstream: https://github.com/storytold/deckcraft
Base commit: 27dd4570b7e34c4479d46fe5371df72c17aa83a7 (version 0.20.0).

This is a local VietSlide development fork, created with the user's approval to reuse the complete Ribbon and its engine/model rather than rebuild each control. It is not an official DeckCraft release and is not affiliated with its maintainers.

Original copyright, LICENSE-MIT, LICENSE-APACHE, NOTICE and ATTRIBUTION.md are retained. Upstream source provenance remains in these distribution notices and contributor credits, not as a VietSlide update service. Internal crate names, command IDs and .deckcraft format identifiers stay unchanged to avoid unnecessary compatibility breakage.

VietSlide-specific changes will be listed here as they are implemented and verified. New app identity assets derive from the Lucide presentation path already included by upstream; their source and licenses are in ATTRIBUTION.md and NOTICE.

Branding cleanup (2026-12-08): everyday UI labels, native save/open labels, default-theme display names, Presenter title and product messages use VietSlide. Start/About no longer promote upstream community/product links. About retains the original copyright/license acknowledgement and contributor credits; the packaged legal files remain intact. Theme names stored inside documents are not rewritten by the display alias. Native files retain their existing extension for compatibility.

The old independent VietSlide workspace remains in the parent directory. Its test results do not certify this fork. Native UI, document roundtrips, font substitution and export must be verified again on this new base. This development fork is not a claim of full PowerPoint parity.

Build from the parent directory with ./build-vietslide.ps1. The script uses a separate workspace and places the executable plus notices in ../dist. The -BuildOnly switch builds without copying a distribution. Fonts from craft-fonts are optional for development; a build warning means the extra bundled font pack is absent, not that it was verified for redistribution.


## Implemented identity changes

- Window/start/About product name and generic Lucide-based icon identify VietSlide; credits still identify DeckCraft and the original authors.
- Default data folder is VietSlide-DeckBase (Windows/macOS) or vietslide-deckbase (Linux). Recovery and dictionary paths remain below that root; no fallback to DeckCraft recovery.
- Upstream self-updater and ArtCraft automatic agent attachment are disabled for this fork. Explicit developer control flags or legacy control environment variables remain opt-in; no listener is intentionally started by default.
- Internal Cargo package names, command IDs, themes and file format names remain upstream-compatible.
- The optional craft-fonts checkout is absent in this development build; bundled fallback and installed fonts remain available. Font fidelity and redistribution of a full font pack are not certified.
