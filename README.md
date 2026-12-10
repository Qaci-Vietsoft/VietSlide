> **2026-12-08 — nền ứng dụng mới:** Người dùng đã chọn DeckCraft làm nền VietSlide để tái sử dụng nguyên Ribbon và engine. Source mới nằm trong [deckcraft-base](deckcraft-base/VIETSLIDE_FORK.md); chạy `./build-vietslide.ps1` để tạo `dist/VietSlide.exe`. Workspace và hướng dẫn bên dưới là lõi VietSlide cũ được giữ để đối chiếu, không phải entry point của nền mới. Xem [kế hoạch chuyển nền](docs/DECKBASE_MIGRATION.md).


> Chuẩn chức năng dài hạn: **PowerPoint 2016 desktop Windows** (theo lựa chọn người dùng). Xem [ma trận chức năng](docs/POWERPOINT_2016_PARITY.md) và [giới hạn](docs/POWERPOINT_2016_LIMITATIONS.md). MVP/Phase 0–6 vẫn là các mốc triển khai, không phải tuyên bố đã đạt toàn bộ chuẩn. WPS add-in và chức năng chỉ có trong Microsoft 365 không tự động thuộc chuẩn.

# VietSlide

Ứng dụng soạn thảo và trình chiếu slide viết bằng **Rust** (`egui` + `eframe` + `wgpu` + `cosmic-text`), hỗ trợ chạy **Native Desktop** (Windows, macOS, Linux) và **WebAssembly (WASM)**, mở/lưu `.pptx`, xuất PDF nhất quán với màn hình và tối ưu tiếng Việt.

## 5 Nhóm tính năng cốt lõi

1. **Slide, Bố cục & Mẫu chủ đề:** Slide Master, ≥ 7 bố cục có sẵn (Layouts) và ≥ 6 mẫu chủ đề (Themes) nhúng font tiếng Việt chuẩn.
2. **Đối tượng trên Slide:** Văn bản (Rich Text hỗ trợ IME tiếng Việt), Ảnh, Hình khối vector, Bảng và Biểu đồ.
3. **Chế độ trình chiếu & Màn hình người thuyết trình:** Trình chiếu toàn màn hình, Presenter View cửa sổ riêng (Multi-Viewport) với ghi chú diễn giả, đồng hồ và slide kế tiếp.
4. **Hiệu ứng chuyển slide & Hoạt ảnh:** Slide Transitions, Object Animations (Entrance/Emphasis/Exit) và Animation Pane.
5. **Chèn Video & Âm thanh:** Phát media đa nền tảng (Native & WASM) với autoplay, loop và âm thanh xuyên slide.

## Tài liệu dự án

- [Hướng giao diện Start/Ribbon theo ảnh tham chiếu](./docs/UI_GUIDE.md)

- [Danh mục Tổng hợp Toàn bộ Tính năng — 10 Modules (`docs/ALL_FEATURES_CATALOG.md`)](./docs/ALL_FEATURES_CATALOG.md)
- [Product Scope & Requirements (`docs/SCOPE.md`)](./docs/SCOPE.md)
- [Technical Architecture Specification (`docs/TECHNICAL.md`)](./docs/TECHNICAL.md)
- [Sơ đồ Cơ sở dữ liệu — ERD (`docs/DATABASE_ERD.md`)](./docs/DATABASE_ERD.md)
- [Luồng hoạt động 5 tính năng cốt lõi (`docs/FEATURE_FLOWS.md`)](./docs/FEATURE_FLOWS.md)
- **Đặc tả chi tiết — Nhóm MVP (01–05):**
  - [Chức năng 1: Slide, Bố cục & Mẫu chủ đề (`docs/features/01-slide-layout-theme.md`)](./docs/features/01-slide-layout-theme.md)
  - [Chức năng 2: Văn bản, Ảnh, Hình, Bảng & Biểu đồ (`docs/features/02-elements-canvas.md`)](./docs/features/02-elements-canvas.md)
  - [Chức năng 3: Chế độ Trình chiếu & Màn hình Người thuyết trình (`docs/features/03-presentation-mode.md`)](./docs/features/03-presentation-mode.md)
  - [Chức năng 4: Hiệu ứng Chuyển slide & Hoạt ảnh (`docs/features/04-transitions-anim.md`)](./docs/features/04-transitions-anim.md)
  - [Chức năng 5: Chèn Video & Âm thanh (`docs/features/05-video-audio.md`)](./docs/features/05-video-audio.md)
- **Đặc tả chi tiết — Nhóm Mở rộng & AI (06–10):**
  - [Chức năng 6: Nội dung & Thiết kế nâng cao (`docs/features/06-advanced-content-design.md`)](./docs/features/06-advanced-content-design.md)
  - [Chức năng 7: Trình chiếu chuyên nghiệp & Tương tác Khán giả (`docs/features/07-presentation-delivery-pro.md`)](./docs/features/07-presentation-delivery-pro.md)
  - [Chức năng 8: Nhập/Xuất đa định dạng, In ấn & Tự động hóa (`docs/features/08-import-export-interop.md`)](./docs/features/08-import-export-interop.md)
  - [Chức năng 9: Cộng tác, Phản biện, Quản lý Phiên bản & Trợ năng (`docs/features/09-collab-review-workspace.md`)](./docs/features/09-collab-review-workspace.md)
  - [Chức năng 10: Ứng dụng AI toàn diện trong VietSlide (`docs/features/10-ai-in-slides.md`)](./docs/features/10-ai-in-slides.md)

## Yêu cầu môi trường (khi chuyển sang giai đoạn code)

- `rustup` (Rust stable `>= 1.85`) + Visual Studio C++ Build Tools (trên Windows).
- Target WASM: `rustup target add wasm32-unknown-unknown` và `trunk`.

## Trạng thái hiện tại

- **Đang ở giai đoạn hoàn thiện tài liệu (chưa viết code).**
- Kiến trúc Rust đang ở mức thiết kế, cần vượt PoC trước khi triển khai; phương án media thuần Rust hoặc FFmpeg native chưa chốt. Xem `docs/TECHNICAL.md`.

## Kế hoạch bắt đầu triển khai

Change [phase-0-editor-foundation](./openspec/changes/phase-0-editor-foundation/proposal.md) gồm proposal, design, 5 capability specs và [tasks](./openspec/changes/phase-0-editor-foundation/tasks.md). Kế hoạch đã soạn; task và PoC chưa được thực hiện. Các nhãn MVP/Mở rộng/Pro khác với milestone Phase 0–6.

## Ribbon tham khảo DeckCraft

Đã tải và cố định revision DeckCraft để chuyển dần chức năng vào model/engine VietSlide. Xem [phạm vi và bằng chứng](docs/DECKCRAFT_PORT.md), [kiểm kê lệnh](docs/reference/deckcraft-ribbon.json) và [ghi nguồn](THIRD_PARTY_NOTICES.md). Hiện mới chuyển một nhóm lệnh Home cùng các đường vào Review/View; chưa phải bản sao đầy đủ mọi tab.
