# VietSlide — bàn giao thiết kế lại giao diện qua Stitch

Ngày: 11/12/2026. Tài liệu này dành cho Antigravity, thay thế hướng dẫn UI cũ khi đường dẫn hoặc stack khác nhau. Chưa kết nối Stitch, chưa tạo mockup và chưa sửa UI trong đợt chuẩn bị này.

## 1. Mục tiêu và phạm vi

Thiết kế lại giao diện VietSlide để người dùng quen PowerPoint dễ tìm công cụ, dùng tiếng Việt rõ ràng và có nhận diện VietSlide. Giữ mô hình desktop Ribbon, danh sách slide trái, canvas giữa. Không chuyển ứng dụng sang web, không thay lõi xử lý tài liệu chỉ để làm UI.

Ưu tiên phong cách desktop gọn, sáng: nền làm việc xám nhạt, slide trắng, điểm nhấn cam ấm của VietSlide, biểu tượng đồng nhất. Tránh khoảng trống quá lớn, chữ/biểu tượng trang trí, dashboard hoặc landing page. Màu chính phải là token để đổi được sau này. Được tham khảo bố cục quen thuộc, không lấy logo, ảnh mẫu hoặc tài sản độc quyền của sản phẩm khác.

## 2. Đúng dự án, đúng trạng thái

- Source đang dùng: `D:/VietSlide/deckcraft-base`.
- Desktop entry point: `apps/deckcraft`.
- UI: Rust, egui/eframe và thư viện Craft; chức năng qua engine command.
- Source `D:/VietSlide/apps` và `D:/VietSlide/crates` bên ngoài `deckcraft-base` là bản thử nghiệm cũ; không triển khai UI mới ở đó.
- Bản chạy mốc: `D:/VietSlide/dist/VietSlide-Fixes-2026-12-11.exe`.
- Báo cáo sửa mới nhất: `D:/VietSlide/reports/FIX_FEATURES_2026-12-11.md`.
- Spec hiện có: `D:/VietSlide/openspec/changes/vietslide-feature-matrix` và các change liên quan. Đọc cả source hiện tại; bảng tính không chứng minh tính năng đã chạy.
- `D:/VietSlide/HANDOFF_ANTIGRAVITY.md` chứa chỉ dẫn của bản thử nghiệm trước; không dùng các đường dẫn source trong đó làm điểm triển khai.
- Workspace có thay đổi chưa commit. Ghi nhận `git status`, giữ toàn bộ thay đổi có sẵn; không reset/clean hoặc ghi đè công việc của AI khác.

## 3. Vai trò của Stitch

Antigravity tự kiểm tra connector/MCP Stitch được cấu hình trên máy và liệt kê đúng công cụ đang có. Nếu chưa có kết nối, báo đúng phần thiếu để người dùng thiết lập; không giả có kết quả, không tự đọc hoặc xuất khóa truy cập.

Stitch phục vụ thiết kế và tạo tham chiếu hình ảnh. Nếu kết quả là HTML/CSS, chỉ dùng để đọc bố cục, khoảng cách, màu, kiểu chữ và trạng thái. Không đưa HTML/CSS đó thành UI sản phẩm, không thêm Electron/Tauri/WebView/React để thay Rust desktop. Những phần không thể ánh xạ nguyên vẹn phải được ghi rõ kèm phương án egui gần nhất.

Không tự giả định dịch vụ xuất Rust/egui hoặc tự nối được engine command. Chỉ báo khả năng đã kiểm chứng bằng công cụ thực sự được kết nối.

## 4. Các màn hình cần thiết kế

### P0 — khung soạn thảo

- Title bar: VietSlide, tên bài, trạng thái chưa lưu, lưu/Undo/Redo, nút Trình chiếu dễ thấy. Không đặt nút mô phỏng trạng thái thành công khi chưa lưu thật.
- Ribbon: Tệp, Trang đầu, Chèn, Vẽ, Thiết kế, Chuyển tiếp, Hoạt ảnh, Trình chiếu, Ghi hình, Xem lại, Hiển thị. Công cụ chia nhóm có nhãn, nút chính lớn vừa phải, thao tác phụ gọn; tab ngữ cảnh chỉ hiện khi chọn đúng loại đối tượng.
- Cột trái: thumbnail, số thứ tự, section, trạng thái slide bị ẩn, chọn/kéo đổi thứ tự và menu ngữ cảnh.
- Canvas: slide giữ đúng tỷ lệ; có vùng trống xung quanh, viền chọn/điểm kéo rõ; không hy sinh không gian canvas cho trang trí.
- Status bar: vị trí/tổng slide, trạng thái lưu, nút chế độ xem và zoom. Ghi chú diễn giả mở/đóng được.
- Không mở thường trực bảng tọa độ X/Y/Rộng/Cao ở bên phải: trước đây người dùng đã yêu cầu bỏ bảng này. Công cụ định dạng nâng cao có thể xuất hiện khi chủ động mở hoặc theo ngữ cảnh.

