# Spec Delta

## Purpose

Cung cấp catalog bố cục và theme có nguồn rõ ràng để người dùng và Agent dựng slide chỉnh sửa được, xem trước và giữ được nội dung khi đổi mẫu.

## ADDED Requirements

### Requirement: Catalog phân biệt bố cục và theme

Hệ thống SHALL công bố mỗi layout bằng ID/version ổn định, tên tiếng Việt, loại nội dung, vai trò slot, giới hạn nội dung và thumbnail; mỗi theme có ID riêng cho màu/font. Người dùng và Agent SHALL sử dụng cùng catalog.

#### Scenario: Tra cứu bố cục so sánh
- **WHEN** người dùng hoặc Agent chọn nhu cầu so sánh hai phương án
- **THEN** catalog trả layout phù hợp cùng vai trò các vùng; việc đổi theme không làm mất binding nội dung của layout.
- **AND** bản ghi ví dụ là `{"id":"vs.compare","version":1,"slots":["title","left","right"],"aspect":"16:9"}`; đây là hợp đồng dự kiến, chưa phải command đang có.

### Requirement: Nguồn và giấy phép của mẫu

Mỗi mẫu/tài nguyên được phát hành SHALL có nguồn, revision/hash và giấy phép tương ứng. Hệ thống SHALL không đưa mẫu chưa xác minh quyền phân phối hoặc ảnh/font không rõ nguồn vào catalog phát hành.

#### Scenario: Mẫu tải miễn phí nhưng hạn chế đóng gói
- **WHEN** nguồn chỉ cho dùng trong bài thuyết trình và không cho phân phối nguyên mẫu trong sản phẩm
- **THEN** mẫu không có trong catalog đóng gói; bộ mẫu MIT được giữ thông báo và ghi nhận thay đổi khi áp dụng.

### Requirement: Dựng slide bằng đối tượng chỉnh sửa được

Áp dụng layout SHALL tạo chữ, hình, bảng/biểu đồ tương ứng dưới dạng đối tượng chỉnh sửa được; ảnh chỉ dùng cho nội dung ảnh. Tài sản ảnh SHALL tham chiếu asset đã được người dùng cho phép, không tự đọc path tùy ý.

#### Scenario: Chỉnh slide sau khi áp dụng
- **WHEN** người dùng áp dụng layout thẻ nội dung rồi chọn một tiêu đề
- **THEN** tiêu đề vẫn sửa trực tiếp được; trang không phải một ảnh chụp phẳng và Undo một lần khôi phục trạng thái trước áp dụng.

### Requirement: Bảo toàn nội dung khi đổi layout

Hệ thống SHALL xem trước ánh xạ slot khi đổi layout, bảo toàn nội dung chưa ánh xạ và cảnh báo phần dư. Không được tự xóa, rút gọn, thay số liệu hoặc ghi đè đối tượng khóa để làm nội dung vừa mẫu.

#### Scenario: Hai cột chuyển sang một cột
- **WHEN** layout mới không có đủ slot cho hai khối nội dung đang có
- **THEN** preview nêu phần dư và phương án giữ/tách slide; Apply không làm mất khối thứ hai một cách im lặng.

#### Scenario: Người dùng yêu cầu giữ nguyên văn
- **WHEN** nội dung không vừa và yêu cầu giữ nguyên chữ
- **THEN** ứng dụng đề nghị layout khác hoặc thêm trang; không cắt chữ hay giảm font dưới ngưỡng đọc của theme chỉ để báo thành công.

### Requirement: Mốc phát hành của catalog

Mốc nền SHALL có 8 layout và 3 theme đạt kiểm tra; mốc cuối kế hoạch SHALL có 15 layout và 7 theme. Mẫu lỗi hoặc chưa kiểm chứng SHALL bị loại khỏi danh sách sẵn sàng, không tính vào số lượng hoàn thành.

#### Scenario: Kiểm tra catalog cuối
- **WHEN** nghiệm thu đủ bộ mẫu
- **THEN** có ảnh render của 105 tổ hợp layout/theme với dữ liệu chuẩn, cùng kết quả kiểm tra tiếng Việt/nội dung dài; không tính các biến thể màu là layout mới.

### Requirement: Định dạng và tỷ lệ trang

Catalog nền SHALL hỗ trợ 16:9; tài liệu nhập có tỷ lệ khác SHALL giữ tỷ lệ hiện tại. Nếu mẫu chưa hỗ trợ tỷ lệ đó, ứng dụng SHALL giải thích hoặc cho xem trước phương án chuyển tỷ lệ, không tự kéo giãn.

#### Scenario: Mở bài 4:3
- **WHEN** người dùng chọn mẫu chỉ hỗ trợ 16:9 trong bài 4:3
- **THEN** nội dung gốc không bị biến dạng; hành động chưa hỗ trợ được báo rõ trước Apply.

### Requirement: Khả dụng cục bộ và định dạng xuất

Catalog và việc dựng mẫu SHALL hoạt động không cần API trên Native và trên WASM theo khả năng renderer hiện tại. PPTX SHALL giữ đối tượng chỉnh sửa được; PDF SHALL xuất qua pipeline CPU, không yêu cầu GPU.

#### Scenario: Lưu và mở lại bài mẫu
- **WHEN** bài được dựng từ catalog rồi lưu PPTX và mở lại
- **THEN** nội dung, slot, hình học và theme quan trọng còn đúng trong phạm vi đã nghiệm thu; mọi sai khác font/hiệu ứng được ghi nhận bằng bằng chứng thay vì khẳng định tương thích tuyệt đối.
