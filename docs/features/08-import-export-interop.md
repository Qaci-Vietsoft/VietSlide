# Chức năng 8: Nhập/Xuất đa định dạng, In ấn & Tự động hóa

> **Phạm vi:** Mở/Lưu `.pptx` an toàn (round-trip), Xuất PDF nâng cao (Full/Handouts/Notes), Xuất ảnh (`PNG`/`JPG`/`SVG`), Xuất Video (`MP4`/`WebM`), Xuất Web HTML5 độc lập, Nhập nhanh từ Markdown/Word/Google Slides, In ấn, Bảo mật & Quản trị file, và Tự động hóa qua CLI + MCP Server.

---

## 1. Tổng quan chức năng

Chức năng 8 đóng vai trò là **cổng giao tiếp (Interop & Automation Layer)** giữa VietSlide với hệ sinh thái văn phòng, trình duyệt, máy in và quy trình tự động hóa:

| Nhóm tính năng | Khả năng chính | Giai đoạn |
| :--- | :--- | :---: |
| **Mở/Lưu `.pptx` & Lưu an toàn** | Phân biệt file VietSlide (Loại A) vs PowerPoint ngoài (Loại B); bảo toàn phần chưa sửa qua `PackageRelGraph`; Atomic Save + Autosave/Crash Recovery. | MVP (MVP) |
| **Xuất PDF nâng cao & In ấn** | 1 slide/trang, Handouts 2/4/6 slide/trang kèm dòng ghi chú, Notes Pages; Print Preview & Page Setup dùng chung `SlideDisplayList` (không phụ thuộc GPU). | MVP (MVP) |
| **Xuất Ảnh (`PNG`/`JPG`/`SVG`)** | Xuất từng trang hoặc nén `.zip` toàn bộ bài; hỗ trợ độ phân giải `1x`/`2x`/tùy chỉnh và vector `SVG`. | MVP (MVP) |
| **Nhập nhanh nội dung** | Nhập từ Markdown (`.md`), Outline (`.txt`), Word (`.docx`) và file `.pptx` xuất từ Google Slides. | MVP–2 |
| **Xuất Video & Web HTML5** | Kết xuất `WebM`/`MP4` (theo Chính sách Codec) kèm transition, animation & âm thanh; xuất gói Web HTML5 tương tác chạy offline. | Sau MVP |
| **Bảo mật & Quản trị file** | Mật khẩu mở/sửa, Watermark bản quyền (tĩnh hoặc động khi xuất/in), công cụ xóa Metadata nhạy cảm (Sanitize). | Sau MVP |
| **CLI & MCP Server** | Chạy headless cho CI/CD, tạo slide hàng loạt từ CSV/JSON, và phơi bày MCP tools cho AI Agent. | Sau MVP |

---

## 2. Kiến trúc luồng xử lý & Bản chất dữ liệu

Toàn bộ đường xuất **PDF, SVG, Print Preview, Raster Ảnh, CLI và MCP Server** đều dùng chung lõi `crates/engine` + `crates/layout` (`SlideDisplayList`), hoàn toàn **không phụ thuộc vào GPU (`wgpu`/`egui`)** để đảm bảo chạy ổn định trên cả Desktop, WASM và server headless.

```mermaid
flowchart LR
    Import["Nguon nhap (.pptx, .md, .docx)"] --> Engine["crates/engine (Model + PackageRelGraph)"]
    CLI["vietslide-cli / MCP Server (Headless)"] --> Engine
    Engine --> Layout["crates/layout (SlideDisplayList CPU)"]
    Engine --> PPTX["crates/pptx (Atomic Save + Patch XML)"]
    Layout --> PDF["crates/pdf (PDF Vector / Handouts / Print)"]
    Layout --> Img["Raster / SVG Exporter (PNG, JPG, SVG, ZIP)"]
    Layout --> HTML["HTML5 SPA Exporter (Offline Bundle)"]
    Layout --> Video["Video Pipeline (Codec Policy / FFmpeg)"]
```

Cấu hình xuất file, in ấn và bảo mật được biểu diễn bằng các DTO JSON gọn gàng (không làm phình bảng cốt lõi trong [DATABASE_ERD.md](../DATABASE_ERD.md); riêng `watermark` cố định có thể lưu trong `SLIDE_MASTER`, còn cấu hình xuất chỉ tồn tại theo job):

