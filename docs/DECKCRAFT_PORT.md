> **Nền mới từ 2026-12-08:** VietSlide dùng checkout DeckCraft trong `deckcraft-base/`; executable hiện tại là `dist/VietSlide.exe`. Nội dung bên dưới mô tả PoC/lộ trình port cũ, không phải kết quả kiểm chứng nền mới. Xem [DECKBASE_MIGRATION.md](DECKBASE_MIGRATION.md).

# Chuyển chức năng Ribbon từ DeckCraft sang VietSlide

## Nguồn đã tải

Repository: https://github.com/storytold/deckcraft. Revision cố định: `27dd4570b7e34c4479d46fe5371df72c17aa83a7`.
Checkout tham khảo: `D:/VietSlide-reference-deckcraft` (không phải dependency runtime). MIT notice được giữ tại `licenses/deckcraft/LICENSE-MIT` và `THIRD_PARTY_NOTICES.md`.

DeckCraft 0.20 dùng model/engine riêng, egui 0.37 và nhiều crate `craft-libs`; VietSlide hiện dùng model/engine riêng và egui 0.38. Vì vậy chuyển hành vi và phần thuật toán phù hợp sang Command của VietSlide, không trộn hai model độc lập hoặc chỉ sao chép nút.

Danh sách ID lệnh trích từ nguồn: [deckcraft-ribbon.json](reference/deckcraft-ribbon.json). Đây là kiểm kê tĩnh ban đầu, chưa bao phủ menu động và không có nghĩa tất cả lệnh đã port hoặc được kiểm chứng.

## Đã nối trong đợt Home đầu tiên

- Clipboard: Cắt/Sao chép/Dán đối tượng, chụp media và định dạng nguồn; paste cấp ID mới, remap ảnh khi dán sang bài khác. Chữ đang sửa dùng clipboard text của widget. Dán văn bản ngoài vào canvas tạo hộp chữ.
- Font: chọn font/cỡ/đậm/màu, tăng giảm cỡ, xóa định dạng trực tiếp. Format Painter cho chữ → chữ hoặc hình → hình giữ nội dung đích.
- Paragraph: trái/giữa/phải/đều cho toàn hộp. Đã mở rộng model, CPU layout, inline editor và PPTX reader/writer; không dùng khoảng trắng để giả căn lề.
- Arrange: căn sáu hướng theo slide, đưa lên/xuống lớp, nhân bản/xóa và ngăn chọn đối tượng bị che.
- Editing: Ctrl+F/H mở tìm/thay thế toàn bài, nhảy đến đối tượng, thay tất cả qua một command/Undo; tìm phân biệt hoa/thường và khớp cả qua nhiều text run.
- Các lệnh mới cũng được mở từ tab Xem lại và Xem khi phù hợp.

## Còn phải chuyển để đáp ứng toàn bộ thanh tab

| Tab | Phần còn thiếu chính |
|---|---|
| Home | italic/underline/strike/super/subscript, bullets/spacing, multi-select/group/distribute, quick shape styles và Design Ideas |
| Insert | Shape gallery, table/chart/SmartArt, link/action, equation, footer/date/page number, audio/video |
| Draw | Bút, marker, tẩy, stroke/ink và chuyển nét vẽ |
| Design | Theme gallery, variants, background, slide size, master/layout editor |
| Transitions | Gallery, options, duration, click/time, apply all và preview |
| Animations | Gallery, animation pane, timeline, order, delay và triggers |
| Slide Show | Presenter notes/timer/next, monitor selection, custom shows và rehearsal |
| Record | Narration, camera/screen capture, recording timing và video export |
| Review | Comments, spellcheck, compare/merge, accessibility và dịch vụ dịch |
| View | Sorter/outline/notes/master, ruler/grid/guides và quản lý cửa sổ |

Không đánh dấu các mục này hoàn tất dựa vào việc DeckCraft có mã nguồn hoặc VietSlide có tab. Từng mục cần UI, command thật, Undo, roundtrip và kiểm thử tương ứng.

## Bằng chứng kiểm tra đợt đầu

