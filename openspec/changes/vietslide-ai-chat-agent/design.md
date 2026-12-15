# Design

## Context

Động cơ và phạm vi nằm trong `proposal.md`. Đã đọc source thực tế:

- `crates/ui-egui/src/assistant.rs`: worker mpsc ngoài UI, snapshot anchor `{uid, revision, slide, shape}`, review dialog và kiểm tra bài trước Apply; pane hiện tại là form tác vụ, chưa có lịch sử hay Cancel.
- `crates/engine/src/cmd/assistant.rs`: `Config` hỗ trợ Ollama/Gemini/OpenAI-compatible; ureq timeout 120 giây, giới hạn body, không redirect, credentials từ biến môi trường. Giao thức hiện tại là một prompt/bản nháp, chưa phải hội thoại tool-calling.
- `crates/ui-egui/src/panels.rs`: pane `assistant` đã có đường truy cập; không cần thêm cửa sổ riêng.
- `crates/engine/src/guard.rs`: panic guard không tự rollback mọi lỗi `Result::Err`; không được coi guard này là giao dịch nguyên tử cho kế hoạch nhiều bước.
- `Session::execute_unguarded` trong `crates/engine/src/lib.rs` có outer-command rollback và gộp history theo depth; rollback lỗi hiện tăng revision. Vì vậy cần kiểm tra/thử toàn kế hoạch trên tài liệu cô lập trước commit, không dựa vào rollback để bảo đảm revision không đổi.
- `docs/features/10-ai-in-slides.md` là lộ trình lớn hơn. Đợt này hiện thực hội thoại/Agent cơ bản, không tuyên bố hoàn thành mọi tính năng AI trong tài liệu đó.

## Goals / Non-Goals

**Goals:** tách trạng thái chat khỏi tài liệu; transport độc lập UI; command áp dụng kế hoạch có thể kiểm thử headless. Duy trì form AI cũ và cùng cấu hình provider.

**Non-Goals:** không thêm JavaScript/webview, dịch vụ máy chủ riêng hoặc sửa renderer/PDF. Không để lịch sử chat vào model slide hoặc gói OOXML.

## Decisions

### 1. Hội thoại và giao diện

Thêm module `assistant/chat.rs` ở UI và `cmd/ai_chat.rs` ở engine, giữ `assistant.rs` làm cầu nối tương thích. Lịch sử RAM keyed theo UID, message gồm role/text/status/requestId và proposalId tùy chọn. Đóng pane không xóa hội thoại; Cuộc trò chuyện mới vô hiệu hóa request cũ. Không lưu hội thoại vào `UiState` vốn được serialize cấu hình.

Pane gồm header provider/model, lựa chọn phạm vi, vùng tin nhắn cuộn, thẻ xem trước kế hoạch và composer cố định dưới. Cấu hình chi tiết trong vùng mở rộng; nhãn qua hệ dịch. Dùng theme tokens, role/name/state, focus bàn phím và wrap chữ tiếng Việt. Không nhúng giao diện web chat bên ngoài vì cần đồng bộ selection/Undo của editor.

### 2. Ngữ cảnh và budget

UI gọi command query snapshot dự kiến `ai.chatContext`; ID cụ thể đăng ký trước khi nối UI. Snapshot do app tạo, gắn UID/revision và danh sách target hợp lệ. Không tin UID/revision do model gửi lại. Lịch sử giữ tối đa 40 message trong RAM; gửi suffix mới nhất vừa giới hạn 100 KB cùng context/instruction. Khi bỏ lượt cũ khỏi request phải hiển thị thông báo; nếu context hiện tại quá lớn thì yêu cầu thu hẹp phạm vi.

Budget MVP là trần request/tool/token: tối đa 6 bước tool, 2048 token đầu ra mỗi lượt và timeout 120 giây. Không hiển thị chi phí tiền như số liệu thật nếu provider không cung cấp usage/bảng giá đã cấu hình. Không fallback, repair hoặc cache cloud tự động. Đồng ý gửi dữ liệu gắn provider/endpoint/model/phạm vi/notes, không chỉ một boolean dùng cho mọi cấu hình.

### 3. Transport và vòng lặp Agent

Tách helper transport nội bộ dùng chung validation endpoint, đọc credentials, giới hạn body và thông báo lỗi đã lọc. Dùng `/api/chat` cho Ollama và `/chat/completions` cho API tương thích; cấu hình capabilities có thể chọn JSON envelope khi không hỗ trợ native tool calls. Nếu model không trả hợp đồng cần thiết, báo không tương thích thay vì thực thi văn bản tùy ý.

