Bạn tiếp quản việc thiết kế lại giao diện VietSlide thông qua Stitch.

Đọc đầy đủ brief và bàn giao tại:
`D:/VietSlide/docs/ui-redesign-stitch/HANDOFF.md`

Source đúng là `D:/VietSlide/deckcraft-base` (Rust + egui/eframe trên nền DeckCraft). Không sửa bản thử nghiệm `apps/` hoặc `crates/` ở thư mục D:/VietSlide bên ngoài deckcraft-base. Giữ các thay đổi chưa commit và đọc AGENTS.md.

Hãy làm GIAI ĐOẠN A trước: kiểm tra kết nối Stitch/MCP thực tế, khảo sát UI hiện tại bằng bài demo, rồi tạo thiết kế desktop Ribbon quen thuộc như phần mềm trình chiếu, nhận diện VietSlide cam, tiếng Việt, canvas rộng và light/dark. Thiết kế editor, Home/New, Ribbon Home/Insert, dialog font có “Thêm phông chữ…”, sơ đồ, Save/Export, bình luận/ghi chú, AI và Presenter. Không mở thường trực pane X/Y/Rộng/Cao bên phải.

Lưu thiết kế và tài liệu ánh xạ tại `D:/VietSlide/design/stitch/`, gồm UI_COMMAND_MAP.md, DESIGN_TOKENS.md và IMPLEMENTATION_PLAN.md. Báo rõ phần thực sự lấy từ Stitch, phần suy luận và phần bị chặn. Nếu Stitch chưa kết nối, chỉ ra bước cấu hình cần thiết, không giả đã dùng tool.

Trình bày thiết kế để tôi chọn/chỉnh trước khi chuyển sang GIAI ĐOẠN B. Khi triển khai, chuyển thiết kế thành Rust/egui trong source hiện có; HTML/CSS nếu Stitch xuất chỉ là tham chiếu. Giữ engine commands, canvas, Undo/Redo, mở/lưu file và dữ liệu PPTX. Không tạo web app thay thế hoặc công cụ giả.

Theo yêu cầu hiện tại, không chạy test tự động hoặc gọi API AI để test; được format/check/build. Không tuyên bố chức năng chưa nghiệm thu là PASS. MP4 không FFmpeg, Version History đầy đủ và các phần cộng tác còn thiếu phải thể hiện đúng trạng thái.

Sau triển khai, build bản riêng `D:/VietSlide/dist/VietSlide-UI-Stitch.exe`, giữ ứng dụng/bài đang mở của tôi và bàn giao danh sách thay đổi, ảnh trước/sau thực có cùng checklist test tay. Bắt đầu bằng đọc brief và khảo sát source; chưa sửa code UI ở giai đoạn A.
