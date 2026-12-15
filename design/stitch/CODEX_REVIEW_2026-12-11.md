# Review Giai đoạn A — chưa xác nhận độ phủ 100%

Đã đọc bốn file Markdown trong thư mục này và đối chiếu các ID với source hiện tại. Không sửa UI, không chạy test. Phiên Codex này không có Stitch connector; mở URL dự án qua công cụ web không thành công. Thư mục local chỉ có tài liệu Markdown, chưa có ảnh PNG/HTML, vì vậy chưa thể thẩm định hình ảnh hay xác minh độc lập ba screen trên dịch vụ.

## Cần sửa trước khi dùng tài liệu để triển khai

1. **Command map có ID sai**, không chỉ khác cách đặt tên trên UI. Ví dụ:

| Trong map | ID thật trong source |
|---|---|
| `text.font` | `format.font` |
| `insert.shape` | `shape.insert` |
| `insert.textbox` | `insert.textBox` |
| `insert.wordart` | `insert.wordArt` |
| `group.group` | `arrange.group` |
| `shape.hyperlink` | `insert.hyperlink` hoặc luồng hộp thoại hyperlink hiện có |
| `file.fontEmbedding` | `font.embed` |
| `file.exportPdf`, `file.exportPng`, `file.exportJpeg`, `file.exportHandout` | `file.export` với format/layout tương ứng; giữ host Save As để chọn đường dẫn |

Các ID có phân biệt hoa/thường. Cần rà toàn bộ map và params, không chỉ thay các ví dụ này. Đối chiếu command engine cùng UI catalog/alias/handler, không xem mọi ID không thuộc engine là sai.

2. **Chưa có cơ sở cho “100%, còn thiếu 0”**. Map đang gộp nhiều tính năng trong một hàng và dùng wildcard như `arrange.*`, `table.*`, `section.*`. Chưa có danh sách gốc được đánh số, tổng số mục và liên kết source cho từng đường truy cập. Đổi kết luận thành “đã lập map sơ bộ, chưa xác nhận đầy đủ” cho đến khi đối chiếu được.

3. **Ba screen không thiết kế hết các trạng thái**. Light, Dark và Review/AI là các mốc tốt, nhưng Backstage, Font/Diagram, Presenter/Master, Insert và các tab ngữ cảnh còn cần minh họa hoặc đặc tả layout đủ chi tiết. Tách “có chỗ trong tài liệu” với “có mockup” và “đã nối code”.

4. **Thiếu artifact local**. Tải PNG và HTML/CSS tham chiếu nếu Stitch cho phép; ghi screen ID và file tương ứng. Nếu không tải được phải nói rõ giới hạn, không ghi như đã lưu ảnh local. Nguyên nhân “giới hạn ghi đồng thời” hiện là lời báo cáo; nếu chưa có log chứng minh thì ghi là nghi vấn, không coi là kết luận về dịch vụ.

5. **Kích thước và khả năng co giãn chưa có bằng chứng**. Các screen được báo là 2560×2048/2052, khác tỷ lệ tham chiếu 1440×900, 1280×720 và 1920×1080. Cần xác định viewport thực/capture toàn trang và mô tả overflow Ribbon, chiều rộng thumbnail/pane, diện tích canvas khi mở bình luận. Chưa kiểm chứng con số canvas 78%.

6. **Token chữ trên nền cam**. Nếu dùng chữ trắng bình thường trên `#E85D1A`, tương phản khoảng 3.49:1; trên `#F47B3B` khoảng 2.71:1 (xem phép tính cập nhật nếu đổi token). Cần chọn cặp màu foreground/background đạt 4.5:1 cho chữ thường; không chỉ quy định màu brand mà thiếu foreground. Đây là kiểm tra cặp màu giả định, không phải kết luận rằng screen thật đang dùng cặp này.

## Đầu ra Antigravity cần bổ sung

- Map dùng ID/params thật, mỗi tính năng có source reference và đường truy cập cụ thể; wildcard phải bung thành danh sách ở phụ lục.
- Cột riêng: trạng thái engine / trạng thái thiết kế / trạng thái nối UI / trạng thái nghiệm thu.
- Danh sách chức năng chưa được đối chiếu; không tự ghi là 0.
- Artifact và các màn hình phụ đủ để triển khai; không cần thay lại toàn bộ hướng thiết kế.
- Sau đó mới triển khai đợt shell + Home nhỏ, giữ command layer hiện có. Không cần chạy test tự động trong đợt bổ sung tài liệu này.

