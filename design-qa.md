# VietSlide Ribbon — visual QA, 2026-12-08

final result: blocked

## Target and evidence
- Reference: C:/Users/Admin/AppData/Local/Temp/codex-clipboard-d10bc6e7-6d6d-4fb7-b10d-f19acf03e9d7.png, opened with view_image. Target content is a 1502x161 light desktop title/tab/Ribbon strip.
- A real native capture was obtained from target/release/VietSlide-Ribbon.exe through @oai/sky. It showed the new light title bar, tab underline, SVG tools, grouped Home, white canvas and thumbnails. This was the first build, not the final Preview.
- Captured native window exceeded the available screen area; the right edge of Present and lower content were clipped. This is not a valid same-viewport pixel comparison. No paired/composited comparison was completed.
- The first click attempt reported user input detected. Re-observation returned a different foreground application instead of the requested VietSlide window. No further input was sent. Native interaction verification and capture of the corrected Preview remain incomplete.

## Findings and changes
- P1: default 1440x900 window exceeded the available screen. Changed startup to 1280x720 with a 960x600 minimum and native maximized state. Requires a fresh native capture to verify.
- P2: quick-access Undo/Redo text glyphs rendered as missing symbols. Replaced with Fluent UI SVG icons. Requires post-fix visual verification.
- P2: original Home content used tall stacks. Removed duplicate/delete rows from Slides (still available from thumbnail menus and keyboard), made Font a two-row group, moved arrangement actions into Arrange and added paragraph icon buttons. Native first build showed these groups, but full fidelity is not proven.

## Required fidelity surfaces
- Typography: local Segoe UI remains; same-density comparison and text baseline verification outstanding.
- Spacing/layout: groups reduced, title clipped to its own center region, startup size corrected. Latest layout needs capture at the reference viewport and a smaller viewport.
- Colors/tokens: light gray title/tabs, white rounded Ribbon and orange Present added. Icon colors are not an exact copy of reference; current Fluent UI assets are a different icon set.
- Image quality: SVG icons replace several glyphs. Latest scale/disabled rendering needs native verification.
- Copy/content: File is intentionally retained for the existing file workflow; Draw/Record are disabled. Unsupported italic/underline and Design Ideas are disabled. Labels remain mixed English/Vietnamese and are not an exact match of the screenshot.

## Scope and release state
- No claim of pixel-perfect fidelity, completed Ribbon parity or completed PowerPoint functionality.
- Latest executable: target/release/VietSlide-Ribbon-Preview.exe. This is a preview for inspection, not visual-QA-approved completion.
- Full workspace tests passed (62 passed, 1 intentional ignored benchmark) before the final startup-size/Undo-icon changes. Latest fmt and Clippy passed; all 19 app regression tests passed again after those changes. See docs/DECKCRAFT_PORT.md for recorded results.

## Remaining checklist
- Capture the Preview at the matching viewport and interaction state; compare reference and implementation together.
- Verify Present is wholly visible and Undo/Redo SVGs render properly.
- Test New Slide, Layout, Reset, Section, hide/show, font/paragraph, Arrange and File actions through native UI.
- Check 960px and normal desktop widths, tab and Ribbon overflow, focus/disabled tooltips.
- Fix remaining actionable visual differences and rerun comparison before changing final result to passed.


## Nền DeckCraft mới

Người dùng đã chọn dùng nguyên frontend + engine DeckCraft, nguồn trong deckcraft-base, app tại dist/VietSlide.exe. Các nhận xét về Ribbon tự dựng phía trên là lịch sử PoC. Native window và accessibility tree của nền mới xác nhận tên/icon VietSlide và trang Start; capture ảnh vẫn trả foreground khác, input tiếp theo bị chặn bởi user-input. Chưa có bộ ảnh editor/Ribbon mới cùng viewport để đối chiếu nên final result vẫn blocked. Smoke PNG/PDF trong docs/poc/artifacts/deckbase là output tài liệu, không phải screenshot chứng minh độ giống Ribbon.
