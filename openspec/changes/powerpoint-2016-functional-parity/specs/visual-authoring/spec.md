## Purpose
Quy định tạo và chỉnh sửa các đối tượng trực quan trên slide, bao gồm quan hệ nhóm và dữ liệu nội dung có thể sửa lại.

## ADDED Requirements

### Requirement: Biến đổi đối tượng
Ứng dụng SHALL hỗ trợ chọn nhiều, kéo, đổi kích thước, xoay, căn chỉnh, phân bố, nhóm và thứ tự lớp; nhóm lồng MUST giữ tọa độ hiển thị khi nhóm hoặc bỏ nhóm.

#### Scenario: Nhóm đã xoay
- **WHEN** bỏ nhóm chứa ảnh và hình trong một nhóm đã xoay
- **THEN** vị trí bốn góc của từng đối tượng không đổi quá 0.1 đơn vị slide và một lần Undo khôi phục nhóm.

### Requirement: Nội dung trực quan có cấu trúc
Ứng dụng SHALL hỗ trợ ảnh, hình, bảng và biểu đồ chỉnh sửa được; sơ đồ, công thức, đường nối và hiệu ứng ảnh MUST được đánh dấu theo mức hỗ trợ thay vì coi ảnh chụp là nội dung chỉnh sửa tương đương.

#### Scenario: Sửa biểu đồ
- **WHEN** thay giá trị dữ liệu biểu đồ từ 10 thành 20
- **THEN** hình vẽ và dữ liệu lưu mở lại cùng phản ánh 20, còn Undo khôi phục 10.

### Requirement: Hình học và hiệu năng
Ứng dụng MUST dùng tọa độ slide độc lập zoom; kéo đối tượng SHALL đạt p95 không quá 16.7ms trên bộ 30–50 slide và máy tham chiếu trong TECHNICAL.

#### Scenario: Đổi zoom rồi kéo
- **WHEN** kéo cùng khoảng cách theo đơn vị slide tại hai mức zoom
- **THEN** tọa độ cuối tương đương và việc xuất PDF không phụ thuộc zoom.
