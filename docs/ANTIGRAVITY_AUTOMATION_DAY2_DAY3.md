# Prompt giao Antigravity: automation test ngày 2 và ngày 3

Bạn là QA automation cho VietSlide. Hãy kiểm tra code và chạy test thực tế, không chỉ đọc code rồi đánh dấu hoàn thành. Sản phẩm là ứng dụng Rust native dùng egui/eframe trên nền DeckCraft.

## 1. Đúng dự án và giới hạn công việc

- Source đang dùng: `D:\VietSlide\deckcraft-base`. `D:\VietSlide\crates` là PoC cũ, không phải sản phẩm hiện tại.
- Đọc `AGENTS.md`, `docs/control-protocol.md`, `docs/mcp.md`, và change `D:\VietSlide\openspec\changes\vietslide-day2-day3` trước khi làm.
- Đọc báo cáo `D:\VietSlide\reports\DAY2_DAY3_RESULT.md` nếu đã có. Báo cáo Codex là đầu vào để đối chiếu, không thay bằng chứng của bạn.
- Giữ thay đổi hiện tại của người dùng và các AI khác. Không reset repo, không bỏ/ignore/hạ điều kiện test để đạt PASS. Không commit/push hoặc sửa tính năng ngoài phạm vi. Khi thấy lỗi, ghi reproduction và đề xuất bản sửa; thay đổi kiểm thử phải kiểm tra hành vi thật.
- Không thêm Electron, webview, JavaScript vào ứng dụng. Không dùng Playwright để giả định toàn bộ giao diện native là DOM. Trang điều khiển điện thoại là trang HTML riêng, có thể test HTTP/browser riêng.
- Chỉ dùng tài liệu mẫu tự tạo, profile test riêng và thư mục output riêng. Không sửa bài đang mở của người dùng, không đóng tiến trình có tài liệu chưa lưu. Không tự mở firewall ra Internet.
- Không ghi API key, token điều khiển, authorization header, ảnh chứa khóa vào source, fixture, stdout, ảnh bằng chứng hoặc báo cáo. Khóa Gemini phải đến từ biến môi trường `GEMINI_API_KEY`; nếu thiếu, báo BLOCKED cho ca dịch vụ thật, vẫn chạy mock và các chức năng khác.

## 2. Build và cách điều khiển

- Kiểm tra executable có đúng bản build source hiện tại bằng timestamp/hash/version. Không mặc định `dist\VietSlide.exe` hoặc `VietSlide-Updated.exe` là bản mới nhất. Dùng đường dẫn bản ngày 2–3 được ghi trong báo cáo Codex hoặc tự build.
- Cache test: `D:\VietSlide\target`; cache release: `D:\VietSlide-reference-deckcraft\target`. Không tạo cache lớn ở ổ C.
- Test Rust:

```powershell
cd D:\VietSlide\deckcraft-base
$env:CARGO_TARGET_DIR='D:/VietSlide/target'
$env:CARGO_PROFILE_DEV_DEBUG='0'
$env:CARGO_PROFILE_DEV_INCREMENTAL='false'
$env:CARGO_BUILD_JOBS='12'
cargo test --locked --no-fail-fast --config 'profile.dev.package.deckcraft-ui-egui.opt-level=0' --config 'profile.dev.package.deckcraft-engine.opt-level=0' -p deckcraft-engine -p deckcraft-ui-egui -p deckcraft-anim --lib
```

- Không đổi profile/feature liên tục rồi kết luận build treo; crate UI và font có thể biên dịch lại khá lâu. Không sửa source khi release build đang chạy.
- Dùng control protocol trên localhost với token xác thực hoặc MCP có `--automation-read-root` và `--automation-write-root` giới hạn vào folder test. Xem tài liệu handshake thực tế, không đoán định dạng token hoặc bỏ xác thực.
- Có thể dùng `deckcraft-cli run --cmd-file FILE --print` để thực thi chuỗi engine command. Dùng `engine.commands`/`describe` để lấy ID và schema hiện tại, không đoán tên lệnh. Ví dụ thêm slide là `slide.new`, không phải `slide.add`.
- API điều khiển không thay việc test nút: mỗi nhóm chức năng phải có ít nhất một ca đi từ nút/tab thực tế. Sau `ui.screenshot`, đọc accessibility tree; dùng nhãn/role thay tọa độ tuyệt đối khi có thể.
- Nếu dùng profile Windows tách biệt, đặt `APPDATA` và `LOCALAPPDATA` chỉ trên process con; không sửa biến hệ thống toàn máy. Không bịa biến `DECKCRAFT_CONFIG_DIR` hoặc giả định stable build nhận flag chỉ dành cho nightly.