- `cargo test --workspace`: 50 test qua, 1 benchmark ignored có chủ đích. Sau đó bổ sung test input egui `clipboard_events_cut_paste_and_undo_use_object_commands` để kiểm tra chuỗi Copy/Paste/Cut/Paste/Undo từ sự kiện UI thật.
- `cargo clippy --workspace --all-targets -- -D warnings` và build release: qua.
- Kiểm thử cửa sổ Windows: mở bản release, tạo bài và hộp chữ, gõ phím trực tiếp, Escape khỏi text edit, Ctrl+C/V tạo đối tượng mới với vị trí lệch 24 đơn vị; nút Giữa đưa đoạn vào giữa hộp. Có thử `sky.type_text` nhưng chuỗi Unicode không xuất hiện; không lấy bước đó làm bằng chứng IME thực hoạt động. UniKey/EVKey vẫn cần kiểm chứng riêng.
- Trình chiếu native: bài hai slide (trang 1 có chữ, trang 2 trống). F5 từ slide 2 mở trang 1; Right → trang 2; Left → trang 1; Escape đóng cửa sổ khán giả. Shift+F5 mở ngay trang 2. Đây là kiểm tra chức năng cơ bản, chưa đo p95 sync/multi-monitor/DPI/Presenter.
- Chưa thử lần lượt tất cả dialog/toolbar ngoài các thao tác nêu trên. Chưa tuyên bố toàn bộ Home hoặc tất cả tab đã được chuyển.

## Cập nhật bố cục và Reset

- Home → Bố cục hiện có Trống, Tiêu đề, Tiêu đề và nội dung, Hai cột nội dung. Bài mới mặc định vẫn là Blank; không tự đổi thành slide bìa.
- Placeholder được nhận diện bằng `(idx, role)`, có hình học và kiểu chữ trong layout. Ô cũ không có trong layout mới được giữ thành đối tượng tự do. Đặt lại bố cục khôi phục hình học/kiểu chữ của ô và giữ nội dung.
- New Slide trong UI dùng layout của slide đang chọn. Clipboard/nhân bản riêng một placeholder tạo đối tượng tự do nhưng giữ cỡ chữ đang nhìn thấy.
- PPTX có layout parts, placeholder tags, quan hệ Master/Layout/Slide và default run properties. Tệp đã mở được patch quan hệ layout; extension ngoài vùng sửa trong Master được giữ nguyên.
- Reader xử lý placeholder có hình học lấy từ layout khi slide không ghi xfrm riêng. Đây chưa phải hỗ trợ đầy đủ mọi kiểu layout/Master của tài liệu ngoài, đặc biệt kế thừa geometry/style từ Master hoặc có nhiều theme.
- Gợi ý “Nhấp đúp để…” chỉ là overlay của editor; không được ghi vào PPTX/PDF.

Kiểm chứng: 57 test trong workspace qua (1 benchmark ignored), thêm test XML master list thiếu/rỗng/prefix khác, vòng đổi layout sau khi mở file, placeholder thiếu xfrm, Reset/Undo và không xuất hint. Clippy không warning. Sau bổ sung paragraph default styles, năm test tích hợp layout được chạy lại và qua. pypdf xác nhận PDF trống không có hint và PDF tiêu đề chứa “Báo cáo có bố cục”; PDFium được dùng để xem bản render.

Bản build cập nhật: `target/release/VietSlide-Layouts.exe`. File exe cũ đang chạy được giữ nguyên; bản mới được link sang tên riêng, không đóng hoặc ghi đè cửa sổ đang có nội dung chưa lưu. Đã mở bản mới trên Windows; kiểm tra click menu/Reset trực tiếp chưa hoàn tất do công cụ báo có user input. Không ghi kiểm tra GUI đó là đã đạt.

Section, ẩn slide và các phần Home còn thiếu tiếp tục được theo dõi, không đánh dấu toàn bộ Home hoàn tất.


## Cập nhật Section và ẩn slide

