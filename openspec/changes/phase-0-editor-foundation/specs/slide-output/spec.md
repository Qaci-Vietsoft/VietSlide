# Spec Delta

## Purpose

Hiển thị và xuất slide theo cùng bố cục để người dùng không gặp chữ xuống dòng hoặc hình lệch vị trí khi chuyển từ editor sang PDF.

## ADDED Requirements

### Requirement: PDF nhất quán với bố cục màn hình
Hệ thống SHALL xuất subset text, ảnh và hình chữ nhật với cùng font, ngắt dòng, vị trí và clipping như màn hình; sai lệch hình học dưới 2 đơn vị logic slide.

#### Scenario: So sánh PDF và editor
- **WHEN** xuất slide tiếng Việt 16:9 và raster PDF về 1920x1080 với cùng font fixture
- **THEN** các dòng text khớp và vị trí glyph/hình lệch dưới 2 đơn vị logic; khác biệt anti-aliasing không bị coi là lỗi layout.

### Requirement: Xuất PDF không cần cửa sổ GPU
Hệ thống SHALL xuất PDF từ tài liệu hợp lệ mà không yêu cầu mở cửa sổ editor hay tạo GPU device.

#### Scenario: Xuất trong môi trường không có cửa sổ
- **WHEN** bài subset được xuất từ test/harness không khởi tạo màn hình
- **THEN** PDF được tạo và đọc lại được với text tiếng Việt cùng ảnh/hình đúng vị trí.

### Requirement: Lỗi font không được thành công giả
Hệ thống MUST báo font thiếu hoặc không chuẩn bị được khi xuất; không âm thầm bỏ chữ rồi báo thành công.

#### Scenario: Font không dùng được
- **WHEN** font cần thiết không nạp/nhúng được
- **THEN** trả lỗi rõ, không ghi đè PDF hợp lệ cũ bằng kết quả thiếu chữ.

### Requirement: Hiệu năng xuất được đo riêng
Hệ thống SHALL báo thời gian xuất fixture 30 slide trên máy ghi rõ cấu hình; mục tiêu <=5 giây và kết quả chưa chạy phải ghi chưa kiểm chứng.

#### Scenario: Báo cáo lần chạy
- **WHEN** chạy benchmark PDF
- **THEN** báo fixture hash, release build, font, số lượt, thời gian và sai lệch hình học thay vì chỉ một ảnh đẹp.

Ví dụ báo cáo tọa độ: `{"referenceSize":[1920,1080],"maxGeometryError":1.2,"lineBreaksMatch":true}`; số liệu trong ví dụ không phải kết quả đã chạy.
