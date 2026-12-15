# Change: `vietslide-ui-redesign-stitch` (Hướng 2 — VietWord Blue `#2563EB`)

- **Ngày**: 11/12/2026
- **Source**: `D:/VietSlide/deckcraft-base` (Rust + `egui`/`eframe` + `craft-libs`).
- **Hướng đã chốt bởi người dùng**: **Hướng 2** — Bảng màu xanh dương `#2563EB` đồng bộ hệ sinh thái VietWord (Light Mode chrome trắng `#FFFFFF`, nền canvas `#F1F5F9`, tương phản nút chính 5.17:1 WCAG AA; Dark Mode `#1E2025` / `#3B82F6`), giữ toàn bộ 339 engine commands & 59 UI catalog commands, không mở thường trực pane tọa độ X/Y/Rộng/Cao, không tạo nút giả cho tính năng chưa hỗ trợ.
- **Đợt 1 (đang triển khai)**: Cập nhật `Tokens::light()` & `Tokens::dark()` trong `crates/ui-egui/src/theme.rs`, giữ nguyên toàn bộ command layer & định dạng PPTX, build bản riêng `D:/VietSlide/dist/VietSlide-UI-Stitch.exe` (không chạy test tự động theo yêu cầu).
