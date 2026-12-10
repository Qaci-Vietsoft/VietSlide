# Spec Delta

## Purpose

Quy định mở, lưu và xuất bài dưới định dạng native, PPTX và PDF với khả năng kiểm tra lỗi, bảo toàn dữ liệu và giới hạn tương thích được thông báo rõ ràng.

## ADDED Requirements

### Requirement: VS-IO-01 Mở và lưu native/PPTX
Ứng dụng SHALL mở và lưu định dạng native .deckcraft và PPTX. Việc mở MUST hoàn tất kiểm tra trước khi thay tài liệu đang sửa. Nội dung trong phạm vi được hỗ trợ SHALL giữ thứ tự slide, tiếng Việt, hình học, định dạng và tài nguyên sau vòng lưu/mở lại.

#### Scenario: Vòng lưu hai định dạng
- **WHEN** bài hai slide có chữ tiếng Việt đậm/nghiêng và một ảnh được lưu native, mở lại, xuất PPTX rồi nhập lại
- **THEN** giữ hai slide đúng thứ tự, nội dung chữ, định dạng và ảnh; sai khác hình học không vượt 0,1 đơn vị slide đối với đối tượng đã hỗ trợ.

#### Scenario: File bị hỏng
- **WHEN** mở file thiếu dữ liệu hoặc gói PPTX không hợp lệ khi đang sửa một bài khác
- **THEN** báo lỗi có nguyên nhân, giữ nguyên bài và lịch sử Undo hiện tại.

### Requirement: VS-IO-02 Ghi file và khôi phục an toàn
Lưu MUST dùng cơ chế ghi thay thế an toàn; lỗi ghi MUST giữ nguyên file cũ và trạng thái chưa lưu. Khôi phục tự động SHALL giữ phiên bản có thể đọc và thông báo rõ tài liệu được phục hồi; dữ liệu phục hồi MUST thuộc profile VietSlide riêng.

#### Scenario: Không đủ dung lượng khi lưu
- **WHEN** quá trình ghi file mới thất bại do hết dung lượng
- **THEN** file đích cũ còn đọc được, tài liệu trong RAM vẫn còn thay đổi và người dùng được báo lưu chưa thành công.

#### Scenario: Phục hồi sau dừng bất thường
- **WHEN** ứng dụng dừng sau một lần tạo bản phục hồi thành công
- **THEN** lần mở sau cho phép phục hồi phiên bản đó mà không tự ghi đè bản người dùng đã lưu.

### Requirement: VS-IO-03 Bảo toàn và công bố giới hạn PPTX
Phần OOXML chưa hỗ trợ SHALL được giữ nếu cơ chế bảo toàn cho phép. Khi không thể giữ, ứng dụng MUST cảnh báo các loại nội dung bị ảnh hưởng trước khi ghi và cho phép hủy hoặc lưu bản sao. Không được tuyên bố tương thích hoàn toàn PowerPoint chỉ từ việc mở file thành công.

#### Scenario: File chứa nội dung ngoài phạm vi
- **WHEN** mở bài có hiệu ứng hoặc thành phần chưa hỗ trợ rồi yêu cầu lưu PPTX
- **THEN** thành phần được bảo toàn có kiểm chứng hoặc xuất hiện cảnh báo trước ghi; hủy không đổi file nguồn.

### Requirement: VS-IO-04 Xuất PDF qua bộ render CPU
Ứng dụng SHALL xuất PDF tĩnh bằng bộ render CPU, không phụ thuộc GPU hay chụp ảnh cửa sổ. Mặc định SHALL xuất các slide không ẩn, mỗi slide một trang đúng tỷ lệ. Chữ tiếng Việt, thứ tự lớp và clipping MUST đúng; thiếu font MUST được thông báo. Hủy hoặc lỗi xuất MUST không ghi đè PDF cũ bằng file dở dang.

#### Scenario: PDF hai trang tiếng Việt
- **WHEN** xuất bài có hai slide hiện, một slide ẩn, chữ tiếng Việt và đối tượng bị cắt trong khung
- **THEN** PDF có hai trang theo thứ tự, chữ đọc/trích xuất được, đối tượng được cắt đúng và tỷ lệ trang khớp bài.

#### Scenario: Xuất khi thiếu font
- **WHEN** một font dùng trong bài không có trên máy xuất
- **THEN** báo font thiếu và phương án thay thế trước khi hoàn tất; người dùng có thể hủy mà PDF đích cũ còn nguyên.
