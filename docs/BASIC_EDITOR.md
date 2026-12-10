> **Nền mới từ 2026-12-08:** VietSlide dùng checkout DeckCraft trong `deckcraft-base/`; executable hiện tại là `dist/VietSlide.exe`. Nội dung bên dưới mô tả PoC/lộ trình port cũ, không phải kết quả kiểm chứng nền mới. Xem [DECKBASE_MIGRATION.md](DECKBASE_MIGRATION.md).

# VietSlide — Luồng biên tập cơ bản

Ngày: 2026-12-07. Nền tảng kiểm tra: Windows hiện tại. Đây là luồng nền của ứng dụng; không phải tuyên bố đã hoàn thành PowerPoint 2016 hoặc toàn bộ tính năng 1 và 2.

## Cách dùng

1. Chọn Bài thuyết trình trống hoặc mở PPTX. Bài mới vẫn là một slide Blank.
2. Trang đầu → Thêm slide; nhấp phải thumbnail để nhân bản, xóa hoặc chuyển lên/xuống. Luôn giữ ít nhất một slide.
3. Chèn → Hộp chữ, Ảnh từ máy (PNG/JPEG) hoặc Chữ nhật. Hộp chữ vào chế độ sửa ngay; có thể nhấp đúp hoặc F2 để sửa lại.
4. Với chữ đang chọn: chọn font, cỡ chữ, đậm và màu. Hiện định dạng áp dụng cho toàn hộp, chưa phải vùng ký tự được chọn.
5. Kéo đối tượng để di chuyển; kéo ô vuông dưới phải để resize. Bảng bên phải cho sửa X/Y/rộng/cao và màu nền hình. Mũi tên dịch 1 đơn vị, Shift+mũi tên dịch 10 đơn vị.
6. Ctrl+D nhân bản đối tượng, Delete xóa. Lên trên cùng/Xuống dưới cùng đổi thứ tự lớp. Ctrl+Z Undo, Ctrl+Y hoặc Ctrl+Shift+Z Redo. Chữ có clipboard do widget xử lý; chưa có clipboard đối tượng liên tài liệu.
7. Ctrl+M thêm slide sau slide hiện tại. Ctrl+N/O/S tạo/mở/lưu; Ctrl+Shift+S lưu thành. Lệnh mở/tạo/đóng có bảo vệ thay đổi chưa lưu.
8. F5 trình chiếu từ đầu; Shift+F5 từ slide đang chọn. Cửa sổ khán giả fullscreen dùng Right/PageDown/Space để tiếp, Left/PageUp để lùi và Escape để thoát.
9. Tệp → Xuất PDF. Chỉ báo thành công sau khi tạo và ghi tệp hoàn tất.

## Thay đổi code

- `engine/command`: MoveSlide, MoveElement, DuplicateElement. Dùng ID mới cho bản sao, giữ tham chiếu ảnh dùng chung; sửa bài qua command/history.
- `engine/text_bridge`: reconcile_plain_text giữ các run không thuộc vùng sửa; widget không ghi IME preedit vào model.
- `desktop/editing`: hành động dùng chung, sửa chữ tại chỗ và inspector. `chrome` giữ Ribbon, thumbnail và shortcut.
- `desktop/rendering`: cache CPU SlideDisplayList theo revision và geometry preview. Canvas, thumbnail và cửa sổ khán giả dùng bố cục CPU cùng pipeline PDF; lỗi thiếu font hiển thị rõ.
- Font cục bộ trên Windows: Segoe UI, Arial, Calibri, Times New Roman và bản đậm nếu có. Không đóng gói font hệ thống vào bộ cài. Font ngoài danh sách hiện có thể báo chưa dựng/xuất được.
- Sửa lỗi click không kéo vẫn giữ pending geometry; chuyển tài liệu hủy tương tác cũ và xóa cache. Đóng từ trang đầu cũng bảo vệ bài chưa lưu.

## Bằng chứng

- Test engine kiểm tra reorder/ID/Undo, layer, nhân bản ảnh và giữ asset qua history.
- Test input egui kiểm tra nhấp/thả không mắc drag, Ctrl+D/Z/M, đúng F5/Shift+F5 và IME preedit/commit tiếng Việt.
- Test tích hợp gọi cùng đường xử lý mà picker sử dụng: chèn PNG thật, text tiếng Việt và hình, hai slide, reorder, xóa/Undo/Redo, lưu/mở lại, sửa và lưu tiếp, xuất PDF.
- Fixture tạo tự động: `docs/poc/artifacts/basic-editor/basic-editor.pptx` và `.pdf`; PDF được đọc bằng pypdf, raster bằng PDFium để kiểm tra độc lập.

## Giới hạn chưa nghiệm thu

