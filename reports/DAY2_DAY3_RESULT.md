# VietSlide — kết quả ngày 2 và ngày 3 (09/12/2026)

> Đây là báo cáo baseline ban đầu. Bản executable hiện tại đã có sửa HTTP/QA và Việt hóa radio AI; xem [kết quả mới nhất](fix-final-2026-12-09/RESULT.md). Hash và kết quả lịch sử bên dưới không đại diện cho bản mới.

Nguồn sản phẩm: `D:/VietSlide/deckcraft-base`. Bản này dùng nền DeckCraft, không dùng PoC ở `D:/VietSlide/crates`.

## Phần đã triển khai

| Nhóm | Thực hiện |
|---|---|
| Ngày 2: transition, animation, show, presenter, hide/theme | Dùng xử lý có sẵn của engine và GUI; chạy lại toàn bộ suite engine, anim và GUI harness. Không tạo nút giả hoặc thay engine nền. |
| AI dùng Ollama/API ngoài | Thêm service Rust, chạy HTTP trên worker của GUI, cấu hình provider/model/endpoint. Mặc định Ollama `qwen2.5:7b` (mô hình đã có trên máy); thêm preset Gemini `gemini-3.1-flash-lite` và API tương thích OpenAI. Khóa API lấy từ biến môi trường, không lưu khóa vào project. |
| Tác vụ AI | Dàn ý → slide, gợi ý ID bố cục sẵn có, viết ghi chú, dịch, sửa chính tả tiếng Việt và mô tả đối tượng. Luôn tạo draft để sửa/duyệt rồi Apply; hỗ trợ Undo. Nếu UID/revision/slide đổi trong khi chờ, GUI từ chối Apply. |
| Mô tả đối tượng bằng AI | Mặc định metadata/chữ; tùy chọn gửi toàn bộ ảnh slide cho model vision. Cần model hỗ trợ ảnh và người dùng duyệt tính chính xác. |
| Import báo cáo | Trích phần chữ chính của DOCX, UTF-8 TXT/MD; mở lại form để duyệt chữ trước khi gọi AI. Có giới hạn 20 MB tệp, 2 MB XML và 100 KB chữ; áp dụng automation read-root. Không nhập bố cục Word/ảnh/macro. |
| Nhúng font | Lệnh `font.embed`, có nút và báo cáo. Chỉ lấy TTF/OTF riêng lẻ có fsType cho editable/installable outline embedding; từ chối preview-only/restricted/bitmap-only/unknown/TTC và báo lý do. Font giữ trong PPTX/native. |
| Điện thoại LAN | Nút Slide Show → Điều khiển bằng điện thoại; QR/link có token ngẫu nhiên, tiến/lùi/màn hình đen và xem ghi chú. Chỉ private IPv4/loopback, có queue/timeout/escape HTML; không mở engine/file API ra LAN. Dừng hoặc đóng panel thu hồi phiên. |
| Nhập bằng giọng nói | Hướng dẫn focus ô chữ/ghi chú và dùng Windows+H hoặc phím tắt dictation macOS; dùng hệ điều hành, không có ASR/thu âm riêng. |
| Diagram/Zoom/Rehearse/Language | Dùng lại các lệnh và giao diện có sẵn; nằm trong suite hồi quy và checklist automation. Thu âm thuyết minh vẫn là GA, không đổi thành chức năng đã có. |
| Việt hóa | Sửa 50 binding caption nhóm Ribbon để thật sự đi qua hệ thống dịch; thêm nhãn Việt cho tính năng mới. Chưa tuyên bố mọi thông báo kỹ thuật đều đã Việt hóa. |

Chính tả Hunspell vẫn cần từ điển được cài. Đường AI proofreading đã có nhưng **không phải** `vs-proof-vi` ba tầng; không tuyên bố có từ điển/thesaurus tiếng Việt offline đầy đủ.

## Kết quả kiểm tra thực tế

