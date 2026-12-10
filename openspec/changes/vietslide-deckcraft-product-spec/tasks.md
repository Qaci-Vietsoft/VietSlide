# Tasks

Tất cả checkbox dưới đây là công việc triển khai/nghiệm thu của change mới, chưa tự đánh dấu từ kết quả PoC hoặc baseline cũ. Mỗi task phải ghi bằng chứng theo requirement ID trước khi hoàn tất.

## 1. Đồng bộ nền và baseline

- [ ] 1.1 Đồng bộ `openspec/config.yaml`, TECHNICAL và ERD theo DeckCraft, phân biệt model RAM với SQL; kiểm tra không còn chỉ dẫn bắt sản phẩm dùng năm crate/egui PoC và giữ lịch sử change cũ (VS-PLAT-01).
- [ ] 1.2 Tạo ma trận requirement/platform/build/fixture/expected/actual/evidence; nhập baseline đã có dưới nhãn CLI hoặc source, giữ GUI chưa kiểm tra; kiểm tra đủ mọi ID trong tám spec (VS-PLAT-03).
- [ ] 1.3 Rà nhận diện, profile và dịch vụ upstream trên bản đóng gói; chạy test định danh/profile thực, kiểm tra About, license/notice và chạy cùng cấu hình DeckCraft không đổi dữ liệu upstream (VS-PLAT-01/02).
- [ ] 1.4 Ghi phiên bản toolchain/lockfile/build và hướng dẫn build bằng helper hiện có; xác minh executable tạo được, tên VietSlide và ma trận ghi riêng Windows/macOS/Linux/WASM (VS-PLAT-03).

## 2. Workspace và Ribbon

- [ ] 2.1 Hoàn thiện/kiểm tra New, Template, Open và Recent qua GUI; thử sửa bài từ mẫu và mở file hỏng để chứng minh mẫu/tài liệu hiện tại không đổi (VS-UI-01).
- [ ] 2.2 Rà toàn bộ tab, trạng thái lệnh và điều khiển thu gọn/mở rộng Ribbon; kiểm tra từng tab bằng ảnh đúng cửa sổ, lệnh ngoài phạm vi có lý do và thao tác UI không làm dirty (VS-UI-02).
- [ ] 2.3 Hoàn thiện workspace, zoom và ngăn phải theo spec; kiểm tra chọn đối tượng không tự mở inspector, zoom không đổi hình học và Cancel của đóng/tạo/mở giữ bài (VS-UI-03).
- [ ] 2.4 Ghi hướng dẫn GUI và bằng chứng thao tác workspace; đối chiếu các scenario VS-UI-01..03 với bản build và ghi rõ mục chưa đạt.

## 3. Slide, layout, master và theme

- [ ] 3.1 Hoàn thiện slide CRUD/reorder/hide/Section qua command; chạy scenario nhân bản ảnh rồi xóa nguồn, xóa Section giữ slide và Undo một bước (VS-SLIDE-01).
- [ ] 3.2 Hoàn thiện ánh xạ placeholder khi đổi layout; test chuyển hai vùng nội dung sang title-only, Undo và native/PPTX round-trip không mất nội dung hoặc lưu hint (VS-SLIDE-02).
- [ ] 3.3 Hoàn thiện kế thừa và override theme/master/layout; test đổi màu theme chỉ cập nhật phần liên kết và Undo phục hồi (VS-SLIDE-03).
- [ ] 3.4 Hoàn thiện Reset; test giữ chữ/đối tượng tự do, phục hồi vị trí/kiểu placeholder, Undo và lưu/mở lại; ghi hướng dẫn tính năng 1 kèm fixture (VS-SLIDE-04).

## 4. Nội dung và canvas

- [ ] 4.1 Rà insert/edit/transform/alignment/z-order đi qua command; test zoom 100/150%, hình học PDF và giá trị âm/NaN/infinity bị từ chối không đổi history (VS-CONTENT-01).
- [ ] 4.2 Hoàn thiện định dạng vùng chọn/caret/toàn hộp; test chọn một từ bật nghiêng, Undo/Redo và PPTX round-trip không đổi kiểu ngoài vùng chọn (VS-CONTENT-02).
- [ ] 4.3 Kiểm tra IME thực bằng UniKey/EVKey trên Windows; chạy nhập/hủy preedit tiếng Việt, caret/selection/clipboard và lưu/mở lại, lưu video hoặc log phù hợp (VS-CONTENT-02).
- [ ] 4.4 Hoàn thiện nhóm lồng, ungroup và paste tài nguyên độc lập; test nhóm xoay sai số góc ≤0,1 đơn vị, copy ảnh sang bài khác rồi xóa nguồn và Undo (VS-CONTENT-03).
- [ ] 4.5 Hoàn thiện chỉnh ô/hàng/cột bảng; test thêm/xóa/sửa, Undo và native/PPTX round-trip giữ cấu trúc có thể sửa (VS-CONTENT-04).
- [ ] 4.6 Hoàn thiện dữ liệu biểu đồ cột/đường/tròn; test 10→20, lỗi category/series, Undo và native/PPTX round-trip; ghi hướng dẫn và fixture tính năng 2 (VS-CONTENT-04).

