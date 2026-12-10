# VietSlide — Technical Architecture Specification (Rust)

## 1. Trạng thái thiết kế & Các hạng mục bắt buộc kiểm chứng (Design vs. PoC Gates)

> **Nguyên tắc:** Việc chọn crate mới chỉ là **giả định thiết kế**, chưa chứng minh các thành phần tích hợp ổn định với nhau. Toàn bộ tính năng MVP chỉ được triển khai sau khi vượt qua **4 cổng kiểm chứng (PoC Gates)** ở Phase 0.

| Hạng mục | Trạng thái | Điều kiện vượt qua PoC (Exit Criteria) |
| :--- | :---: | :--- |
| **Gõ tiếng Việt IME + `cosmic-text` trong `egui`** | `[Giả định — Cần PoC]` | Gõ Telex/VNI bằng UniKey & EVKey trên Windows không mất ký tự, đúng vị trí con trỏ, bôi đen, copy/paste và `Ctrl+Z`. |
| **Đọc/ghi `.pptx` (OOXML) round-trip** | `[Giả định — Cần PoC]` | File do VietSlide tạo mở được trong PowerPoint không báo lỗi repair; file PowerPoint cơ bản mở/lưu lại không hỏng các phần không sửa. |
| **Bố trí dùng chung Màn hình ↔ PDF (`DisplayList`)** | `[Giả định — Cần PoC]` | Cùng 1 slide tiếng Việt render lên màn hình và xuất PDF cho vị trí ngắt dòng, font và khung hình nhất quán (sai lệch layout `< 2px`). |
| **Media & Multi-Window trên Native vs. WASM** | `[Giả định — Cần PoC]` | Xác nhận codec video thực tế chạy được trên cả 2 nền tảng và hành vi mở cửa sổ Presenter View (kể cả fallback khi WASM bị chặn pop-up). |

### Yêu cầu môi trường phát triển (khi chuyển sang giai đoạn code)
- `rustup` (Rust stable `>= 1.85`), Visual Studio C++ Build Tools (MSVC linker trên Windows).
- Target WASM: `rustup target add wasm32-unknown-unknown` và `trunk`.

---

## 2. Chính sách "Pure Rust" & Ranh giới phụ thuộc Codec Media

Cần tách rõ 2 lựa chọn để không mâu thuẫn về mặt kiến trúc:

| Phương án | Phạm vi phụ thuộc | Định dạng Video / Audio hỗ trợ trên Native | Đánh đổi |
| :--- | :--- | :--- | :--- |
| **Phương án A (Mặc định): Thuần Rust 100%** | Không phụ thuộc thư viện C/FFmpeg bên ngoài. | • **Audio:** `MP3`, `WAV`, `OGG`, `FLAC` (`rodio` + `symphonia`).<br>• **Video ứng viên:** WebM chứa AV1 dùng `rav1d`; demuxer WebM và decoder audio đi kèm chưa chốt. VP9 chưa có decoder được chọn, chưa cam kết hỗ trợ. | Build đơn giản, an toàn bộ nhớ, nhưng **không giải mã trực tiếp `MP4 (H.264/HEVC)`** trên Native (WASM dùng `<video>` nhưng phải kiểm tra codec trên từng trình duyệt mục tiêu). |
| **Phương án B (Tùy chọn feature-flag): Rust Core + FFmpeg Native** | Bật Cargo feature `native-ffmpeg` (`ffmpeg-next`), có phụ thuộc thư viện C/FFmpeg của hệ thống. | Mục tiêu hỗ trợ MP4 H.264/AAC, WebM và MOV theo codec thực sự được bật trong bản FFmpeg đóng gói; chỉ công bố tổ hợp đã vượt PoC. | Mất tính "100% Pure Rust", tăng độ phức tạp đóng gói & bản quyền codec. |

*(Quyết định cuối cùng giữa Phương án A và B sẽ được chốt sau PoC ở Phase 0).*

**Ma trận codec cần hoàn thành trong PoC:** Mỗi dòng phải ghi container, video codec/decoder, audio codec/decoder, demuxer, phiên bản/feature, hệ điều hành hoặc trình duyệt và kết quả thử. `rav1d` chỉ giải mã AV1, không giải mã VP9. MP3/WAV/OGG/FLAC cũng chỉ được công bố theo codec/feature thực tế; riêng OGG là container, phải ghi rõ Vorbis hay Opus. Chưa đạt PoC thì trạng thái là **ứng viên**, không phải định dạng đã hỗ trợ. Kiểm chứng thêm seek, vòng lặp đoạn, audio/video sync và đường đưa frame vào renderer WASM.


