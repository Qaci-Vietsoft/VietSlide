
> Chuẩn chức năng dài hạn: **PowerPoint 2016 desktop Windows** (theo lựa chọn người dùng). Xem [ma trận chức năng](POWERPOINT_2016_PARITY.md) và [giới hạn](POWERPOINT_2016_LIMITATIONS.md). MVP/Phase 0–6 vẫn là các mốc triển khai, không phải tuyên bố đã đạt toàn bộ chuẩn. WPS add-in và chức năng chỉ có trong Microsoft 365 không tự động thuộc chuẩn.

# VietSlide — Danh mục Tổng hợp Toàn bộ Tính năng (10 Modules: 01 → 10)

Tài liệu này là **bản đồ tổng thể (Master Feature Catalog)** hợp nhất toàn bộ 10 nhóm tính năng của **VietSlide** — từ **5 module cốt lõi MVP** đến **4 module mở rộng/chuyên nghiệp/cộng tác/nhập-xuất** và **Module 10: Ứng dụng AI toàn diện**.

> **Lưu ý kiến trúc dùng chung:**
> - Toàn bộ thay đổi dữ liệu (kể cả từ AI và Tìm & Thay thế) đều đi qua **Command Bus** (`crates/engine/src/cmd/*`) để đảm bảo **Undo/Redo** đồng nhất.
> - Mô hình dữ liệu tuân thủ `DECK 1–N SLIDE_MASTER`, nhóm đối tượng lồng nhau qua `ELEMENT.parent_id` (affine `local_transform`), và `SlideDisplayList` tách biệt hoàn toàn render Màn hình vs xuất PDF (không phụ thuộc GPU).
> - Xem chi tiết phạm vi MVP tại [SCOPE.md](./SCOPE.md), kiến trúc kỹ thuật tại [TECHNICAL.md](./TECHNICAL.md) và lược đồ dữ liệu tại [DATABASE_ERD.md](./DATABASE_ERD.md).

---

> MVP / Mở rộng / Pro là cấp phát hành, không phải Phase triển khai. Phase 0–6 theo SCOPE.md: M1 ở Phase 1, M2 ở Phase 2–3, M3/M4 ở Phase 4, M5 ở Phase 5; Phase 6 kiểm thử/phát hành. Các nhãn Phase 2+ trong đặc tả mở rộng cũ được hiểu là sau MVP, không phải milestone 2.

## 1. Chỉ mục 10 Module Tính năng

| Mã | Tên Module | Trọng tâm lộ trình | Bảng ERD chính | Tài liệu đặc tả |
| :--- | :--- | :--- | :--- | :--- |
| **M01** | Slide, Bố cục & Mẫu chủ đề | `MVP` | `TEMPLATE`, `DECK`, `THEME`, `SLIDE_MASTER`, `SLIDE_LAYOUT`, `PLACEHOLDER`, `SLIDE` | [01-slide-layout-theme.md](./features/01-slide-layout-theme.md) |
| **M02** | Đối tượng trên Slide (Text, Ảnh, Hình, Bảng, Biểu đồ) | `MVP` | `ELEMENT`, `ASSET`, `THEME` | [02-elements-canvas.md](./features/02-elements-canvas.md) |
| **M03** | Chế độ Trình chiếu & Màn hình Người thuyết trình | `MVP` | `SLIDE`, `PresentationSession` *(RAM)* | [03-presentation-mode.md](./features/03-presentation-mode.md) |
| **M04** | Hiệu ứng Chuyển slide & Hoạt ảnh | `MVP` | `SLIDE`, `ANIMATION`, `ELEMENT` | [04-transitions-anim.md](./features/04-transitions-anim.md) |
| **M05** | Chèn Video & Âm thanh | `MVP` | `ELEMENT`, `ASSET`, `ANIMATION` | [05-video-audio.md](./features/05-video-audio.md) |
| **M06** | Nội dung & Thiết kế nâng cao | `Mở rộng` → `Pro` | `DECK`, `SLIDE`, `ELEMENT`, `ASSET`, `THEME` | [06-advanced-content-design.md](./features/06-advanced-content-design.md) |
| **M07** | Trình chiếu chuyên nghiệp & Tương tác Khán giả | `Mở rộng` → `Pro` | `DECK`, `SLIDE`, `ELEMENT`, `ASSET`, `PresentationSession` *(RAM)* | [07-presentation-delivery-pro.md](./features/07-presentation-delivery-pro.md) |
| **M08** | Nhập/Xuất đa định dạng, In ấn & Tự động hóa | `MVP` → `Pro` | `DECK`, `SLIDE_LAYOUT`, `SLIDE`, `ELEMENT`, `ANIMATION`, `ASSET` | [08-import-export-interop.md](./features/08-import-export-interop.md) |
| **M09** | Cộng tác, Phản biện, Phiên bản & Trợ năng | `Mở rộng` → `Pro` | `COMMENT`, `VERSION_SNAPSHOT`, `BRAND_KIT`, `DECK`, `SLIDE`, `ELEMENT` | [09-collab-review-workspace.md](./features/09-collab-review-workspace.md) |
| **M10** | Ứng dụng AI toàn diện trong VietSlide | `Mở rộng` → `Pro` | `AI_SESSION`, `AI_ACTION_LOG`, `DECK`, `SLIDE`, `ELEMENT`, `ASSET`, `BRAND_KIT` | [10-ai-in-slides.md](./features/10-ai-in-slides.md) |