### P1 — luồng sử dụng thường xuyên

1. Home/New: bài trống, mẫu tiếng Việt, mở file và bài gần đây; không dựng tìm kiếm template online nếu backend chưa có.
2. Trang đầu: Clipboard, Slide/Layout/Reset/Section, font, đoạn văn, sắp xếp đối tượng.
3. Chèn: ảnh, bảng, hình, chữ, sơ đồ, biểu đồ, link và media; phải thấy cách sửa sau khi chèn.
4. Font: chọn font/size, preview, nút **Thêm phông chữ…** nhập TTF/OTF. Phân biệt thêm font vào ứng dụng và đóng gói font vào PPTX; không hứa tự nhúng khi chưa đối chiếu luồng lưu thật.
5. Sơ đồ: chọn mẫu, nhập nội dung, thêm/xóa mục, đổi bố cục/màu; không biến sơ đồ chỉnh sửa được thành ảnh phẳng.
6. Save/Export: định dạng thực có, tiến trình, lỗi và xác nhận ghi đè qua luồng file hiện có.
7. Bình luận và ghi chú: tách rõ bình luận trên đối tượng với ghi chú diễn giả; Notes Page có vùng nội dung ghi chú thực.
8. Trợ lý AI: cấu hình Ollama/Gemini, chọn tác vụ, tạo nháp, xem/sửa nháp, Áp dụng, hủy và báo lỗi. Gọi dịch vụ ngoài cần đồng ý gửi nội dung theo cơ chế hiện có; không tự điền hoặc hiển thị API key.

### P2 — giao diện bổ sung

- Trình chiếu và màn hình diễn giả: slide hiện tại/kế, ghi chú, đồng hồ, điều khiển; bản một màn hình vẫn dùng được.
- Thiết kế/chuyển tiếp/hoạt ảnh: gallery và các pane có chọn đối tượng, preview, thứ tự, thời gian rõ ràng.
- Normal, Sorter, Outline, Notes Page và các Master: có dấu hiệu chế độ hiện tại và đường quay về soạn thảo.
- Light và dark dùng cùng một hệ thống token, bao gồm lỗi, disabled, hover, pressed, selected và focus.

## 5. Kích thước và hành vi

Thiết kế chính: 1440×900. Có bản thu gọn 1280×720 và bản rộng 1920×1080. Ghi rõ đây là kích thước tham chiếu và tính đến vùng title bar/DPI, không đồng nhất pixel ảnh với egui points. Kiểm tra bố cục ở scale 100/150/200% bằng phương tiện có sẵn, ghi rõ phần chưa kiểm tra.

Khi thiếu chiều ngang: Ribbon thu gọn nhóm, có menu overflow và tooltip; người dùng vẫn tìm được công cụ. Nhãn tiếng Việt có dấu không bị cắt hoặc dính nhau. Không dùng một vùng cuộn ngang khổng lồ như cách duy nhất để tiếp cận công cụ.

Bàn phím: Tab/Shift+Tab, Enter, Esc, shortcut hiện có. Giữ focus và vùng nhấn rõ; tên điều khiển accessibility khớp nhãn. Mỗi screenshot dùng để nghiệm thu phải có accessibility tree tương ứng nếu giao thức hỗ trợ. Không tuyên bố đạt screen reader chỉ từ ảnh.

## 6. Bản đồ code để tích hợp

Các đường dẫn dưới đây tương đối với `deckcraft-base`:

| Phần | Điểm đọc ban đầu |
|---|---|
| App và vòng cập nhật | `crates/ui-egui/src/app.rs`, `app/frame.rs` |
| Cửa sổ tài liệu | `crates/ui-egui/src/doc_window.rs` |
| Ribbon và nhóm công cụ | `crates/ui-egui/src/ribbon.rs`, `ribbon/` |
| Nút nhanh | `crates/ui-egui/src/qat.rs` |
| Home/File/Save | `crates/ui-egui/src/backstage.rs`, `backstage/`, `app/files.rs` |
| Canvas/thumbnails | `crates/ui-egui/src/canvas.rs`, `canvas/`, `sorter.rs`, `sorter/` |
| Pane và dialog | `crates/ui-egui/src/panels.rs`, `panels/`, `dialogs.rs`, `dialogs/` |
| Theme và cấu hình | `crates/ui-egui/src/theme.rs`, `settings.rs`, `app/scheme.rs` |
| Tiếng Việt | `crates/ui-egui/locales/vi.tsv`, `src/i18n.rs` |
| Command UI | `crates/ui-egui/src/app/commands.rs`, `app/catalog.rs` |
| Trình chiếu | `crates/ui-egui/src/show.rs`, `show/` |
| Engine | `crates/engine/src/cmd.rs`, `cmd/` |

