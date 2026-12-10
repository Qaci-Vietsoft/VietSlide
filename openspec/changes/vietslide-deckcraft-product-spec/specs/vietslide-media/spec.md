# Spec Delta

## Purpose

Quy định chèn, quản lý và phát video, âm thanh cục bộ trong bài trình chiếu, bao gồm trạng thái lỗi và việc giải phóng tài nguyên khi kết thúc phiên.

## ADDED Requirements

### Requirement: VS-MEDIA-01 Chèn và lưu tài nguyên media
Ứng dụng SHALL chèn video và âm thanh cục bộ vào slide, quản lý như tài nguyên của bài và lưu được vị trí, kích thước đối tượng video. Bài đã lưu MUST không phụ thuộc đường dẫn tạm của file nguồn. Xóa đối tượng MUST hoàn tác được cùng liên kết tài nguyên.

#### Scenario: Di chuyển file nguồn sau khi lưu
- **WHEN** chèn media, lưu bài rồi di chuyển file nguồn ra khỏi đường dẫn ban đầu
- **THEN** mở lại bài vẫn đọc được tài nguyên đã đóng gói, giữ vị trí/kích thước và không tạo liên kết hỏng.

### Requirement: VS-MEDIA-02 Điều khiển phát có hiệu lực
Trên Windows, ứng dụng SHALL phát fixture WAV PCM 16-bit 48 kHz và MP4 H.264 8-bit 720p30 với AAC-LC, hỗ trợ phát/tạm dừng, âm lượng, thời điểm bắt đầu, tự động phát và lặp. Các thiết lập MUST tồn tại sau lưu/mở lại. Tự động phát SHALL áp dụng khi vào slide trình chiếu, không tự phát chỉ vì chọn đối tượng trong editor.

#### Scenario: Điểm bắt đầu và lặp
- **WHEN** video dài 10 giây được đặt bắt đầu ở giây 2, âm lượng 50%, tự động phát và lặp
- **THEN** vào slide trình chiếu bắt đầu tại giây 2, phát với cấu hình âm lượng đã đặt và lặp lại từ giây 2 khi kết thúc.

### Requirement: VS-MEDIA-03 Lỗi phát và vòng đời phiên
Ứng dụng MUST báo rõ media hỏng, codec không hỗ trợ hoặc thiết bị âm thanh không khả dụng; lỗi MUST không làm mất tài nguyên hoặc làm sập editor. Rời slide hoặc kết thúc phiên SHALL dừng media của slide đó và giải phóng tài nguyên phát; phát lại phiên MUST khởi tạo đúng thiết lập ban đầu.

#### Scenario: Codec chưa hỗ trợ
- **WHEN** chèn một file có codec ngoài khả năng phát của bản Windows
- **THEN** báo không phát được, vẫn giữ file trong bài nếu nhập thành công, và không giả báo phát thành công.

#### Scenario: Thoát khi đang phát
- **WHEN** video đang lặp và người dùng nhấn Escape kết thúc trình chiếu
- **THEN** hình và tiếng dừng, không còn âm thanh nền; phiên sau bắt đầu đúng thời điểm cấu hình.
