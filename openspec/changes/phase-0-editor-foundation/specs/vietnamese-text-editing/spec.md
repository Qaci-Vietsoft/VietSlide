# Spec Delta

## Purpose

Cho phép soạn thảo tiếng Việt trong hộp text, quản lý chuỗi đang ghép dấu và phục hồi nội dung đã xác nhận mà không mất ký tự.

## ADDED Requirements

### Requirement: Soạn thảo tiếng Việt không mất nội dung
Hệ thống SHALL hỗ trợ nhập, chọn, thay thế, xóa và copy/paste text tiếng Việt; không lặp ký tự, nhảy con trỏ hay cắt dấu kết hợp khi xóa một cụm ký tự.

#### Scenario: Bộ gõ Windows
- **WHEN** nhập và sửa giữa câu với UniKey và EVKey, mỗi bộ gõ lần lượt dùng Telex và VNI
- **THEN** chuỗi cuối khớp fixture gồm ă â đ ê ô ơ ư và sáu thanh; vùng chọn và con trỏ đúng sau paste, Backspace, Home/End và phím mũi tên.

#### Scenario: Chuỗi dấu kết hợp
- **WHEN** xóa một cụm ký tự tiếng Việt dạng Unicode phân tách dấu
- **THEN** một lần xóa không để lại dấu mồ côi hay UTF-8 không hợp lệ.

### Requirement: Preedit tách khỏi nội dung đã xác nhận
Hệ thống SHALL hiển thị chuỗi đang ghép dấu tạm thời, chỉ đưa nội dung đã commit vào tài liệu; một IME commit là giao dịch không bị chia theo từng ký tự.

#### Scenario: Hủy composition
- **WHEN** bộ nhập liệu hủy chuỗi preedit
- **THEN** tài liệu và lịch sử không chứa chuỗi preedit đó, không mất text đã commit trước đó.

### Requirement: Text được autosave khi đang focus
Hệ thống SHALL cập nhật tài liệu và trạng thái chưa lưu ngay khi text được commit, độc lập việc gộp Undo; snapshot recovery MUST chứa nội dung đã commit dù focus chưa rời hộp chữ.

#### Scenario: Autosave giữa lúc gõ
- **WHEN** người dùng commit câu "Báo cáo quý 4" rồi autosave chạy khi vẫn đang sửa hộp chữ
- **THEN** khôi phục snapshot có đúng câu đó, không chứa preedit đang dang dở.

### Requirement: Hoàn tác text có ranh giới
Hệ thống SHALL gộp các lần gõ cùng editor cách nhau không quá 500ms thành một mục Undo; đổi selection/focus, paste, đổi định dạng hoặc thao tác khác đóng nhóm.

#### Scenario: Paste là bước độc lập
- **WHEN** người dùng gõ một từ rồi dán một câu
- **THEN** một Undo bỏ câu đã dán nhưng giữ từ đã gõ.

### Requirement: Ghi bằng chứng nền tảng và độ trễ
Hệ thống SHALL đo p95 từ sự kiện text commit đến frame hiển thị, mục tiêu <=25ms trên máy fixture; macOS và WASM có kết quả kiểm thử riêng trước khi công bố hỗ trợ.

#### Scenario: Chưa có máy macOS
- **WHEN** mới kiểm chứng Windows nhưng chưa chạy macOS
- **THEN** báo Windows theo kết quả thực, macOS là chưa kiểm chứng, không đóng gate IME đa nền tảng.

Ví dụ dữ liệu kỳ vọng: `{"text":"Tiếng Việt: ă â đ ê ô ơ ư","preeditSaved":false}`. Bộ test phải có Unicode NFC và dạng dấu kết hợp.