---

## 3. Chiến lược chia Crate & Kiến trúc dùng chung Màn hình / PDF

### 3.1 Nguyên tắc chia Crate theo giai đoạn (Tránh chia nhỏ sớm)
Không tạo 9–10 crate rỗng ngay từ ngày đầu chỉ để khớp sơ đồ:
- **Giai đoạn Phase 0–1 (Khởi đầu gọn — 5 crate):** `crates/model`, `crates/engine`, `crates/render` *(gồm layout chữ + vẽ màn hình + PDF ban đầu)*, `crates/pptx`, và `apps/vietslide-desktop`.
- **Giai đoạn Phase 2+ (Tách dần khi độ phức tạp tăng):** Tách `crates/layout` (tính bố trí & `DisplayList` dùng chung), `crates/text`, `crates/anim`, `crates/media`, `crates/pdf`, `apps/vietslide-web`, và `xtask` (kiểm tra quy tắc phụ thuộc tầng).

### 3.2 Kiến trúc phân tầng & Tách đường vẽ Màn hình khỏi PDF

> **Quan trọng:** `PDF Exporter` **KHÔNG** phụ thuộc vào đường render GPU (`wgpu` / `egui`). Cả Màn hình và PDF đều tiêu thụ chung một kết quả bố trí CPU là **`SlideDisplayList`** (đã tính sẵn tọa độ hình học, vùng cắt `clip_rect`, glyph runs từ `cosmic-text` và thông tin font).

```mermaid
flowchart TD
    Desktop["apps/vietslide-desktop (Native)"] --> UI["crates/ui-egui (Giao diện & Nhập liệu)"]
    Web["apps/vietslide-web (WASM)"] --> UI
    UI --> Engine["crates/engine (CRUD Commands, Undo/Redo, Safe Save, Session)"]
    UI --> ScreenRender["crates/render (Backend Màn hình: wgpu / egui)"]
    Engine --> PPTX["crates/pptx (.pptx OOXML Reader/Writer)"]
    Engine --> PDF["crates/pdf (Backend PDF Vector: krilla / pdf-writer)"]
    ScreenRender --> Layout["crates/layout + text (SlideDisplayList: cosmic-text, hình học, clipping, font)"]
    PDF --> Layout
    Engine --> Model["crates/model (Deck, Masters, Layouts, Element Tree, Animations)"]
    Layout --> Model
    PPTX --> Model
```

---

## 4. Cầu nối Nhập liệu Tiếng Việt (`cosmic-text` ↔ `egui` Bridge)

Không mặc định bắt `egui::Event::Ime` là đủ để gõ tiếng Việt ổn định. Module `TextEditorBridge` phải thiết kế rõ 6 thành phần:

1. **Quản lý phiên nhập liệu (Focus & IME Rect):** Khi con trỏ nằm trong khung chữ/ô bảng/shape, gửi tọa độ vùng con trỏ (qua `PlatformOutput.ime: Option<IMEOutput>`; đối chiếu API với phiên bản egui được pin sau PoC) cho hệ điều hành để cửa sổ gợi ý IME định vị đúng.
2. **Xử lý chuỗi đang gõ (Preedit & Commit):** Tách riêng vùng `preedit` (chữ đang ghép dấu bởi UniKey/EVKey) khỏi văn bản đã commit; hỗ trợ xóa lùi (`Backspace`) theo cụm ký tự tiếng Việt (grapheme cluster), không cắt đôi dấu thanh.
3. **Hit-test con trỏ & Bôi đen (Caret & Selection):** Ánh xạ tọa độ chuột `(x, y)` trên slide về đúng chỉ số byte/grapheme trong `cosmic-text::Buffer`, vẽ highlight vùng chọn đa dòng và di chuyển bằng phím `←/→/↑/↓`, `Home/End`, `Ctrl+←/→`.
4. **Clipboard:** Đọc/ghi văn bản thuần và văn bản định dạng (rich text nội bộ) qua tầng trừu tượng clipboard theo nền tảng.
5. **Cập nhật text và gom Undo riêng:** Mỗi thay đổi văn bản đã commit từ bridge được áp dụng ngay qua Command vào model, tăng revision và đánh dấu dirty; không chờ mất focus hoặc hết 500ms. CommandHistory gộp các thay đổi liên tiếp cùng editor trong cửa sổ 500ms thành một mục Undo (giữ before đầu tiên và after mới nhất); đóng nhóm khi đổi selection/focus, paste, đổi định dạng hoặc bắt đầu thao tác khác. Preedit chưa commit chỉ ở trạng thái tạm, không ghi vào model, recovery hay Undo; một lần IME commit là một giao dịch không được tách theo ký tự.
6. **Kiểm thử bắt buộc:** Test trực tiếp trên Windows (UniKey, EVKey — cả Telex & VNI) và macOS (bộ gõ mặc định) trong PoC Phase 0.

