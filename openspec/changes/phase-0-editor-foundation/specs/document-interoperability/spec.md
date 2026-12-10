# Spec Delta

## Purpose

Trao đổi bài thuyết trình PPTX với phạm vi được kiểm chứng và giữ bản gốc an toàn, bao gồm nội dung chưa hỗ trợ được bảo toàn khi sửa vùng khác.

## ADDED Requirements

### Requirement: Round trip subset PPTX
Hệ thống SHALL đọc, hiển thị, sửa và ghi slide 16:9 có text tiếng Việt, ảnh PNG/JPEG và hình chữ nhật; không công bố hỗ trợ mọi file PowerPoint.

#### Scenario: Tạo và mở bằng PowerPoint
- **WHEN** tạo deck subset, sửa chữ và vị trí ảnh rồi lưu PPTX
- **THEN** PowerPoint mở không hỏi repair; text, thứ tự đối tượng và vị trí theo fixture được giữ trong sai số dưới 2 đơn vị logic, ngắt dòng được ghi nhận khi có khác biệt font.

### Requirement: Bảo toàn nội dung và tài nguyên chưa hiểu
Hệ thống MUST giữ nội dung XML chưa sửa và toàn bộ tài nguyên được nội dung đó tham chiếu; không xóa tài nguyên chỉ vì editor không hiểu đối tượng sở hữu.

#### Scenario: Sửa text bên cạnh đối tượng chưa hỗ trợ
- **WHEN** file có extension và đối tượng chưa hỗ trợ dùng media riêng hoặc media chung, người dùng chỉ sửa text hỗ trợ
- **THEN** lưu lại giữ extension, đối tượng và media; không có relationship trỏ đến part thiếu.

#### Scenario: Không bảo toàn được
- **WHEN** thay đổi không thể giữ phần chưa hỗ trợ một cách hợp lệ
- **THEN** hệ thống không tự ghi đè bản gốc và cho chọn hủy hoặc lưu bản sao với danh sách mất tính năng rõ ràng.

### Requirement: Ghi file lỗi không làm mất bản gốc
Hệ thống SHALL chỉ thay thế file đích sau khi dữ liệu mới đã ghi hoàn chỉnh; lỗi ghi, sync hoặc replace giữ bản gốc và dữ liệu phục hồi khả dụng, không báo lưu thành công.

#### Scenario: File đích bị khóa
- **WHEN** hệ điều hành từ chối thay thế file đang bị khóa
- **THEN** bản gốc giữ nguyên, trạng thái chưa lưu còn nguyên và lỗi được hiển thị; file tạm hoàn chỉnh có thể phục hồi.

#### Scenario: Hết dung lượng khi ghi
- **WHEN** ghi file tạm thất bại giữa chừng do hết dung lượng
- **THEN** bản gốc không đổi và file tạm không hoàn chỉnh không được coi là bản phục hồi hợp lệ.

### Requirement: Tài nguyên còn dùng không bị thu hồi
Hệ thống SHALL giữ tài nguyên còn được tài liệu, lịch sử hoàn tác, nội dung bảo toàn hoặc snapshot đang lưu tham chiếu; file xuất chỉ loại phần không còn dùng trong kết quả xuất.

#### Scenario: Xóa ảnh rồi hoàn tác
- **WHEN** ảnh bị xóa nhưng bước xóa còn trong Undo, trong lúc đó một snapshot đang được lưu
- **THEN** Undo và snapshot vẫn lấy được đầy đủ binary, không bị GC xóa mất.

### Requirement: Đo mở và lưu riêng
Hệ thống SHALL đo mở đến frame đầu với mục tiêu <=1.5 giây trên fixture 30 slide; thời gian nạp toàn bộ và thời gian lưu hoàn tất được báo cáo riêng, chưa dùng cùng ngưỡng 1.5 giây.

#### Scenario: Mở nhanh nhưng lưu chậm
- **WHEN** mở đạt mục tiêu còn lưu mất lâu hơn 1.5 giây
- **THEN** báo đúng hai số đo, không coi lưu vi phạm ngưỡng chưa được chốt.

Ví dụ kết quả kiểm thử: `{"fixture":"basic-v1.pptx","repairPrompt":false,"missingParts":[],"unsupportedPreserved":true}`; chỉ ghi các giá trị này sau khi đã đo và kiểm tra.
