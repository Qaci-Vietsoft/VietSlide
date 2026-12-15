# Trò chuyện AI trong VietSlide

Tính năng native đang được triển khai theo `openspec/changes/vietslide-ai-chat-agent`. Danh sách này mô tả hành vi thiết kế; trạng thái build/test nằm trong báo cáo bàn giao.

## Mở và cấu hình

Mở **Trợ lý AI** trong menu công cụ của Ribbon hoặc pane `assistant`. **Cấu hình AI** cho chọn Ollama, Gemini hoặc API tương thích OpenAI, nhập endpoint và tên model do dịch vụ hỗ trợ.

Với API ngoài máy: dán khóa vào **Khóa API**, bấm **Lưu**. Khóa lưu trong Windows Credential Store hoặc macOS Keychain bằng keyring 3.6.3; không nằm trong settings JSON, lịch sử chat, PPTX/PDF hoặc log. Trường để trống giữ khóa đã lưu, không đọc lại khóa ra ô nhập. Kho được phân biệt theo provider, endpoint, model và tên biến môi trường. Đổi các giá trị này có thể cần lưu khóa mới. Linux/WASM chưa có backend lưu khóa trong đợt này; không fallback plaintext. Native có thể dùng biến môi trường thay thế nếu không có khóa trong kho hệ điều hành.

**Kiểm tra kết nối** chỉ gửi lời chào tổng hợp, không gửi dữ liệu slide; có thể dùng khóa vừa nhập mà chưa lưu. Việc kiểm tra có thể phát sinh phí API. Không dùng gói đăng ký ChatGPT như một API key.

Ollama không cần API key. Model phải cài sẵn và hiểu JSON envelope trong hướng dẫn Agent; model không tuân thủ schema sẽ báo lỗi, không tự đổi model/dịch vụ.

## Dùng hội thoại

- Chọn đối tượng, slide hiện tại hoặc toàn bài. Có thể bật kèm ghi chú diễn giả; xem nội dung trước khi gửi.
- Đồng ý gửi API ngoài gắn với cấu hình, tài liệu và phạm vi đã chọn. Đổi tài liệu, slide/đối tượng đích hoặc mở rộng phạm vi sẽ phải đồng ý lại. Local loopback không cần đồng ý cloud.
- Nhập yêu cầu tự nhiên, ví dụ “rút gọn chữ ở slide này” hoặc “thêm ba slide kết luận”. Không cần chọn tác vụ trước.
- AI có thể trả lời hoặc đề xuất sửa chữ, ghi chú, bố cục và thêm slide. Hình ảnh không được gửi; AI không thể nhận xét chính xác pixel/ảnh ở đợt này.
- Xem trước **Trước/Sau**, bấm **Áp dụng** hoặc **Hủy đề xuất**. Apply là một command, Undo một lần khôi phục cả kế hoạch. Thay chữ có thể đơn giản hóa các run định dạng khác nhau; preview phải cảnh báo.
- Nếu sửa tay trong lúc chờ, đề xuất cũ sẽ bị từ chối; yêu cầu AI tạo lại. Không tự đổi target theo selection mới.

## Giới hạn

Hội thoại chỉ trong RAM, tối đa 40 message mỗi tài liệu; ngữ cảnh gửi tối đa 100 KB, tối đa 6 bước công cụ và 2048 token đầu ra mỗi lượt model. Lịch sử quá dài được lược khi gửi và có thông báo; không gửi ngầm toàn bài khi scope nhỏ.

**Dừng** vô hiệu hóa kết quả đến muộn và ngăn bước tiếp theo, không đảm bảo ngắt socket/provider hoặc hoàn phí. Trong khi transport cũ chưa thoát, vẫn nhập được nhưng lượt gửi tiếp chờ kết nối trước đóng (tối đa timeout 120 giây mỗi request). Không tạo worker vô hạn sau nhiều lần Dừng.

Không sinh ảnh/tìm web/đọc file tùy ý/chạy shell/cùng sửa trực tuyến. Không tự fallback dịch vụ, retry trả phí hoặc cache cloud. Lỗi phản hồi không được coi là đã sửa bài.

## Command headless

- `ai.chatContext {scope: "selection"|"slide"|"deck", notes?: bool}` trả snapshot UID/revision, slide/object ID, text và layout ID. Không có ảnh/path.
- `ai.chatPreview {snapshot, plan}` kiểm tra toàn kế hoạch trên tài liệu cô lập và trả danh sách before/after, chưa sửa bài.
- `ai.chatApply {snapshot, plan}` kiểm tra lại revision và commit nguyên tử qua outer command có Undo.

Plan version 1 có `summary`, `operations` (1–50): `set_text`, `set_notes`, `set_layout`, `add_slide`. Đây là dữ liệu có kiểu; không phải danh sách command tùy ý để model thực thi. Thêm slide luôn nối cuối bài, không xóa bài đang mở.

## Hướng dẫn thiết kế slide

Transport có kèm bộ hướng dẫn ngắn từ `crates/engine/src/cmd/ai_chat/slide_design.md`: giữ mục tiêu, ngôn ngữ và template người dùng; mỗi slide có ý chính; chọn layout đã có; giữ nguồn, đơn vị và dấu tiếng Việt. Quy tắc này nằm trong system prompt và được tính vào giới hạn ngữ cảnh 100 KB.

Các skill cho Codex/Claude được đặt riêng tại `../.agents/skills/`; xem `../docs/AI_SLIDE_SKILLS.md`. Cài skill cho coding agent không tự cấp thêm công cụ cho chat trong ứng dụng. Chat hiện chưa nhận ảnh render hoặc thông tin font/tọa độ nên chưa thể tự kiểm tra hình thức, đổi font/màu hay chèn biểu đồ/ảnh qua plan hiện tại. Bộ hướng dẫn phải giải thích giới hạn đó, không báo đã thiết kế hoặc kiểm tra các phần chưa làm được.