## 5. Trình chiếu và Presenter

- [ ] 5.1 Hoàn thiện start/current/fullscreen/Escape/skip-hidden và biên; chạy bài `[hiện, ẩn, hiện]`, tất cả ẩn và mở trực tiếp slide ẩn, xác minh không làm dirty (VS-SHOW-01/02).
- [ ] 5.2 Hoàn thiện Presenter với current/next/notes/clock/elapsed và chọn màn hình; kiểm tra hai màn hình thật không lộ notes và fallback một màn hình (VS-SHOW-03).
- [ ] 5.3 Ghi hướng dẫn, cấu hình màn hình và bằng chứng riêng audience/Presenter; đối chiếu toàn bộ scenario trình chiếu, không dùng CLI thay cho đa màn hình (VS-SHOW-01..03).

## 6. Hiệu ứng

- [ ] 6.1 Hoàn thiện None/Fade, preview, duration và Apply All; test ba slide 500 ms, round-trip và Undo một bước (VS-FX-01).
- [ ] 6.2 Hoàn thiện timeline object Fade/order/delay/trigger; dùng đồng hồ điều khiển trong test để xác minh A/B/C và reset phiên, sau đó kiểm tra GUI phát thật (VS-FX-02).
- [ ] 6.3 Chặn timing âm/không hữu hạn và xử lý effect chưa hỗ trợ; test không đổi history khi lỗi, cảnh báo trước ghi và tài liệu hướng dẫn giới hạn (VS-FX-03).

## 7. Media

- [ ] 7.1 Chạy PoC backend/codec hiện có với WAV PCM và MP4 H.264/AAC theo spec; ghi build feature, fixture và dependency/notice, không đánh dấu hỗ trợ nếu chỉ chèn được (VS-MEDIA-02).
- [ ] 7.2 Hoàn thiện đóng gói asset, vị trí/kích thước và Undo; test di chuyển file nguồn sau lưu và mở lại vẫn phát được (VS-MEDIA-01).
- [ ] 7.3 Hoàn thiện play/pause/volume/start/autoplay/loop; test video 10 giây bắt đầu giây 2 và không tự phát khi chỉ chọn ở editor; lưu/mở lại giữ cấu hình (VS-MEDIA-02).
- [ ] 7.4 Hoàn thiện vòng đời và thông báo lỗi; test codec không hỗ trợ, thiết bị không khả dụng, Escape/rời slide dừng tiếng và mở phiên mới đúng cấu hình; ghi ma trận codec Windows (VS-MEDIA-03).

## 8. File I/O và recovery

- [ ] 8.1 Kiểm tra native/PPTX round-trip theo fixture nội dung đã hỗ trợ; thêm test file hỏng không thay session/history và ghi sai số hình học (VS-IO-01).
- [ ] 8.2 Hoàn thiện save transaction và recovery; failure injection hết dung lượng/ghi lỗi trên Windows, kiểm tra file cũ còn đọc được, dirty còn đúng và phục hồi không ghi đè bản lưu (VS-IO-02).
- [ ] 8.3 Rà OOXML passthrough, relationship và asset GC; test thành phần chưa hỗ trợ được giữ hoặc cảnh báo Save Copy/Cancel trước ghi, cập nhật bảng giới hạn PPTX (VS-IO-03).
- [ ] 8.4 Kiểm tra/hoàn thiện PDF CPU, font/clipping/lớp/slide ẩn và commit an toàn; test hai trang tiếng Việt trích xuất được, thiếu font và hủy/lỗi không hỏng PDF cũ; ghi hướng dẫn xuất (VS-IO-04).

## 9. Nghiệm thu tích hợp Windows

- [ ] 9.1 Tạo fixture và instrumentation SLO theo design; chạy đủ mẫu ba lần, ghi p95 drag/IME/Presenter cùng cấu hình và giữ cổng chưa đạt nếu thiếu đo (VS-PLAT-04).
- [ ] 9.2 Chạy luồng GUI tạo bài → thiết kế → nội dung → hiệu ứng/media → Presenter → save/reopen/PDF; đối chiếu mọi requirement với bằng chứng đúng build, không suy từ số tab (VS-PLAT-03 và tám capability).
- [ ] 9.3 Chạy fmt/Clippy và test liên quan trên nền mới, kiểm tra tầng/asset, đóng gói executable/notice và checksum; ghi test chưa chạy/nền tảng chưa kiểm tra, xác minh hướng dẫn rollback và bản build cuối (VS-PLAT-01..03).

## Workflow follow-up

- Chỉ triển khai khi có yêu cầu tiếp theo; lượt này dừng ở đặc tả và bản Word/PDF.
- Sau triển khai và verify, review kết quả rồi archive theo quy trình OpenSpec. Không archive chỉ vì đủ artifact hoặc tự chuyển task change cũ sang hoàn tất.
