# Spec Delta

## Purpose

Quy định phiên trình chiếu và màn hình người thuyết trình để điều hướng đúng thứ tự, không lộ ghi chú lên màn hình khán giả và kết thúc được bằng bàn phím.

## ADDED Requirements

### Requirement: VS-SHOW-01 Bắt đầu và kết thúc trình chiếu
Ứng dụng SHALL trình chiếu từ đầu hoặc slide hiện tại, hỗ trợ toàn màn hình và kết thúc bằng Escape. Bắt đầu từ đầu MUST chọn slide không ẩn đầu tiên; nếu tất cả đều ẩn MUST báo rõ và không mở phiên không hợp lệ. Trình chiếu MUST không làm bẩn tài liệu.

#### Scenario: Trình chiếu từ trang đang chọn
- **WHEN** chọn slide 3 và yêu cầu trình chiếu từ slide hiện tại
- **THEN** màn hình khán giả mở đúng slide 3; Escape kết thúc và trở về bài đang sửa mà không đổi nội dung.

#### Scenario: Tất cả trang bị ẩn
- **WHEN** yêu cầu trình chiếu từ đầu trong bài không có slide hiện
- **THEN** báo cần hiện ít nhất một slide, không mở phiên rỗng hoặc gây lỗi.

### Requirement: VS-SHOW-02 Điều hướng và slide ẩn
Điều hướng tuần tự SHALL bỏ qua slide ẩn và không truy cập ngoài biên. Yêu cầu mở trực tiếp slide hiện tại SHALL cho phép xem slide ẩn đó; việc này MUST không thay trạng thái ẩn hoặc thứ tự của bài.

#### Scenario: Bỏ qua trang giữa
- **WHEN** trình chiếu bài có trạng thái `[hiện, ẩn, hiện]`, đi Tiếp từ trang đầu rồi Trước
- **THEN** thứ tự hiển thị là trang 1 → 3 → 1, không hiện trang 2 và không sửa tài liệu.

### Requirement: VS-SHOW-03 Presenter và ghi chú
Presenter SHALL hiển thị slide hiện tại, slide kế tiếp, ghi chú, đồng hồ và thời gian đã trình bày. Trên Windows có hai màn hình, người dùng SHALL chọn màn hình khán giả riêng. Khi không có màn hình phụ, hệ thống MUST báo hoặc dùng chế độ thay thế rõ ràng; ghi chú MUST không tự xuất hiện lên audience.

#### Scenario: Hai màn hình
- **WHEN** chọn màn hình phụ cho audience và chuyển slide từ Presenter
- **THEN** audience cập nhật đúng slide, Presenter cập nhật ghi chú/slide kế tiếp, và audience không chứa giao diện ghi chú.

#### Scenario: Không có màn hình phụ
- **WHEN** yêu cầu Presenter riêng trên máy chỉ có một màn hình
- **THEN** người dùng được thông báo chế độ khả dụng, có thể tiếp tục hoặc hủy mà không mất nội dung.