---

## 2. Danh mục Chi tiết Toàn bộ Tính năng (F01 → F10)

### Phần A — 5 Module Cốt lõi (Core MVP: M01 → M05)

| Mã | Tên nhóm tính năng | Danh sách chi tiết các tính năng con | Phân loại lộ trình | Bảng ERD liên quan | File chi tiết |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **F01.1** | Khởi tạo & Thư viện mẫu | Tạo bài trống (`+`), chọn từ Thư viện mẫu (`.pptx` mẫu sẵn), mở file `.pptx` từ máy | `MVP` | `TEMPLATE`, `DECK` | [01-slide-layout-theme.md](./features/01-slide-layout-theme.md) |
| **F01.2** | Quản lý danh sách Slide | Thêm, xóa, nhân bản, kéo thả đổi thứ tự, ẩn/hiện slide khi chiếu, chuyển tỉ lệ `16:9` / `4:3` | `MVP` | `DECK`, `SLIDE` | [01-slide-layout-theme.md](./features/01-slide-layout-theme.md) |
| **F01.3** | Slide Master (`1–N`) | Nền mặc định, bảng màu & cặp font toàn cục, logo cố định, footer, số trang tự động, 9 cấp bullet (schema hỗ trợ `1–N` Master; UI MVP chỉnh `primary_master_id`) | `MVP` | `SLIDE_MASTER`, `THEME`, `ASSET` | [01-slide-layout-theme.md](./features/01-slide-layout-theme.md) |
| **F01.4** | Bố cục có sẵn (Layouts) | ≥ 7 layout chuẩn (`Trang bìa`, `Tiêu đề & Nội dung`, `Hai cột`, `So sánh`, `Tiêu đề phần`, `Ảnh & Chú thích`, `Trang trống`); đổi layout không mất nội dung nhờ định danh `(idx, role)` | `MVP` | `SLIDE_LAYOUT`, `PLACEHOLDER`, `SLIDE` | [01-slide-layout-theme.md](./features/01-slide-layout-theme.md) |
| **F01.5** | Mẫu chủ đề tiếng Việt (Themes) | ≥ 6 bộ Theme nhúng 6 font tiếng Việt không lỗi dấu (`Be Vietnam Pro`, `Inter`, `Merriweather`, `Roboto`, `Lora`, `JetBrains Mono`) | `MVP` | `THEME`, `SLIDE_MASTER` | [01-slide-layout-theme.md](./features/01-slide-layout-theme.md) |
| **F02.1** | Văn bản Rich Text & IME | Font, cỡ chữ, đậm/nghiêng/gạch chân/gạch ngang, màu chữ & nền, căn lề, bullet/number; gõ ổn định UniKey/EVKey (Telex/VNI) qua `cosmic-text` + `egui` | `MVP` | `ELEMENT` | [02-elements-canvas.md](./features/02-elements-canvas.md) |
| **F02.2** | Ảnh (Images) | Chèn `PNG`, `JPG`, `WebP`, `SVG`; resize giữ tỉ lệ, crop cơ bản, bo góc, viền, opacity, thay ảnh nhanh; chống trùng binary bằng SHA-256 | `MVP` | `ELEMENT`, `ASSET` | [02-elements-canvas.md](./features/02-elements-canvas.md) |
| **F02.3** | Hình khối (Shapes) | Chữ nhật, bo góc, tròn/ellipse, tam giác, mũi tên, ngôi sao, callout, đường thẳng/nối; fill, stroke, shadow, gõ chữ bên trong | `MVP` | `ELEMENT` | [02-elements-canvas.md](./features/02-elements-canvas.md) |
| **F02.4** | Bảng (Tables) | Tạo bảng $N \times M$, thêm/xóa hàng & cột, kéo chỉnh độ rộng cột, định dạng ô, header row, gộp/tách ô cơ bản | `MVP` | `ELEMENT` | [02-elements-canvas.md](./features/02-elements-canvas.md) |
| **F02.5** | Biểu đồ (Charts) | 4 loại (`Bar/Column`, `Line`, `Pie/Donut`, `Area`), bảng nhập số liệu inline, tiêu đề, legend, tự đồng bộ màu theo Theme | `MVP` | `ELEMENT`, `THEME` | [02-elements-canvas.md](./features/02-elements-canvas.md) |
| **F02.6** | Thao tác Canvas & Nhóm lồng nhau | Chọn đơn/đa, Snap Guides, resize 8 điểm, xoay, align/distribute, **nhóm lồng nhau (`parent_id`)** dùng `local_transform` affine 2D, `z_index`, Copy/Paste/Duplicate, Undo/Redo | `MVP` | `ELEMENT` | [02-elements-canvas.md](./features/02-elements-canvas.md) |
| **F03.1** | Màn hình khán giả (Audience View) | Toàn màn hình đúng tỉ lệ, điều hướng (`Space`, `Enter`, `←/→`), màn hình đen/trắng (`B`/`W`), `Esc` thoát sạch, chạy hiệu ứng và phát media | `MVP` | `SLIDE`, `PresentationSession` *(RAM)* | [03-presentation-mode.md](./features/03-presentation-mode.md) |
| **F03.2** | Màn hình người thuyết trình (Presenter View) | Cửa sổ riêng (Native Multi-Viewport) hoặc tab phụ/overlay (WASM); Slide hiện tại, Slide/bước hoạt ảnh kế tiếp, Ghi chú diễn giả (`A+`/`A-`), Đồng hồ thực & Timer (Start/Pause/Reset), chọn nhanh slide | `MVP` | `SLIDE` (`notes`, `hidden`), `PresentationSession` *(RAM)* | [03-presentation-mode.md](./features/03-presentation-mode.md) |
| **F04.1** | Chuyển slide (Slide Transitions) | `None`, `Fade`, `Push` (4 hướng), `Wipe`, `Zoom`, `Flip`; tùy chỉnh thời lượng và áp dụng hàng loạt cho toàn bộ slide | `MVP` | `SLIDE` (`transition_*`) | [04-transitions-anim.md](./features/04-transitions-anim.md) |
| **F04.2** | Hoạt ảnh đối tượng (Object Animations) | 3 nhóm: Xuất hiện (`Fade In`, `Fly In`, `Zoom In`, `Bounce`), Nhấn mạnh (`Pulse`, `Shake`, `Grow`), Biến mất (`Fade Out`, `Fly Out`, `Zoom Out`) | `MVP` | `ANIMATION`, `ELEMENT` | [04-transitions-anim.md](./features/04-transitions-anim.md) |
| **F04.3** | Animation Pane & ClickStep | Kéo đổi thứ tự, chỉnh thời lượng, độ trễ, 3 kiểu kích hoạt (`on_click`, `with_prev`, `after_prev`), Preview không làm lệch tọa độ gốc | `MVP` | `ANIMATION`, `SLIDE` | [04-transitions-anim.md](./features/04-transitions-anim.md) |
| **F05.1** | Chèn & phát Video | Chèn file local theo Chính sách Codec (`WebM/AV1` thuần Rust qua PoC; `MP4 H.264` chỉ khi backend FFmpeg đóng gói hỗ trợ); trim `start`/`end`, âm lượng, autoplay/click, loop, hiện/ẩn điều khiển | `MVP` | `ELEMENT` (`video`), `ASSET`, `ANIMATION` (`media_play`) | [05-video-audio.md](./features/05-video-audio.md) |
| **F05.2** | Chèn & phát Âm thanh (Audio) | Chèn `MP3`, `WAV`, `OGG`; âm lượng, điểm phát, autoplay, loop, **phát xuyên slide**, ẩn icon loa khi chiếu, tắt sạch khi bấm `Esc` | `MVP` | `ELEMENT` (`audio`), `ASSET`, `ANIMATION` (`media_play`) | [05-video-audio.md](./features/05-video-audio.md) |

