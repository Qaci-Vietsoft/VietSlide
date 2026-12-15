# VietSlide — Kế Hoạch Triển Khai Giai Đoạn B (`IMPLEMENTATION_PLAN.md`)

> **Trạng thái hiện tại**: Đang ở cuối **Giai đoạn A** (Khảo sát & Thiết kế). **Chưa sửa bất kỳ file code UI nào** trong `D:/VietSlide/deckcraft-base`. Chỉ bắt đầu Giai đoạn B sau khi người dùng duyệt/chọn hướng thiết kế.

---

## Nguyên tắc triển khai Giai đoạn B
1. **Source duy nhất**: `D:/VietSlide/deckcraft-base` (Rust + `egui`/`eframe` + `craft-libs`). Không đụng `D:/VietSlide/apps` hoặc `D:/VietSlide/crates` cũ.
2. **Bảo toàn 100% engine & command**: Không đổi command ID, không đổi định dạng PPTX, không thêm handler giả, không bật nút cho tính năng chưa hỗ trợ.
3. **Không chạy test tự động / không gọi API AI để test**: Chỉ dùng `cargo fmt`, `cargo check`, `cargo build --release` theo yêu cầu hiện tại.
4. **Bản build riêng**: Xuất ra `D:/VietSlide/dist/VietSlide-UI-Stitch.exe`, không đóng ứng dụng đang mở của người dùng.

---

## Lộ trình triển khai theo 5 đợt (sau khi duyệt thiết kế)

### Đợt 0 — OpenSpec UI Change
- Tạo change OpenSpec mới `openspec/changes/vietslide-ui-redesign-stitch/` ghi rõ yêu cầu từng màn hình, token màu, quy tắc ẩn pane tọa độ mặc định, và trạng thái Disabled cho tính năng chưa hỗ trợ.

### Đợt 1 — Design Tokens + Shell (`theme.rs`, `app/scheme.rs`, `ribbon/title_bar.rs`, `qat.rs`)
- Áp dụng bảng màu **VietSlide Cam (`#E85D1A` Light / `#F47B3B` Dark)** và đầy đủ semantic/state tokens (hover, pressed, selected, focus, disabled, error) trong `crates/ui-egui/src/theme.rs` & `app/scheme.rs`.
- Nâng cấp Title bar + QAT: nhận diện VietSlide, tên bài + trạng thái chưa lưu (`*`), Lưu / Undo / Redo, nút **Trình chiếu** nổi bật và nút chuyển Sáng/Tối.
- Đảm bảo **không mở thường trực pane X/Y/Rộng/Cao bên phải** khi khởi động hoặc chọn đối tượng thường.

### Đợt 2 — Ribbon Trang đầu + Cột Thumbnail + Canvas + Status Bar (`ribbon/home.rs`, `panels/thumbs.rs`, `panels/notes.rs`)
- Tinh chỉnh khoảng cách, nhóm công cụ có nhãn tiếng Việt rõ dấu, không cắt chữ ở `1440×900` và thu gọn nhóm có overflow menu ở `1280×720`.
- Đảm bảo cột trái hiển thị rõ số trang, section, icon slide bị ẩn, kéo đổi thứ tự và context menu đầy đủ.
- Đảm bảo Status bar có đủ: `Trang X / Y`, trạng thái lưu, nút mở/đóng `Ghi chú`, `Bình luận`, chế độ xem và Zoom.

### Đợt 3 — Backstage (Home/New/Save/Export/Info) + Insert + Dialogs/Panes
- Làm mới `backstage/files.rs`, `backstage/info.rs`, `backstage/print.rs`: Trang chủ gọn với bài trống + mẫu FPT tiếng Việt + bài gần đây; Xuất PDF/PNG/JPEG/Handout rõ tiến trình/lỗi; thể hiện đúng trạng thái **Chưa hỗ trợ** cho MP4 không FFmpeg và Version History đầy đủ (chỉ có AutoRecover).
- Kiểm tra và đồng bộ styling cho: Dialog Font (có nút **Thêm phông chữ… TTF/OTF**), SmartArt/Diagram pane, Chart Data + **Dán từ Excel**, Comments pane, Notes Page, và **Trợ lý AI** (Ollama/Gemini + đồng ý gửi API ngoài).

### Đợt 4 — 7 Tab Ngữ Cảnh + Chế độ Master + Trình chiếu & Presenter View
- Đánh dấu màu nhận diện riêng cho **7 Tab Ngữ Cảnh** (`#0F766E` Teal) và **Chế độ Bản cái Master** (`#7C3AED` Violet + nút Đóng nổi bật).
- Đồng bộ màu tối & bố cục cho cửa sổ **Presenter View — VietSlide** (hỗ trợ cả 1 màn hình và 2 màn hình).

### Đợt 5 — Kiểm tra DPI/Co giãn + Build & Bàn giao
- Chạy `cargo check -p deckcraft-ui-egui` và `cargo build --release --locked -p deckcraft`.
- Xuất `D:/VietSlide/dist/VietSlide-UI-Stitch.exe` (giữ nguyên `VietSlide.exe` nếu đang mở).
- Lập báo cáo `D:/VietSlide/reports/UI_STITCH_HANDOFF.md` kèm danh sách file đổi, ảnh trước/sau thực có, giới hạn và checklist test tay cho người dùng.