| Kiểm tra | Kết quả | Bằng chứng |
|---|---|---|
| Engine unit/regression | 690 PASS, 1 ignored có sẵn | `day2-day3-tests-final.log` |
| Animation unit/regression | 115 PASS | `day2-day3-tests-final.log` |
| GUI harness | 390 PASS, 2 FAIL, 1 ignored có sẵn | `day2-day3-tests-final.log` |
| Tổng ba crate | **1.195 PASS, 2 FAIL, 2 ignored** | Exit code suite = 101, không phải toàn bộ xanh |
| Kiểm thử mới | HTTP mock Ollama, chặn API ngoài thiếu đồng ý, DOCX Unicode, Apply/Undo, từ chối draft cũ, quyền font và điều khiển điện thoại đều PASS | Tên test trong log trên |
| Clippy engine + UI, all-targets, `-D warnings` | PASS | `day2-day3-clippy-final.log`, exit 0 |
| Format | PASS | `day2-day3-fmt-exit.txt` = 0 |
| Layering | PASS, 20 crate | `day2-day3-layers.log` |
| OpenSpec change mới | PASS strict validation | `openspec validate vietslide-day2-day3 --strict` |
| Gemini kiểm tra khóa + compatibility HTTP | API models 200; generation `gemini-3.1-flash-lite` 200 | `day2-day3-gemini-key-smoke.json` |
| Gemini qua engine Rust thật | **4/4 PASS**: generate không sửa doc, Apply notes, PPTX roundtrip và Undo | `day2-day3-gemini-engine/result.json` + command files, output PPTX |
| Năm tác vụ Gemini còn lại qua engine thật | **5/5 PASS**: deck, layout ID hợp lệ, dịch, sửa lỗi `ngiên` → `nghiên`, alt text với ảnh slide/model vision và Apply | `day2-day3-gemini-tasks/result.json` + output PPTX |
| Font qua engine/PPTX thật | **4/4 PASS**: từ chối preview-only, nhúng editable vào doc mới, không nhân đôi media, byte font giữ và mở lại được | `day2-day3-font-smoke/result.json` + output PPTX |
| PowerShell launcher Gemini | Parse/syntax PASS | `run-vietslide-gemini.ps1` |
| WASM | PASS, 15 crate | `day2-day3-wasm.log`, exit 0 |
| Windows release | PASS, build release 18 phút 17 giây; có GUI và CLI | `day2-day3-release-build.log`, exit 0, `day2-day3-build-hashes.json` |
| GUI native từ bản release | PASS: click nút AI Gemini thật, tạo draft qua Gemini thật, duyệt/Apply, hiển thị Notes Page và lưu PPTX; mỗi screenshot kèm accessibility tree | `day2-day3-gui/result.json`, `assistant.png`, `draft.png`, `notes-page.png` |

Một model cũ (`gemini-2.5-flash-lite`) trả 404 trong thử nghiệm đầu; đổi sang model hiện có quyền truy cập `gemini-3.1-flash-lite` thì generation thành công. Không ghi API key hoặc authorization header vào báo cáo/fixture.

Hai lỗi còn lại là baseline font đã được xác nhận trước: `interface_text_in_every_shipped_script_has_ink` thiếu Hangul và `ui_soak_random_input_keeps_the_app_sound` thiếu glyph Hán `漢`. Checkout `craft-fonts` đang thiếu. Không xóa/ignore/hạ điều kiện của hai test này.

Kiểm tra ảnh GUI xác nhận các nhãn tác vụ radio trong dialog AI vẫn còn tiếng Anh (Create slides, Speaker notes, …), dù caption và trường chính đã có tiếng Việt. Đây là việc hoàn thiện Việt hóa còn lại, không đánh dấu giao diện đã Việt hóa 100%.

## Chưa nghiệm thu thiết bị và chất lượng

- Quét QR trên điện thoại thật cùng Wi-Fi; hiện test HTTP loopback + GUI harness đã PASS, không thay bằng chứng thiết bị thật.
- Micro/nhập giọng nói hệ điều hành, bố trí presenter trên hai màn hình thật.
- Chất lượng từng tác vụ AI/model vision và toàn bộ đường click GUI: bàn giao Antigravity kiểm tra. Mock và engine test không được ghi thành GUI PASS.
- Mở PPTX nhúng font trên máy không cài font và ứng dụng trình chiếu ngoài. Kiểm tra quyền font theo cờ không thay thế các điều kiện licence bổ sung của từng font.
- API Gemini đã test thật; Ollama mới kiểm tra danh sách mô hình, chưa nghiệm thu generation thật trong lượt này vì người dùng ưu tiên API key trước.
- Không làm ngày 4: xuất video có thuyết minh, thu camera/màn hình, Compare mở rộng, realtime collaboration và các mục GA khác.

## Mở ứng dụng và bàn giao

Bản mới: `D:/VietSlide/dist/VietSlide.exe` và `D:/VietSlide/dist/VietSlide-Day2-Day3.exe` có cùng hash. Bản trước được giữ ở `VietSlide-Before-Day2-Day3.exe`; không tự đóng cửa sổ người dùng. Trong Home/Trang đầu có Trợ lý AI, AI Gemini, Nhập bằng giọng nói hệ thống và Nhúng font. Trong Slide Show/Trình chiếu có Điều khiển bằng điện thoại.

SHA256 GUI: `2BFECC58C1F70231C4128010A39EE710E8A7286DF666E679A25543DB551C7F09`. CLI: `0F18E5069794D6CE73E0B6B4B2839251FE95C2CB4C0CDA6CF1A727EE2FCD5CC6`. Version hiển thị vẫn `VietSlide 0.20.0`; dùng hash để phân biệt bản build. Phiên GUI QA dùng profile riêng, tài liệu giả lập, đã lưu output và đóng; token QA đã thu hồi, không lưu Gemini key.

`D:/VietSlide/run-vietslide-gemini.ps1` hỏi khóa ở chế độ ẩn khi chưa có `GEMINI_API_KEY`, chỉ truyền cho phiên app con và không lưu vào file. Mở app → Trang đầu → AI Gemini → kiểm tra model → cho phép gửi nội dung → Tạo bản nháp → duyệt/sửa → Áp dụng.

Prompt đầy đủ để đưa Antigravity: `D:/VietSlide/docs/ANTIGRAVITY_AUTOMATION_DAY2_DAY3.md`. Script test engine với Gemini: `D:/VietSlide/tools/qa_gemini_smoke.py` (cần `GEMINI_API_KEY`, không chứa khóa).