```json
// 1. Cấu hình Xuất PDF nâng cao (ExportPdfRequest)
{
  "slideRange": "all",
  "includeHidden": false,
  "layoutMode": "handout_4",
  "handoutOptions": {
    "order": "horizontal",
    "includeNoteLines": true,
    "frameSlides": true
  },
  "pageSetup": {
    "paperSize": "A4",
    "orientation": "portrait",
    "colorMode": "color"
  },
  "watermark": {
    "enabled": true,
    "text": "NOI BO - KHONG PHAT TAN",
    "opacity": 0.15,
    "angleDeg": -45
  }
}

// 2. Báo cáo tương thích khi mở/nhập file ngoài (InteropReport)
{
  "sourceType": "external_pptx",
  "fileClassification": "type_b",
  "importedSlides": 24,
  "passthroughParts": ["ppt/diagrams/data1.xml"],
  "warnings": [
    {
      "slideOrder": 7,
      "code": "UNSUPPORTED_SMARTART",
      "message": "Slide 7 chua SmartArt 3D, giu nguyen qua PassthroughStore (chi doc)."
    }
  ]
}
```

---

## 3. Luồng sử dụng chi tiết

### Luồng 8.1 — Mở & Lưu `.pptx` (Phân biệt Loại A vs Loại B)
Tuân thủ chặt chẽ ma trận tương thích tại [TECHNICAL.md](../TECHNICAL.md) (Mục 6 & Mục 8):
1. **Khi Mở file `.pptx`:**
   - Hệ thống đọc ZIP, dựng đồ thị quan hệ **`PackageRelGraph`** (`[Content_Types].xml`, `*.xml.rels`), nhận diện chữ ký ứng dụng để phân loại:
     - **Loại A (File do VietSlide tạo):** Nạp trực tiếp toàn bộ `DECK`, `THEME`, `SLIDE_MASTER`, `SLIDE_LAYOUT`, `SLIDE`, `ELEMENT`, `ANIMATION`, `ASSET`.
     - **Loại B (File PowerPoint ngoài):** Nạp mọi thành phần hỗ trợ vào model; các XML part chưa hỗ trợ (SmartArt 3D, extension lạ, chart 3D) được giữ nguyên trong `PassthroughStore` gắn với `PackageRelGraph`. Nếu có phần tử chưa hỗ trợ hoặc Macro (`.pptm`), hiển thị banner cảnh báo kèm danh sách slide bị ảnh hưởng (không chặn mở file).
2. **Khi Lưu file `.pptx`:**
   - **Với part không bị sửa:** Copy nguyên vẹn từ `PassthroughStore`.
   - **Với part bị sửa:** Patch trực tiếp các node/attribute đã hiểu trên XML gốc để giữ namespace và extension đi kèm; cập nhật đồng bộ `*.xml.rels`, `[Content_Types].xml` và target ID (như animation target).
   - **Cảnh báo mất dữ liệu rõ ràng:** Nếu một thao tác (VD: biến đổi shear không biểu diễn được sang OOXML, hoặc không thể patch an toàn trên XML gốc) có nguy cơ làm mất tính năng lạ, hệ thống **dừng và hỏi người dùng**: *Hủy lưu* hoặc *Lưu thành bản sao giảm tính năng* — tuyệt đối không âm thầm ghi đè bản gốc.
   - **Lưu an toàn (Atomic Save) & Phục hồi:**
     - **Native Desktop:** Ghi ZIP vào file tạm duy nhất trong cùng thư mục → `flush` + `sync_all()` → thay thế nguyên tử file đích. Bản gốc luôn an toàn nếu lỗi đĩa hoặc file đang bị khóa.
     - **Web WASM:** Ghi qua File System Access API (nếu trình duyệt hỗ trợ) hoặc tải file `.pptx` xuống; bản nháp Autosave lưu trong OPFS / IndexedDB.
     - **Autosave & Crash Recovery:** Tự động chụp snapshot model đã commit (kèm `schema_version`, `ASSET` và dữ liệu passthrough) mỗi `30 giây` hoặc sau `N` thao tác; khi mở lại sau crash, hiện hộp thoại *Khôi phục bản chưa lưu* hoặc *Bỏ qua*.

---

