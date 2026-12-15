# Duyệt thiết kế trong pane AI

Đường thiết kế bổ sung vào pane chat đã có; giữ giao diện trắng/xanh và các token
Light/Dark hiện tại. Không đổi ribbon/canvas hoặc mở pane tọa độ thường trực.

Mẫu tương tác: nhóm tùy chọn (mode, phong cách, token, số lượt sửa), lịch sử chat,
thẻ bản nháp trước/sau theo trang, danh sách lỗi và nút Áp dụng/Bỏ bản nháp. Controls
dùng Button/ComboBox chuẩn egui, Tab/Shift+Tab và Enter/Space; focus thật, không vẽ
nút giả. Phím mũi tên của ComboBox theo egui. Không tạo modal mới hoặc giữ focus trap.
Mỗi ảnh có tên Trước/Sau; lỗi ghi trang/ID/bounds bằng chữ, không chỉ dùng màu.
Các trạng thái tạo/bản nháp/lỗi/đã áp dụng có text; kết quả và lỗi qua status live
region hiện có. Áp dụng không đồng nghĩa đẹp; lỗi tràn/glyph/vượt canvas được báo rõ.

Khi chưa chạy: người dùng chọn Thiết kế slide, phạm vi, phong cách và ngân sách.
Mặc định 2048 output token, không sửa tự động; tối đa 4096 token và hai lượt sửa
khi người dùng chọn. Đổi mode/phạm vi/notes/provider/model hoặc ngân sách yêu cầu
duyệt lại consent chữ. Vision chưa có: không hiển thị như đã hỗ trợ và không gửi ảnh.

Khi đang làm: không cho tạo worker thứ hai, Dừng ngăn dùng kết quả muộn và lượt tiếp.
Đổi tài liệu/revision/config/consent vô hiệu kết quả. HTTP đang chờ có thể cần tới
timeout; không thông báo đã dừng socket. Chờ worker đóng trước request mới.

Khi có bản nháp: render tại chỗ từ draft engine, trang thật giữ nguyên. Pager chỉ
giữ hai ảnh của trang đang xem trong RAM; scope selection không hiển thị ảnh toàn
trang. Báo cáo có vị trí, overflow/glyph/outside/overlap; overlap là ứng viên, cần
xem vì panel/text có thể cố ý chồng. Lỗi chữ/thiếu glyph/vượt canvas chặn Apply;
gợi ý đổi bố cục hoặc tách trang, không tự rút gọn/ngầm đổi số. Nội dung chưa ánh xạ
được giữ và yêu cầu duyệt thủ công. Có thể Bỏ bản nháp hoặc sửa yêu cầu và chạy mới.

Áp dụng gọi command engine có revalidation và một bước Undo/Redo. Không sửa trực
tiếp model từ UI. Giữ thông báo khi draft hết hạn; không báo thành công giả.

Kiểm chứng dự kiến: kittest keyboard/focus và trạng thái; fake-provider v1/v2 routing,
chưa consent không gửi dữ liệu, stale/Stop không commit; Native Light/Dark ở
1280×720 và 1920×1080 kèm screenshot + accessibility tree. Việc qua kittest chưa
đồng nghĩa đã kiểm tra screen reader hoặc model thật. Chỉ đánh dấu các cổng sau khi
bằng chứng thực tế đã được lưu.
