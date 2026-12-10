## Purpose
Quy định phiên trình chiếu và trình tự hiệu ứng để màn hình khán giả đồng bộ với thao tác của người thuyết trình.

## ADDED Requirements

### Requirement: Phiên trình chiếu
Ứng dụng SHALL trình chiếu từ đầu hoặc slide hiện tại, bỏ qua slide ẩn khi đi tuần tự và kết thúc bằng Escape; Presenter MUST hiển thị ghi chú, slide kế tiếp và đồng hồ trên màn hình riêng khi nền tảng hỗ trợ.

#### Scenario: Điều hướng từ Presenter
- **WHEN** chuyển slide trên Presenter
- **THEN** màn hình khán giả cập nhật trong 33ms Native hoặc 100ms WASM theo cấu hình tham chiếu; thiếu màn hình phụ được báo rõ.

### Requirement: Timeline hiệu ứng
Ứng dụng SHALL quản lý thứ tự, thời lượng, độ trễ và kích hoạt của chuyển cảnh và hoạt ảnh; xem trước MUST không sửa dữ liệu gốc.

#### Scenario: Chuỗi kích hoạt
- **WHEN** phát chuỗi gồm On Click, With Previous và After Previous
- **THEN** thứ tự và mốc bắt đầu tuân theo cấu hình, còn phát lại bắt đầu từ trạng thái ban đầu.

### Requirement: Hiệu ứng không hỗ trợ
Ứng dụng MUST báo tên hiệu ứng chưa phát được và giữ dữ liệu gốc khi lưu; ảnh tĩnh thay thế MUST không được báo là phát đầy đủ.

#### Scenario: Mở hiệu ứng lạ
- **WHEN** PPTX chứa hiệu ứng ngoài danh sách hỗ trợ
- **THEN** người dùng thấy cảnh báo và nội dung slide vẫn mở được.
