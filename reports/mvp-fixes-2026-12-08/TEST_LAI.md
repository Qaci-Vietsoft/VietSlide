# Các mục cần test lại sau khi cập nhật VietSlide

Tài liệu cho đợt sửa ngày 08/12/2026. Kết quả kiểm thử tự động được ghi riêng trong các log, không thay thế kiểm thử trực tiếp trên máy người dùng.

| Mục | Cách bấm | Kết quả mong đợi |
| --- | --- | --- |
| Mẫu tiếng Việt | Tệp / File → Tạo mới / New | Có Bảo vệ đồ án, Thuyết trình môn học, Báo cáo tuần; tạo ra bài có nội dung và ghi chú tiếng Việt. Đây là mẫu VietSlide tự thiết kế, không phải mẫu FPT chính thức. |
| Ngôn ngữ | Thiết lập / Preferences → Interface language → Tiếng Việt | Các tab và điều khiển cơ bản hiển thị tiếng Việt. Có thể chọn English để đối chiếu hướng dẫn cũ. Một số chuỗi chưa dịch vẫn dùng tiếng Anh. |
| Đổi tên Section | Chọn slide thuộc phần cần sửa → Home → Section → Rename Section | Đổi đúng phần đang chứa slide, kể cả phần đầu tiên. Ctrl+Z khôi phục tên cũ. |
| Bình luận đối tượng | Chọn hộp chữ/hình → Review → New Comment → nhập → Post | Bình luận giữ đúng đối tượng đã chọn lúc mở hộp thoại; chọn bình luận sẽ chọn lại đối tượng. Bình luận cả slide vẫn được hỗ trợ khi không chọn đối tượng. |
| Notes Master | View → Notes Master → chọn vùng chữ ghi chú → đổi cỡ/màu/phông → đóng dạng xem bản cái → Notes Page | Trang ghi chú sử dụng định dạng của Notes Master ở chế độ xem trước. Bấm ra ngoài vùng sửa chữ để thấy bản xem trước. Không thay chữ của từng slide bằng nội dung mẫu của Master. |
| PDF ghi chú | File → Print → Notes Page → xuất PDF | Nội dung ghi chú và định dạng kế thừa từ Notes Master xuất hiện trong PDF. |
| Symbol | Insert → Symbol → chọn ký hiệu | Nếu đang sửa chữ, ký hiệu được chèn tại con trỏ. Nếu chưa có vùng chữ, tạo hộp chữ chứa ký hiệu. Kiểm tra mũi tên/hình ký hiệu không còn ô vuông thiếu font trên Windows. |
| Variants | Design | Có nhãn nhóm Variants / Biến thể; chọn ô biến thể thay đổi bảng màu của chủ đề. |
| ODP cơ bản | Tạo bài đơn giản có chữ, hình chữ nhật/ellipse, ảnh PNG/JPEG/SVG → Save As → OpenDocument (*.odp) — basic → mở lại | Tệp là ODP thực sự và nội dung cơ bản vẫn sửa được; không phải ảnh chụp trang chiếu. Có cảnh báo giới hạn khi nhập. |

## Giới hạn ODP

- Bộ chuyển đổi hiện hỗ trợ trao đổi nội dung cơ bản, chưa tương đương PowerPoint/LibreOffice.
- Bảng, biểu đồ, nhóm, xoay/lật, hoạt ảnh, chuyển cảnh, comment và đồ họa bản cái chưa được xuất qua ODP; ứng dụng yêu cầu lưu PPTX thay vì âm thầm bỏ các mục đó.
- Một số định dạng đoạn văn, hiệu ứng chữ và bố cục có thể khác khi trao đổi ODP. Giữ bản PPTX/VietSlide gốc.
- Chưa xác nhận tương thích trực tiếp bằng một phiên LibreOffice/PowerPoint ngoài ứng dụng.

## Trạng thái

Đã đóng gói bản mới trong `D:/VietSlide/dist/VietSlide.exe` và `VietSlide-Updated.exe`. Kiểm thử tự động: 1.443 ca qua; hai ca font đa ngôn ngữ tái hiện trên bản cũ; hai ca bỏ qua có sẵn. Xem [KET_QUA.md](KET_QUA.md) và `verification.json` để phân biệt phần đã kiểm chứng với giới hạn còn lại. Các bước ở trên vẫn cần bạn xác nhận trực tiếp trên giao diện.
