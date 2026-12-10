# Why

Hoàn thiện nhóm ngày 2 và ngày 3 theo bảng test của người dùng. Nhiều chức năng ngày 2 và sơ đồ/Zoom/diễn tập đã có trong nền DeckCraft; phải kiểm chứng lại thay vì tạo nút giả. Các phần thiếu gồm kết nối AI, nhúng font có kiểm tra quyền và điều khiển điện thoại trong LAN.

# What Changes

- Dùng lại transition, animation, custom show, presenter, hide slide, theme, diagram, Zoom và rehearsal của engine hiện có; kiểm thử hồi quy.
- Thêm trợ lý AI: Ollama mặc định, API tương thích OpenAI tùy chọn, tạo bản nháp và duyệt trước khi áp dụng; ghi chú, dàn ý/báo cáo, bố cục, dịch, chính tả, mô tả đối tượng.
- Đọc chữ từ DOCX/TXT/MD, có giới hạn và quyền thư mục automation; không nhập bố cục Word.
- Cho gửi ảnh slide vào mô hình nhìn ảnh khi người dùng chọn rõ ràng; không gửi ảnh mặc định.
- Nhúng toàn bộ font TTF/OTF có quyền editable/installable; báo font bị bỏ qua.
- Trang điều khiển điện thoại LAN: QR, tiến/lùi, màn hình đen, ghi chú. Không mở MCP hay quyền file ra LAN.
- Hướng dẫn nhập giọng nói bằng chức năng hệ điều hành, không tự nhận dạng âm thanh.
- Sửa binding dịch của 50 nhóm Ribbon và dịch nhãn mới.

# Impact

Nguồn sản phẩm: `D:/VietSlide/deckcraft-base`. Thêm phụ thuộc Rust `ureq`, `qrcode`, `getrandom`, dùng lại `zip`, `craft-xml`, `ttf-parser`. Không thêm webview hay FFmpeg. Không đổi schema tài liệu để lưu khóa API hoặc token điện thoại. Không đánh dấu các yêu cầu GA ngày 4 hoàn tất.