---

### Phần B — 4 Module Mở rộng, Chuyên nghiệp, Nhập/Xuất & Cộng tác (M06 → M09)

| Mã | Tên nhóm tính năng | Danh sách chi tiết các tính năng con | Phân loại lộ trình | Bảng ERD liên quan | File chi tiết |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **F06.1** | Siêu liên kết & Nút hành động | Hyperlink tới trang web hoặc nhảy tới slide nội bộ; Action Buttons tạo bài thuyết trình tương tác/phi tuyến tính | `Mở rộng` | `ELEMENT`, `SLIDE` | [06-advanced-content-design.md](./features/06-advanced-content-design.md) |
| **F06.2** | Tìm & Thay thế toàn bài (`Ctrl+H`) | Tìm kiếm theo từ khóa/Regex trên toàn deck (kể cả trong nhóm `parent_id`, bảng, ghi chú), thay thế đơn hoặc tất cả có hỗ trợ Undo | `Mở rộng` | `DECK`, `SLIDE`, `ELEMENT` | [06-advanced-content-design.md](./features/06-advanced-content-design.md) |
| **F06.3** | Thước kẻ, Lưới, Đường dẫn & Hút màu | Ruler, Grid, Guides cố định căn chỉnh pixel chuẩn xác; công cụ hút màu Eyedropper lấy mẫu màu từ ảnh/canvas | `Mở rộng` | `DECK`, `THEME` | [06-advanced-content-design.md](./features/06-advanced-content-design.md) |
| **F06.4** | Công thức Toán & Khối mã nguồn | Chèn công thức Toán/Khoa học (LaTeX/MathML); Code Blocks hỗ trợ syntax highlight, số dòng và theme tối/sáng cho bài kỹ thuật | `Mở rộng` | `ELEMENT` | [06-advanced-content-design.md](./features/06-advanced-content-design.md) |
| **F06.5** | Sơ đồ thông minh & Sticky Connectors | SmartArt & Lưu đồ (`Flowchart`, `Org Chart`, `Timeline`, `Process`); đường nối dính thông minh tự bám điểm neo khi di chuyển hình | `Pro` | `ELEMENT` (`parent_id`) | [06-advanced-content-design.md](./features/06-advanced-content-design.md) |
| **F06.6** | Boolean hình học, Vẽ tay & Ảnh nâng cao | Phép toán `Union`/`Subtract`/`Intersect`/`Exclude`, vẽ Freeform/Pen vector; Mask ảnh theo hình dạng, bộ lọc màu, tách nền | `Pro` | `ELEMENT`, `ASSET` | [06-advanced-content-design.md](./features/06-advanced-content-design.md) |
| **F07.1** | Con trỏ Laser & Bút chú thích trực tiếp | Laser Pointer, Bút vẽ & Bút dạ quang (Live Ink Annotations) khi đang chiếu; chọn lưu nét vẽ thành `ELEMENT` hoặc xóa sau khi kết thúc | `Mở rộng` | `ELEMENT`, `PresentationSession` *(RAM)* | [07-presentation-delivery-pro.md](./features/07-presentation-delivery-pro.md) |
| **F07.2** | Phóng to vùng chi tiết & Trình chiếu tùy chỉnh | Zoom-in / Spotlight làm nổi bật vùng chi tiết; Custom Slide Shows lọc tập slide theo từng nhóm khán giả mà không phải tách nhiều file | `Mở rộng` | `DECK`, `SLIDE`, `PresentationSession` *(RAM)* | [07-presentation-delivery-pro.md](./features/07-presentation-delivery-pro.md) |
| **F07.3** | Diễn tập canh giờ & Chế độ Kiosk | Rehearse Timings lưu thời lượng từng slide tự động; Kiosk Mode chạy lặp không cần người điều khiển tại sảnh/sự kiện | `Mở rộng` | `SLIDE`, `PresentationSession` *(RAM)* | [07-presentation-delivery-pro.md](./features/07-presentation-delivery-pro.md) |
| **F07.4** | Ghi hình thuyết trình (Record Slideshow) | Ghi lại toàn bộ buổi trình chiếu gồm slide, hoạt ảnh, nét bút chú thích, giọng nói và webcam thành file video bài giảng | `Pro` | `DECK`, `SLIDE`, `ASSET` | [07-presentation-delivery-pro.md](./features/07-presentation-delivery-pro.md) |
| **F07.5** | Phụ đề trực tiếp & Điều khiển qua QR | Live Captions tiếng Việt thời gian thực trên màn hình chiếu; QR Code Remote Control điều khiển slide từ điện thoại (Native LAN / WASM WebSocket) | `Pro` | `PresentationSession` *(RAM)* | [07-presentation-delivery-pro.md](./features/07-presentation-delivery-pro.md) |
| **F08.1** | Mở/Lưu `.pptx`, Atomic Save & Phục hồi | Đọc/ghi `.pptx` bảo toàn XML ngoài qua `PackageRelGraph`; Atomic Save (file tạm → `fsync` → đổi tên) + Autosave & Crash Recovery | `MVP` | `DECK`, `SLIDE`, `ELEMENT`, `ASSET` | [08-import-export-interop.md](./features/08-import-export-interop.md) |
| **F08.2** | Xuất PDF vector nhất quán màn hình | Xuất PDF 1 slide/trang dùng chung `SlideDisplayList` với màn hình (không phụ thuộc GPU, sai lệch `< 2px` đơn vị logic) | `MVP` | `DECK`, `SLIDE`, `ELEMENT` | [08-import-export-interop.md](./features/08-import-export-interop.md) |
| **F08.3** | Xuất PDF nâng cao, Ảnh & In ấn | Xuất PDF Handouts (2/4/6 slide/trang + dòng ghi chú), xuất kèm Speaker Notes; xuất ảnh `PNG`/`JPG`/`SVG` (lẻ hoặc ZIP); Print Preview & Page Setup | `Mở rộng` | `DECK`, `SLIDE`, `ELEMENT` | [08-import-export-interop.md](./features/08-import-export-interop.md) |
| **F08.4** | Nhập từ Markdown / Outline / DOCX / Google Slides | Chuyển nhanh dàn ý Markdown, tài liệu Word (`.docx`) hoặc gói Google Slides sang cấu trúc `SLIDE` + `PLACEHOLDER` có bố cục sẵn | `Mở rộng` | `DECK`, `SLIDE_LAYOUT`, `SLIDE`, `ELEMENT` | [08-import-export-interop.md](./features/08-import-export-interop.md) |
| **F08.5** | Xuất Video (`MP4`/`WebM`) & Web HTML5 | Render toàn bài kèm chuyển cảnh, hoạt ảnh, thuyết minh ra video (theo chính sách Codec); đóng gói Web HTML5 SPA tương tác độc lập | `Pro` | `DECK`, `SLIDE`, `ANIMATION`, `ASSET` | [08-import-export-interop.md](./features/08-import-export-interop.md) |
| **F08.6** | Bảo mật tài liệu & Tự động hóa (CLI / MCP) | Đặt mật khẩu mở/sửa, Watermark bản quyền, xóa metadata nhạy cảm; Headless CLI & MCP Server cho kịch bản/AI Agent tạo & xuất slide hàng loạt | `Pro` | `DECK`, `SLIDE`, `ELEMENT` | [08-import-export-interop.md](./features/08-import-export-interop.md) |
| **F09.1** | Kiểm tra Trợ năng tự động (Accessibility) | Quét độ tương phản màu chữ WCAG, phát hiện ảnh thiếu Alt Text, kiểm tra thứ tự đọc Screen Reader và cảnh báo cỡ chữ quá nhỏ | `Mở rộng` | `SLIDE`, `ELEMENT`, `THEME` | [09-collab-review-workspace.md](./features/09-collab-review-workspace.md) |
| **F09.2** | Bình luận & Phản biện (`@mention`) | Comment Threads gắn theo từng slide hoặc đối tượng cụ thể, gắn thẻ `@mention`, trạng thái Resolve/Reopen | `Mở rộng` | `COMMENT`, `SLIDE`, `ELEMENT` | [09-collab-review-workspace.md](./features/09-collab-review-workspace.md) |
| **F09.3** | Lịch sử phiên bản (Version History) | Lưu snapshot đặt tên mốc, so sánh diff trực quan giữa 2 bản, khôi phục phiên bản cũ an toàn | `Mở rộng` | `VERSION_SNAPSHOT`, `DECK` | [09-collab-review-workspace.md](./features/09-collab-review-workspace.md) |
| **F09.4** | Brand Kit & Quản lý Không gian làm việc | Thư viện thương hiệu dùng chung (Logo, Bảng màu, Font, Slide mẫu công ty); tổ chức thư mục, Tag, tìm kiếm toàn văn trong slide | `Pro` | `BRAND_KIT`, `TEMPLATE`, `THEME`, `DECK` | [09-collab-review-workspace.md](./features/09-collab-review-workspace.md) |
| **F09.5** | Cộng tác thời gian thực (Real-time CRDT) | Nhiều người chỉnh sửa đồng thời qua CRDT/WebSocket, hiển thị con trỏ trực tiếp, phân quyền Xem / Bình luận / Sửa | `Pro` | `DECK`, `SLIDE`, `ELEMENT`, `COMMENT` | [09-collab-review-workspace.md](./features/09-collab-review-workspace.md) |