## 3. Dữ liệu chuẩn bị

Tạo bài mẫu 5 slide, có title/body tiếng Việt, 2 đối tượng cùng ID ổn định giữa slide phục vụ Morph, ảnh mẫu tự tạo, bảng, 2 section, ghi chú khác nhau từng slide. Tạo bản PPTX và native để test lưu/mở. Tạo DOCX nhỏ bằng công cụ có sẵn với văn bản tiếng Việt; không tải font/fixture không rõ license. Với font, dùng fixture CC0 hiện có hoặc font có quyền phù hợp; không sửa font hệ thống.

## 4. Ma trận bắt buộc — ngày 2

| ID | Hàng bảng | Test và kết quả cần kiểm chứng |
|---|---:|---|
| D2-01 | 24 | Chọn Fade/Push/Wipe qua tab Chuyển tiếp; đổi hướng và thời lượng; preview có thay đổi; lệnh inspect và lưu/mở giữ thuộc tính. |
| D2-02 | 24 | Morph giữa hai slide có đối tượng liên quan; lấy frame đầu/giữa/cuối, kiểm tra chuyển động trung gian và kết thúc đúng slide. Đừng xem tên Morph trong gallery là bằng chứng render chạy. |
| D2-03 | 24 | Âm thanh chuyển cảnh, On Click, After, Apply All; tự chuyển theo thời gian, bỏ auto thì dừng; file mở lại giữ cấu hình. Nếu môi trường không có âm thanh, test command/clock riêng và đánh dấu nghe âm thanh BLOCKED. |
| D2-04 | 25 | Thêm hiệu ứng vào/nhấn/ra/đường đi; pane hiện đúng đối tượng, thứ tự, delay, duration, With/After Previous. |
| D2-05 | 25 | Trigger theo đối tượng chỉ chạy khi click đúng đối tượng; preview và show đều không tự kích hoạt sai. Animation Painter sao chép hiệu ứng; Undo/Redo có tác dụng. |
| D2-06 | 26 | Trình chiếu từ đầu, từ slide hiện tại, next/previous, Esc; slide ẩn bị bỏ qua trong show bình thường; mở file lại vẫn ẩn. |
| D2-07 | 26 | Custom Show với thứ tự khác thứ tự slide, setup theo range/loop; dừng được bằng Esc, không kẹt ở end screen. |
| D2-08 | 27 | Presenter có slide hiện tại, slide tiếp theo, ghi chú đúng slide và đồng hồ. Điều hướng đồng bộ với audience. Tách test popup một màn hình và test bố trí hai màn hình thật. |
| D2-09 | 31 | Spelling/Thesaurus: kiểm tra có từ điển tiếng Việt thực sự hay không. Nếu thiếu, phải báo thiếu, không đánh dấu đoạn sai thành đúng vì checker trả danh sách rỗng. Test AI proofreading riêng ở D3-11. |
| D2-10 | 41 | Skip/Hide slide và Change theme: trạng thái ẩn, màu/font/theme đổi đúng; Undo và PPTX/native roundtrip. |

## 5. Ma trận bắt buộc — ngày 3

