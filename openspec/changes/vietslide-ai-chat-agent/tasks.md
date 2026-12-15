# Tasks

## 1. Ngữ cảnh và hợp đồng Agent

- [x] 1.1 Thêm schema chat message/scope/snapshot/proposal có version và target ID; xác nhận bằng `cargo test -p deckcraft-engine` với JSON sai kiểu, quá giới hạn và ID giả.
- [x] 1.2 Đăng ký command context giới hạn theo đối tượng/slide/toàn bài và tùy chọn notes; test dữ liệu ngoài scope/đường dẫn/ảnh không lọt vào payload và scope rỗng không tự mở rộng; ghi hợp đồng JSON trong tài liệu command.
- [x] 1.3 Thêm kiểm tra UID/revision/before và prepare plan trên tài liệu cô lập; test sửa tay, chuyển tài liệu, xóa target khiến proposal không áp dụng được và không đổi revision/dirty/history.

## 2. Công cụ và Apply

- [x] 2.1 Thêm allowlist `set_text`, `set_notes`, `add_slide`, `set_layout` và preview trước/sau; test công cụ lạ, ID ngoài scope và chuỗi prompt injection không chạy command tùy ý; tài liệu hóa các loại chưa hỗ trợ.
- [x] 2.2 Thêm một outer command commit kế hoạch đã kiểm tra; test batch lỗi ở operation thứ hai không để lại thay đổi, batch hợp lệ Undo một lần/Redo khôi phục toàn bộ và giữ sửa tay trước Apply.
- [x] 2.3 Test thêm 3 slide cùng sửa notes/text qua Apply rồi lưu/mở PPTX; xác nhận nội dung/ID hợp lệ, hội thoại/credentials không nằm trong package.

## 3. Provider và vòng lặp

- [x] 3.1 Tách transport dùng chung và adapter hội thoại Ollama/Gemini/OpenAI-compatible, giữ form AI cũ; test qua HTTP server loopback giả lập payload nhiều lượt, timeout, response lỗi/quá lớn, thiếu key, chặn redirect/endpoint giả localhost; không gọi API ngoài thật.
- [x] 3.2 Thực hiện vòng lặp snapshot/tool-result/proposal/final có budget 6 bước và giới hạn context/token; test provider giả lập yêu cầu bước thứ bảy, tool sai và ngữ cảnh quá lớn; báo rõ khi lịch sử gửi bị rút gọn.
- [x] 3.3 Thêm requestId/cancel và kiểm tra kết quả đến muộn, giới hạn worker còn chạy sau Dừng; test fake provider chậm cho nhập tiếp được, không sửa bài và không sinh worker vô hạn; ghi rõ Dừng không cam kết ngắt phí/provider.
- [x] 3.4 Thêm hộp cấu hình provider/model/endpoint/keyEnv, API key che ký tự lưu kho hệ điều hành và Kiểm tra kết nối bằng lời chào tổng hợp; test đổi cấu hình/phạm vi/notes phải đồng ý lại, không fallback plaintext và không ghi key trong diagnostics; cập nhật hướng dẫn thiết lập không chứa khóa thật.

## 4. Thanh chat native

- [x] 4.1 Nối pane assistant thành hội thoại keyed UID, composer cố định và lịch sử RAM; test headless nhiều lượt, đổi tài liệu, đóng/mở pane và Cuộc trò chuyện mới không nhận kết quả cũ.
- [x] 4.2 Thêm scope/context preview, tiến trình, Dừng và thẻ proposal Áp dụng/Hủy/Hoàn tác; test egui_kittest các hành động UI đi đúng command, lỗi hiển thị thật và không sửa khi chỉ xem preview.
- [ ] 4.3 Bổ sung nhãn qua i18n/vi.tsv, focus và trạng thái accessibility; test bàn phím Light/Dark và kiểm tra thủ công nhập tiếng Việt khi được phép Computer Use, ở 1280×720 và 1920×1080; lưu kết quả quan sát riêng.
- [x] 4.4 Giữ đường mở dialog AI tác vụ cũ và báo chưa hỗ trợ mạng Agent trên WASM; chạy regression form cũ và `cargo xtask wasm`, ghi rõ nếu thiếu toolchain hoặc gate nền tảng chưa đạt.

## 5. Tích hợp và bàn giao

- [x] 5.1 Chạy `cargo fmt --all --check`, Clippy `deckcraft-engine`/`deckcraft-ui-egui` all-targets và test hai crate bằng cache D đang có; ghi chính xác pass/fail và ignore có sẵn, không sửa test để bỏ assertion dữ liệu.
- [x] 5.2 Build executable AI preview tên riêng, test native một luồng đọc slide → gợi ý → preview → Apply → Undo → Save/Open PPTX; bàn giao hướng dẫn chạy và trạng thái chưa test API thật. Thử live API chỉ khi có quyền dùng khóa mới trên máy.

## Workflow follow-up

- Đối chiếu tài liệu tính năng/ERD với phạm vi đã làm trước khi đề xuất archive; không đánh dấu các trụ cột AI khác hoàn thành.