### Luồng 8.2 — Xuất `.pdf` nâng cao
1. Người dùng chọn **Tệp → Xuất → PDF (`.pdf`)**.
2. Chọn chế độ bố cục trang:
   - **Toàn trang (1 slide / trang):** Giữ nguyên tỷ lệ `16:9` hoặc `4:3`, chữ dạng vector sắc nét, nhúng subset font tiếng Việt để copy/tìm kiếm được chữ trong PDF.
   - **Tài liệu phát tay (Handouts — 2 / 4 / 6 slide / trang):** Chọn thứ tự sắp xếp (ngang/dọc), bật/tắt khung viền slide, bật/tắt **dòng kẻ ghi chú** bên cạnh/bên dưới slide (đặc biệt hữu ích cho bố cục 2–3 slide/trang kèm dòng ghi chú).
   - **Trang ghi chú diễn giả (Notes Pages):** Nửa trên hiển thị khung slide, nửa dưới hiển thị toàn văn `SLIDE.notes` (tự động nối sang trang tiếp theo nếu ghi chú dài vượt 1 trang).
3. Chọn phạm vi slide (`Tất cả`, `Slide hiện tại`, hoặc dải tùy chọn `1-3, 5, 8-10`), bật/tắt xuất slide ẩn (`SLIDE.hidden`), và tùy chọn Watermark động.
4. Hệ thống sinh `SlideDisplayList` trên CPU → `crates/pdf` (`krilla`/`pdf-writer`) xuất file vector đảm bảo sai lệch bố cục `< 2px` logic so với màn hình.

---

### Luồng 8.3 — Xuất ảnh (`PNG` / `JPG` / `SVG`)
1. Người dùng chọn **Tệp → Xuất → Hình ảnh**.
2. Chọn định dạng và thông số:
   - **`PNG`:** Ảnh raster không nén mất dữ liệu; tùy chọn nền trong suốt (nếu slide không đặt nền).
   - **`JPG`:** Ảnh raster dung lượng nhẹ; thanh trượt chất lượng `60% – 100%`.
   - **`SVG`:** Xuất trực tiếp đồ họa vector từ `SlideDisplayList` (chữ chuyển thành `<text>` hoặc path tùy chọn, không cần GPU).
3. Chọn độ phân giải cho ảnh raster: `1x` (1920×1080), `2x` (3840×2160) hoặc nhập kích thước pixel tùy chỉnh.
4. Chọn **Chỉ slide hiện tại** (lưu 1 file đơn) hoặc **Toàn bộ / Dải slide** (tự động đánh số `slide-01.png`, `slide-02.png`... và gom thành 1 file `.zip` hoặc xuất vào thư mục chọn trên Native).

---

### Luồng 8.4 — Xuất Video (`MP4` / `WebM`)
1. Người dùng chọn **Tệp → Xuất → Video**.
2. Cấu hình đầu ra:
   - **Định dạng (tuân theo Chính sách Codec tại [TECHNICAL.md](../TECHNICAL.md), Mục 2):**
     - Bản **Pure Rust mặc định (Phương án A):** Xuất `WebM` theo tổ hợp codec đã vượt PoC (ứng viên AV1/Opus; chỉ công bố tổ hợp đã kiểm chứng).
     - Bản **Native FFmpeg (Phương án B — `native-ffmpeg`):** Hỗ trợ thêm `MP4 (H.264/AAC)` theo codec thực tế được bật trong bản FFmpeg đóng gói.
     - **Web WASM:** Dùng `WebCodecs` / `MediaRecorder` nếu trình duyệt hỗ trợ; nếu không, hiển thị thông báo hướng dẫn dùng bản Desktop.
   - **Chất lượng:** Độ phân giải (`720p`, `1080p`, `4K`), tốc độ khung hình (`24`, `30`, `60 fps`).
   - **Nhịp thời gian (Timing):** Đặt thời gian dừng mặc định cho mỗi slide và mỗi bước `on_click` trong `ANIMATION` (VD: `3 giây/bước`, `5 giây/slide`); giữ nguyên tốc độ chuyển cảnh (`transition_ms`), hoạt ảnh (`duration_ms`, `delay_ms`), video/audio nhúng (Chức năng 5) và audio thuyết minh (nếu có).
3. Hệ thống chạy kết xuất ở luồng nền, hiển thị tiến độ theo từng slide (`Đang xuất slide 12/30 — 40%`) và cho phép bấm **Hủy** bất cứ lúc nào (tự dọn file tạm).