---

## 5. Mô hình dữ liệu cốt lõi & Rà soát quan hệ

Các quy tắc đã được thống nhất giữa `TECHNICAL.md`, `DATABASE_ERD.md` và đặc tả từng chức năng:

- **Theme theo Master:** `DECK.default_theme_id` chỉ là mặc định khi tạo Master mới. Deck giữ tập `themes`; mỗi `SLIDE_MASTER.theme_id` trỏ tới theme của chính Master đó. Render slide đi theo `Slide → Layout → Master → Theme`, giữ nguyên theme riêng khi nhập PPTX. `ApplyTheme { target_master_ids, theme_id }` chỉ đổi các Master được chọn; thao tác áp dụng toàn bài phải chọn rõ toàn bộ Master, không tự ghi đè theme khác khi import.
- **Đa Slide Master (`DECK 1–N SLIDE_MASTER`):** Schema hỗ trợ nhiều `SlideMaster` (để mở đúng file PowerPoint bên ngoài có nhiều Master); giao diện MVP mặc định hiển thị và chỉnh sửa 1 Master chính.
- **Định danh Placeholder chuẩn OOXML:** Mỗi `Placeholder` được xác định bằng cặp **`(idx, role)`** (VD: `idx = 0, role = title`; `idx = 1, role = body`) thay vì chỉ dựa vào `role` để tránh nhập nhằng khi layout có nhiều ô cùng loại.
- **Quy tắc kế thừa & Override:** `Thuộc tính chỉnh tay trên Element` → `Placeholder của SlideLayout` → `Style mặc định trên SlideMaster` → `Token màu/font của Theme`.
- **Nguồn dữ liệu hình học duy nhất:** `UpdateTransform` nhận local_transform before/after; kéo/resize/xoay/align/group đều ghi ma trận này qua Command. Kích thước hình học nội tại (geometry width/height) được lưu riêng; x/y/rotation và kích thước hiển thị trên Inspector là giá trị suy ra, không phải nguồn dữ liệu thứ hai. Nếu resize thay đổi kích thước nội tại để reflow text/bảng, Command phải lưu cả geometry và local_transform trong cùng giao dịch. Preview không ghi lịch sử; PointerUp commit một giao dịch, Escape hủy. Autosave trong lúc kéo chỉ lấy model đã commit.
- **Biến đổi nhóm:** Lưu `local_transform` affine 2D (6 hệ số) làm dữ liệu chuẩn; x/y/w/h/rotation là thông số UI hoặc thông tin hình học bổ sung, không đủ biểu diễn mọi shear. `world = parent_world × local`. Khi đổi cha: `new_local = inverse(new_parent_world) × old_world`; chỉ về tọa độ slide khi cha mới là gốc. Từ chối transform không khả nghịch (scale bằng 0); chặn chu kỳ và parent khác slide. Z-order được xác định trong các phần tử cùng cha. Renderer, PDF và hit-test phải dùng cùng ma trận. PPTX writer chỉ xuất các transform ánh xạ được sang OOXML; trường hợp shear không biểu diễn được phải báo giới hạn và cho chọn hủy hoặc xuất bản sao làm phẳng có mất khả năng sửa, không tự làm mất dữ liệu.
- **Cây đối tượng cho Nhóm lồng nhau (Nested Groups):**
  - Bảng `ELEMENT` dùng khóa ngoại tự tham chiếu **`parent_id`** (trỏ tới 1 `ELEMENT` có `type = "group"`), thay cho cột phẳng `group_id`.
  - `local_transform` của phần tử con là ma trận tương đối theo nhóm cha; khi group/ungroup phải giữ nguyên `world_transform`, kể cả nhóm xoay và scale không đều.

---

## 6. Ma trận tương thích `.pptx` (OOXML) & Giới hạn `PassthroughStore`

