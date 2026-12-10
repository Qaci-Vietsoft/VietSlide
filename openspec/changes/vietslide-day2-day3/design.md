# Decisions

1. Engine tạo context và áp dụng kết quả bằng lệnh có Undo. Công việc HTTP chạy trên worker của GUI; headless dùng `ai.generate` với `confirm:true`. Không thực thi lệnh tùy ý do mô hình trả về.
2. Cấu hình dịch vụ/mô hình lưu trong UI settings. Khóa API chỉ đọc từ biến môi trường được đặt tên; không lưu khóa vào file cấu hình. Endpoint ngoài loopback cần HTTPS và người dùng cho phép gửi nội dung; không theo redirect, không dùng proxy môi trường.
3. Bản nháp GUI giữ UID, revision, slide ID và object ID. Nếu tài liệu hoặc slide thay đổi trong lúc chờ thì từ chối áp dụng để tránh sửa nhầm.
4. Gợi ý bố cục AI chỉ chọn ID trong gallery engine, không nhận script/toạ độ tự do. Dịch/chính tả thay thế chữ trong đối tượng và có thể giản lược định dạng; thông báo trước khi áp dụng.
5. Import báo cáo chỉ đọc phần chính `word/document.xml`, không truy cập quan hệ ngoài, ảnh hoặc macro. Tệp tối đa 20 MB; XML tối đa 2 MB; chữ tối đa 100 KB. Trích chữ xong mở lại form để duyệt, chưa gọi AI.
6. Mô tả ảnh: mặc định chỉ metadata/chữ. Checkbox gửi toàn bộ ảnh slide ở scale 0.5 cho model vision; người dùng phải hiểu đây là toàn bộ slide, không chỉ đối tượng. Phải duyệt tính chính xác của kết quả.
7. Font embedding kiểm tra OS/2 fsType qua ttf-parser, cho installable/editable outline; không subset, từ chối preview-only, restricted, bitmap-only, unknown và collection TTC. Báo riêng font/style thiếu hoặc giới hạn dung lượng; lưu PPTX/native để giữ font.
8. Phone server chỉ khởi động khi `app.phoneControl {on:true}` hoặc nút tương ứng. Chỉ bind IPv4 private/loopback, cổng tự chọn. Token 256 bit tạo bằng OS randomness; không lưu vào profile, không log. Trang HTML không có JavaScript, chỉ form POST cho 3 hành động cho phép. Header/read timeout có giới hạn, queue 8 phần tử, command gắn show instance. Ghi chú được escape HTML. Đóng bảng điều khiển hoặc bấm dừng sẽ thu hồi phiên. HTTP chỉ dành cho LAN tin cậy, không mở firewall/Internet tự động.
9. Dictation tái sử dụng Windows+H / phím tắt macOS. Đây là luồng nhập hệ điều hành, chưa có API thu âm/nhận dạng riêng. Chính tả Hunspell vẫn cần từ điển người dùng cài; AI proofreading là đường bổ sung, không phải `vs-proof-vi` ba tầng.

# Validation boundaries

Mock HTTP chứng minh giao thức và xử lý lỗi, không chứng minh chất lượng mô hình thật. Kiểm thử loopback không thay cho quét QR trên điện thoại cùng Wi-Fi. Một màn hình không chứng minh bố trí hai màn hình. Ghi riêng source/unit/control/GUI/device và PASS/FAIL/BLOCKED trong báo cáo.
