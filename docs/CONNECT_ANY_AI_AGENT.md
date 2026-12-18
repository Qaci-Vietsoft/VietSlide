# Hướng dẫn & Prompt kết nối bất kỳ AI Agent nào với VietSlide

## Cách nhanh nhất (v0.2-beta): Thiết lập tự động

Nếu máy bạn đã cài và đăng nhập **Codex**, **Claude Code** hoặc **Gemini CLI**:
mở **Trợ lý AI** → bấm **Thiết lập tự động**. VietSlide tự tìm công cụ đã đăng nhập, kết nối và dùng luôn gói tài khoản của bạn, không cần API key.

| Công cụ | Cài đặt | Đăng nhập |
|---|---|---|
| Codex | `npm install -g @openai/codex` | `codex login` |
| Claude Code | `npm install -g @anthropic-ai/claude-code` | `claude auth login` |
| Gemini CLI | `npm install -g @google/gemini-cli` | chạy `gemini` một lần, chọn *Login with Google* |

Sau đó chỉ cần gõ yêu cầu (ví dụ *"Làm slide này đẹp hơn"*) hoặc bấm **Thiết kế lại slide này bằng AI** / **Làm đẹp cả bài**.
Các cách bên dưới (API key, Ollama, MCP, bridge) vẫn dùng được trong **Cấu hình AI → Tùy chọn khác**.

---

> **Mẹo nhanh nhất (không cần tự sửa đường dẫn):** Mở `VietSlide.exe` → bấm **Trợ lý AI** → **Xem hướng dẫn & Prompt** → tab **3. Nối AI Agent (Prompt)** → bấm **Sao chép Prompt kết nối Agent**. Ứng dụng sẽ **tự động điền đúng đường dẫn thư mục thực tế** mà bạn vừa giải nén trên máy!

VietSlide hỗ trợ **3 cách kết nối AI**:

| Cách | Phù hợp với | Thiết lập |
|---|---|---|
| **1. Gemini / OpenAI API** | Dùng ngay trong khung chat VietSlide (Gemini có gói miễn phí) | Mở **Trợ lý AI** → ⚙️ **Cấu hình AI** → dán API Key |
| **2. Ollama Offline** | Chạy 100% nội bộ không cần Internet | Cài Ollama (`ollama pull qwen2.5:7b`) → chọn Ollama `http://127.0.0.1:11434` |
| **3. Nối bất kỳ AI Agent nào** (Antigravity, Claude Code / Desktop, Codex, Cursor, Gemini CLI) | Tận dụng Agent & gói AI bạn đang cài trên máy để vẽ slide trực tiếp | Dùng MCP Server (`VietSlide-CLI.exe mcp`) hoặc HTTP Bridge cổng `18787` |

---

## Cách 3A: Prompt kết nối bất kỳ AI Agent nào (MCP Live / CLI)

Nếu bạn copy trực tiếp từ file này (thay vì nút copy trong app), hãy thay `<THU_MUC_VIETSLIDE>` bằng đường dẫn thư mục nơi bạn giải nén `VietSlide.exe` (hoặc mở terminal ngay trong thư mục VietSlide và bảo Agent tự dùng thư mục hiện tại):

```text
Hãy kết nối với ứng dụng VietSlide trên máy Windows của tôi để bạn có thể thiết kế và chỉnh sửa slide trực tiếp:

1. Thông tin hệ thống VietSlide (thay <THU_MUC_VIETSLIDE> bằng thư mục chứa VietSlide.exe trên máy tôi; nếu chưa biết hãy tìm file VietSlide.exe trong thư mục làm việc hiện tại hoặc hỏi tôi):
- App GUI: <THU_MUC_VIETSLIDE>\VietSlide.exe
- CLI & MCP Server: <THU_MUC_VIETSLIDE>\VietSlide-CLI.exe
- Cổng điều khiển trực tiếp: 7979
  (Tạo sẵn file chứa chuỗi token 64 ký tự hex, giới hạn quyền chỉ chủ sở hữu đọc tại "%TEMP%\vietslide-agent\control.token", sau đó khởi chạy:
   "<THU_MUC_VIETSLIDE>\VietSlide.exe" --control 7979 --control-token-file "%TEMP%\vietslide-agent\control.token")
- Lưu ý: Có thể chạy "<THU_MUC_VIETSLIDE>\VietSlide-CLI.exe" mcp --headless --automation-read-root "<THU_MUC>" --automation-write-root "<THU_MUC>" nếu muốn AI tạo/sửa file .pptx độc lập mà không cần mở cửa sổ GUI. Bắt buộc có hai thư mục này: AI chỉ đọc, ghi tệp trong đó.

2. Cách điều khiển slide trực tiếp (chọn 1 trong 2 cách phù hợp với bạn):
- Nếu bạn hỗ trợ MCP (stdio): đăng ký/kết nối MCP server với lệnh:
  "<THU_MUC_VIETSLIDE>\VietSlide-CLI.exe" mcp --connect 7979 --control-token-file "%TEMP%\vietslide-agent\control.token"
- Nếu bạn chạy qua terminal/CLI: gọi trực tiếp lệnh:
  "<THU_MUC_VIETSLIDE>\VietSlide-CLI.exe" app --port 7979 --control-token-file "%TEMP%\vietslide-agent\control.token" <COMMAND> '<JSON_PARAMS>'
  (Chạy `VietSlide-CLI.exe commands` để xem danh sách lệnh; dùng `--method ui.screenshot '{"path":"..."}'` để chụp ảnh tự kiểm tra bố cục.)

3. Quy tắc thiết kế slide:
- Luôn kiểm tra trạng thái bài hiện tại trước khi sửa (`slide.inspect` / `deck.info`).
- Đặt tọa độ rõ ràng không chồng chữ, dùng font hỗ trợ đầy đủ tiếng Việt.
- Sau khi tạo/sửa slide, chụp ảnh kiểm chứng và tự chỉnh lại nếu bị tràn/chồng chữ.

4. Việc cần làm ngay:
- Xác định đúng đường dẫn VietSlide.exe & VietSlide-CLI.exe trên máy tôi.
- Kiểm tra xem VietSlide đã mở ở cổng 7979 chưa; nếu chưa thì khởi chạy kèm token file an toàn hoặc hướng dẫn tôi mở.
- Đọc thông tin bài trình chiếu hiện tại và xác nhận "Đã kết nối VietSlide thành công".
```