Phân biệt rõ **2 loại file `.pptx`**:
- **Loại A — File do VietSlide tạo:** Hỗ trợ đầy đủ Đọc / Hiển thị / Chỉnh sửa / Ghi lại cho toàn bộ các phần tử thuộc phạm vi MVP.
- **Loại B — File PowerPoint từ bên ngoài:**

| Thành phần trong `.pptx` | Đọc | Hiển thị | Chỉnh sửa | Ghi lại | Ghi chú / Fallback |
| :--- | :---: | :---: | :---: | :---: | :--- |
| **Slide Master, Layout, Theme cơ bản** | Có | Có | Có | Có | Hỗ trợ màu scheme, font scheme, nền solid/gradient/image, placeholder theo `(idx, role)`. |
| **Văn bản (Rich Text, Bullet Cấp 1–9)** | Có | Có | Có | Có | Autofit phức tạp hoặc WordArt 3D fallback về văn bản phẳng. |
| **Ảnh (`PNG`, `JPG`, `WebP`, `SVG`)** | Có | Có | Có | Có | Hiệu ứng bộ lọc ảnh nâng cao (artistic effects) bỏ qua khi vẽ. |
| **Hình khối cơ bản & Nhóm lồng nhau** | Có | Có | Có | Có | Preset shapes phổ biến; shape tùy biến phức tạp fallback sang đường path/hộp giới hạn. |
| **Bảng & Biểu đồ cơ bản (Bar/Line/Pie/Area)** | Có | Có | Có | Có | Biểu đồ 3D/combo nâng cao fallback hiển thị dạng đọc-chỉ hoặc placeholder thông báo. |
| **Video & Audio nhúng (`ppt/media/`)** | Có | Phụ thuộc codec | Có | Có | Tuân theo Chính sách Codec ở Mục 2. |
| **Transitions & Animations cơ bản** | Có | Có | Có | Có | Hiệu ứng ngoài danh sách MVP được bỏ qua khi chiếu. |
| **SmartArt 3D, Macros (`.pptm`), OLE** | Không | Không | Không | Giới hạn | Thông báo rõ cho người dùng khi mở file chứa phần tử chưa hỗ trợ. |

### Giới hạn của `PassthroughStore` & Quản lý toàn vẹn Relationship
- `PassthroughStore` **không tự bảo đảm** file không bị lỗi nếu người dùng xóa/sửa slide, xóa ảnh/media hoặc đổi layout làm đứt liên kết `rId` trong `*.xml.rels` hay `[Content_Types].xml`.
- **Thiết kế bắt buộc ở `crates/pptx`:** Duy trì **`PackageRelGraph`** theo dõi quan hệ giữa các XML part:
  - Part không liên quan đến vùng bị sửa mới được copy nguyên vẹn (passthrough).
  - Part bị sửa phải **patch các node/attribute đã hiểu trên XML gốc**, giữ namespace, extension và node chưa hỗ trợ khi chúng vẫn hợp lệ. `PackageRelGraph` chỉ quản lý liên kết, không thay thế việc bảo toàn XML bên trong part.
  - Nếu không thể patch an toàn, không tái tạo part rồi âm thầm bỏ dữ liệu. Báo danh sách tính năng bị ảnh hưởng và cho chọn hủy hoặc lưu bản sao giảm tính năng; chỉ tái tạo khi người dùng chấp nhận mất dữ liệu cụ thể.
  - Cập nhật `*.xml.rels`, `[Content_Types].xml`, ID và các tham chiếu nội bộ như animation target; không chỉ kiểm tra rId. Quan hệ external không được tải về tự động.
  - Round-trip phải thử sửa text trong slide chứa extension lạ, xóa đối tượng được animation tham chiếu, đổi layout và dùng media chung. Kiểm tra PowerPoint không repair, phần không sửa giữ nguyên và bản gốc không bị ghi đè khi lưu thất bại.

---

## 7. Tách biệt Phần dùng chung & Phần riêng theo Nền tảng (Native vs. WASM)

Không mặc định Native Desktop và Web WASM có hành vi giống nhau; toàn bộ tương tác hệ điều hành phải đi qua trait `PlatformHost`:

