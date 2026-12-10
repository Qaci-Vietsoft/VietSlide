
> Chuẩn chức năng dài hạn: **PowerPoint 2016 desktop Windows** (theo lựa chọn người dùng). Xem [ma trận chức năng](POWERPOINT_2016_PARITY.md) và [giới hạn](POWERPOINT_2016_LIMITATIONS.md). MVP/Phase 0–6 vẫn là các mốc triển khai, không phải tuyên bố đã đạt toàn bộ chuẩn. WPS add-in và chức năng chỉ có trong Microsoft 365 không tự động thuộc chuẩn.

# VietSlide — Product Scope & Requirements Specification

## 1. Thông tin dự án

| Hạng mục | Chi tiết |
| :--- | :--- |
| **Tên dự án** | **VietSlide** |
| **Phân loại** | Ứng dụng soạn thảo & trình chiếu slide viết bằng **Rust** (Native Desktop Windows/macOS/Linux + Browser WASM) |
| **Phụ trách** | `LongTG@fpt.com` |
| **Mục tiêu cốt lõi** | Xây dựng công cụ tạo, biên tập và trình chiếu slide tương đương PowerPoint / Google Slides (tham khảo kiến trúc ArtCraft / DeckCraft), mở/lưu `.pptx`, xuất PDF nhất quán với màn hình, tối ưu bộ gõ và font tiếng Việt, chạy offline an toàn. |

---

## 2. Phạm vi tính năng cốt lõi (In-Scope — MVP)

### Module 1: Slide, Bố cục & Mẫu chủ đề (Slides, Layouts & Themes)
- **Màn hình khởi đầu & Thư viện mẫu:** Tạo bài trống (`+`), chọn từ Thư viện mẫu (`.pptx` mẫu sẵn) hoặc mở file `.pptx` từ máy.
- **Quản lý danh sách slide:** Thêm, xóa, nhân bản, kéo thả đổi thứ tự, ẩn/hiện slide khi trình chiếu, chuyển đổi tỉ lệ khung hình `16:9` (mặc định) và `4:3`.
- **Slide Master:** Cấu hình nền mặc định, bảng màu & cặp font toàn cục, logo cố định, footer, số trang tự động và kiểu 9 cấp gạch đầu dòng *(schema hỗ trợ `1–N` Master để mở file ngoài; UI MVP chỉnh sửa 1 Master chính)*.
- **Bố cục có sẵn (Slide Layouts):** Tối thiểu 7 layout chuẩn (`Trang bìa`, `Tiêu đề & Nội dung`, `Hai cột`, `So sánh`, `Tiêu đề phần`, `Ảnh & Chú thích`, `Trang trống`), đổi layout không làm mất nội dung.
- **Mẫu chủ đề (Themes):** Tối thiểu 6 bộ theme tiếng Việt nhúng sẵn 6 font không lỗi dấu (`Be Vietnam Pro`, `Inter`, `Merriweather`, `Roboto`, `Lora`, `JetBrains Mono`).

### Module 2: Đối tượng trên Slide (Văn bản, Ảnh, Hình, Bảng, Biểu đồ)
- **Văn bản (Rich Text):** Font, cỡ chữ, đậm/nghiêng/gạch chân/gạch ngang, màu chữ & nền chữ, căn lề, danh sách bullet/number, hỗ trợ ổn định bộ gõ tiếng Việt IME (UniKey/EVKey — Telex/VNI).
- **Ảnh (Images):** Chèn file local (`PNG`, `JPG`, `WebP`, `SVG`); resize giữ tỉ lệ, crop cơ bản, bo góc, viền, opacity, thay ảnh nhanh.
- **Hình khối (Shapes):** Chữ nhật, bo góc, tròn/ellipse, tam giác, mũi tên, ngôi sao, callout, đường thẳng/nối; fill, stroke, shadow, gõ chữ bên trong.
- **Bảng (Tables):** Tạo bảng $N \times M$, thêm/xóa hàng & cột, kéo chỉnh độ rộng cột, định dạng ô, header row, gộp/tách ô cơ bản.
- **Biểu đồ (Charts):** 4 loại (`Bar/Column`, `Line`, `Pie/Donut`, `Area`), bảng nhập số liệu trực quan, tiêu đề, legend, màu theo theme.
- **Thao tác Canvas chung:** Chọn đơn/đa đối tượng, kéo thả có Snap Guides, resize 8 điểm, xoay, align/distribute, **nhóm lồng nhau (`Group` tree)**, thứ tự lớp (`z_index`), Copy/Paste/Duplicate, Undo/Redo.