- Home → Section mở cửa sổ quản lý nhóm. Nhập tên và thêm nhóm tại slide hiện tại; chọn nhóm để đổi tên hoặc xóa tên nhóm. Xóa Section giữ toàn bộ slide và ghép vào nhóm kề bên. Nhóm rỗng vẫn có trong cửa sổ quản lý.
- Filmstrip hiển thị tên nhóm trước slide đầu tiên. Thêm/nhân bản slide nhận nhóm của trang lân cận; xóa và chuyển slide cập nhật danh sách thành viên. Mọi thay đổi đi qua command transaction và Undo/Redo. Chuyển tới đúng vị trí hiện tại không đổi nhóm.
- Menu chuột phải thumbnail có Ẩn slide/Hiện slide và nhãn (Ẩn). Trạng thái lưu bằng thuộc tính `p:sld show="0"` và đọc được cả `false`.
- F5 chọn slide hiện đầu tiên, từ chối bắt đầu nếu tất cả đều ẩn. Shift+F5 là yêu cầu mở trực tiếp slide hiện tại nên vẫn có thể xem một slide ẩn; điều hướng tuần tự bỏ qua slide ẩn và giữ nguyên trang khi không còn trang hiện ở hướng đó.
- PPTX Section dùng extension p14 chuẩn. Sau sửa thứ tự, danh sách thành viên được cập nhật theo numeric slide ID của output. Đọc được file có numeric IDs không liên tiếp; giữ GUID nhóm đã nhập, extension của Section và extension khác của presentation trong fixture kiểm thử. Đây chưa phải xác nhận mở không repair bằng PowerPoint thật.
- Có sửa vùng patch danh sách slide: chỉ thay danh sách con trực tiếp của presentation, không thay nhầm danh sách slide bên trong Section. Phần XML ngoài vùng thay được giữ nguyên.

Kiểm chứng: `cargo test --workspace` có 62 test qua, 1 benchmark ignored; fmt và Clippy all-targets qua. Test mới gồm nhóm/Undo, chuyển/nhân bản/xóa slide, invalid rename không đổi model, ẩn/hiện qua cả fresh và patched PPTX, bỏ qua trang ẩn hai chiều, tất cả slide ẩn, giữ GUID và extension ngoài vùng sửa. Fixture: `docs/poc/artifacts/sections/sections-roundtrip.pptx`.

Bản chạy: `target/release/VietSlide-Sections.exe`. Build dùng tên riêng để giữ bản Layouts đang chạy. Đã yêu cầu mở bản mới, nhưng kiểm tra GUI chưa hoàn tất: công cụ báo `user input was detected in this window`, tiếp đó `foreground window did not report a process id`; danh sách cửa sổ VietSlide trả về rỗng. Không ghi test click Section/menu ẩn slide là đã qua. Task 11.4 vẫn mở vì còn bước GUI.


## Cập nhật Ribbon — 2026-12-08

- Tiếp tục theo yêu cầu người dùng; bản Antigravity chưa được tiếp quản.
- Title/tabs nền sáng, tên tài liệu giữa, nút Present cam. Có hàng tab Draw/Record nhưng giữ disabled vì chưa có chức năng.
- Home dùng nhóm Clipboard/Slides/Font/Paragraph/Drawing/Design/Editing; icon Fluent UI MIT cho các thao tác chính, căn đoạn có icon. Arrange gom vào menu, Slides bỏ các hàng lặp để giảm chiều cao. Nhân bản/xóa slide vẫn ở menu thumbnail và shortcut.
- Cửa sổ khởi động 1280x720, minimum 960x600 và maximize để tránh bị cắt trên màn hình nhỏ. Tên tài liệu được clip trong vùng riêng. Undo/Redo thay glyph bằng SVG.
- egui_extras SVG loader là dependency optional của feature screen; không nối thư viện UI của DeckCraft.
- `cargo test --workspace --locked`: 62 pass, 1 benchmark ignored. fmt/Clippy all-targets qua. Sau thay đổi size/icon cuối cùng có chạy lại app tests; kết quả ghi bổ sung dưới đây.
- Build mới: `target/release/VietSlide-Ribbon-Preview.exe`. Giữ các exe cũ, không đóng hoặc ghi đè tài liệu người dùng đang sửa.
- Có quan sát cửa sổ bản Ribbon đầu, chưa kiểm tra đủ Preview sau sửa. Công cụ chặn click do có user input và lần refresh trả về app khác; đã dừng gửi input. Xem `design-qa.md` với `final result: blocked`. Không tick các task GUI hay tuyên bố giống 1:1.

Sau thay đổi size/icon cuối: `cargo test -p vietslide-desktop --lib` có 19/19 test qua; fmt và Clippy all-targets qua.
