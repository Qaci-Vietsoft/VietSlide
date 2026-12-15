# VietSlide — Kết Quả Stitch Thực Tế & Artifact Local (`STITCH_ARTIFACTS.md`)

- **Cập nhật theo review Codex (`CODEX_REVIEW_2026-12-11.md`)**: 11/12/2026.
- **Trạng thái kết nối StitchMCP**: **Đã kết nối thực tế** (`create_project`, `list_screens`, `generate_screen_from_text`, `download_file`).
- **Stitch Project ID**: `562567306361508315`
- **Link xem trực tiếp trên Stitch**: https://stitch.withgoogle.com/projects/562567306361508315

## 1. 7 Màn Hình Chính Đã Tải PNG Về Local (`D:/VietSlide/design/stitch/artifacts/`)

| STT | Screen ID (Stitch) | File PNG local | Tiêu đề | Kích thước ảnh Stitch |
|---|---|---|---|---|
| 1 | `6db116f3545d437c8f09f6bd2a6da9f6` | `artifacts/01_editor_light.png` (242 KB) | VietSlide - Trình soạn thảo thuyết trình (Light Mode) | 2560×2048 |
| 2 | `38dd5b696a724796b8815bbc9d185a28` | `artifacts/02_editor_dark.png` (279 KB) | VietSlide - Trình soạn thảo thuyết trình (Dark Mode + Ghi chú) | 2560×2048 |
| 3 | `6c2b79a5e3c3475facf599263bc77e0d` | `artifacts/03_review_comments_ai.png` (638 KB) | VietSlide - Tab Xem lại, Bình luận & Trợ lý AI | 2560×2052 |
| 4 | `f1dd33989d3b4446a31f5523ff90595c` | `artifacts/04_backstage_file.png` (295 KB) | VietSlide - Tab Tệp (Backstage: Home/New/Export/Disabled MP4) | 2560×2048 |
| 5 | `8fc02ab20de94d7d948f45122d8a933f` | `artifacts/05_insert_smartart_font.png` (411 KB) | VietSlide - Chèn & Thiết kế sơ đồ (SmartArt) + Hộp thoại Phông chữ (`Thêm phông chữ…`) | 2560×2052 |
| 6 | `ea4d06afc10244ac96ed1d85574172e2` | `artifacts/06_presenter_view_dark.png` (349 KB) | Dạng xem diễn giả — VietSlide (Dark Mode) | 2560×2048 |
| 7 | `be8f75e924f54bb29264c213918b53cc` | `artifacts/07_slide_master.png` (258 KB) | VietSlide - Chế độ Bản cái (Slide Master) | 2560×2052 |

> **Lưu ý về kích thước & tỷ lệ**: Stitch mặc định xuất ảnh độ phân giải cao `2560×2048` / `2560×2052` (tỷ lệ ~5:4 full-page render), khác với viewport tham chiếu đích `1440×900`, `1280×720`, `1920×1080` của desktop egui. Vì vậy ảnh PNG chỉ dùng làm tham chiếu thị giác (bố cục, thứ bậc, màu sắc); kích thước thực và hành vi overflow/DPI (100/150/200%) sẽ được kiểm chứng trực tiếp trên bản build Rust/`egui` ở Giai đoạn B.

## 2. Phân tách rõ nguồn thông tin & giới hạn
- **Lấy trực tiếp từ Stitch**: 7 file PNG trong `D:/VietSlide/design/stitch/artifacts/` tải qua `StitchMCP::download_file`.
- **Chưa tải về local**: File HTML/CSS tham chiếu của 7 screen vẫn nằm trên Stitch (`htmlCode.name` trong `list_screens`); chưa tải vì không đưa HTML/CSS vào sản phẩm Rust/`egui`.
- **Chưa có mockup Stitch riêng**: Tab `Vẽ`, `Thiết kế`, `Chuyển tiếp`, `Hoạt ảnh`, tab ngữ cảnh `Bảng`, `Ảnh`, `Biểu đồ`, `Media`, và các chế độ xem `Outline` / `Sorter` / `Notes Page` (hiện mới có đặc tả và ánh xạ command trong `UI_COMMAND_MAP.md`).
- **Trạng thái code & test**: Chưa sửa code UI, chưa triển khai Giai đoạn B, không chạy test tự động.
