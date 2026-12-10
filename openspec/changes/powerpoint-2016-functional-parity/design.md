# Design

## Context

Chuẩn đối chiếu là PowerPoint 2016 desktop Windows do người dùng chọn. Hai ảnh có cả add-in WPS; các nút đó không thuộc chuẩn. Mã hiện tại có shell egui, các đối tượng cơ bản, command/Undo, PPTX và PDF bước đầu; chưa thể coi là bộ soạn thảo tương đương. Ma trận docs/POWERPOINT_2016_PARITY.md ghi trạng thái và tiêu chí theo từng chức năng. Chưa có build PowerPoint 2016 cụ thể được xác nhận; mỗi fixture phải bổ sung edition, build và cấu hình font khi đối chiếu.

## Goals / Non-Goals

**Goals:** Xây bộ soạn thảo có trải nghiệm Ribbon quen thuộc, tái triển khai hành vi bằng mã của VietSlide; đối chiếu từng mục của ma trận bằng UI, engine, Undo, lưu mở lại và fixture. Windows là nền tảng nghiệm thu tương đương đầu tiên; Native khác và WASM có bảng khả năng riêng.

**Non-Goals:** Không sử dụng mã nguồn, logo hoặc tài nguyên Microsoft chưa có quyền sử dụng; không giả lập toàn bộ Office host để chạy mọi COM/VSTO/VBA add-in; không coi dịch vụ Microsoft là backend sẵn có. AI là hướng mở rộng riêng. Các giới hạn không đồng nghĩa bất khả thi về thuật toán.

## Decisions

### Tổ chức theo chức năng trên nền lõi dùng chung
Giữ năm crate hiện có trong giai đoạn đầu: model giữ trạng thái; engine xử lý command, validation và history; render nhận display list; pptx đọc ghi package; desktop giữ UI và tích hợp nền tảng. Trong mỗi crate chia module theo chức năng. Controller/service/repository là vai trò khi cần, không ép mọi thao tác đi qua năm tầng hình thức. Repository có thể lưu RAM hoặc tệp, không bắt buộc SQL.

### Một nguồn dữ liệu và một đường sửa đổi
Mọi thao tác sửa đi qua command có revision và Undo transaction. UI chỉ giữ selection, caret và trạng thái tương tác. Nhóm dùng transform tương đối; master/layout/theme giữ tham chiếu và ghi đè riêng. Rich text cần run, paragraph và style typed, không nhét toàn bộ vào chuỗi phẳng. Table và chart giữ dữ liệu cấu trúc; SmartArt và equation có mức hỗ trợ riêng. Clipboard và nhân bản phải cấp lại ID và ánh xạ quan hệ.

### Bố cục và kết xuất dùng chung
Dùng cosmic-text cho shaping/layout chữ và bridge IME; egui/eframe cho shell; wgpu cho màn hình và hiệu ứng. CPU SlideDisplayList là đầu vào chung cho màn hình và krilla PDF; không đọc ngược framebuffer làm nguồn PDF. Layout phải giải quyết font fallback, text runs, paragraph, clipping và transforms trước khi mở rộng hiệu ứng. Lyon/resvg/image là thành phần hình học/ảnh tùy định dạng đã thử nghiệm, không thay thế logic biên tập.

### Tương thích theo tập dữ liệu
PPTX tiếp tục PackageRelGraph và bảo toàn XML chưa hiểu; save dùng atomic replace và recovery của Phase 0. Macro, OLE và extensions có trạng thái bảo toàn khác trạng thái thực thi. Chỉnh sửa có nguy cơ phá quan hệ phải báo trước và lưu bản sao. PDF, ảnh, video và in có pipeline riêng; xuất PDF không thuộc trách nhiệm repository tài liệu.

### Khả năng nền tảng và dịch vụ ngoài
Media qua adapter: decoder/encoder native tùy chọn, web media trên WASM; không giả định FFmpeg có sẵn hoặc trình duyệt hỗ trợ mọi codec. In, nhiều màn hình, ghi âm và clipboard phải kiểm tra runtime capability. Chỉ tích hợp dịch vụ ngoài sau khi có API, tài khoản và đồng ý gửi dữ liệu. Không tự chạy macro hay ActiveX khi mở tệp.

### Triển khai theo gói và kiểm chứng tăng dần
P1 workspace → P2 slide design → P3 text → P4 visual → P5 presentation → P6 media → P7 review/print → P8 compatibility audit. Các gói không thay thế Phase 0–6 trong SCOPE. Phần interop và kiểm thử đi cùng từng gói, không để đến P8 mới kiểm tra mất dữ liệu. Thay đổi này phụ thuộc các gate còn mở của phase-0-editor-foundation và không tự đánh dấu chúng hoàn tất.

Mỗi mục ma trận có trạng thái chưa làm/làm một phần/đã kiểm chứng/phụ thuộc ngoài; kèm native/WASM, build PowerPoint và fixture. Tính năng chỉ có nút không được xem hoàn tất. Lỗi repair của PowerPoint, mất dữ liệu hoặc Undo sai là chặn phát hành; khác biệt hình ảnh phải có ngưỡng nghiệm thu theo fixture, không hứa pixel-perfect mọi tệp.

## Risks / Trade-offs

- Rich text, SmartArt, chart, animation và legacy PPT là các hệ thống lớn; phải chia thành tập hỗ trợ có tiêu chí cụ thể. Không hứa hoàn thành toàn bộ trong một lượt.
- Font, codec và nền tảng tạo khác biệt đầu ra; cần fixture có quyền sử dụng và cấu hình tái lập.
- Giữ nguyên dữ liệu lạ hạn chế một số chỉnh sửa; ưu tiên không mất dữ liệu và giải thích giới hạn.
- Các tài liệu Microsoft hiện hành trộn nhiều phiên bản; đối chiếu thực tế trên 2016 là cổng bắt buộc trước nhãn tương đương.
- Chưa có kiểm chứng mới về IME, multi-monitor hoặc phát media trong thay đổi tài liệu này.
