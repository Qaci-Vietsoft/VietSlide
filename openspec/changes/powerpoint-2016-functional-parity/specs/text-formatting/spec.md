## Purpose
Quy định trải nghiệm soạn chữ trực tiếp trên slide, giữ đúng văn bản tiếng Việt và phạm vi định dạng được chọn.

## ADDED Requirements

### Requirement: Soạn thảo trực tiếp
Ứng dụng SHALL hỗ trợ caret, chọn vùng, clipboard, xuống dòng và IME trực tiếp trong hộp chữ; hủy phiên nhập MUST giữ nội dung đã xác nhận trước đó.

#### Scenario: Nhập tiếng Việt
- **WHEN** nhập và xác nhận chuỗi “Bài thuyết trình tiếng Việt” bằng IME trên Native
- **THEN** không mất dấu hoặc nhân đôi ký tự; p95 độ trễ nhập không quá 25ms trên cấu hình tham chiếu trong TECHNICAL.

### Requirement: Định dạng theo vùng
Ứng dụng SHALL hỗ trợ định dạng ký tự, đoạn, bullet, đánh số, căn lề, khoảng cách và autofit; thay đổi MUST chỉ tác động phạm vi đã chọn và hoàn tác được.

#### Scenario: Chữ có nhiều định dạng
- **WHEN** đổi cỡ chữ của một từ trong đoạn có chữ đậm và nghiêng
- **THEN** phần còn lại giữ định dạng sau hoàn tác, làm lại và lưu mở lại PPTX.

### Requirement: Font và hướng chữ
Ứng dụng MUST thông báo font thay thế; chữ dọc, RTL, nhiều cột và WordArt SHALL có trạng thái hỗ trợ riêng khi chưa tái hiện đầy đủ.

#### Scenario: Thiếu font
- **WHEN** mở tài liệu dùng font không cài
- **THEN** hiển thị cảnh báo font thay thế và giữ tên font gốc trong tài liệu.
