# VietSlide

Ứng dụng soạn thảo và trình chiếu slide **tiếng Việt** viết bằng **Rust** (`egui` + `wgpu` + `cosmic-text`), hỗ trợ mở/lưu **`.pptx` (OOXML)** & `.deckcraft`, mở **`.odp`** & **PDF**, xuất **PDF / ODP / PNG / JPEG**, tích hợp sẵn **từ điển chính tả tiếng Việt** và **Trợ lý AI / MCP** cho mọi AI Agent.

> **Bản chạy thử hiện tại:** [**VietSlide v0.3.1-beta (Windows x64 Portable)**](https://github.com/Qaci-Vietsoft/VietSlide/releases/tag/v0.3.1-beta) — giải nén là chạy ngay, không cần cài đặt.

---

## Tải về & Chạy thử (Windows 64-bit)

1. Mở trang [**Releases → VietSlide v0.3.1-beta**](https://github.com/Qaci-Vietsoft/VietSlide/releases/tag/v0.3.1-beta) và tải tệp **`vietslide-0.3.1-beta-windows-x64.zip`**.
2. Giải nén vào bất kỳ thư mục nào và nhấp đúp **`VietSlide.exe`**.
3. **Lưu ý Windows SmartScreen:** Vì bản chạy thử chưa ký số (Code Signing), lần đầu mở Windows có thể hiện *"Windows protected your PC"* → bấm **More info (Thông tin thêm)** → **Run anyway (Vẫn chạy)**.

---

## Mới trong v0.3.1-beta

- **Mở tệp:** mở được `.odp` và PDF có sẵn trên máy.
- **Biểu đồ:** 15 kiểu; chỉnh loại, tiêu đề, chú giải, màu, giá trị; bảng dữ liệu thêm/xóa hàng cột và kéo thả được.
- **Mẫu:** cả 9 mẫu có màu và bố cục; ảnh xem trước là slide thật.
- **Lịch sử phiên bản:** có cho `.deckcraft`, `.pptx` và `.odp`.
- **Chèn slide từ tệp khác**, hoàn tác nét bút khi trình chiếu, đổi theme thì màu nội dung đổi theo.

---

## Dùng AI thiết kế slide

1. Cài và đăng nhập **một** trong ba công cụ AI dưới đây trên máy (dùng tài khoản/gói bạn đang có, không cần API key):

   | Công cụ | Cài đặt | Đăng nhập |
   |---|---|---|
   | Codex | `npm install -g @openai/codex` | `codex login` |
   | Claude Code | `npm install -g @anthropic-ai/claude-code` | `claude auth login` |
   | Gemini CLI | `npm install -g @google/gemini-cli` | chạy `gemini` một lần, chọn *Login with Google* |

   (Cần [Node.js](https://nodejs.org) để có lệnh `npm`.)
2. Mở VietSlide → **Trợ lý AI** → **Thiết lập tự động**. App tự tìm công cụ đã đăng nhập và kết nối.
3. Gõ yêu cầu bằng tiếng Việt, ví dụ *"Làm slide này đẹp hơn"*, *"Thêm slide mục lục"*, hoặc bấm **Thiết kế lại slide này bằng AI** / **Làm đẹp cả bài**. AI chọn bố cục và bộ màu, bạn xem bản nháp *Trước / Sau* rồi bấm **Áp dụng thiết kế** (hoàn tác được bằng `Ctrl+Z`).

Không có công cụ nào ở trên? Vào **Cấu hình AI → Tùy chọn khác** để dùng API key (Gemini, OpenAI…) hoặc Ollama chạy offline.

---

## Tính năng chính

| Nhóm | Tính năng |
|---|---|
| **Soạn thảo & Định dạng** | Tạo/mở/lưu `.pptx` (OOXML) và `.deckcraft`; mở `.odp` và PDF; giữ trọn vẹn tiếng Việt (nhúng sẵn font `Be Vietnam Pro` & `Inter`), định dạng chữ, bảng, biểu đồ thật với bảng dữ liệu sửa được, WordArt, ký hiệu (`₫`, toán học…), nhóm/bỏ nhóm, Undo/Redo, Section, Slide/Handout/Notes Master. |
| **Xuất & Trình chiếu** | Xuất **PDF, ODP, PNG/JPEG, GIF động** và **video MP4** (Windows; theo thời gian đã tập và lời thuyết minh, mỗi trang là ảnh tĩnh, chưa có hiệu ứng động); trình chiếu toàn màn hình; điều khiển từ xa qua điện thoại; chế độ Bình thường / Sắp xếp / Đọc / Ghi chú / Ghi hình (`Record`). |
| **Tiếng Việt & Chính tả** | Giao diện 100% tiếng Việt; tích hợp sẵn từ điển kiểm tra chính tả tiếng Việt mã nguồn mở Hunspell (`dictionaries/vi_VN.*`). |
| **Thiết kế slide bằng AI** | Kết nối một chạm với Codex / Claude Code / Gemini CLI đã đăng nhập; AI tự hiểu yêu cầu, chọn trong **15 bố cục** (bìa, mục lục, thẻ, dòng thời gian, số liệu, trích dẫn, lưới, trang kết…) và **9 bộ màu**; nút **Làm đẹp cả bài**; luôn giữ nguyên chữ gốc, không bịa số liệu; xem trước rồi mới áp dụng. |
| **Trợ lý AI & Đính kèm tài liệu** | Khung chat **Trợ lý AI** tích hợp sẵn **Hướng dẫn chi tiết 4 tab** (Gemini miễn phí / Ollama offline / Nối AI Agent / Mẹo & Sửa lỗi); nút kẹp giấy (`📎`) mở thẳng Windows Explorer chọn **`.docx` / `.txt` / `.md`** để đính kèm vào chat; xem trước thay đổi & Hoàn tác (`Ctrl+Z`); khóa API lưu an toàn trong Windows Credential Store (không lưu vào `.pptx`). |
| **Kết nối mọi AI Agent (MCP & CLI)** | Đi kèm `VietSlide-CLI.exe` hỗ trợ MCP Server (`mcp --connect`, hoặc `mcp --headless` kèm `--automation-read-root` / `--automation-write-root` để AI chỉ đụng tới thư mục bạn chỉ định) cho **Antigravity, Claude Code / Desktop, Codex, Cursor** — có nút **Sao chép Prompt kết nối** tự động điền đúng đường dẫn máy người dùng ngay trong app. Xem thêm [Hướng dẫn kết nối AI Agent](docs/CONNECT_ANY_AI_AGENT.md). |

---

## Chất lượng & Kiểm thử

- **Engine tests (`deckcraft-engine`):** 755 PASS (1 bỏ qua có chủ đích)
- **UI tests (`deckcraft-ui-egui`):** 449 PASS (1 bỏ qua có chủ đích)
- **Kiểm tra mẫu thiết kế:** 135/135 tổ hợp bố cục × bộ màu không tràn chữ, không thiếu dấu tiếng Việt
- **AI thử thật (ở v0.2-beta):** Codex, Claude Code và Gemini CLI đều kết nối, viết ghi chú và thiết kế slide được
- Bản web (WASM) chưa được kiểm tra lại trong v0.3.1-beta.

### Giới hạn bản chạy thử (Beta)
- Mở PDF: mỗi trang thành một ảnh, không sửa được chữ; chỉ có trên Windows; tối đa 300 trang hoặc 256 MB ảnh trang.
- Lưu `.odp`: biểu đồ, bảng và nhóm đối tượng thành ảnh; mất hoạt ảnh và chuyển trang. Muốn giữ đủ thì lưu `.pptx`.
- GIF động và video MP4 hiện mỗi trang thành ảnh tĩnh: chưa có hiệu ứng chuyển trang và hoạt ảnh. Video MP4 chỉ có trên Windows.
- Chưa hỗ trợ **SmartArt nâng cao**, **mô hình 3D**, **Equations**, chạy **macro VBA/COM Add-in**, định dạng `.ppt/.pot/.pps` cũ và cộng tác đám mây thời gian thực.
- Khuyến nghị sao lưu bản gốc trước khi chỉnh sửa tệp `.pptx` quan trọng.
- Xem thêm phân tích giới hạn nền tảng tại [docs/POWERPOINT_2016_LIMITATIONS.md](docs/POWERPOINT_2016_LIMITATIONS.md).

---

## Tự build từ mã nguồn (Windows)

Yêu cầu: Rust toolchain (`rustup`, stable) + Visual Studio C++ Build Tools.

```powershell
.\build-vietslide.ps1
```

Kết quả build sẽ được xuất ra thư mục `dist/` (`VietSlide.exe`, từ điển tiếng Việt, tài liệu hướng dẫn và giấy phép nguồn mở).

---

## Nguồn gốc & Giấy phép

VietSlide được phát triển trên nền mã nguồn mở **DeckCraft** (`deckcraft-base/`). Toàn bộ thông báo bản quyền, ghi nhận tác giả và giấy phép bên thứ ba được giữ nguyên tại:
- [deckcraft-base/VIETSLIDE_FORK.md](deckcraft-base/VIETSLIDE_FORK.md)
- [deckcraft-base/NOTICE](deckcraft-base/NOTICE) & [deckcraft-base/ATTRIBUTION.md](deckcraft-base/ATTRIBUTION.md)
- [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)
