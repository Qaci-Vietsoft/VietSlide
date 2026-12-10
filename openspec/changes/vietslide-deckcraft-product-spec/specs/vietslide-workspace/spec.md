# Spec Delta

## Purpose

Quy định không gian làm việc để người dùng tạo/mở bài, tìm công cụ phù hợp và thao tác trên slide mà không mất thay đổi chưa lưu.

## ADDED Requirements

### Requirement: VS-UI-01 Khởi tạo và mở tài liệu
Ứng dụng SHALL có bài mới, thư viện mẫu, mở tệp và danh sách gần đây. Bài mới MUST có ít nhất một slide hợp lệ; tạo từ mẫu MUST tạo bản độc lập, không sửa mẫu gốc. Mở tệp thất bại MUST giữ nguyên tài liệu đang làm việc.

#### Scenario: Tạo từ mẫu
- **WHEN** chọn một mẫu có nhiều slide và sửa tiêu đề trong bài mới
- **THEN** bài mới thay đổi, còn dữ liệu và tệp mẫu gốc không đổi.

#### Scenario: Tệp hỏng
- **WHEN** mở tệp có package hoặc dữ liệu không hợp lệ
- **THEN** hệ thống báo lỗi có nguyên nhân, tài liệu và lựa chọn hiện tại vẫn được giữ.

### Requirement: VS-UI-02 Ribbon theo ngữ cảnh và trạng thái thu gọn
Ribbon SHALL cung cấp File, Home, Insert, Draw, Design, Transitions, Animations, Slide Show, Record, Review và View. Lệnh không khả dụng MUST hiển thị lý do. Trạng thái thu gọn MUST có cách mở lại được chỉ dẫn rõ; không được thể hiện như công cụ đã bị xóa.

#### Scenario: Ribbon đang thu gọn
- **WHEN** dùng thao tác mở rộng Ribbon đã được giao diện chỉ dẫn
- **THEN** nhóm công cụ của tab đang chọn hiện trở lại và nội dung tài liệu không bị đánh dấu đã sửa.

#### Scenario: Lệnh chưa được hỗ trợ
- **WHEN** chọn tab hoặc lệnh ngoài khả năng hiện tại của nền tảng
- **THEN** lệnh bị vô hiệu hóa kèm lý do hoặc trả thông báo chưa hỗ trợ, không báo thực hiện thành công.

### Requirement: VS-UI-03 Không gian soạn thảo và thay đổi chưa lưu
Workspace SHALL có thumbnail, canvas, trạng thái slide và zoom. Đổi zoom hoặc mở/đóng ngăn công cụ MUST không sửa tài liệu. Ngăn định dạng bên phải MUST không tự mở chỉ vì chọn đối tượng. Khi rời tài liệu chưa lưu, hệ thống MUST cho lưu, bỏ thay đổi hoặc hủy.

#### Scenario: Chọn đối tượng và đổi zoom
- **WHEN** chọn hình rồi đổi zoom từ 100% sang 150%
- **THEN** ngăn định dạng không tự bật, hình học và trạng thái đã sửa của tài liệu không đổi do các thao tác giao diện này.

#### Scenario: Hủy rời tài liệu
- **WHEN** có thay đổi chưa lưu và chọn Hủy trong xác nhận đóng/tạo/mở bài khác
- **THEN** tài liệu, slide đang chọn và thay đổi chưa lưu còn nguyên.
