# VietSlide — Hướng giao diện theo tham chiếu người dùng

## Trạng thái và phạm vi

Người dùng yêu cầu trải nghiệm tương tự hai ảnh PowerPoint đã cung cấp: màn hình khởi động và màn hình editor kiểu Ribbon. Shell Start/Ribbon và luồng biên tập cơ bản đã được triển khai một phần; xem [BASIC_EDITOR.md](BASIC_EDITOR.md) để biết thao tác và bằng chứng. Các yêu cầu chưa nghiệm thu phía dưới vẫn giữ nguyên. Giữ tên VietSlide, tự tạo icon và template; không dùng logo hoặc nội dung mẫu của PowerPoint/WPS. Không thay đổi các gate Phase 0 hoặc đánh dấu task chưa kiểm chứng là hoàn tất.

## 1. Màn hình khởi động

- Cột trái dùng màu chủ đạo đỏ gạch, hiển thị VietSlide, danh sách file gần đây và nút Mở bài thuyết trình.
- Khu vực bên phải nền sáng, gồm ô lọc mẫu local và lưới thumbnail: Bài trống trước, sau đó các mẫu VietSlide.
- File gần đây có tên, đường dẫn rút gọn và trạng thái không tồn tại; mở file phải thực sự gọi IO hiện có hoặc báo chưa hỗ trợ, không giả báo thành công.
- Bài trống mở editor. Luồng thay tài liệu có thay đổi chưa lưu phải cho Lưu / Không lưu / Hủy; Cancel không làm mất tài liệu hiện tại. Mở lỗi giữ tài liệu cũ.
- Chưa có tìm kiếm online, tài khoản hoặc cloud thì không dựng các ô tài khoản/nút online gây hiểu nhầm. Placeholder tìm kiếm ghi rõ tìm trong mẫu cục bộ.

## 2. Màn hình editor

### Bố cục từ trên xuống

1. Thanh tiêu đề đỏ gạch: nút Lưu, Undo, Redo phía trái; tên bài và dấu chưa lưu; cửa sổ vẫn có điều khiển OS.
2. Hàng tab: Tệp, Trang đầu, Chèn, Thiết kế, Chuyển tiếp, Hoạt ảnh, Trình chiếu, Xem lại, Xem. Tab ngoài phạm vi hiện tại vô hiệu hóa hoặc có chú giải rõ, không dựng panel chức năng giả.
3. Ribbon sáng theo tab, chia nhóm bằng đường phân cách. Trang đầu: Clipboard, Slide, Font, Đoạn văn, Hình và Sắp xếp. Chèn: Văn bản, Ảnh, Hình; Bảng/Biểu đồ chỉ bật khi thực sự có engine support.
4. Filmstrip bên trái có số trang và thumbnail thực, viền nhấn slide được chọn, cuộn độc lập; bỏ danh sách chỉ có chữ Slide 1/Slide 2.
5. Workspace xám nhạt, slide trắng giữ đúng tỉ lệ, căn giữa vùng làm việc. Click/pointer phải dùng transform tọa độ sau zoom/scroll, không đổi kích thước dữ liệu chỉ để fit cửa sổ.
6. Thanh trạng thái: Trang x/y, mức zoom, Fit to window. Chỉ hiển thị Notes/Comments hay view mode khi hành vi tương ứng đã có.
7. Khi có tính năng cần inspector, mở panel phải theo ngữ cảnh, không chiếm chỗ thường trực nếu không dùng.

### Tỉ lệ khởi đầu dự kiến

Dùng egui UI points và đáp ứng DPI: title 32, tab 30, ribbon khoảng 100–125, filmstrip khoảng 230–270, status 26. Đây là mức thiết kế để thử trên 1366x768, 1920x1080 và scale 100/125/150%; khi hẹp ribbon cuộn hoặc thu nhóm, canvas không bị ép mất khả năng thao tác. Không dùng tọa độ pixel cố định cho toàn màn hình.

## 3. Hành vi tính năng 1 và 2

- Tab Thiết kế chứa layout/theme theo phạm vi engine đã có; không tự gán 7 layout hoặc 6 theme là hoàn tất nếu mới có Blank.
- Hướng sản phẩm là slide bìa có placeholder tiêu đề/phụ đề. Phase 0 hiện quy định Blank; đổi mặc định sang Title cần update change/spec riêng, không âm thầm thay hành vi đã kiểm chứng. Gợi ý placeholder chỉ là editor overlay, không xuất PPTX/PDF như nội dung thật.
- Double-click text vào edit mode, Escape rời chế độ theo quy tắc IME; phím tắt phân biệt text Undo/clipboard với object actions. Toolbar Undo/Redo phải sync bridge sau khi đổi model.
- UI command đi qua engine; không thêm dữ liệu trực tiếp chỉ để nút trông có hoạt động. Người dùng gặp lỗi phải thấy thông báo, không nuốt mọi Result.
- Chèn ảnh cần File Picker đọc ảnh thật; nút ảnh mẫu 1x1 trong PoC không được coi là tính năng Chèn ảnh hoàn chỉnh.
- Lưu/PDF gọi pipeline thật và báo lỗi IO. Core đã có API không có nghĩa editor đã tích hợp đường đi end-to-end.
- Loại thông tin debug revision, dirty bool và ID ra khỏi toolbar sản phẩm; chỉ để trong debug panel. Thể hiện chưa lưu bằng dấu tên bài.

## 4. Tổ chức code đề xuất

Giữ engine/model/render/pptx. Bên trong app tách UI thành start_screen, title_bar, ribbon, filmstrip, workspace, status_bar và shared ui_theme, không dồn mọi thứ vào app.rs. UI state active tab/window/zoom tách khỏi document model; các sửa đổi tài liệu vẫn qua Command. Đây là đề xuất cấu trúc module, chưa phải code hiện có.

## 5. Nghiệm thu giao diện

- Chụp Start và Editor ở 1366x768 và 1920x1080, có kiểm tra 125/150% DPI: không cắt chữ, tràn ribbon hay che canvas.
- Luồng Bài trống → Chèn text/ảnh/hình → kéo/resize → Undo/Redo → lưu → mở lại giữ nội dung; chỉ pass bước đã thực sự tích hợp.
- Thumbnail cập nhật theo document revision và slide selection; việc đổi tab Ribbon không sửa dirty hoặc tạo Undo.
- Zoom và Fit chỉ đổi viewport; drag/hit-test đúng cùng một vị trí đối tượng ở nhiều zoom.
- Nút chưa hỗ trợ disabled với lý do; không dùng toast thành công thay cho chức năng thật.
- Trạng thái UI này được quản lý ở change riêng, không thay kết quả PoC ở docs/poc/RESULTS.md.