| ID | Hàng bảng | Test và kết quả cần kiểm chứng |
|---|---:|---|
| D3-01 | 5 | Home → Nhúng font: font cho editable/installable được đóng gói, restricted/preview-only/bitmap-only/unknown/TTC bị bỏ qua kèm lý do. Kiểm tra part font và relationship trong PPTX, import lại; không chỉ nhìn thông báo số lượng. Lặp lại không nhân đôi media giống nhau. |
| D3-02 | 11 | Home → Nhập bằng giọng nói hệ thống: thông tin hướng dẫn đúng; focus hộp chữ/ghi chú rồi Windows+H nhập chữ bằng mic nếu có. Việc inject text/IME chỉ chứng minh đường nhập, không chứng minh nhận dạng giọng nói. Thiếu mic/OS hỗ trợ thì ca mic BLOCKED. |
| D3-03 | 12 | AI layout chọn ID thuộc `design.ideas`, sửa bố cục sau Apply, Undo được. Kết quả trả ID lạ hoặc lệnh tùy ý phải bị từ chối, không chạy code do model trả. |
| D3-04 | 13 | AI tạo slide từ dàn ý tiếng Việt: chưa Apply thì tài liệu không đổi; sửa draft rồi Apply tạo tối đa 20 slide mới, giữ chữ có dấu; Undo một lần loại phần vừa thêm. |
| D3-05 | 13 | Import báo cáo DOCX/TXT/MD: trích chữ đúng thứ tự/có dấu, mở form cho duyệt trước khi gọi AI; không tuyên bố import được bố cục Word. File sai/hỏng, ngoài read-root, >20 MB, XML quá lớn, chữ >100 KB phải có lỗi và tài liệu không đổi. |
| D3-06 | 16 | Chèn sơ đồ, thêm/xóa node, đổi layout/màu, sửa chữ; không mất node khi lưu/mở. |
| D3-07 | 18 | Zoom slide/section/summary: chèn thumbnail, chạy show, click đến đúng slide/section, Return to Zoom hoạt động. Kiểm tra giới hạn fallback khi PPTX roundtrip. |
| D3-08 | 28 | Rehearse Timings: chuyển slide sau khoảng chờ, kết thúc và giữ thời gian; show Use Timings dùng được các mốc đã ghi. Thu âm thuyết minh là GA, không đánh dấu đã có. |
| D3-09 | 30 | Slide Show → Điều khiển điện thoại: chỉ bật khi người dùng yêu cầu, URL/QR hợp lệ. HTTP test loopback và thiết bị cùng Wi-Fi là hai ca riêng. Next/Previous/Black hoạt động trong show; ngoài show phải báo lỗi. |
| D3-10 | 30 | Token sai/thiếu bị 403, GET không đổi slide, POST lệnh ngoài allowlist không chạy. Ghi chú chứa HTML được escape. Dừng/đóng panel thu hồi link; bật lại token mới. Queue cũ không tác động một show instance mới. Không có engine/file API mở ra LAN. |
| D3-11 | 31/33 | AI sửa chính tả và dịch text đã chọn: tạo draft, người dùng duyệt, Apply đúng đối tượng và Undo được. Không đổi nhầm ghi chú hoặc shape khác. Proofing Language là cấu hình riêng và lưu/mở được. Ghi rõ việc dịch có thể giản lược định dạng; không gọi AI proofreading là `vs-proof-vi` ba tầng. |
| D3-12 | 32 | AI mô tả đối tượng: mặc định chỉ gửi metadata/chữ; bật includeImage thì gửi toàn bộ ảnh slide và cần model vision. Kiểm tra payload bằng mock. Apply đi vào alt text, không chèn textbox mới. Decorative/manual alt text vẫn dùng được. |
| D3-13 | 39 | AI viết ghi chú: bản nháp xuất hiện, Apply vào ghi chú đúng slide; Notes Page và Presenter đọc được nội dung. Undo khôi phục ghi chú trước đó. |
| D3-14 | AI | Thử Ollama không chạy/sai model, API key thiếu/sai, HTTP lỗi, JSON sai/rỗng/quá lớn và timeout. UI vẫn phản hồi, báo lỗi, không mất/sửa tài liệu; không in credential. |
| D3-15 | AI | Request đang chạy: đổi slide, sửa tài liệu, đóng/mở tài liệu khác cùng tên, hoặc đổi selection. Bản nháp không được áp dụng sai UID/revision/slide/object. Cancel dialog không sửa nội dung. |
| D3-16 | AI | API ngoài cần checkbox cho phép gửi, HTTPS, không theo redirect sang host khác. Cấu hình Gemini preset dùng endpoint chính thức, model đang có quyền truy cập, khóa từ `GEMINI_API_KEY`. Không dùng kết quả GET models để kết luận text generation đã PASS. |
| D3-17 | UI | Giao diện tiếng Việt ở nhóm Ribbon mới/cũ, assistant dialogs, nhãn tác vụ, keyboard Tab/Enter/Esc, dark/light, DPI 100/150/200%. Không dùng ảnh đẹp làm bằng chứng chức năng xử lý đã chạy. |

