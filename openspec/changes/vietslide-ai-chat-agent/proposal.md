# Proposal

## Why

VietSlide hiện có form tạo bản nháp AI theo từng tác vụ, chưa có hội thoại nhiều lượt và vòng lặp Agent đọc bài rồi đề xuất sửa. Người dùng cần một thanh chat bên phải để làm việc liên tục trên bài đang mở, giữ quyền xem trước và hoàn tác.

## What Changes

### In-Scope — MVP của thay đổi này

- Thay nội dung pane `assistant` bằng hội thoại có lịch sử trong phiên, ô nhập, gửi, dừng, tạo cuộc trò chuyện mới và trạng thái xử lý.
- Chọn phạm vi đối tượng, slide hiện tại hoặc toàn bài; hiển thị nội dung nào sẽ gửi cho model.
- Cấu hình Ollama, Gemini và API tương thích OpenAI bằng adapter dùng chung; nhập API key trong hộp cấu hình có che ký tự, lưu kho credentials hệ điều hành; giữ biến môi trường làm lựa chọn thay thế.
- Agent đọc dữ liệu có cấu trúc, trả lời/gợi ý, lập kế hoạch tạo slide, sửa chữ, ghi chú và bố cục bằng bộ công cụ giới hạn.
- Xem trước từng thay đổi; Áp dụng qua command có kiểm tra tài liệu/revision và Undo một bước. Không tự thực thi command tùy ý từ model.
- Giới hạn kích thước ngữ cảnh, số bước và token mỗi yêu cầu; lỗi, hủy và kết quả đến muộn không sửa bài.

### Out-of-Scope — sau MVP

- Dùng gói đăng ký ChatGPT thay API khi chưa có phương thức tích hợp chính thức phù hợp.
- Sinh ảnh, tìm web, điều khiển máy tính, shell, tự truy cập file tùy ý, cộng tác nhiều người và Agent chạy nền không giám sát.
- Phân tích hình ảnh slide, truyền token streaming, lưu hội thoại bền vững và hỗ trợ mạng trên WASM. Các mục này có thể phát triển sau; giao diện không báo đã hỗ trợ.
- Không thay thế toàn bộ lộ trình sáu trụ cột trong `docs/features/10-ai-in-slides.md` bằng đợt MVP này.

## Capabilities

### New Capabilities

- `ai-chat-agent`: hội thoại theo tài liệu, ngữ cảnh có phạm vi, bộ công cụ Agent, xem trước và áp dụng thay đổi.

### Modified Capabilities

Không có main spec hiện hành trong `openspec/specs/`; giữ tương thích các command `ai.context`, `ai.generate`, `ai.apply` đang có.

## Impact

- `deckcraft-ui-egui`: `assistant.rs`, pane, trạng thái hội thoại, worker, cấu hình và bản dịch tiếng Việt; giữ đường mở form cũ để không phá luồng đang dùng.
- `deckcraft-engine`: module AI chat riêng, context theo ID, schema kế hoạch và command query/apply; tái sử dụng transport và các lệnh chỉnh slide đang có sau kiểm chứng hợp đồng.
- Không thêm bảng SQL hay sửa định dạng `.pptx`. `DECK`, `SLIDE`, `ELEMENT` là các thực thể logic bị tác động; `AI_SESSION`/`AI_ACTION_LOG` trong ERD chỉ ánh xạ trạng thái phiên trong RAM ở đợt này, chưa triển khai kho local bền vững.
- Tái sử dụng Rust, egui, serde và ureq; chưa có lý do thêm framework Agent hoặc SDK đa ngôn ngữ.
- Cần test provider giả lập, hủy/race/revision, Undo/rollback, bàn phím/tiếng Việt và PPTX round-trip. Không dùng API key từng xuất hiện trong chat để thử tự động.