---

### Luồng 8.5 — Xuất Web HTML5 độc lập (Interactive SPA)
1. Người dùng chọn **Tệp → Xuất → Trang Web tương tác (HTML5)**.
2. Chọn 1 trong 2 kiểu đóng gói:
   - **Một file duy nhất (`presentation.html`):** Toàn bộ CSS, JS player gọn nhẹ, SVG/HTML của slide và ảnh/font nhúng dưới dạng Data URI (phù hợp gửi email, mở offline không cần giải nén).
   - **Thư mục Web (`index.html` + `assets/`):** Tách riêng media/ảnh dung lượng lớn (phù hợp bài có nhiều ảnh/video hoặc đưa lên web tĩnh/GitHub Pages).
3. File xuất ra mở trực tiếp trên mọi trình duyệt hiện đại, hỗ trợ: phím mũi tên `←/→`/`Space`, toàn màn hình `F`, chuyển cảnh cơ bản, bảng điều hướng slide, và phím `N` mở bảng Speaker Notes.

---

### Luồng 8.6 — Nhập nhanh từ Markdown / Outline / Word (`.docx`) / Google Slides
1. Người dùng chọn **Tệp → Nhập nội dung (Import)** và chọn nguồn:
   - **Markdown (`.md`) / Outline (`.txt`):**
     - Quy ước: Dấu `---` hoặc tiêu đề `# ` bắt đầu một slide mới; `## ` làm phụ đề hoặc tiêu đề mục; danh sách `-`/`1.` ánh xạ vào placeholder `(idx=1, role=body)` giữ nguyên cấp độ thụt lề (`list_levels` Cấp 1–9); bảng Markdown → `ELEMENT (type="table")`; đường dẫn ảnh cục bộ → nạp vào `ASSET`.
     - Cho phép chọn ngay `TEMPLATE` / `THEME` áp dụng cho bài vừa nhập.
   - **Word (`.docx`):**
     - Đọc cấu trúc OOXML (`word/document.xml`), tách slide tự động theo `Heading 1` (hoặc ngắt trang `pageBreakBefore`); giữ nguyên chữ đậm/nghiêng/màu, danh sách, bảng biểu và ảnh nhúng. Các thành phần đặc thù Word (footnote, header/footer phức tạp, SmartArt) được bỏ qua có ghi nhận trong `InteropReport`.
   - **Google Slides:**
     - **MVP:** Hướng dẫn tải từ Google Slides dạng `.pptx` rồi mở qua luồng Loại B (`PackageRelGraph`).
     - **Sau MVP:** Tích hợp kết nối OAuth (tùy chọn) để chọn file từ Google Drive và nhập trực tiếp, tự động ánh xạ font Google phổ biến sang bộ font tiếng Việt tương đương.
2. Trước khi tạo bài, hiện màn hình **Xem trước cấu trúc slide** (số trang dự kiến + cảnh báo nếu có nội dung quá dài cần tách trang).

---

### Luồng 8.7 — In ấn (Print Preview & Page Setup)
1. Người dùng bấm `Ctrl+P` hoặc **Tệp → In ấn**.
2. Màn hình chia 2 cột:
   - **Trái (Cấu hình):** Chọn máy in (Native), phạm vi trang, số bản in, bố cục (1 slide / Handout 2-4-6 / Notes), khổ giấy (`A4`, `Letter`, `A3`), hướng giấy (Ngang/Dọc), tỷ lệ (*Vừa trang* / *100%*), và chế độ màu (*Màu* / *Thang xám* / *Đen trắng thuần* tự động chuyển nền tối thành trắng để tiết kiệm mực).
   - **Phải (Print Preview):** Hiển thị trực tiếp từng trang kết xuất từ `SlideDisplayList` — bảo đảm **bản in ra giống hệt bản xem trước**.
3. **Khác biệt nền tảng:**
   - **Native Desktop:** Đẩy luồng PDF/trang in trực tiếp sang hệ thống in của OS (Windows Print Spooler / CUPS trên macOS & Linux).
   - **Web WASM:** Tạo tài liệu in tối ưu CSS `@page` / PDF blob và gọi hộp thoại in gốc của trình duyệt (`window.print()`).

---

