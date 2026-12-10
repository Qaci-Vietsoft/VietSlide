# Spec Delta

## Purpose

Quy định nhận diện và cô lập dữ liệu của VietSlide khi dùng nền DeckCraft, đồng thời xác định cách công bố bằng chứng hỗ trợ theo từng nền tảng.

## ADDED Requirements

### Requirement: VS-PLAT-01 Nhận diện và nguồn kế thừa
Ứng dụng MUST hiển thị tên VietSlide ở cửa sổ và trang thông tin sản phẩm; bản phân phối MUST giữ giấy phép, thông báo bản quyền và credit của các thành phần kế thừa, không tự nhận là bản phát hành chính thức của upstream.

#### Scenario: Kiểm tra bản phân phối
- **WHEN** mở executable phát triển và trang thông tin sản phẩm
- **THEN** tên sản phẩm là VietSlide, nguồn kế thừa được ghi rõ và các tệp giấy phép/notice tồn tại trong gói phân phối.

### Requirement: VS-PLAT-02 Cô lập cấu hình và dịch vụ upstream
Ứng dụng MUST dùng vùng dữ liệu riêng cho cấu hình, recovery và từ điển; khởi động mặc định MUST không dùng updater hay tự gắn agent của upstream. Mọi giao diện điều khiển dành cho developer MUST cần cấu hình chủ động và xác thực phù hợp.

#### Scenario: Cùng máy có bản upstream
- **WHEN** VietSlide được mở trên máy đã có cấu hình và recovery của DeckCraft
- **THEN** VietSlide không thay đổi hoặc tự khôi phục dữ liệu đó, và dữ liệu mới nằm trong vùng riêng của VietSlide.

#### Scenario: Chưa cấu hình cập nhật
- **WHEN** yêu cầu kiểm tra cập nhật ở bản chưa cấu hình kênh cập nhật VietSlide
- **THEN** hệ thống báo chưa cấu hình và không tải hoặc chạy bộ cập nhật của upstream.

### Requirement: VS-PLAT-03 Bằng chứng theo nền tảng
Hệ thống nghiệm thu MUST ghi riêng Windows, macOS/Linux và WASM; mỗi mục MUST có trạng thái chưa kiểm tra, một phần, đạt hoặc phụ thuộc ngoài. Mục đạt MUST có phiên bản build, fixture, bước chạy và kết quả, không suy từ việc có nút hoặc kế thừa source.

#### Scenario: Chỉ kiểm tra Windows
- **WHEN** một luồng đã qua trên Windows nhưng chưa chạy trên WASM
- **THEN** Windows có bằng chứng tương ứng và WASM vẫn được ghi chưa kiểm tra.

### Requirement: VS-PLAT-04 Đo hiệu năng có cấu hình tham chiếu
Các cổng hiệu năng MUST dùng fixture và máy được ghi lại; mục tiêu Windows SHALL là drag p95 ≤16,7 ms, IME p95 ≤25 ms và đồng bộ trình chiếu p95 ≤33 ms. Mục tiêu đồng bộ WASM SHALL là p95 ≤100 ms khi nền tảng đó được nghiệm thu riêng.

#### Scenario: Chạy bộ đo
- **WHEN** đo fixture 50 slide, mỗi slide 20 đối tượng, trên máy i5/R5 16 GB RAM với CPU/GPU/OS/font và mức zoom được ghi rõ
- **THEN** báo cáo có cỡ mẫu, p95 và cấu hình; cổng nào vượt ngưỡng hoặc chưa đo không được đánh dấu đạt.