---

### Phần C — Module 10: Ứng dụng AI Toàn diện trong VietSlide (M10)

| Mã | Tên nhóm tính năng | Danh sách chi tiết các tính năng con | Phân loại lộ trình | Bảng ERD liên quan | File chi tiết |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **F10.1** | AI Biên tập nội dung tiếng Việt (Writing Copilot) | Tóm tắt đoạn dài thành bullet, mở rộng ý, đổi giọng văn (trang trọng/thuyết phục/học thuật/ngắn gọn), sửa chính tả tiếng Việt, dịch đa ngôn ngữ giữ nguyên định dạng & bố cục | `Mở rộng` | `ELEMENT`, `AI_SESSION`, `AI_ACTION_LOG` | [10-ai-in-slides.md](./features/10-ai-in-slides.md) |
| **F10.2** | AI Sinh bài thuyết trình (Prompt / Tài liệu → Deck) | Nhập prompt hoặc tải PDF/DOCX/Markdown/URL → bước duyệt/sửa Dàn ý (Editable Outline) → sinh bộ slide đúng Layout, đúng Theme tiếng Việt, tự cân mật độ chữ | `Mở rộng` | `DECK`, `SLIDE_LAYOUT`, `SLIDE`, `ELEMENT`, `AI_SESSION`, `AI_ACTION_LOG` | [10-ai-in-slides.md](./features/10-ai-in-slides.md) |
| **F10.3** | AI Thiết kế & Dàn trang thông minh (Smart Designer) | Gợi ý 3–5 bố cục đẹp cho slide hiện tại bằng 1 click, tự phát hiện & sửa tràn chữ/lệch lề/tương phản kém, đồng bộ toàn bài theo Brand Kit | `Mở rộng` | `SLIDE`, `ELEMENT`, `THEME`, `BRAND_KIT`, `AI_ACTION_LOG` | [10-ai-in-slides.md](./features/10-ai-in-slides.md) |
| **F10.4** | AI Hỗ trợ Diễn giả & Luyện thuyết trình (Speaker Coach) | Tự sinh Ghi chú diễn giả theo thời lượng (5/10/15 phút), tạo bộ Q&A phản biện + gợi ý trả lời, phản hồi tốc độ nói/từ thừa, tạo phụ đề & giọng đọc tiếng Việt (TTS) | `Pro` | `SLIDE` (`notes`), `ASSET`, `AI_SESSION`, `AI_ACTION_LOG` | [10-ai-in-slides.md](./features/10-ai-in-slides.md) |
| **F10.5** | AI Hình ảnh, Biểu đồ & Sơ đồ thông minh | Sinh ảnh minh họa đồng bộ phong cách Theme, tách nền ảnh tự động, chuyển đoạn văn/bảng số liệu thành Biểu đồ (`Bar`/`Line`/`Pie`/`Area`) hoặc Sơ đồ (`Flowchart`/`Timeline`), gợi ý icon/ảnh | `Pro` | `ELEMENT`, `ASSET`, `THEME`, `AI_ACTION_LOG` | [10-ai-in-slides.md](./features/10-ai-in-slides.md) |
| **F10.6** | Hạ tầng AI: Model Router, Preview Diff, Undo & Bảo mật | Định tuyến Model tối ưu chi phí (Groq `llama-3.1-8b-instant`, OpenRouter `google/gemma-4-31b-it:free`, Gemini `gemini-2.5-flash` + Prompt Caching, Ollama offline); mọi thao tác AI đều qua Command Bus có Preview/Diff & 1 bước `Ctrl+Z`, kiểm soát Prompt Injection & dữ liệu nhạy cảm | `Mở rộng` | `AI_SESSION`, `AI_ACTION_LOG` | [10-ai-in-slides.md](./features/10-ai-in-slides.md) |