## 6. Test AI thật và mock

Ưu tiên Gemini theo yêu cầu mới nhất của người dùng, sau đó Ollama. Dùng dữ liệu mẫu ngắn. Codex đã thử compatibility endpoint bằng `gemini-3.1-flash-lite`; vẫn cần xác nhận lại với code/build của bạn. Một model cũ trả 404 không đồng nghĩa key sai. Không tự nâng sang model đắt hoặc gửi hàng loạt tài liệu thật.

Các script có thể tái sử dụng: `tools/qa_gemini_smoke.py` (ghi chú, Apply, Undo, PPTX), `tools/qa_gemini_tasks.py` (5 tác vụ còn lại, bao gồm ảnh cho vision) và `tools/qa_vietslide_gui.py` (nút Gemini → draft → Apply → Notes Page). Đọc `--help`; script GUI chỉ dùng với process QA/profile mới riêng, mặc định từ chối nếu đã có tài liệu. Token control phải có ACL chỉ owner được đọc và phải gửi frame `auth` trước lệnh. Kết quả cũ trong `reports/day2-day3-gemini-*` là engine evidence; `reports/day2-day3-gui` mới có native GUI evidence. Mỗi script dùng dữ liệu mẫu; không chạy vào cửa sổ có bài thật của người dùng.

Mỗi tác vụ AI cần:

1. Mock deterministic để kiểm tra payload, timeout/error, target anchoring và Apply/Undo mà không tốn API.
2. Một ca provider thật khi có khóa/model: lưu model ID, HTTP status, thời gian, kết quả đã che dữ liệu nhạy cảm.
3. Một ca GUI mở dialog, nhập yêu cầu, chờ draft, sửa/Apply và kiểm tra tài liệu.

Không so khớp nguyên văn câu trả lời của model thật; kiểm tra nội dung không rỗng, đúng ngôn ngữ/loại tác vụ, dữ liệu đích và giới hạn. Con người cần duyệt chất lượng nội dung. Nếu thiếu khóa/model/vision thì ghi BLOCKED cho ca thật, không quy thành PASS từ mock.

## 7. Bàn giao

Tạo `D:\VietSlide\reports\antigravity-day2-day3\` gồm:

- `RESULT.md`: tổng số PASS/FAIL/BLOCKED, lỗi theo mức ảnh hưởng, cách chạy lại.
- `cases.csv` và `cases.json`: ID, hàng bảng, chức năng, build hash, platform, loại test (unit/control/GUI/device), prerequisite, steps, expected, actual, status, evidence path.
- Log lệnh thực sự đã chạy và exit code, ảnh + accessibility tree cho ca GUI, fixture tự tạo và output mở lại được.
- Script/chương trình test có thể chạy lại bằng một lệnh; không chỉ một danh sách bước chưa thực hiện.
- Phân biệt lỗi mới với baseline. Hai lỗi font đã biết là `interface_text_in_every_shipped_script_has_ink` và `ui_soak_random_input_keeps_the_app_sound` khi thiếu craft-fonts; kiểm chứng lại, không bỏ qua hoặc ghi toàn bộ suite xanh.

Báo kết quả thật, kể cả khi có FAIL/BLOCKED. Không sửa spreadsheet gốc hoặc đánh dấu “Xong” thay người dùng khi chưa có bằng chứng nghiệm thu.
