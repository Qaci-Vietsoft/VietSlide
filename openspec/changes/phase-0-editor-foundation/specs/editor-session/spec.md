# Spec Delta

## Purpose

Quản lý phiên tài liệu và các thay đổi editor tối thiểu để người dùng kiểm chứng tạo, sửa, hoàn tác mà không mất dữ liệu trong RAM.

## ADDED Requirements

### Requirement: Tạo và quản lý slide tối thiểu
Hệ thống SHALL tạo bài mới với một slide Blank tỉ lệ 16:9, một Master và một theme; cho thêm, nhân bản và xóa slide nhưng luôn giữ ít nhất một slide.

#### Scenario: Tạo và nhân bản
- **WHEN** người dùng tạo bài mới rồi nhân bản slide
- **THEN** bài có hai slide với ID khác nhau, cùng nội dung hiển thị; mọi ID đối tượng trong bản sao là mới và asset được dùng chung.

#### Scenario: Xóa hết slide bị từ chối
- **WHEN** người dùng yêu cầu xóa toàn bộ slide
- **THEN** hệ thống từ chối toàn bộ, giữ tài liệu, lựa chọn, revision và lịch sử trước lệnh.

### Requirement: Sửa đối tượng tối thiểu
Hệ thống SHALL cho chèn text, PNG/JPEG và hình chữ nhật; chọn một đối tượng, kéo và resize; một thao tác hoàn tất tương ứng một bước hoàn tác.

#### Scenario: Kéo và hủy
- **WHEN** người dùng kéo hình rồi nhấn Escape trước khi nhả chuột
- **THEN** đối tượng về trạng thái trước khi kéo, không tăng revision hay tạo bước Undo.

#### Scenario: Kéo và hoàn tác
- **WHEN** người dùng kéo ảnh rồi nhả chuột và Undo
- **THEN** một lần Undo khôi phục hình học và lựa chọn trước kéo, Redo khôi phục trạng thái sau kéo.

### Requirement: Lệnh thất bại không đổi state
Hệ thống MUST kiểm tra dữ liệu trước khi áp dụng; tham chiếu không tồn tại, số không hữu hạn hoặc kích thước không dương SHALL bị từ chối mà không ghi nửa vời.

#### Scenario: Dữ liệu lỗi
- **WHEN** yêu cầu resize mang width bằng 0 hoặc tham chiếu ID đã xóa
- **THEN** trả lỗi có thể hiểu, giữ nguyên model, revision, dirty và lịch sử.

### Requirement: Revision và trạng thái chưa lưu
Hệ thống SHALL tăng revision đơn điệu cho thay đổi đã commit, Undo và Redo; chỉ đánh dấu đã lưu cho đúng snapshot hiện tại đã ghi thành công.

#### Scenario: Sửa trong lúc lưu
- **WHEN** revision 5 đang lưu và người dùng tạo revision 6 trước khi ghi xong
- **THEN** kết quả lưu revision 5 không xóa trạng thái chưa lưu của revision 6.

### Requirement: Phạm vi đo thử editor
Hệ thống SHALL báo cáo p95 frame time trên release build và fixture cố định; mục tiêu kéo/resize là <=16.7ms/frame, kèm cấu hình, số lượt và trạng thái đạt hoặc chưa đạt.

#### Scenario: Chưa có bằng chứng
- **WHEN** fixture hoặc máy tham chiếu chưa được đo
- **THEN** kết quả được ghi chưa kiểm chứng, không tự công bố đạt hiệu năng.

Ví dụ dữ liệu kiểm chứng: `{"slideSize":"16:9","slides":[{"id":1,"layoutId":"blank","elements":[]}]}`. Đây là ví dụ trao đổi, không bắt buộc tên field nội bộ.