---

## 3. Bản đồ Ứng dụng AI xuyên suốt Vòng đời làm Slide

Mọi tương tác AI trong VietSlide tuân theo luồng an toàn **`Prompt → Model Router → Structured JSON Plan → Preview / Diff → Command Bus (1-step Ctrl+Z Undo)`**, đảm bảo AI không bao giờ tự ý phá hỏng bố cục slide đang làm.

```mermaid
flowchart LR
    S1["1. Trước khi làm\n(Prompt / Tài liệu -> Outline -> Deck)"]
    S2["2. Khi đang soạn\n(Writing Copilot & Dịch giữ bố cục)"]
    S3["3. Khi thiết kế\n(Smart Designer, Biểu đồ, Ảnh & Brand Kit)"]
    S4["4. Khi luyện tập & trình chiếu\n(Speaker Coach, Q&A, Live Captions & TTS)"]
    S5["5. Sau khi trình chiếu\n(Tóm tắt Handout, Xuất đa định dạng & Review)"]

    S1 --> S2 --> S3 --> S4 --> S5
```

| Giai đoạn vòng đời | Ứng dụng AI tiêu biểu | Mã tính năng | Model ưu tiên (Tối ưu chi phí = $0 / Nội bộ) |
| :--- | :--- | :--- | :--- |
| **1. Trước khi làm** | Đọc tài liệu dài (PDF/DOCX/MD/URL), tạo Editable Outline, sinh khung bài đúng Theme tiếng Việt | `F10.2`, `F08.4` | **Gemini 2.5 Flash** (`gemini-2.5-flash` + Prompt Caching) hoặc **Ollama local** (nội bộ) |
| **2. Khi đang soạn** | Rút gọn đoạn văn thành bullet, đổi giọng văn, sửa chính tả tiếng Việt, dịch đa ngôn ngữ giữ layout | `F10.1` | **Groq** (`llama-3.1-8b-instant`) hoặc **OpenRouter Free** (`google/gemma-4-31b-it:free`) |
| **3. Khi thiết kế** | Gợi ý 3–5 bố cục Smart Designer, sửa tràn chữ/tương phản WCAG, chuyển số liệu thành Biểu đồ/Sơ đồ, sinh/tách nền ảnh | `F10.3`, `F10.5`, `F09.1` | **Groq / OpenRouter Free** (JSON layout plan) + **Gemini 2.5 Flash** (phân tích toàn bài/Brand Kit) |
| **4. Khi luyện tập & trình chiếu** | Sinh Speaker Notes theo phút, tạo bộ câu hỏi Q&A phản biện, chấm tốc độ nói/từ thừa, Live Captions & giọng đọc TTS | `F10.4`, `F07.5` | **Gemini 2.5 Flash** (ngữ cảnh toàn deck) + STT/TTS cục bộ hoặc cloud tùy chọn |
| **5. Sau khi trình chiếu** | Tự tóm tắt bài thành bản gửi khán giả (Handout PDF/Email), ghi log thay đổi, hỗ trợ tự động hóa qua MCP Server | `F08.3`, `F08.6`, `F10.6` | **Groq / OpenRouter Free** (tóm tắt nhanh) hoặc **Ollama local** (`http://localhost:11434`) |

