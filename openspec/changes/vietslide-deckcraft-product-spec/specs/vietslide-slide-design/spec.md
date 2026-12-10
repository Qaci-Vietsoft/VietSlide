# Spec Delta

## Purpose

Quy định quản lý trang và kế thừa thiết kế để áp dụng bố cục/chủ đề nhất quán, đồng thời giữ nội dung riêng khi thay đổi bài trình bày.

## ADDED Requirements

### Requirement: VS-SLIDE-01 Quản lý slide và Section
Ứng dụng SHALL thêm, nhân bản, xóa, đổi thứ tự, ẩn/hiện và chia Section. Nhân bản MUST tạo định danh độc lập và giữ tài nguyên hợp lệ; xóa Section MUST cho chọn giữ slide hoặc xóa kèm với xác nhận rõ. Mỗi thao tác sửa MUST hoàn tác được một bước.

#### Scenario: Nhân bản rồi xóa trang gốc
- **WHEN** nhân bản slide có chữ và ảnh rồi xóa trang gốc
- **THEN** slide mới vẫn có nội dung/tài nguyên hợp lệ sau lưu–mở lại; một Undo khôi phục lần xóa.

#### Scenario: Bỏ tên nhóm
- **WHEN** xóa Section với lựa chọn giữ slide
- **THEN** mọi slide trong nhóm còn nguyên và thứ tự hiển thị không đổi.

### Requirement: VS-SLIDE-02 Layout và placeholder không làm mất nội dung
Ứng dụng SHALL áp dụng layout và ghép placeholder theo vai trò/chỉ số. Khi layout mới thiếu ô tương ứng, nội dung MUST được giữ dưới dạng đối tượng tự do. Đổi layout MUST không ghi các gợi ý nhập liệu của editor thành nội dung tài liệu.

#### Scenario: Chuyển sang layout ít ô hơn
- **WHEN** slide có tiêu đề và hai vùng nội dung được chuyển sang layout chỉ có tiêu đề
- **THEN** hai vùng nội dung cũ vẫn còn, Undo phục hồi bố cục trước và lưu–mở lại không mất chữ/ảnh.

### Requirement: VS-SLIDE-03 Kế thừa theme và master
Ứng dụng SHALL quản lý theme/master/layout và ghi đè riêng theo thứ tự theme → master → layout → slide/đối tượng. Thay đổi thuộc tính kế thừa SHALL cập nhật các đối tượng liên kết; thuộc tính đã ghi đè riêng MUST giữ nguyên.

#### Scenario: Đổi màu chủ đề
- **WHEN** đổi màu chủ đạo của theme trong bài có một hình theo theme và một hình đã tô màu cố định
- **THEN** hình theo theme cập nhật, hình tô riêng giữ màu và một Undo khôi phục thay đổi.

### Requirement: VS-SLIDE-04 Reset bố cục
Reset SHALL khôi phục các thuộc tính hình học và định dạng do layout/master quản lý cho placeholder, giữ nội dung đã nhập và không tự xóa đối tượng tự do. Thao tác MUST hoàn tác được và giữ đúng sau lưu–mở lại.

#### Scenario: Reset ô đã kéo lệch
- **WHEN** sửa nội dung tiêu đề, kéo ô sang vị trí khác rồi Reset
- **THEN** ô trở về vị trí/kiểu của layout, chữ đã nhập còn nguyên và đối tượng tự do không bị thay đổi.