Chu trình: snapshot → model → kiểm tra response → đọc qua tools trong snapshot hoặc tạo proposal → phản hồi tool → model tổng kết. Tool đọc chỉ thấy snapshot, không đọc lại rộng hơn scope. Tool sửa chỉ tạo các operation có kiểu như `set_text`, `set_notes`, `add_slide`, `set_layout`; không thay đổi engine trong vòng lặp mạng. Không dùng tên command tùy ý từ model. Tạo bài nhiều slide bằng danh sách add_slide trong cùng proposal, không thay thế tài liệu đang làm.

Worker mang requestId và cancellation flag. Dừng đóng nhận kết quả/vô hiệu hóa ID, không chờ socket trả về. Dùng một worker hoạt động theo UI; nếu transport blocking còn chạy sau Cancel thì không tạo thread mới không giới hạn: chờ worker thoát hoặc báo đang giải phóng kết nối. Cách xử lý này phải đáp ứng khả năng nhập tiếp; Send có thể chờ transport cũ, có thông báo rõ. Không tự ngắt API từ phía provider hay hứa hoàn phí.

### 4. Kế hoạch và giao dịch

Response JSON version 1 được parse vào enum Rust đóng, giới hạn số operation (tối đa 50), string và ID. Draft do app gắn UID/baseRevision/target/before; kiểm tra trước/sau và thay đổi có hiệu lực trên bản làm việc cô lập. Khi Apply, revalidate mọi operation rồi chạy một command engine, tạo đúng một mốc Undo và commit toàn bộ model khi tất cả hợp lệ. Không chạy tuần tự nhiều `Session::execute` trên tài liệu thật rồi coi đó là nguyên tử.

Dùng một outer command undoable cho commit để tận dụng cơ chế history/depth đã có; kết quả trên bản làm việc cô lập phải hợp lệ trước khi publish model. Không sao chép toàn Session có service/network/clipboard; snapshot thử nghiệm chỉ chứa trạng thái tài liệu cần thiết. Nếu thao tác lỗi, không publish model/history hay asset side effect. Tác vụ ảnh/file không nằm trong allowlist MVP nên không có AssetStore mutation trong vòng mạng.

### 5. Nền tảng và cấu hình

Native trước, WASM compile được nhưng trả trạng thái chưa hỗ trợ kết nối Agent. Không đăng nhập ChatGPT hoặc sử dụng session/cookie trình duyệt. Hộp Cấu hình AI cho nhập khóa che ký tự, Kiểm tra kết nối và Lưu; dùng keyring (MIT/Apache-2.0) cho Windows Credential Store/macOS Keychain, không fallback plaintext ở nền tảng chưa có backend. Credential keyed theo provider+endpoint+model để không tự chuyển khóa sang endpoint khác. Khóa được chuyển trực tiếp cho worker, không dùng set_var, không chứa trong message/plan/log; tên biến môi trường vẫn dùng thay thế. Cấu hình đã lưu không chứa key và không âm thầm đổi sang preset.

## Risks / Trade-offs

- [Model local không tuân thủ schema] → parse chặt, báo lỗi/cho sửa yêu cầu; không retry trả phí ngầm.
- [Cancel không ngắt socket blocking ngay] → requestId và vô hiệu hóa kết quả; giới hạn worker và timeout, thông báo trạng thái thật.
- [Apply nhiều operation làm hỏng Undo] → test rollback lỗi thao tác thứ hai và Undo/Redo trên đúng revision là điều kiện nghiệm thu bắt buộc.
- [Rich text đơn giản hóa khi thay chữ] → preview nêu rõ định dạng bị tác động; không hứa giữ mọi run.
- [Không có font embedded trong checkout hiện tại] → nghiệm thu nhập tiếng Việt trên máy có font hệ thống; không thêm font không rõ quyền sử dụng.
- [Trạng thái RAM mất khi tắt máy] → nhãn rõ lịch sử chỉ trong phiên; local persistence là thay đổi sau.

## Migration Plan

1. Thêm module/commands mới mà không đổi hợp đồng `ai.generate` và form review cũ.
2. Dùng pane mới qua đường `view.pane` sẵn có; giữ đường mở form tác vụ cũ trong menu nâng cao.
3. Chạy provider giả lập trước; thử API thật chỉ khi được cho phép và có khóa cấu hình riêng, không dùng khóa trong lịch sử chat.
4. Build executable tên riêng trước khi cập nhật bản preview. Nếu cần rollback UI, khôi phục route pane cũ mà không sửa tài liệu người dùng.

## Verification Status

Đã kiểm chứng bằng đọc source các nền tảng nêu ở Context. Chưa có code Agent, chưa thử tool-call thật của model, chưa chứng minh Undo nguyên tử của batch mới. Các giới hạn/schema ở trên là quyết định thiết kế, không phải kết quả đo hiệu năng hoặc tính năng đã chạy.