> **Nguyên tắc định tuyến Model:** Không mặc định dùng các model trả phí (GPT-4o, Claude Sonnet) trừ khi người dùng chủ động cấu hình API key riêng. Chế độ Doanh nghiệp/Offline chạy hoàn toàn qua **Ollama local** (`http://localhost:11434`) không gửi dữ liệu ra ngoài.

---

## 4. Tóm tắt Ma trận Quy mô theo Giai đoạn

Bảng tổng hợp số lượng **46 nhóm tính năng con** trên **10 Modules**, phân bổ theo 3 giai đoạn phát triển:

| Module | `MVP` | `Mở rộng` | `Pro` | Tổng số nhóm tính năng |
| :--- | :---: | :---: | :---: | :---: |
| **M01 — Slide, Bố cục & Mẫu chủ đề** | 5 | 0 | 0 | **5** |
| **M02 — Đối tượng trên Slide** | 6 | 0 | 0 | **6** |
| **M03 — Trình chiếu & Presenter View** | 2 | 0 | 0 | **2** |
| **M04 — Chuyển slide & Hoạt ảnh** | 3 | 0 | 0 | **3** |
| **M05 — Video & Âm thanh** | 2 | 0 | 0 | **2** |
| **M06 — Nội dung & Thiết kế nâng cao** | 0 | 4 | 2 | **6** |
| **M07 — Trình chiếu chuyên nghiệp** | 0 | 3 | 2 | **5** |
| **M08 — Nhập/Xuất, In ấn & Tự động hóa** | 2 | 2 | 2 | **6** |
| **M09 — Cộng tác, Phiên bản & Trợ năng** | 0 | 3 | 2 | **5** |
| **M10 — Ứng dụng AI toàn diện** | 0 | 4 | 2 | **6** |
| **Tổng cộng** | **20** *(43.5%)* | **16** *(34.8%)* | **10** *(21.7%)* | **46** *(100.0%)* |