Chưa chứng minh độ trễ IME với UniKey/EVKey thực, DPI nhiều màn hình, font thay thế, sửa text đã xoay, rendering glyph phức tạp hoặc pixel-perfect với PowerPoint. Các gate Phase 0 này giữ nguyên trạng thái mở. Chưa có title placeholder/layout/theme editor, group/multiselect/rotate, table/chart/SmartArt, animation, media, Presenter notes/timer hoặc print. Không coi các nút disabled là chức năng đã làm. Native khác và WASM chưa có đủ picker/font/export UI.

## Kết quả chạy ngày 2026-12-07

- `cargo test --workspace`: 46 test qua, 1 benchmark có chủ đích để ignored. Không tính benchmark ignored là đã chạy.
- `cargo fmt --all --check` và `cargo clippy --workspace --all-targets -- -D warnings`: qua.
- `cargo build --release -p vietslide-desktop`: qua; executable `target/release/vietslide-desktop.exe` khoảng 18.1 MiB trên máy này. Đây chưa phải bộ cài hoặc số đo RAM.
- pypdf đọc đủ 2 trang và chuỗi “Bài thuyết trình tiếng Việt”; PDFium raster hai trang, đã xem trang chứa chữ/hình/ảnh không bị chồng che trong fixture.
- Đã mở bản release thật và quan sát được Start → Editor. Thao tác chuột tiếp theo bị công cụ từ chối do có user input; chưa hoàn tất kiểm tra fullscreen/điều hướng/Escape trên cửa sổ native thật. Task 9.5 giữ mở, không ghi gate multi-monitor/Presenter đạt.
- Luồng picker dialog, DPI khác, PowerPoint repair thực và UniKey/EVKey thực chưa được kiểm chứng trong đợt này. Test IO dùng cùng handler phía sau picker, không phải bằng chứng đã thao tác hộp chọn tệp thật.

## Cập nhật sau khi chuyển nhóm Home từ DeckCraft

Bổ sung Clipboard đối tượng, Format Painter, căn theo slide, ngăn chọn, tăng/giảm cỡ và xóa kiểu, căn đoạn văn và Find/Replace. Xem [DECKCRAFT_PORT.md](DECKCRAFT_PORT.md) để biết nguồn, phạm vi và kết quả test mới.

Kiểm tra fullscreen còn thiếu ở đợt trước đã thực hiện: F5/Shift+F5, Left/Right và Escape hoạt động trên cửa sổ Windows của bản release. Không đồng nghĩa gate Presenter latency hoặc UniKey/EVKey đã đạt.

## Cập nhật layout

Home → Bố cục để chọn Trống/Tiêu đề/Tiêu đề và nội dung/Hai cột nội dung. Nhấp đúp ô gợi ý để nhập chữ. Đặt lại bố cục giữ chữ và trả ô về vị trí/định dạng của layout. Nội dung không còn ô tương ứng sau đổi layout vẫn được giữ thành đối tượng tự do. Ctrl+M thêm slide dùng cùng layout hiện tại.

Bản chạy mới nhất cho phần này: `target/release/VietSlide-Layouts.exe`. Xem [chi tiết kiểm chứng](DECKCRAFT_PORT.md). Section và ẩn slide chưa được nối trong đợt layout này.


## Cập nhật Section và ẩn slide

Bản mới: `target/release/VietSlide-Sections.exe`. Trong Home chọn Section để thêm nhóm tại slide hiện tại, chọn nhóm để đổi tên hoặc xóa nhóm mà giữ nguyên slide. Chuột phải thumbnail để ẩn/hiện slide. F5 và điều hướng bỏ qua slide ẩn; Shift+F5 vẫn cho mở trực tiếp slide hiện tại. Nhóm và trạng thái ẩn lưu được qua PPTX và Undo/Redo. Xem `DECKCRAFT_PORT.md` để biết phạm vi kiểm chứng và bước GUI còn thiếu.


## Bản giao diện mới — 2026-12-08

Mở `target/release/VietSlide-Ribbon-Preview.exe` để xem Ribbon mới. Thanh trên nền sáng, Present ở góc phải, nhóm Home gọn hơn và các lệnh đã nối vẫn dùng model/command cũ. Layout/Reset/Section ở nhóm Slides; nhân bản/xóa/ẩn slide ở menu chuột phải thumbnail; Arrange mở menu căn chỉnh và thứ tự lớp. Đây là Preview, chưa được xác nhận khớp ảnh đầy đủ; đọc `design-qa.md` trước khi coi UI hoàn tất.


## Bỏ ngăn định dạng bên phải theo yêu cầu người dùng

Bản `target/release/VietSlide-Clean.exe` không còn ngăn Định dạng đối tượng tự mở khi chọn phần tử. Canvas dùng phần không gian đó; chọn đối tượng không làm co canvas để nhường chỗ cho inspector. Các ô nhập X/Y/Rộng/Cao và màu nền trong inspector cũ được gỡ cùng ngăn. Kéo/resize trên canvas, font trên Ribbon, nhân bản/xóa/sắp lớp trong Arrange và menu chuột phải vẫn giữ. Clippy all-targets đã qua sau thay đổi.