### Module 3: Chế độ trình chiếu & Màn hình người thuyết trình (Presentation & Presenter View)
- **Màn hình khán giả (Audience View):** Toàn màn hình đúng tỉ lệ, điều hướng (`Space`, `Enter`, `←/→`, `B`/`W` màn hình đen/trắng, `Esc`), chạy hiệu ứng và phát media.
- **Màn hình người thuyết trình (Presenter View):** Cửa sổ riêng (Native Multi-Viewport) hoặc tab phụ/overlay dự phòng (WASM); gồm Slide hiện tại, **Slide kế tiếp / Bước hoạt ảnh kế tiếp**, **Ghi chú diễn giả (`A+`/`A-`)**, **Đồng hồ thực & Bộ đếm thời gian (Start/Pause/Reset)**, thanh chọn nhanh slide.

### Module 4: Hiệu ứng chuyển slide & Hoạt ảnh (Transitions & Animations)
- **Chuyển slide (Slide Transitions):** `None`, `Fade`, `Push` (4 hướng), `Wipe`, `Zoom`, `Flip`; chỉnh thời lượng và áp dụng cho tất cả slide.
- **Hoạt ảnh đối tượng (Object Animations):** 3 nhóm — Xuất hiện (`Fade In`, `Fly In`, `Zoom In`, `Bounce`), Nhấn mạnh (`Pulse`, `Shake`, `Grow`), Biến mất (`Fade Out`, `Fly Out`, `Zoom Out`).
- **Animation Pane:** Kéo đổi thứ tự, chỉnh thời lượng, độ trễ và 3 kiểu kích hoạt (`Khi bấm`, `Cùng lúc`, `Sau đó`), nút Preview.

### Module 5: Chèn Video & Âm thanh (Video & Audio)
- **Video:** Chèn file local *(định dạng theo Chính sách Codec ở [TECHNICAL.md](TECHNICAL.md): WebM/AV1 là ứng viên thuần Rust cần PoC, VP9 chưa chốt decoder; MP4 H.264 chỉ khi backend FFmpeg đóng gói hỗ trợ và đã kiểm chứng)*; tùy chỉnh kích thước, vị trí, âm lượng, điểm bắt đầu/kết thúc, tự động phát, phát lặp, hiện/ẩn điều khiển.
- **Âm thanh (Audio):** Chèn file `MP3`, `WAV`, `OGG`; tùy chỉnh âm lượng, điểm phát, tự động phát, phát lặp, **phát xuyên slide**, ẩn icon loa khi chiếu.

### Tính năng nền tảng hỗ trợ MVP
- **Lưu an toàn & Phục hồi:** Atomic Save theo giới hạn OS/filesystem và kiểm thử lỗi tại `TECHNICAL.md`, Mục 8, Autosave định kỳ và khôi phục bản nháp sau crash.
- **Định dạng file & Export:** Mở/lưu `.pptx` (phân biệt rõ file do VietSlide tạo vs. file PowerPoint bên ngoài theo Ma trận tương thích trong `TECHNICAL.md`) và **Export PDF vector** dùng chung kết quả layout với màn hình.

---

## 3. Ngoài phạm vi MVP (Out of Scope — Sau MVP)

- Cộng tác thời gian thực nhiều người cùng chỉnh sửa (Real-time CRDT / WebSocket).
- Hệ thống đăng nhập tài khoản & đồng bộ Cloud.
- Các phần tử PowerPoint nâng cao: SmartArt 3D, WordArt 3D, VBA Macros (`.pptm`), OLE objects, định dạng binary `.ppt` (97–2003).
- Headless CLI & MCP Server cho AI Agent tự động tạo/sửa slide.

---

## 4. Tiêu chí nghiệm thu đo được (Acceptance Criteria & SLOs)

*(Đo trên cấu hình tham chiếu: Laptop Intel i5 / Ryzen 5, 16GB RAM, GPU tích hợp, 1080p; bài 30–50 slide, ≤ 40 đối tượng/slide).*

