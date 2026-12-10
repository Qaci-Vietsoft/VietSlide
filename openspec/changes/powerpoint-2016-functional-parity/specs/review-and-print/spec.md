## Purpose
Quy định công cụ rà soát nội dung và đầu ra in để người dùng kiểm tra tài liệu trước khi chia sẻ hoặc trình bày.

## ADDED Requirements

### Requirement: Tìm và rà soát
Ứng dụng SHALL hỗ trợ tìm, thay thế, nhận xét và kiểm tra trợ năng; kết quả MUST chỉ rõ slide và đối tượng liên quan.

#### Scenario: Thay thế toàn bộ
- **WHEN** thay toàn bộ một từ trên nhiều slide
- **THEN** báo đúng số lần thay và một thao tác Undo khôi phục toàn bộ lần thay.

### Requirement: In và PDF
Ứng dụng SHALL hỗ trợ slide, notes và handout với xem trước, phạm vi trang và màu; PDF MUST được tạo từ bố cục CPU độc lập GPU.

#### Scenario: In phạm vi
- **WHEN** chọn slide 2–4 trong tài liệu 5 slide
- **THEN** xem trước và đầu ra chứa đúng ba slide theo thứ tự và giữ kích thước giấy đã chọn.

### Requirement: Dịch vụ rà soát tùy chọn
Ứng dụng MUST báo ngôn ngữ và nền tảng hỗ trợ của kiểm tra chính tả, so sánh và dịch; dịch vụ ngoài MUST có đồng ý trước khi gửi nội dung.

#### Scenario: Không có từ điển
- **WHEN** yêu cầu kiểm tra ngôn ngữ chưa cài từ điển
- **THEN** báo chưa hỗ trợ và không đánh dấu tài liệu là đã kiểm tra thành công.