### Luồng 8.8 — Bảo mật & Quản trị file
1. **Mật khẩu mở file & Khóa chỉnh sửa (Sau MVP):**
   - **Mật khẩu mở (Encrypt Open):** Mã hóa toàn bộ gói `.pptx` theo chuẩn OOXML Agile Encryption (MS-OFFCRYPTO, AES-256). Yêu cầu nhập mật khẩu mỗi lần mở; hệ thống cảnh báo rõ nếu quên mật khẩu sẽ không thể khôi phục.
   - **Mật khẩu chỉnh sửa (Modify Protection):** Cho phép mở ở chế độ *Chỉ đọc (Read-only)*, chỉ cho lưu đè khi nhập đúng mật khẩu sửa.
2. **Watermark bản quyền:**
   - Cho phép chèn chữ mờ (VD: *"BẢO MẬT"*, *"BẢN NHÁP"*) hoặc logo mờ, chỉnh `opacity`, góc xoay, kích thước và kiểu lặp (1 dấu giữa trang hoặc lưới chéo).
   - 2 phạm vi áp dụng: **Gắn cố định vào `SLIDE_MASTER`** (lưu luôn trong `.pptx`) hoặc **Chỉ chèn động khi Xuất PDF / Ảnh / In ấn** (giữ sạch file gốc).
3. **Xóa Metadata nhạy cảm (Document Sanitizer):**
   - Người dùng mở **Tệp → Kiểm tra & Làm sạch tài liệu**.
   - Hệ thống quét và liệt kê theo từng hạng mục (có checkbox chọn xóa):
     - Thông tin tác giả, tổ chức, đường dẫn máy tính (`docProps/core.xml`, `app.xml`).
     - Toàn bộ ghi chú diễn giả (`SLIDE.notes`).
     - Các slide đang ẩn (`SLIDE.hidden = true`).
     - Bình luận nội bộ (Chức năng 9).
     - Dữ liệu phần tử nằm hoàn toàn ngoài khung nhìn slide hoặc part passthrough không cần thiết (chỉ xóa khi người dùng xác nhận).
   - Xuất ra bản sạch hoặc lưu thành bản sao mới (`*_clean.pptx`).

---

### Luồng 8.9 — CLI & MCP Server (Tự động hóa hàng loạt)
1. **VietSlide CLI (`vietslide-cli`):**
   - Dùng chung `crates/engine`, `crates/layout`, `crates/pptx`, `crates/pdf` ở chế độ headless (không cần màn hình hay GPU):
     ```bash
     # Xuất PDF Handout 4 slide/trang kèm dòng ghi chú
     vietslide export deck.pptx --to pdf --layout handout-4 --note-lines -o handout.pdf

     # Nhập Markdown áp dụng mẫu công ty
     vietslide import outline.md --template corp-theme.pptx -o deck.pptx

     # Tạo hàng loạt chứng chỉ / báo cáo từ dữ liệu JSON/CSV (Template Binding)
     vietslide batch --template cert.pptx --data students.csv --format pdf --out-dir ./certs

     # Làm sạch metadata & ghi chú trước khi gửi khách hàng
     vietslide sanitize deck.pptx --strip-notes --strip-hidden --strip-metadata -o external.pptx
     ```
   - Trả về mã thoát (exit code) rõ ràng và tùy chọn `--json` in báo cáo lỗi/cảnh báo chuẩn hóa cho pipeline CI/CD.
2. **VietSlide MCP Server (Model Context Protocol):**
   - Chạy cục bộ qua `stdio` (hoặc HTTP có xác thực cục bộ), cung cấp các tool cho AI Agent thao tác an toàn qua `Command` của `crates/engine`:
     - `inspect_deck(path)`: Đọc tóm tắt cấu trúc slide, layout, placeholder và danh sách đối tượng.
     - `create_deck_from_outline(outline_md, template_path, out_path)`: Dựng nhanh bài thuyết trình từ dàn ý.
     - `edit_slide(path, slide_order, operations)`: Thêm/sửa/xóa `ELEMENT` hoặc cập nhật `SLIDE.notes` theo đúng schema.
     - `export_deck(path, format, options, out_path)`: Xuất `.pdf`, `.png`, `.svg`, `.html`.
   - Mọi thao tác ghi qua MCP đều đi qua **Atomic Save** và kiểm tra hợp lệ của model, tránh tạo ra file `.pptx` hỏng cấu trúc.

