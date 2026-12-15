# Tasks

Mỗi nhóm kết thúc bằng đầu ra và kiểm tra của chính nhóm đó. Checkbox chỉ đánh dấu khi đầu ra và kiểm tra tương ứng đã có; việc lập tài liệu không tính là đã triển khai tính năng. Tên command/module mới trong design là đề xuất.

## 1. Nguồn mẫu và cổng PoC

- [x] 1.1 Chốt manifest nguồn MIT đã cài, phạm vi được chuyển và giấy phép từng font/ảnh; kiểm tra hash/revision đối chiếu `docs/ai-slide-skills.json`, lưu notices cho tài nguyên được dùng.
- [x] 1.2 Tạo bộ đầu vào tiếng Việt ngắn/dài/nguyên văn cho đồ án, báo cáo số liệu và giới thiệu sản phẩm; kiểm tra có dữ liệu chuẩn và các trường hợp lỗi, dùng nội dung/tài sản được phép.
- [x] 1.3 Dựng 3 recipe PoC bằng model Rust: bìa, so sánh, chữ/ảnh; render contact sheet, sửa trực tiếp một đối tượng, Apply/Undo và lưu/mở lại PPTX để chứng minh không là ảnh phẳng.
- [x] 1.4 Thử đo overflow/glyph coverage với tiếng Việt và nhóm xoay; giữ ảnh/bounds so sánh, ghi giới hạn phát hiện và số đo render trên cấu hình thử trước khi đóng cổng PoC.

## 2. Catalog nền và materializer

- [x] 2.1 Bổ sung metadata recipe/theme/slot/source và tra cứu catalog ổn định; test ID/version lạ, thiếu slot và tương quan slot sau đổi theme.
- [x] 2.2 Materialize 8 layout nền thành chữ/hình chỉnh sửa được, gắn binding slot; test nội dung thiếu/dư, đối tượng khóa và không mất nội dung khi đổi mẫu.
- [x] 2.3 Thêm 3 theme bằng token màu/font/typography, resolve theo kích thước trang; render 24 tổ hợp và kiểm tra tiếng Việt, thiếu ảnh/font, không co nội dung chính dưới ngưỡng preset.
- [x] 2.4 Thêm gallery có thumbnail lazy-load và áp dụng thử offline; kiểm tra Native/WASM, điều hướng bàn phím, bài 4:3 không tự kéo giãn, cập nhật tài liệu cách dùng catalog.

## 3. Context và kế hoạch thiết kế v2

- [x] 3.1 Thêm context thiết kế hiệu lực và capabilities; test kế thừa master/layout, local/world transform nhóm và không lộ slide/notes/asset ngoài scope.
- [x] 3.2 Thêm decoder v2 và operation compose recipe có kiểu; test version/schema/slot/ID lạ, đầu vào quá lớn, số không hữu hạn và giới hạn operation; chạy lại toàn bộ test hợp đồng v1.
- [x] 3.3 Thêm thao tác style/bounds/alignment/fill/assetRef được công bố; test mục tiêu khóa, asset không được duyệt, theme dùng chung không sửa ngoài phạm vi và lỗi giữa kế hoạch không gây thay đổi dở dang.
- [x] 3.4 Viết tài liệu API/capability và ví dụ v1/v2; thử ví dụ qua test hoặc control/headless trên tài liệu mẫu, không dùng raw command do model sinh.

## 4. Draft và kiểm tra cục bộ

- [x] 4.1 Lưu draft biệt lập gắn UID/revision/plan hash/asset digest, giữ asset đang dùng; test preview/cancel không đổi document/dirty/history và dọn draft không mất asset của undo.
- [x] 4.2 Render draft bằng cùng pipeline CPU của file.render/PDF; kiểm tra ảnh có đúng thay đổi dự kiến trong khi slide thật còn nguyên, benchmark mục tiêu render trong design.
- [x] 4.3 Tạo báo cáo overflow, glyph thiếu, ngoài canvas và overlap candidates; đối chiếu với fixture/ảnh thật, test overlay chủ đích không bị coi là lỗi chắc chắn.
- [ ] 4.4 Hiện báo cáo kèm vị trí và phương án đổi layout/tách trang; kiểm tra ca nguyên văn giữ đủ chữ, số liệu không đổi và không auto-shrink vô hạn; cập nhật docs giới hạn local QA.

## 5. Agent thiết kế và quyền xem ảnh

