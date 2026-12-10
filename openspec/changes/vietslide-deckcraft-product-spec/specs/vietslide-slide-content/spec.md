# Spec Delta

## Purpose

Quy định nội dung chỉnh sửa được trên slide và các phép biến đổi đối tượng, bao gồm tiếng Việt, dữ liệu bảng/biểu đồ và hành vi hoàn tác.

## ADDED Requirements

### Requirement: VS-CONTENT-01 Nội dung và hình học đối tượng
Ứng dụng SHALL chèn/sửa chữ, ảnh và hình; chọn, kéo, đổi kích thước, xoay, căn chỉnh và sắp lớp theo tọa độ slide độc lập zoom. Giá trị không hữu hạn hoặc kích thước không dương MUST bị từ chối mà không đổi tài liệu hoặc history.

#### Scenario: Di chuyển ở hai mức zoom
- **WHEN** di chuyển cùng một khoảng cách theo đơn vị slide tại zoom 100% và 150%
- **THEN** vị trí cuối tương đương, Undo phục hồi hình học và PDF không phụ thuộc zoom editor.

#### Scenario: Kích thước không hợp lệ
- **WHEN** nhập dữ liệu thử `{"width":-1,"height":180}` vào thuộc tính hình
- **THEN** báo giá trị không hợp lệ, đối tượng và số bước Undo không thay đổi.

### Requirement: VS-CONTENT-02 Soạn và định dạng tiếng Việt
Editor SHALL hỗ trợ caret, vùng chọn, clipboard và IME tiếng Việt. Chữ đang gõ chưa xác nhận MUST không trở thành nội dung lưu. Font/cỡ/đậm/nghiêng/gạch chân/màu SHALL áp dụng vùng chọn; khi chỉ chọn hộp chữ thì áp dụng toàn hộp; khi chỉ có caret thì áp dụng nội dung nhập tiếp.

#### Scenario: Định dạng một từ
- **WHEN** chọn một từ trong đoạn có nhiều kiểu chữ và bật nghiêng
- **THEN** chỉ vùng chọn thay đổi, phần còn lại giữ kiểu và Undo/Redo cùng lưu–mở lại PPTX giữ đúng phạm vi.

#### Scenario: Hủy IME
- **WHEN** nhập “Bài thuyết trình tiếng Việt”, xác nhận một phần rồi hủy phần preedit còn lại
- **THEN** giữ nguyên phần đã xác nhận, không nhân đôi ký tự và không lưu phần preedit.

### Requirement: VS-CONTENT-03 Nhóm và clipboard độc lập
Ứng dụng SHALL chọn nhiều, nhóm/bỏ nhóm lồng và căn/phân bố các đối tượng. Bỏ nhóm đã xoay MUST giữ vị trí các góc trong sai số 0,1 đơn vị slide. Copy/paste hoặc nhân bản MUST tạo định danh độc lập, giữ tài nguyên và cho phép hoàn tác một thao tác.

#### Scenario: Bỏ nhóm đã xoay
- **WHEN** bỏ một nhóm lồng có ảnh và hình đang xoay
- **THEN** vị trí bốn góc của từng đối tượng không lệch quá 0,1 đơn vị slide và Undo khôi phục nhóm.

#### Scenario: Dán ảnh sang tài liệu khác
- **WHEN** copy ảnh từ bài A, chuyển sang B rồi paste và xóa ảnh nguồn trong A
- **THEN** ảnh ở B vẫn hiển thị/lưu–mở lại được, không trùng định danh với đối tượng sẵn có và Undo chỉ bỏ lần paste.

### Requirement: VS-CONTENT-04 Bảng và biểu đồ chỉnh sửa được
Bảng SHALL cho sửa ô và cấu trúc hàng/cột; biểu đồ cột, đường và tròn SHALL giữ dữ liệu có thể sửa, không thay bằng ảnh chụp. Thay dữ liệu MUST cập nhật hình, Undo và lưu–mở lại; dữ liệu không hợp lệ MUST được báo trước khi thay tài liệu.

#### Scenario: Sửa giá trị biểu đồ
- **WHEN** đổi dữ liệu thử từ 10 thành 20 với `{"categories":["Q1"],"series":[{"name":"A","values":[20]}]}`
- **THEN** hình biểu đồ và tệp mở lại cùng phản ánh 20, còn Undo phục hồi 10.

#### Scenario: Số lượng dữ liệu không khớp
- **WHEN** nhập một category nhưng hai giá trị cho cùng series mà chưa xác định cách ghép
- **THEN** hệ thống yêu cầu dữ liệu hợp lệ, không âm thầm bỏ giá trị và không làm mất dữ liệu biểu đồ trước đó.
