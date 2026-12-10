## Purpose
Quy định cách đánh giá tương thích PowerPoint 2016 Windows và thông báo trung thực khi chức năng hoặc dữ liệu chưa được hỗ trợ.

## ADDED Requirements

### Requirement: Ma trận kiểm chứng
Ứng dụng MUST phân biệt chưa làm, làm một phần, đã kiểm chứng và phụ thuộc ngoài cho từng chức năng; đã kiểm chứng SHALL kèm nền tảng, build đối chiếu và fixture.

#### Scenario: Chỉ có nút giao diện
- **WHEN** một chức năng mới có nút nhưng chưa có hành vi lưu mở lại
- **THEN** chức năng không được đánh dấu hoàn tất.

### Requirement: Bảo toàn nội dung lạ
Ứng dụng MUST giữ nguyên phần OOXML chưa hiểu khi không chỉnh sửa phần đó; nếu không thể giữ an toàn MUST cảnh báo và yêu cầu lưu bản sao có xác nhận mất dữ liệu.

#### Scenario: Macro hoặc OLE
- **WHEN** mở tài liệu có macro hoặc đối tượng OLE
- **THEN** không tự thực thi, báo giới hạn và kiểm tra phần dữ liệu gốc vẫn tồn tại sau lưu bản sao.

### Requirement: Chuẩn đối chiếu
Ứng dụng MUST lấy PowerPoint 2016 Windows làm chuẩn; tính năng chỉ có trong Microsoft 365 hoặc WPS SHALL không tự động được tính là thiếu chức năng chuẩn.

#### Scenario: Báo cáo khả năng
- **WHEN** xuất báo cáo với dữ liệu {"feature":"VBA","platform":"windows","status":"external-runtime"}
- **THEN** báo cáo phân biệt không chạy được VBA với không bảo toàn được macro và không tuyên bố tương thích toàn bộ.
