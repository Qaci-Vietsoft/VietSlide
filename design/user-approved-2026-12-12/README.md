# Mẫu giao diện VietSlide do người dùng cung cấp

Nguồn: bảy ảnh đính kèm trong hội thoại ngày 12/12/2026, được người dùng chọn làm tham chiếu giao diện VietSlide. Bản PNG được giữ nguyên để đối chiếu, không dùng làm texture hay mã nguồn giao diện. Không suy luận giấy phép hoặc tác giả khác ngoài nguồn cung cấp này.

Quyết định đã chốt: giữ bố cục editor hiện tại; áp dụng diện mạo trong các ảnh cho Trang đầu/Tệp, chat AI, cấu hình AI, Bình luận, Định dạng đối tượng và Presenter View. Không đưa số liệu minh họa, tên model, trạng thái kết nối hoặc tính năng chưa hỗ trợ thành dữ liệu thật.

Nguyên tắc triển khai: thẻ trắng, nền sáng nhẹ, viền mảnh, điểm nhấn xanh dương, nút có phân cấp; vẫn hỗ trợ Dark và bàn phím. Các tác vụ tiếp tục qua command hiện có, không thay engine hoặc tự sửa dữ liệu bài trình chiếu khi chỉ mở panel.

## Đối chiếu ảnh

- `01_home.png`: trang tạo bài và xuất/nhúng font.
- `02_chat.png`: thẻ đề xuất, lịch sử và composer.
- `03_ai_settings.png`: thẻ chọn dịch vụ và thiết lập xác thực.
- `04_chat_states.png`: trống, chờ, lỗi, xem trước Trước/Sau. Bản engine hiện tại chờ trọn phản hồi, chưa streaming token.
- `05_comments.png`: bộ lọc, thẻ hội thoại và trả lời.
- `06_format.png`: các nhóm thuộc tính đối tượng.
- `07_presenter.png`: slide lớn bên trái, preview kế tiếp và ghi chú bên phải.

GIF, token/độ trễ và nút hỗ trợ chưa có không được tạo thành hành động giả. Các công cụ nâng cao vẫn có đường truy cập qua tab/menu hiện có.