---

## 4. Bảng tra nhanh CRUD & Tác động Dữ liệu

| Thao tác người dùng | Thực thể / Thành phần tác động | Hành vi tương đương |
| :--- | :--- | :--- |
| **Mở `.pptx` (Loại A / B)** | Toàn bộ bảng ERD + `PackageRelGraph` | Đọc ZIP → nạp 10 bảng vào RAM (`PresentationDeck`) + giữ part chưa hiểu trong `PassthroughStore` |
| **Lưu `.pptx` (Atomic Save)** | Toàn bộ bảng ERD + `PackageRelGraph` + `ASSET` | Đóng gói output package graph → ghi file tạm → `fsync` → đổi tên nguyên tử |
| **Xuất PDF / Ảnh / SVG / HTML5 / Video** | Chỉ đọc (`SLIDE`, `ELEMENT`, `ANIMATION`, `ASSET`, `THEME`) | Sinh `SlideDisplayList` (CPU) → truyền vào exporter đích (không làm dirty model) |
| **Nhập Markdown / `.docx`** | `DECK`, `SLIDE`, `ELEMENT`, `ASSET` | `INSERT` hàng loạt `SLIDE` + `ELEMENT` khớp `PLACEHOLDER (idx, role)` + `ASSET` (SHA-256) |
| **Làm sạch Metadata (Sanitize)** | `SLIDE`, `ELEMENT`, `DECK` metadata | `UPDATE SLIDE SET notes = ''`; `DELETE FROM SLIDE WHERE hidden = true`; xóa `docProps` |
| **Gắn Watermark cố định** | `SLIDE_MASTER`, `ASSET` *(nếu dùng logo)* | `UPDATE SLIDE_MASTER SET background / watermark_overlay = ?` |
| **Chạy lệnh CLI / MCP Server** | `crates/engine` Commands | Thực thi cùng tập Command như UI ở chế độ headless, xuất kết quả + exit code |

---

## 5. Các tình huống biên cần xử lý (Edge Cases)

| Tình huống | Cách hệ thống xử lý đúng |
| :--- | :--- |
| **File `.pptx` đang bị PowerPoint khóa trên Windows khi bấm Lưu** | Atomic Save phát hiện lỗi replace/lock → giữ nguyên bản gốc và file tạm recovery, báo lỗi rõ ràng, **không** đánh dấu tài liệu là đã lưu (`dirty` giữ nguyên). |
| **Sửa chữ trong slide PowerPoint ngoài có chứa SmartArt 3D dùng ảnh chung** | `crates/pptx` patch đúng node text trên XML gốc; GC giữ nguyên binary được `PackageRelGraph` tham chiếu bắc cầu; mở lại trong PowerPoint không báo lỗi repair và còn nguyên SmartArt. |
| **Bài trình bày dùng font cài riêng trên Windows nhưng mở/xuất PDF trên Web WASM** | Cảnh báo danh sách font thiếu và ánh xạ fallback sang font tiếng Việt nhúng sẵn gần nhất trước khi xuất; không để ô vuông (tofu) hoặc mất dấu tiếng Việt. |
| **Xuất PDF/Ảnh cho slide chứa Video nhúng** | Tự động dùng khung hình đại diện (poster frame) của video tại `startTimeMs` để vẽ lên PDF/Ảnh tĩnh, không để khung đen trống. |
| **Xuất Video trên bản Pure Rust khi người dùng chọn `MP4 H.264`** | Kiểm tra capability backend ngay tại hộp thoại xuất: ẩn hoặc vô hiệu hóa `MP4 H.264` kèm giải thích rõ chính sách codec (chỉ bật khi dùng bản build có feature `native-ffmpeg`). |
| **Nhập file Markdown có 1 slide chứa 500 chữ vượt khung** | Cảnh báo tràn khung trong `InteropReport`, tự động bật co chữ nhẹ hoặc gợi ý tách thành nhiều slide thay vì cắt mất văn bản. |
| **Mở file `.pptx` có đặt mật khẩu mở nhưng nhập sai mật khẩu** | Báo lỗi sai mật khẩu và cho nhập lại, không làm crash parser ZIP và không ghi đè bản nháp recovery hiện có. |
| **Lệnh CLI `batch` gặp 1 dòng dữ liệu CSV lỗi trong 200 dòng** | Ghi log lỗi chi tiết dòng đó (kèm exit code khác 0 khi kết thúc hoặc cờ `--fail-fast` nếu người dùng muốn dừng ngay), không làm hỏng các file đã xuất thành công. |

