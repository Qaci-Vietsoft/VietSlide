## Purpose
Quy định chèn và phát nội dung đa phương tiện cùng cách ghi và xuất bài trình chiếu trên từng nền tảng.

## ADDED Requirements

### Requirement: Điều khiển media
Ứng dụng SHALL hỗ trợ vị trí, kích thước, âm lượng, điểm bắt đầu và kết thúc, tự phát và lặp cho định dạng đã công bố; codec không hỗ trợ MUST được báo trước khi phát.

#### Scenario: Không có decoder
- **WHEN** mở video có codec chưa hỗ trợ
- **THEN** hiển thị poster và lỗi có nguyên nhân, giữ tài nguyên gốc khi lưu.

### Requirement: Ghi và xuất
Ứng dụng SHALL ghi lời thuyết trình và timing sau khi được cấp quyền; xuất video MUST dùng timing xác định, hỗ trợ hủy và chỉ báo thành công sau khi tệp hoàn tất.

#### Scenario: Hủy xuất
- **WHEN** người dùng hủy xuất khi đang mã hóa
- **THEN** tài liệu đang mở không đổi và tệp xuất dở không thay thế tệp đích hoàn chỉnh.

### Requirement: Khả năng theo nền tảng
Ứng dụng MUST công bố riêng định dạng Native và WASM; từ chối quyền micro hoặc thiếu encoder MUST không gây treo và không tự gửi media lên dịch vụ ngoài.

#### Scenario: Từ chối micro
- **WHEN** người dùng từ chối quyền ghi âm
- **THEN** phiên ghi không bắt đầu và nội dung cũ được giữ nguyên.