| Khả năng | Native Desktop (Windows / macOS / Linux) | Web Browser (WASM) |
| :--- | :--- | :--- |
| **Đa cửa sổ (Presenter View)** | Mở 2 cửa sổ OS độc lập qua `egui` Multi-Viewport, dùng chung session trong RAM. | Mở tab phụ đồng bộ qua `BroadcastChannel`; bắt buộc có chế độ **Presenter Overlay** dự phòng khi trình duyệt chặn pop-up. |
| **Hệ thống file & Lưu đè** | Đọc/ghi trực tiếp đĩa cứng qua `rfd` + **Atomic Save** (ghi file tạm → thay thế). | Tải file qua File Picker / File System Access API (hoặc tải xuống `.pptx`), lưu nháp trên OPFS / IndexedDB. |
| **Clipboard** | Truy cập OS clipboard (text, rich text nội bộ, ảnh). | Phụ thuộc quyền Async Clipboard API của trình duyệt (cần user gesture). |
| **Font tiếng Việt** | Dùng 6 font nhúng sẵn + quét thêm font hệ thống qua `fontdb`. | Chỉ dùng 6 font nhúng sẵn (hoặc font người dùng nạp thêm vào session), không đọc được font cài trên máy. |
| **Media (Video/Audio)** | `rodio`/`symphonia` + VideoDecoder (theo Mục 2). | `HtmlVideoElement` / `HtmlAudioElement` (`web-sys`); chịu ràng buộc chính sách chặn Autoplay có tiếng của trình duyệt. |

---

## 8. Thiết kế Lưu an toàn, Autosave & Quản lý Tài nguyên với Undo

1. **Ghi file an toàn (Atomic Save trên Native):** Tạo file tạm tên duy nhất cùng thư mục đích; hoàn tất ZIP, flush và `sync_all()` trước khi thay thế bằng primitive phù hợp từng OS/filesystem. Đóng handle cần thiết; sync thư mục cha trên nền tảng có hỗ trợ để tăng độ bền metadata. Không xóa file gốc trước khi replace. Nếu file bị khóa, hết dung lượng, sync/replace thất bại: giữ bản gốc và bản tạm có thể phục hồi, báo lỗi, không đánh dấu đã lưu. Serialize các lần save cùng đích và chỉ xóa dirty nếu revision đã lưu vẫn là revision hiện tại. Atomicity và độ bền khi mất điện là hai thuộc tính khác nhau; không cam kết chống mọi mất điện/filesystem. PoC phải fault-inject ở từng bước trên Windows/macOS/Linux và ghi rõ filesystem, giới hạn, kết quả.
2. **Autosave & Phục hồi sau Crash:**
   - Tự động lưu bản nháp định kỳ (mỗi `30 giây` hoặc sau `N` thao tác nếu có thay đổi) vào thư mục recovery của ứng dụng (OS AppData trên Native / OPFS trên WASM).
   - Autosave chụp snapshot nhất quán của model đã commit cùng revision, kể cả text đang còn focus. Không đợi đóng nhóm Undo; pending Undo coalescing không được giữ nội dung ngoài model. Recovery chứa đủ asset và dữ liệu package passthrough để khôi phục, được ghi an toàn trước khi công bố snapshot mới.
   - Khi mở lại app sau crash đột ngột, phát hiện bản nháp mới hơn file đã lưu → hiện hộp thoại **Khôi phục bản chưa lưu** hoặc **Bỏ qua**.
3. **Phiên bản dữ liệu (Versioning):** File recovery và cấu trúc nội bộ mang trường `schema_version` (VD: `1`) để hỗ trợ nâng cấp tương thích ngược khi bổ sung thuộc tính mới.
4. **Quản lý `AssetStore` an toàn với Undo/Redo:**
   - Khi người dùng xóa ảnh/video khỏi slide, **không xóa ngay binary trong `AssetStore`** vì lệnh `DeleteElement` vẫn nằm trong `undoStack`.
   - **Mark-and-Sweep GC trong RAM:** Tập gốc gồm model hiện tại, undo/redo, snapshot save/recovery đang chạy và các part passthrough được giữ lại. Duyệt bao đóng các relationship nội bộ qua PackageRelGraph, giữ cả binary/part chưa được chuyển thành AssetId. Không tự tải external relationship.
   - **Khi lưu PPTX:** Dựng output package graph từ model cùng các part/XML passthrough còn giữ; đóng gói toàn bộ tài nguyên được tham chiếu bắc cầu trong graph này, không chỉ asset model hiểu. Các tài nguyên chỉ còn trong Undo không cần xuất nếu output graph không dùng. Nếu chưa chứng minh part/binary là không còn dùng, giữ nguyên thay vì xóa. Xóa tài nguyên không được làm graph còn dangling relationship.
   - **Nghiệm thu:** Sửa text trong slide có đối tượng chưa hỗ trợ dùng media riêng/chung; lưu rồi mở PowerPoint phải giữ đối tượng và binary. Xóa đối tượng hiểu được không được xóa asset vẫn được passthrough, Undo hoặc snapshot dùng.