### Tóm lược mục tiêu từng giai đoạn
- **`MVP` (20 nhóm tính năng):** Đủ toàn bộ 5 năng lực cốt lõi của một trình soạn thảo & trình chiếu slide hoàn chỉnh + mở/lưu `.pptx` an toàn (Atomic Save) + xuất PDF vector chuẩn xác màn hình (`< 2px`).
- **`Mở rộng` (16 nhóm tính năng):** Bổ sung công cụ biên tập nâng cao (`Ctrl+H`, Hyperlink, LaTeX, Code), trình chiếu trực quan (Laser, Live Ink, Zoom, Custom Show), nhập từ Markdown/DOCX, phản biện & lịch sử phiên bản, trợ năng WCAG và lõi **AI Copilot / Prompt-to-Deck / Smart Designer** ưu tiên ngân sách thấp, phụ thuộc quota/tier.
- **`Pro` (10 nhóm tính năng):** Hoàn thiện hệ sinh thái chuyên nghiệp gồm SmartArt & Boolean vector, ghi hình thuyết trình, Live Captions & QR Remote, xuất Video/HTML5, bảo mật & CLI/MCP Server, Brand Kit & cộng tác thời gian thực CRDT, cùng AI Speaker Coach & AI Hình ảnh/Sơ đồ.
