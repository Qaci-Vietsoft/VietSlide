## Purpose
Quy định tổ chức bộ slide và kế thừa định dạng để thay đổi thiết kế nhất quán mà vẫn giữ nội dung riêng.

## ADDED Requirements

### Requirement: Quản lý slide
Ứng dụng SHALL hỗ trợ thêm, nhân bản, xóa, đổi thứ tự, ẩn slide và chia section; mỗi thao tác sửa MUST hoàn tác được một bước.

#### Scenario: Nhân bản
- **WHEN** nhân bản slide có nhóm và ảnh
- **THEN** slide mới có định danh riêng, nội dung tương đương và dùng tài nguyên hợp lệ sau khi xóa bản gốc.

### Requirement: Kế thừa thiết kế
Ứng dụng SHALL áp dụng định dạng theo theme, master, layout rồi ghi đè riêng; reset layout MUST giữ nội dung và khôi phục thuộc tính do layout quản lý.

#### Scenario: Đổi màu theme
- **WHEN** màu chủ đạo đổi
- **THEN** đối tượng liên kết màu theme cập nhật, đối tượng có màu cố định giữ nguyên.

### Requirement: Placeholder và kích thước
Ứng dụng SHALL ghép placeholder theo chỉ số và vai trò, hỗ trợ kích thước slide tùy chỉnh; đổi kích thước MUST cho chọn cách co nội dung trước khi áp dụng.

#### Scenario: Layout không có ô tương ứng
- **WHEN** đổi sang layout thiếu placeholder đang chứa chữ
- **THEN** nội dung được giữ dưới dạng đối tượng tự do và không bị mất sau lưu mở lại.