---

## 9. Tiêu chí hiệu năng đo được (Measurable SLOs)

Bỏ các cam kết tuyệt đối không đo được (như *"0ms"*, *"mượt 60fps mọi lúc"*). Mọi mục tiêu hiệu năng được kiểm chứng trên **cấu hình chuẩn tham chiếu**:
- **Cấu hình máy tham chiếu:** Khi tạo benchmark, ghi chính xác model CPU/GPU, RAM, OS, driver, phiên bản app, release build và DPI; cấu hình dự kiến là laptop i5/Ryzen 5, 16GB RAM, GPU tích hợp, 1080p. Chưa có máy/file cố định thì các số bên dưới chỉ là mục tiêu dự kiến.
- **Bài trình bày tham chiếu:** Bộ fixture cố định 30 và 50 slide, tối đa 40 đối tượng/slide; manifest lưu hash, tổng dung lượng gói, kích thước pixel/số lượng ảnh, font, số glyph và media codec/duration. Giới hạn dự kiến 4MB/ảnh nén không thay thế việc đo RAM ảnh đã giải mã và GPU texture.
- **Quy trình đo:** Ghi số lượt, warm-up và p95; tách cold/warm file cache. Đo mở file từ yêu cầu mở đến frame slide đầu được trình bày, ghi riêng thời gian nạp toàn bộ. Độ trễ đồng bộ đo từ command được nhận đến frame cập nhật, không chỉ thời gian truyền message.
- **Chuẩn so sánh PDF:** `< 2px` nghĩa là dưới 2 đơn vị logic slide, không phải pixel màn hình vật lý. So sánh ở 1920×1080 (16:9) hoặc 1440×1080 (4:3), cùng font, zoom 100%; raster PDF về đúng kích thước đó. Ngắt dòng phải trùng; đo vị trí glyph/hình, không dùng chênh lệch anti-aliasing làm sai lệch layout.

| Hạng mục đo | Ngưỡng mục tiêu nghiệm thu (MVP) |
| :--- | :--- |
| **Tương tác kéo/resize/xoay 1 đối tượng** | Thời gian khung hình `p95 ≤ 16.7ms` (tương đương ~60fps) trên slide tham chiếu. |
| **Gõ tiếng Việt liên tục trong khung văn bản** | Độ trễ hiển thị ký tự `p95 ≤ 25ms`. |
| **Đồng bộ Audience ↔ Presenter View** | Độ trễ chuyển slide/bước: `≤ 33ms` (Native Multi-Viewport) và `≤ 100ms` (WASM `BroadcastChannel`). |
| **Mở file `.pptx` tham chiếu (30 slide)** | Thời gian mở đến khi vẽ được trang đầu `≤ 1.5 giây` (Native). |
| **Lưu file `.pptx` tham chiếu (30 slide)** | Đo riêng từ snapshot revision đến hoàn tất ZIP, sync và replace thành công; ghi p95 cold/warm và tổng dung lượng. Chưa đặt ngưỡng thời gian trước PoC; không dùng ngưỡng mở file 1.5 giây cho phép lưu. |
| **Xuất PDF vector (30 slide)** | Hoàn tất `≤ 5 giây`, sai lệch vị trí chữ/hình so với màn hình `< 2px`. |

## 10. Chuẩn bị code và nguồn quyết định

MVP/Mở rộng/Pro là cấp phát hành; Phase 0–6 là milestone triển khai theo SCOPE.md. Các phần AI/collab mở rộng không chặn thử nghiệm editor. Windows là host PoC ban đầu trên máy hiện có; smoke test WASM và bằng chứng IME/atomic save trên OS khác vẫn bắt buộc trước khi công bố hỗ trợ, không được ghi pass nếu chưa chạy.

Đợt đầu là change `phase-0-editor-foundation`, không phải triển khai hết M1/M2. Trong task toolchain, chọn và pin phiên bản Rust cùng crate tương thích sau khi compile probe; số >=1.85 trong README là nền dự kiến, không phải MSRV đã đo. Chốt Cargo.lock, rust-toolchain.toml và ma trận build trong bước triển khai; chưa tạo code hay lockfile khi đang lập kế hoạch.