- [ ] 5.1 Route tác vụ thiết kế qua capabilities v2, chọn recipe/slot/theme trước chỉnh vi mô; fake-provider test request đúng phạm vi, plan decode/preview hợp lệ và câu hỏi thông thường vẫn dùng v1.
- [ ] 5.2 Bổ sung payload ảnh cho adapter/model công bố vision, với đồng ý riêng; fake-provider test không có ảnh khi chưa đồng ý, model text-only hoặc scope selection; kiểm tra kích thước request và không tự đổi provider.
- [ ] 5.3 Bổ sung vòng sinh/render/check/sửa có giới hạn 1+2, cấu hình token và giới hạn ảnh; test hết lượt, lỗi API, Dừng, timeout và kết quả muộn không commit hoặc tiếp tục gọi ngầm.
- [ ] 5.4 Chạy PoC một model vision thật do người dùng cấu hình với ngân sách được chọn; lưu kết quả nhận xét gắn ảnh, số lượt gọi và lỗi còn lại, không ghi key/dữ liệu nhạy cảm vào báo cáo; giữ hướng dẫn dùng model text-only.

## 6. Trải nghiệm duyệt và áp dụng

- [ ] 6.1 Nối gallery/chọn phong cách và phạm vi vào pane AI hiện có; test keyboard/focus, Light/Dark, 1280×720 và 1920×1080; chụp UI thật với accessibility tree.
- [ ] 6.2 Hiển thị contact sheet trước/sau theo slide, thay đổi nội dung/hình thức, ngân sách và trạng thái đang làm/còn lỗi/chờ duyệt; kiểm tra người dùng phân biệt được đề xuất với thay đổi đã áp dụng.
- [ ] 6.3 Apply một transaction có revalidation rồi Undo/Redo toàn kế hoạch; test đổi tài liệu, sửa tay, xóa asset hoặc target trong lúc chờ và đổi master dùng chung không vượt scope.
- [ ] 6.4 Cập nhật tài liệu in-app chat, schema/ERD khái niệm và catalog tính năng theo triển khai thật; đối chiếu UI/command/docs không có nút thành công giả hoặc capability chưa thực hiện.

## 7. Mở rộng đủ kho 15 × 7

- [ ] 7.1 Bổ sung phân cách phần, agenda, bảng và timeline; render/test nội dung dài, sửa từng thành phần và round-trip PPTX, chỉ công bố recipe đạt.
- [ ] 7.2 Bổ sung biểu đồ, trích dẫn và kết thúc; test chart/table giữ dữ liệu và chỉnh sửa được, không dùng ảnh screenshot thay cho chart; cập nhật metadata slot và tài liệu catalog.
- [ ] 7.3 Hoàn thiện 7 theme đã chọn, render 105 tổ hợp 15×7 và contact sheet; kiểm tra không có glyph lỗi, thiếu asset, clipping nghiêm trọng hoặc template chỉ đổi màu để tăng số layout.
- [ ] 7.4 Đo cache/khởi động/render cho bài mẫu theo design; test cache có giới hạn và gallery offline, giữ số đo/cấu hình và xử lý PoC không đạt trước khi ghi hoàn thành.

## 8. Nghiệm thu tích hợp và bàn giao

- [ ] 8.1 Dùng Agent dựng ba bài tiếng Việt 5–10 slide: đồ án, số liệu, sản phẩm; lưu brief, bản nháp, ảnh trước/sau, PPTX/PDF và kết quả model thật, kiểm tra đủ nội dung theo brief.
- [ ] 8.2 Chạy kiểm tra tích hợp Apply/Cancel/Undo/Redo và reopen PPTX; so sánh PDF với render CPU, kiểm tra trong PowerPoint nếu có môi trường được phép và ghi phạm vi tương thích thực tế.
- [ ] 8.3 Chạy fmt, Clippy/test cho crate thay đổi, `cargo xtask wasm`, assets/layers khi liên quan; phân biệt test giả lập, local QA, model thật và kiểm tra bằng mắt trong báo cáo.
- [ ] 8.4 Người dùng xem contact sheet/slide đầy đủ và đánh giá bốn tiêu chí thẩm mỹ theo design; giải quyết lỗi P0/P1 và ghi các giới hạn/cảnh báo còn lại, không đánh dấu xong chỉ dựa trên test tự động.
- [ ] 8.5 Build bản bàn giao có tên/hash/bằng chứng kiểm tra, hướng dẫn chạy và rollback; mở bản mới kiểm tra một lượt end-to-end trước khi thông báo kết quả.

## Workflow follow-up

- Sau nghiệm thu, dùng quy trình OpenSpec để đồng bộ spec và archive khi được yêu cầu; giữ nguồn mẫu/notices và bằng chứng kiểm tra cùng phiên bản phát hành.
- Vai trò phối hợp gợi ý: Codex phụ trách engine/giao thức/review; Claude phụ trách nội dung, recipe và contact sheet; Antigravity phụ trách gallery/pane và automation UI. Các vai trò là phân công đề xuất, chưa tự khởi chạy agent khác; không cho nhiều agent cùng sửa một vùng source chưa thống nhất.
