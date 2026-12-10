# Tasks

Các mục đều chưa triển khai trong thay đổi lập kế hoạch này. Mỗi gói phải cập nhật các ID tương ứng trong docs/POWERPOINT_2016_PARITY.md.

## 1. Nền nghiệm thu và workspace

- [ ] 1.1 Ghi edition/build PowerPoint 2016 và font của máy đối chiếu; xác minh bằng fixture có metadata và ảnh chuẩn.
- [ ] 1.2 Đối chiếu các gate Phase 0 còn mở và ghi bằng chứng hoặc blocker riêng; không đánh dấu đạt nếu chưa chạy.
- [ ] 1.3 Hoàn thiện Start, recent, template và unsaved guard; kiểm tra tạo/mở/hủy đóng không mất dữ liệu.
- [ ] 1.4 Tạo Ribbon có nhóm ngữ cảnh và capability state; kiểm tra lệnh chưa hỗ trợ không báo thành công.
- [ ] 1.5 Thêm quick access, tìm lệnh và tùy chỉnh Ribbon; xác minh cấu hình giữ sau khởi động lại.
- [ ] 1.6 Bổ sung cửa sổ tài liệu, properties và recovery; kiểm tra đóng một cửa sổ không đổi tài liệu khác.
- [ ] 1.7 Cập nhật hướng dẫn workspace và trạng thái ma trận; xác minh phím tắt và luồng UI thực tế.

## 2. Slide và thiết kế

- [ ] 2.1 Hoàn thiện CRUD, reorder, hidden và section; chạy test ID, thứ tự và Undo một bước.
- [ ] 2.2 Thêm slide size và lựa chọn scale; kiểm tra hai tỉ lệ và lưu mở lại.
- [ ] 2.3 Thêm theme, nhiều master và layout; test ghi đè màu riêng không bị đổi theo theme.
- [ ] 2.4 Thêm placeholder mapping và reset; test layout thiếu placeholder không mất chữ.
- [ ] 2.5 Thêm background, header/footer, page number và photo album; đối chiếu fixture PPTX từng loại.
- [ ] 2.6 Thêm POTX/PPSX và mẫu nội bộ; kiểm tra nội dung, MIME và chế độ mở đúng.
- [ ] 2.7 Cập nhật tài liệu thiết kế và ma trận sau đối chiếu trên 2016; đính kèm kết quả repair và sai khác.

## 3. Chữ và định dạng

- [ ] 3.1 Thêm model run/paragraph và migration nội dung cũ; test đọc lại tài liệu cũ.
- [ ] 3.2 Thêm caret, selection, IME trực tiếp; kiểm tra UniKey/EVKey và p95 trên máy tham chiếu.
- [ ] 3.3 Thêm định dạng font, màu, superscript/subscript và vùng chọn; test Undo và PPTX roundtrip.
- [ ] 3.4 Thêm bullets, numbering, spacing và indent; đối chiếu fixture nhiều cấp.
- [ ] 3.5 Thêm columns, vertical/RTL và autofit; kiểm tra tràn khung và font fallback có cảnh báo.
- [ ] 3.6 Thêm rich clipboard, paste special và format painter; kiểm tra copy giữa hai tài liệu.
- [ ] 3.7 Thêm WordArt theo tập hỗ trợ; đối chiếu fixture và công bố hiệu ứng còn thiếu.
- [ ] 3.8 Cập nhật hướng dẫn và ma trận chữ; lưu bằng chứng nhập tiếng Việt và PDF cùng bố cục.

## 4. Đối tượng trực quan

- [ ] 4.1 Hoàn thiện multiselect, resize, rotate và z-order; test tọa độ độc lập zoom và Undo.
- [ ] 4.2 Thêm snap, align, distribute và selection pane; kiểm tra chọn đối tượng bị che.
- [ ] 4.3 Hoàn thiện nested group và ungroup; test sai số bốn góc không quá 0.1 đơn vị.
- [ ] 4.4 Thêm crop, poster ảnh, corrections và transparency; kiểm tra nguồn ảnh được giữ sau Undo.
- [ ] 4.5 Thêm shape paths, connectors, fills, strokes và merge shapes; test nhóm hình giao nhau.
- [ ] 4.6 Thêm bảng chỉnh sửa dữ liệu và style; test merge/split cell và PPTX roundtrip.
- [ ] 4.7 Thêm chart dữ liệu và trục theo từng loại; kiểm tra thay dữ liệu cập nhật hình và tệp.
- [ ] 4.8 Thêm SmartArt theo tập layout công bố; test dữ liệu chỉnh sửa được và giữ phần chưa hỗ trợ.
- [ ] 4.9 Thêm equation, link/action và screenshot; kiểm tra quyền nền tảng và lưu mở lại.
- [ ] 4.10 Cập nhật ma trận visual và fixture PDF/PPTX; đo drag p95 với 30–50 slide.