| Module | Tiêu chí nghiệm thu tối thiểu |
| :--- | :--- |
| **M1 — Slide, Layout, Theme** | Quản lý slide, Master, 7 Layouts, 6 Themes chuẩn tiếng Việt; đổi Layout không mất dữ liệu; mở `.pptx` 30 slide đến frame đầu `≤ 1.5s`; thời gian lưu đo riêng theo `TECHNICAL.md`, Mục 9, ngưỡng chốt sau PoC. |
| **M2 — Đối tượng Slide** | Đủ 5 loại (Text, Image, Shape, Table, Chart); gõ UniKey/EVKey độ trễ `p95 ≤ 25ms`; kéo/resize 1 đối tượng `p95 ≤ 16.7ms`; nhóm lồng nhau & Undo/Redo chính xác. |
| **M3 — Trình chiếu & Presenter** | Đồng bộ Audience ↔ Presenter `≤ 33ms` (Native) / `≤ 100ms` (WASM); đầy đủ Next Preview, Notes (`A+`/`A-`), Đồng hồ & Timer, `B`/`W`/`Esc`. |
| **M4 — Transition & Animation** | Preview & trình chiếu chạy đúng thứ tự `OnClick` / `WithPrevious` / `AfterPrevious`, thời lượng, độ trễ; không làm lệch tọa độ gốc. |
| **M5 — Video & Audio** | Phát đúng âm lượng, điểm `start`/`end`, `play_trigger` (Auto/OnClick), `loop`, Audio xuyên slide; tắt sạch media khi bấm `Esc`. |
| **Lưu an toàn & PDF** | Vượt fault-injection khi lưu trên OS/filesystem mục tiêu; lỗi ghi/replace giữ bản gốc và dữ liệu phục hồi, không cam kết chống mọi mất điện; xuất PDF 30 slide `≤ 5s`, sai lệch layout chữ/hình so với màn hình `< 2px`. |

---

## 5. Lộ trình triển khai ưu tiên theo rủi ro (Risk-First Milestones)

| Phase | Trọng tâm & Rủi ro cần giải quyết | Deliverables & Cổng kiểm chứng |
| :--- | :--- | :--- |
| **Phase 0 (PoC & Risk Spike)** | Kiểm chứng 3 rủi ro sống còn trước khi xây tính năng: (1) cầu nối `cosmic-text` + `egui` gõ tiếng Việt UniKey/EVKey, (2) đọc/ghi `.pptx` cơ bản, (3) `SlideDisplayList` xuất nhất quán ra Màn hình & PDF. Khởi tạo gọn 5 crate ban đầu. | **Pass 4 PoC Gates**; chốt Phương án Codec Video (thuần Rust hay optional FFmpeg). |
| **Phase 1 (Core Slide & Safe Save)** | M1 hoàn chỉnh: Màn hình khởi đầu & Thư viện mẫu, Slide Filmstrip, Slide Master, 7 Layouts, 6 Themes + Atomic Save & Autosave/Crash Recovery. | Mở/tạo/sửa khung slide, lưu an toàn `.pptx`, xuất PDF nhất quán màn hình. |
| **Phase 2 (Text, Image, Shape & Group Tree)** | M2 phần cốt lõi: Rich Text IME hoàn chỉnh, Ảnh (`AssetStore` + Undo-safe GC), Hình khối, Transform/Snap/Align và **Nhóm lồng nhau (`parent_id`)**. | Biên tập trơn tru văn bản, ảnh, hình khối đạt ngưỡng SLO `p95 ≤ 16.7ms`. |
| **Phase 3 (Tables & Charts)** | M2 phần phức tạp: Bảng $N \times M$ (resize cột, gộp/tách ô, header) và 4 loại Biểu đồ kèm bảng nhập số liệu inline + đọc/ghi OOXML. | Tạo/sửa bảng & biểu đồ, lưu mở `.pptx` & xuất PDF sắc nét. |
| **Phase 4 (Animations & Presentation)** | M4 (Transitions, Animations, Animation Pane, `ClickStep`) + M3 (Audience View & Presenter View trên Native Multi-Viewport và WASM fallback). | Trình chiếu 2 màn hình đạt ngưỡng đồng bộ `≤ 33ms` Native / `≤ 100ms` WASM. |
| **Phase 5 (Video & Audio)** | M5: `MediaBackend` cho Native & WASM, âm lượng, trim `start`/`end`, autoplay, loop, phát theo click, audio xuyên slide. | Phát media ổn định theo chính sách codec đã chốt, tắt sạch khi `Esc`. |
| **Phase 6 (External PPTX Hardening & Release)** | Kiểm thử mở/lưu file PowerPoint bên ngoài (tinh chỉnh `PackageRelGraph`), benchmark SLO trên bài 50 slide, tách crate nếu cần và đóng gói Native + WASM. | Bản MVP hoàn chỉnh đạt toàn bộ Checklist nghiệm thu & ngưỡng đo SLO. |

## Quy tắc nghiệm thu dùng chung

Theme được liên kết theo Master; deck.default_theme_id chỉ dùng cho Master mới. Group/ungroup giữ world transform bằng ma trận affine theo cha mới. File PPTX bên ngoài phải bảo toàn XML chưa hỗ trợ trong part bị sửa, hoặc yêu cầu chọn lưu bản sao giảm tính năng; không tự loại bỏ dữ liệu. Toàn bộ SLO là mục tiêu chưa đo, dùng bộ fixture, máy, DPI và quy trình chuẩn tại `TECHNICAL.md`, Mục 9; `< 2px` là đơn vị logic slide tại kích thước tham chiếu, không phải pixel vật lý.