Xác minh file/hook thực tế trước khi sửa. Tái sử dụng widget/theme/icon hiện có. Không chỉnh checkout dependency để có thay đổi chỉ tồn tại trên máy. Không thay phiên bản thư viện hay renderer ngoài phạm vi cần thiết của UI.

## 7. Quy tắc giữ chức năng

Lập bảng `UI → command id → params → enabled/disabled → nơi xử lý` cho các control được chuyển. Dùng command registry và host file picker hiện có; không thêm handler giả chỉ đổi thông báo hoặc vẽ ảnh thành công.

Giữ nguyên thao tác canvas, selection, Undo/Redo, clipboard, engine/model, mở/lưu file và dữ liệu PPTX. Không bỏ công cụ đã có để làm ảnh mockup đẹp hơn. Không đưa chức năng chưa có vào trạng thái enabled.

Các giới hạn cần thể hiện đúng: MP4 hiện chưa hỗ trợ trong bản sửa 11/12 và không gọi FFmpeg; Version History đầy đủ, chính tả offline, giao/khóa slide và cộng tác realtime chưa hoàn thành. Icon/menu không chứng minh các phần này đã được triển khai. Giữ license/attribution trong repo và nơi phù hợp; chỉ thay nhận diện sản phẩm trên UI, không xóa nghĩa vụ giấy phép.

## 8. Trình tự và đầu ra

### Giai đoạn A — khảo sát và thiết kế, chưa đổi UI sản phẩm

1. Đọc repo, spec, báo cáo và code; xác minh kết nối Stitch.
2. Chụp giao diện hiện tại bằng bài demo tự tạo; không sửa bài người dùng. Giữ dữ liệu riêng và khóa API ra khỏi ảnh gửi dịch vụ ngoài.
3. Gửi brief này sang Stitch. Tạo một hướng chính desktop Ribbon sáng, điểm nhấn cam, có light/dark; không cần ba ứng dụng khác nhau.
4. Lưu kết quả Stitch thực sự lấy được, screen/project ID, ảnh, token thiết kế và giới hạn xuất dưới `D:/VietSlide/design/stitch/`. Nếu không xuất được artifact nào thì ghi đúng, không tạo bằng chứng giả.
5. Tạo `UI_COMMAND_MAP.md`, `DESIGN_TOKENS.md`, `IMPLEMENTATION_PLAN.md` trong cùng thư mục. Đánh dấu phần có screenshot thực và phần mới chỉ là mockup.
6. Trình bày thiết kế để người dùng chọn/chỉnh trước giai đoạn B. Đây là mốc lựa chọn thiết kế, không phải hỏi lại quyền đọc repo hay chuẩn bị tài liệu.

### Giai đoạn B — sau khi đã có hướng được chọn

1. Tạo change OpenSpec riêng cho UI, bám cấu trúc spec hiện có và ghi rõ yêu cầu từng màn hình.
2. Triển khai theo đợt: tokens + shell → Home Ribbon/canvas → Insert + dialog/pane → các tab còn lại + trình chiếu → hoàn thiện co giãn/DPI.
3. Tránh đổi ID, ngữ nghĩa command và định dạng tài liệu. Mọi sửa nghiệp vụ bắt buộc phải ghi riêng lý do.
4. Người dùng hiện yêu cầu không chạy test tự động: không tự chạy cargo test, GUI automation, gọi API AI hoặc kịch bản QA. Được format/check/build. Ghi rõ chưa test; không lặp kết quả PASS của bản cũ. Thao tác khảo sát ảnh màn hình khác với tự chạy bộ test chức năng.
5. Build một bản mới tên `VietSlide-UI-Stitch.exe` vào `D:/VietSlide/dist/`; không đóng ứng dụng đang mở hoặc ghi đè executable đang chạy. Dùng target dir hiện có khi phù hợp, kiểm tra dung lượng trước build.
6. Lưu báo cáo `D:/VietSlide/reports/UI_STITCH_HANDOFF.md`: file đổi, ảnh trước/sau thực sự có, bản build, giới hạn và checklist để người dùng test tay. Không tự publish/merge/đưa dữ liệu lên máy chủ.

## 9. Điều kiện nghiệm thu

- Người dùng tìm được công cụ quen thuộc; nhãn tiếng Việt dễ đọc và bố cục ổn định qua các tab.
- Nhóm công cụ không biến mất khi đổi tab, chọn đối tượng hoặc đổi kích thước cửa sổ.
- Không thường trực pane tọa độ lớn bên phải, không che canvas hoặc thumbnail.
- Thêm font, sơ đồ, bảng, ảnh, chữ và bình luận vẫn đi qua luồng thật.
- Lưu/mở, Undo/Redo và trình chiếu được bảo toàn về code; mức kiểm chứng được báo riêng.
- Tính năng chưa hỗ trợ có trạng thái và lý do rõ, không nút giả hoặc báo thành công giả.
- Bản giao là ứng dụng Rust desktop đang chạy được, không chỉ file thiết kế hoặc prototype web.