---

## Cách 3B: Prompt bảo AI Agent tự nối chính nó vào khung Chat bên trong VietSlide

Copy prompt này gửi cho **Claude Code / Codex / Antigravity / Cursor**:

```text
Hãy giúp tôi nối chính bạn (hoặc AI CLI/API tôi đang dùng trên máy) vào khung "Trợ lý AI" bên trong ứng dụng VietSlide:

1. Cơ chế kết nối của khung Chat VietSlide:
- Khung Trợ lý AI trong VietSlide gửi request theo chuẩn Ollama HTTP (`GET /api/tags`, `POST /api/chat`) hoặc OpenAI-compatible (`POST /v1/chat/completions`) tới địa chỉ cấu hình (ví dụ http://127.0.0.1:18787).
- VietSlide hỗ trợ điều khiển trực tiếp qua CLI/MCP server tại `<THU_MUC_VIETSLIDE>\VietSlide-CLI.exe` (chạy `VietSlide-CLI.exe mcp --help` để xem cờ chi tiết).

2. Yêu cầu triển khai:
- Tạo một local HTTP bridge nhỏ trên cổng 18787 (chuẩn Ollama `/api/tags` + `/api/chat`) chuyển tiếp tin nhắn từ khung chat VietSlide tới AI Agent/CLI của bạn (ví dụ `claude -p`, `codex exec`, Gemini API hoặc OpenAI-compatible API).
- Cho phép Agent gọi MCP live hoặc CLI của VietSlide để thao tác trực tiếp lên slide đang mở.
- Cung cấp 1 file `.cmd` khởi động 1 chạm dùng đường dẫn tương đối (`%~dp0`) để chạy được từ bất kỳ thư mục nào, cùng hướng dẫn 3 dòng điền vào mục Cấu hình AI trong VietSlide.
```

---

## Cấu hình MCP JSON mẫu (Claude Desktop / Cursor / Antigravity / Codex)

Thay `<THU_MUC_VIETSLIDE>` bằng đường dẫn thật nơi bạn giải nén VietSlide (ví dụ `C:\\Apps\\VietSlide`):

```json
{
  "mcpServers": {
    "vietslide": {
      "command": "<THU_MUC_VIETSLIDE>\\VietSlide-CLI.exe",
      "args": [
        "mcp",
        "--headless"
      ]
    }
  }
}
```

*(Hoặc thay `"--headless"` bằng `"--connect", "7979", "--control-token-file", "<DUONG_DAN_TOKEN>"` để điều khiển trực tiếp cửa sổ `VietSlide.exe` đang mở.)*

---

## Chú thích & Lưu ý an toàn
- **Bảo mật API Key:** Khóa API được lưu trong Credential Store của hệ điều hành, **không bao giờ lưu vào tệp `.pptx`**.
- **An toàn nội dung:** Mọi thay đổi từ khung chat AI chỉ là bản xem trước; slide chỉ thay đổi khi bạn bấm **Áp dụng** và luôn **Hoàn tác (`Ctrl+Z`)** được.
- **Di chuyển thư mục tự do:** Bạn có thể giải nén hoặc chuyển thư mục VietSlide sang bất kỳ ổ đĩa nào (`C:\`, `D:\`, `Desktop`, USB…) — ứng dụng sẽ tự nhận diện đường dẫn mới ở lần mở tiếp theo.