## 5. Trình chiếu và hoạt ảnh

- [ ] 5.1 Thêm normal, outline, sorter, notes, reading và master views; kiểm tra selection đồng bộ.
- [ ] 5.2 Hoàn thiện fullscreen, custom show và hidden slide; kiểm tra Escape và thứ tự điều hướng.
- [ ] 5.3 Thêm Presenter và chọn màn hình; đo độ trễ đồng bộ Native/WASM riêng.
- [ ] 5.4 Thêm timeline cùng click/with/after previous; test replay cho cùng trạng thái cuối.
- [ ] 5.5 Thêm transition và nhóm effect theo fixture; kiểm tra duration, delay và apply all.
- [ ] 5.6 Thêm motion path, trigger, repeat và per-paragraph; test tương tác thứ tự độc lập.
- [ ] 5.7 Thêm ink, rehearse và timing; kiểm tra quay lại slide không làm bẩn nội dung ngoài ý muốn.
- [ ] 5.8 Cập nhật ma trận effect theo tên cụ thể và hướng dẫn; đối chiếu PPTX trong 2016.

## 6. Media và xuất

- [ ] 6.1 Chốt decoder/encoder bằng PoC codec và capability report; chạy fixture có audio và seek.
- [ ] 6.2 Thêm video/audio insert và playback controls; kiểm tra volume, loop và autoplay.
- [ ] 6.3 Thêm trim, bookmark, across-slide và poster; kiểm tra đồng bộ thời gian sau seek.
- [ ] 6.4 Thêm record narration và camera khi có quyền; kiểm tra từ chối quyền không mất dữ liệu.
- [ ] 6.5 Thêm video export có tiến độ và hủy; test không ghi đè tệp đích khi lỗi.
- [ ] 6.6 Thêm compress và package media/font theo khả năng sử dụng; kiểm tra package mở lại độc lập.
- [ ] 6.7 Thêm online media adapter tùy chọn; kiểm tra offline/provider lỗi không treo ứng dụng.
- [ ] 6.8 Cập nhật ma trận codec và nền tảng; kiểm chứng media trong PowerPoint 2016.

## 7. Rà soát và in

- [ ] 7.1 Thêm find/replace theo phạm vi; test replace-all Undo một bước.
- [ ] 7.2 Thêm comments, compare và merge theo revision; test xung đột không ghi đè âm thầm.
- [ ] 7.3 Thêm spellcheck và dictionary tiếng Việt; test thiếu từ điển và từ tùy chỉnh.
- [ ] 7.4 Thêm accessibility checker và inspector metadata; kiểm tra điều hướng tới đối tượng lỗi.
- [ ] 7.5 Hoàn thiện PDF vector và image export; đối chiếu font, clip và transform bằng fixture CPU.
- [ ] 7.6 Thêm print preview, slide/notes/handout và page range; kiểm tra đầu ra trên máy in PDF hệ điều hành.
- [ ] 7.7 Cập nhật hướng dẫn review/print và ma trận; lưu kết quả đối chiếu trang in 2016.

## 8. Tương thích và kiểm toán tích hợp

- [ ] 8.1 Thêm báo cáo import/export theo part và feature; test UI-only không được đánh dấu hoàn tất.
- [ ] 8.2 Thêm bảo toàn macro, OLE, ActiveX và add-in metadata; test không thực thi và không mất payload.
- [ ] 8.3 Thêm chính sách legacy PPT/WMF/EMF với adapter tùy chọn; test cảnh báo khi adapter thiếu.
- [ ] 8.4 Thêm xử lý password/encryption theo định dạng hỗ trợ; test mật khẩu sai không sửa tệp.
- [ ] 8.5 Thêm cảnh báo chữ ký và IRM; test chỉnh sửa không được báo giữ chữ ký hợp lệ.
- [ ] 8.6 Phân loại cloud/coauthor/dịch vụ Microsoft thành dependency riêng; kiểm tra không tự gửi dữ liệu.
- [ ] 8.7 Đối chiếu toàn bộ ID trong ma trận với fixture, build và trạng thái; liệt kê còn thiếu thay vì tuyên bố clone hoàn chỉnh.
- [ ] 8.8 Chạy cargo test, cargo clippy và luồng E2E trên Windows; ghi riêng kết quả Mac/Linux/WASM chưa chạy.
- [ ] 8.9 Cập nhật giới hạn, tài liệu sử dụng và release label theo bằng chứng; xác minh mọi tuyên bố hoàn tất có kết quả tương ứng.

