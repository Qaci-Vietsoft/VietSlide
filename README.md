# VietSlide

Ứng dụng soạn thảo và trình chiếu slide **tiếng Việt** viết bằng **Rust** (`egui` + `wgpu` + `cosmic-text`), hỗ trợ mở/lưu **`.pptx` (OOXML)** & `.deckcraft`, xuất **PDF / ODP / PNG / JPEG**, tích hợp sẵn **từ điển chính tả tiếng Việt** và **Trợ lý AI / MCP** cho mọi AI Agent.

> **Bản chạy thử hiện tại:** [**VietSlide v0.1-beta (Windows x64 Portable)**](https://github.com/Qaci-Vietsoft/VietSlide/releases/tag/v0.1-beta) — giải nén là chạy ngay, không cần cài đặt.

---

## Tải về & Chạy thử (Windows 64-bit)

1. Mở trang [**Releases → VietSlide v0.1-beta**](https://github.com/Qaci-Vietsoft/VietSlide/releases/tag/v0.1-beta) và tải tệp **`VietSlide-v0.1-beta-win64.zip`** (~65 MB).
2. Giải nén vào bất kỳ thư mục nào và nhấp đúp **`VietSlide.exe`**.
3. **Lưu ý Windows SmartScreen:** Vì bản chạy thử chưa ký số (Code Signing), lần đầu mở Windows có thể hiện *"Windows protected your PC"* → bấm **More info (Thông tin thêm)** → **Run anyway (Vẫn chạy)**.

---

## Tính năng chính đã có trong v0.1-beta

| Nhóm | Tính năng |
|---|---|
| **Soạn thảo & Định dạng** | Tạo/mở/lưu `.pptx` (OOXML) và `.deckcraft`; giữ trọn vẹn tiếng Việt (nhúng sẵn font `Be Vietnam Pro` & `Inter`), định dạng chữ, bảng, biểu đồ thật từ dữ liệu TSV, WordArt, ký hiệu (`₫`, toán học…), nhóm/bỏ nhóm, Undo/Redo, Section, Slide/Handout/Notes Master. |
| **Xuất & Trình chiếu** | Xuất **PDF, ODP, PNG/JPEG**; trình chiếu toàn màn hình; điều khiển từ xa qua điện thoại; chế độ Bình thường / Sắp xếp / Đọc / Ghi chú / Ghi hình (`Record`). |
| **Tiếng Việt & Chính tả** | Giao diện 100% tiếng Việt; tích hợp sẵn từ điển kiểm tra chính tả tiếng Việt mã nguồn mở Hunspell (`dictionaries/vi_VN.*`). |
| **Trợ lý AI & Đính kèm tài liệu** | Khung chat **Trợ lý AI** tích hợp sẵn **Hướng dẫn chi tiết 4 tab** (Gemini miễn phí / Ollama offline / Nối AI Agent / Mẹo & Sửa lỗi); nút kẹp giấy (`📎`) mở thẳng Windows Explorer chọn **`.docx` / `.txt` / `.md`** để đính kèm vào chat; xem trước thay đổi & Hoàn tác (`Ctrl+Z`); khóa API lưu an toàn trong Windows Credential Store (không lưu vào `.pptx`). |
| **Kết nối mọi AI Agent (MCP & CLI)** | Đi kèm `VietSlide-CLI.exe` hỗ trợ MCP Server (`mcp --connect` / `mcp --headless`) cho **Antigravity, Claude Code / Desktop, Codex, Cursor** — có nút **Sao chép Prompt kết nối** tự động điền đúng đường dẫn máy người dùng ngay trong app. Xem thêm [Hướng dẫn kết nối AI Agent](docs/CONNECT_ANY_AI_AGENT.md). |

---

## Chất lượng & Kiểm thử

- **Engine unit tests (`deckcraft-engine`):** 734/734 PASS
- **UI unit tests (`deckcraft-ui-egui`):** 426/426 PASS
- **Kiểm thử E2E & bảo mật (50+ màn hình):** 59/61 PASS *(2 ca còn mở là edge-case chụp cửa sổ Presenter phụ và resize DPI trong test harness)*

### Giới hạn bản chạy thử (Beta)
- Chưa hỗ trợ xuất **GIF động / Video (`.mp4`)**, **SmartArt nâng cao**, **mô hình 3D**, **Equations**, chạy **macro VBA/COM Add-in**, định dạng `.ppt/.pot/.pps` cũ và cộng tác đám mây thời gian thực.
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
