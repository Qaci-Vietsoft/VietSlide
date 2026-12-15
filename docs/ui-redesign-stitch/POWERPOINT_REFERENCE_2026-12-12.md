# Giao diện tham chiếu mới — 12/12/2026

Yêu cầu mới nhất: ưu tiên giao diện giống 9 ảnh PowerPoint do người dùng cung cấp. Kiểm toán chức năng tổng thể đã được người dùng tạm dừng. Không mở rộng engine trong đợt giao diện này.

## Tiêu chí

- Tab trên nền xám nhạt, tab đang chọn có đường gạch đỏ cam.
- Thanh công cụ một hàng trên thẻ trắng bo góc, đường phân nhóm mảnh, icon màu từ bộ icon nguyên bản của dự án.
- Nhóm Bình luận / Trình chiếu / Chỉnh sửa / Chia sẻ bên phải hàng tab; tiêu đề tài liệu và thao tác lưu ở hàng riêng gọn phía trên.
- Trang đầu: clipboard, trang mới/bố cục, phông/cỡ/B-I-U/màu, đoạn văn, hình dạng, tô hình, sắp đặt, tìm kiếm.
- Chèn: hộp chữ, bảng, ảnh, camera, media, hình dạng, ảnh thư viện, biểu tượng, sơ đồ, biểu đồ, liên kết, bình luận và văn bản khác.
- Vẽ: chọn, tẩy, bút màu, dạ quang, thước; giữ chuyển mực thành hình.
- Thiết kế: dải thumbnail chủ đề, biến thể, bố cục, kích thước, nền, gợi ý thiết kế.
- Chuyển trang: xem trước, các kiểu chuyển, thời lượng, áp dụng tất cả.
- Hoạt ảnh: dải hiệu ứng, thêm hiệu ứng, ngăn hoạt ảnh (ảnh riêng chưa được cung cấp).
- Trình chiếu: từ đầu / hiện tại / diễn giả / tùy chỉnh / tập thời gian / thiết lập.
- Xem lại: kiểm lỗi, trợ năng, so sánh, các thao tác bình luận.
- Xem: ghi chú, thước, bản cái, sắp xếp, bình thường, trang ghi chú, đọc, zoom, vừa cửa sổ, sáng/tối, lưới.
- Trợ giúp: tìm lệnh/phím tắt; các kênh hỗ trợ chưa cấu hình phải hiện đúng trạng thái.
- Giữ lối vào công cụ nâng cao và AI; giữ chức năng Ghi hình hiện có.
- Ở cửa sổ hẹp, cuộn ngang công cụ và tab; nút mở rộng luôn truy cập được.

## Giới hạn trung thực

Không sao chép tài sản/icon/mã nguồn Microsoft. Dùng bộ icon nguyên bản đã có trong dự án. Camera, kho ảnh trực tuyến, lịch sử cộng tác, cùng sửa trực tuyến hoặc kênh hỗ trợ chưa triển khai phải hiện disabled/chưa hỗ trợ. Chia sẻ hiện có nghĩa là lưu/xuất bản sao, không tạo liên kết cộng tác giả.

Link người dùng cung cấp không tải được bằng công cụ đọc web trong phiên này; 9 ảnh đính kèm là nguồn đối chiếu thị giác thực tế. Chưa tuyên bố giống từng pixel hoặc đã nghiệm thu trước khi có ảnh bản chạy ở cùng kích thước.

## Trạng thái

Cập nhật sau kiểm tra source/headless: xem [UI_COVERAGE_2026-12-12.md](UI_COVERAGE_2026-12-12.md) cho toàn bộ 40 hàng yêu cầu và giới hạn. Bản mới nhất là `dist/VietSlide-Ribbon-Preview.exe`, có sửa menu layout theo tài liệu; phần build 16 dưới đây là lịch sử đối chiếu ảnh. Không dùng Computer Use trong đợt kiểm tra mới; 2 regression headless, format, Clippy all-targets và build đã đạt.

Đã build bản native xem trước `dist/VietSlide-Ribbon-Preview-16.exe` (12/12/2026). Bản này dùng Ribbon một hàng, nhóm thao tác căn phải, nút công cụ khác cố định cuối thanh và palette bút vẽ bằng hình vector nguyên bản.

Đã xem ảnh chụp thực tế của 10 tab, Trang đầu ở 1280×720 và 1440×900, cùng Trang đầu chế độ tối. Ảnh 10 tab có kích thước thực tế 1800×1080; không ghi nhận là 1920×1080 chỉ dựa trên kích thước cửa sổ yêu cầu. Mỗi ảnh có accessibility tree đi kèm trong `reports/system-ui-audit-2026-12-11/`.

Build 16 và Clippy 16 đạt. Regression xóa bình luận giữ nguyên các thread khác đạt trên build 15; build 16 chỉ sửa bố cục và hình bút. Không chạy lại toàn bộ suite trong đợt kiểm tra thị giác này, không tuyên bố toàn bộ chức năng đạt.

Chưa nghiệm thu thao tác menu nâng cao, chia sẻ và chuyển tab ngữ cảnh trên build 16: lượt bấm thử qua control bị timeout 60 giây, chụp lại không nhận được frame trong 8 giây. Trạng thái ứng dụng vẫn đọc được qua control; chưa đủ bằng chứng kết luận lỗi menu hay xác nhận tương tác đạt. Không dùng ảnh desktop không thuộc cửa sổ kiểm thử làm bằng chứng.