## 9. Luồng cơ bản được chọn để triển khai trước

Các mục 1–8 vẫn giữ tiêu chí parity đầy đủ. Nhóm này theo dõi riêng luồng cơ bản người dùng yêu cầu ngày 2026-12-07, không thay thế hoặc hạ tiêu chí các mục phía trên.

- [x] 9.1 Nối đổi thứ tự slide và nhân bản/xóa/thứ tự lớp đối tượng vào UI; test ID, Undo và giữ ảnh dùng chung.
- [x] 9.2 Thêm inspector vị trí/kích thước/màu hình và sửa lỗi chọn/thả chuột; test input egui không còn pending drag.
- [x] 9.3 Sửa chữ trực tiếp, giữ style ngoài vùng sửa và tách IME preedit khỏi model; test widget với preedit/commit tiếng Việt.
- [x] 9.4 Dùng CPU DisplayList trên canvas và giữ font/màu/cỡ chữ/đậm khi định dạng; chạy test layout/screen/PDF và clippy.
- [x] 9.5 Nối F5/Shift F5 với trình chiếu fullscreen cùng phím điều hướng/Escape; test đúng slide bắt đầu và xác minh cửa sổ thực.
- [x] 9.6 Kiểm tra luồng ảnh thật, hai slide, lưu/mở lại/sửa/lưu tiếp và PDF; test roundtrip, trích chữ và xem trang PDF bằng công cụ độc lập.
- [x] 9.7 Cập nhật hướng dẫn, giới hạn và kết quả kiểm chứng; chạy fmt, clippy, toàn bộ test và build bản ứng dụng mới.

## 10. Chuyển Ribbon từ DeckCraft theo yêu cầu mới

- [x] 10.1 Tải DeckCraft, cố định revision, kiểm kê lệnh từng tab và giữ MIT notice; xác minh source/JSON inventory và giấy phép trong repo.
- [x] 10.2 Chuyển Clipboard, Format Painter, căn theo slide và ngăn chọn; test paste ảnh khác bài, ID collision, Undo, format và hình học.
- [x] 10.3 Chuyển căn đoạn và Find/Replace; test qua nhiều run/slide, một Undo và giữ alignment sau PPTX roundtrip/layout.
- [ ] 10.4 Hoàn thiện phần Home còn lại trong DECKCRAFT_PORT.md; kiểm chứng command, Undo, persistence và UI tương ứng.
- [ ] 10.5 Chuyển các lệnh Insert còn thiếu; kiểm chứng nội dung chỉnh sửa được, Undo và PPTX/PDF roundtrip.
- [ ] 10.6 Chuyển Draw và Design; kiểm chứng ink, theme/master/layout/size, Undo và đầu ra.
- [ ] 10.7 Chuyển Transitions và Animations; kiểm chứng scheduler, preview và OOXML.
- [ ] 10.8 Chuyển Slide Show và Record; kiểm chứng cửa sổ native, ghi media, timing, export và cleanup.
- [ ] 10.9 Chuyển Review và View còn thiếu; kiểm chứng dữ liệu nhận xét, các view, phím tắt và file.
- [ ] 10.10 Build bản chạy sau từng nhóm port và cập nhật bằng chứng; không báo toàn bộ Ribbon hoàn tất khi còn command thiếu.

## 11. Bố cục và quản lý slide trong Home

- [x] 11.1 Thêm placeholder theo cặp idx/role, bốn layout dựng sẵn và UI Apply/Reset; test giữ nội dung khi đổi layout và Undo khôi phục bảng layout.
- [x] 11.2 Lưu/mở layout và placeholder bằng PresentationML, cập nhật quan hệ khi đổi layout trên file đã mở; test roundtrip, graph hợp lệ và giữ extension Master.
- [x] 11.3 Dùng định dạng placeholder trong render, editor và clipboard; test cỡ chữ kế thừa, paste/duplicate thành đối tượng tự do và không xuất hint ra PDF.
- [ ] 11.4 Thêm Section, ẩn slide và điều hướng bỏ qua slide ẩn; test command, Undo, UI và PPTX roundtrip trước khi đánh dấu đạt.