---

## 6. Ghi chú kỹ thuật ngắn cho Dev

- **Không phụ thuộc GPU cho Export & CLI:** `crates/pdf`, SVG exporter, Print Preview và `vietslide-cli` chỉ tiêu thụ `SlideDisplayList` từ `crates/layout` + `cosmic-text`. Mọi phép đo sai lệch layout PDF `< 2px` phải tuân theo quy trình đo tại [TECHNICAL.md](../TECHNICAL.md) (Mục 9).
- **Bảo toàn `.pptx` với `PackageRelGraph`:** Không tái tạo toàn bộ XML part từ đầu khi mở file Loại B; bắt buộc patch XML theo node/attribute đã hiểu và kiểm tra đủ `*.xml.rels`, `[Content_Types].xml` và internal target IDs. Tuyệt đối không tự động tải `external relationship` từ mạng (phòng SSRF/lộ dữ liệu).
- **Quản lý `AssetStore` khi lưu & Sanitize:** Chỉ loại bỏ tài nguyên không còn nằm trong bao đóng relationship của output package graph; giữ nguyên asset đang được `undoStack` hoặc `PassthroughStore` tham chiếu (xem [TECHNICAL.md](../TECHNICAL.md), Mục 8).
- **Bảo mật đường dẫn (ZIP Slip & Batch CLI):** Khi giải nén `.pptx`/`.docx` hoặc sinh tên file từ CSV trong `vietslide batch`, bắt buộc chuẩn hóa và chặn ký tự duyệt thư mục (`../`) để tránh ghi file ra ngoài thư mục đích.
- **MCP Server:** Mọi tool MCP chỉ gọi qua tầng Command của `crates/engine` (không sửa thẳng struct nội bộ) để đảm bảo kiểm tra bất biến (invariants) và tính nhất quán với ứng dụng chính.

---

## 7. Checklist nghiệm thu Chức năng 8

- [ ] Mở file `.pptx` loại A (VietSlide) và loại B (PowerPoint ngoài có SmartArt/extension lạ), sửa text rồi lưu lại mở trong PowerPoint không báo lỗi repair và không mất phần chưa sửa.
- [ ] Atomic Save giữ nguyên bản gốc khi mô phỏng lỗi ghi đĩa/file bị khóa; Autosave & Crash Recovery khôi phục đúng bản nháp chưa lưu sau khi tắt đột ngột.
- [ ] Xuất PDF hỗ trợ đủ 3 chế độ (1 slide/trang, Handouts 2/4/6 slide/trang kèm dòng ghi chú, Notes Pages), font tiếng Việt copy được và sai lệch vị trí `< 2px` logic so với màn hình.
- [ ] Xuất ảnh `PNG`, `JPG`, `SVG` (từng trang và nén `.zip` toàn bộ) hoạt động đúng độ phân giải đã chọn.
- [ ] Xuất Video tuân thủ đúng ma trận Codec đã vượt PoC, giữ đúng thứ tự chuyển cảnh, hoạt ảnh và âm thanh; có tiến độ và nút Hủy.
- [ ] Xuất Web HTML5 độc lập mở offline trực tiếp trên trình duyệt, điều hướng bàn phím và xem Speaker Notes mượt mà.
- [ ] Nhập nhanh từ Markdown (`.md`) và Word (`.docx`) ánh xạ đúng tiêu đề, bullet, bảng, ảnh vào layout và hiển thị `InteropReport`.
- [ ] Print Preview hiển thị khớp với bản in/PDF ở các chế độ khổ giấy, hướng giấy và thang xám/đen trắng.
- [ ] Công cụ Sanitize xóa triệt để `docProps`, `SLIDE.notes`, slide ẩn theo đúng lựa chọn; Watermark động hiển thị đúng trên PDF/bản in mà không làm thay đổi file `.pptx` gốc.
- [ ] CLI (`export`, `import`, `batch`, `sanitize`) và MCP Server chạy headless thành công không cần GPU/GUI, trả về báo cáo JSON và mã thoát chuẩn.
