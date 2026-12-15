# Local craft-pptx patch

Source: https://github.com/storytold/craft-libs, revision `82ae5969349f2f70175011e01983eea32e4ae905`, `crates/pptx`.
MIT OR Apache-2.0; both upstream licences are retained. `Cargo.upstream.toml` and `README.upstream.md` record the original package metadata.

This reviewed source patch keeps the existing pinned format engine while fixing loss of object-comment anchors in PPTX save/reopen. Do not edit a Cargo cache: the dependency must be reproducible from this repository. All other craft-libs dependencies remain at the original revision. The local package manifest replaces workspace inheritance with equivalent explicit dependencies; this is not a library upgrade.

Format references:
- https://learn.microsoft.com/en-us/openspecs/office_standards/ms-pptx/af0dc8d7-ee58-435b-80fb-72f2b351b689
- https://learn.microsoft.com/en-us/openspecs/office_standards/ms-odrawxml/145d263b-da8a-4cad-b076-1e51a9d149bf
- https://learn.microsoft.com/en-us/openspecs/office_standards/ms-odrawxml/496f12c8-6363-42cb-b75c-90b7c2d9c37f

Changes: modern comments write a drawing-element moniker chain for existing shape targets; readers resolve its part-local file ids using the same map as animations, rejecting another slide's anchors. Missing targets fall back to slide comments. Replies and legacy fallback remain unchanged.

Regression coverage belongs to `crates/pptx/tests/it/comments.rs` in the app workspace. Remove this patch only after the shared upstream version has equivalent fixes and the app roundtrip tests pass.
