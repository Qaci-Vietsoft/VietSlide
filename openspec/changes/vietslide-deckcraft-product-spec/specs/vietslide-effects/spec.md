# Spec Delta

## Purpose

Quy định chuyển cảnh và hoạt ảnh đối tượng có thể chỉnh sửa, phát lại ổn định và giữ thông tin khi lưu, thay vì chỉ cung cấp nút chọn hiệu ứng.

## ADDED Requirements

### Requirement: VS-FX-01 Chuyển cảnh slide
Ứng dụng SHALL cho phép chọn không chuyển cảnh hoặc Fade, chỉnh thời lượng, xem trước và áp dụng cho một hoặc tất cả slide. Thao tác áp dụng tất cả MUST hoàn tác được trong một bước và lưu/mở lại đúng cấu hình.

#### Scenario: Áp dụng Fade cho cả bài
- **WHEN** bài có ba slide được áp dụng Fade thời lượng 500 ms cho tất cả rồi lưu/mở lại
- **THEN** cả ba giữ cấu hình đó; Undo của thao tác áp dụng khôi phục cấu hình trước khi áp dụng.

### Requirement: VS-FX-02 Timeline hoạt ảnh đối tượng
Ứng dụng SHALL hỗ trợ tối thiểu hiệu ứng xuất hiện Fade cho đối tượng, chỉnh thứ tự, thời lượng, độ trễ và trigger On Click, With Previous, After Previous. Phiên phát mới MUST khởi tạo lại trạng thái hoạt ảnh và không sửa nội dung tài liệu.

#### Scenario: Phát theo thứ tự và trigger
- **WHEN** A chạy On Click trong 500 ms, B chạy With Previous trễ 100 ms và C chạy After Previous sau B
- **THEN** một lần bấm khởi động A và lịch B; C bắt đầu sau khi B kết thúc; mở phiên mới cho cùng kết quả theo đồng hồ phiên.

### Requirement: VS-FX-03 Cấu hình không hợp lệ và hiệu ứng chưa hỗ trợ
Thời lượng MUST hữu hạn và lớn hơn 0; độ trễ MUST hữu hạn và không âm. Cấu hình vi phạm MUST bị từ chối mà không đổi tài liệu. Hiệu ứng nhập từ file chưa hỗ trợ MUST được cảnh báo; ứng dụng MUST không âm thầm thay bằng hiệu ứng khác khi lưu.

#### Scenario: Thời lượng âm
- **WHEN** nhập thời lượng -100 ms
- **THEN** báo lỗi, giữ cấu hình cũ và không thêm thao tác vào lịch sử Undo.

#### Scenario: Nhập hiệu ứng ngoài phạm vi
- **WHEN** mở PPTX có hiệu ứng chưa phát được
- **THEN** hiển thị giới hạn, giữ dữ liệu nếu có khả năng bảo toàn; nếu không, yêu cầu xác nhận lưu bản sao kèm cảnh báo mất hiệu ứng.
