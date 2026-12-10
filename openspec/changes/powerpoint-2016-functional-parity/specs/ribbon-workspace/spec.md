## Purpose
Quy định không gian làm việc quen thuộc theo PowerPoint 2016 Windows, với trạng thái lệnh phản ánh đúng khả năng thực tế.

## ADDED Requirements

### Requirement: Ribbon theo ngữ cảnh
Ứng dụng SHALL cung cấp File, Home, Insert, Design, Transitions, Animations, Slide Show, Review và View; lệnh chưa hỗ trợ MUST hiển thị lý do và không báo thành công giả.

#### Scenario: Chọn đối tượng
- **WHEN** người dùng chọn ảnh rồi chọn hộp chữ
- **THEN** nhóm công cụ và trạng thái khả dụng cập nhật theo loại đối tượng.

### Requirement: Mở đầu và điều hướng tài liệu
Ứng dụng SHALL có tạo mới, chọn mẫu, mở tệp, danh sách gần đây và danh sách slide; đóng tài liệu chưa lưu MUST cho phép lưu, bỏ thay đổi hoặc hủy.

#### Scenario: Hủy đóng
- **WHEN** người dùng hủy đóng tài liệu đang sửa
- **THEN** tài liệu, slide đang chọn và thay đổi chưa lưu được giữ nguyên.

### Requirement: Trạng thái không gian làm việc
Ứng dụng SHALL hiển thị slide hiện tại, tổng số slide, zoom và chế độ xem; thiết lập giao diện MUST không làm bẩn nội dung tài liệu.

#### Scenario: Đổi zoom
- **WHEN** zoom đổi từ 100% sang 150%
- **THEN** kích thước mô hình không đổi và trạng thái chưa lưu không đổi.
