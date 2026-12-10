# Chức năng 6: Nội dung & Thiết kế nâng cao (Advanced Content & Design Tools)

> **Phạm vi:** Mở rộng bộ công cụ soạn thảo nội dung chuyên sâu (Toán học, Mã nguồn, Sơ đồ thông minh, Đường nối dính, Phép toán Boolean/Vẽ tay, Ảnh nâng cao, Siêu liên kết) và công cụ hỗ trợ thiết kế chính xác (Thước kẻ/Lưới/Đường dẫn cố định, Hút màu, Tìm & Thay thế toàn bài).

---

## 1. Tổng quan & Phân loại lộ trình (MVP-ext vs. Sau MVP)

Sau khi hoàn thiện 5 loại đối tượng cốt lõi ở Chức năng 2 (*Văn bản, Ảnh, Hình khối, Bảng, Biểu đồ*), Chức năng 6 bổ sung **9 nhóm công cụ** giúp VietSlide phục vụ tốt bài giảng STEM/IT, báo cáo kỹ thuật và thiết kế slide chuyên nghiệp.

| # | Nhóm tính năng con | Phân loại lộ trình | Mục đích chính |
| :---: | :--- | :---: | :--- |
| **6.1** | **Thước kẻ, Lưới & Đường dẫn cố định** *(Ruler, Grid, Guides)* | `MVP-ext` | Căn bố cục chính xác theo lưới và trục cố định trên toàn bài. |
| **6.2** | **Hút màu** *(Eyedropper)* | `MVP-ext` | Lấy nhanh mã màu từ ảnh/logo trên slide để đồng bộ nhận diện. |
| **6.3** | **Tìm & Thay thế toàn bài** *(`Ctrl + H`)* | `MVP-ext` | Sửa hàng loạt thuật ngữ/số liệu tiếng Việt trên mọi slide & ghi chú. |
| **6.4** | **Siêu liên kết & Nút hành động** *(Hyperlinks & Action Buttons)* | `MVP-ext` | Chuyển trang nội bộ (mục lục tương tác) hoặc mở URL ngoài khi chiếu. |
| **6.5** | **Khối mã nguồn có syntax highlight** *(Code Blocks)* | `MVP-ext` | Trình bày code kỹ thuật đẹp, có số dòng và tô sáng dòng trọng tâm. |
| **6.6** | **Công thức Toán/Khoa học** *(LaTeX / MathML)* | `Sau MVP` | Nhập công thức bằng cú pháp LaTeX, render vector sắc nét cả màn hình & PDF. |
| **6.7** | **Sơ đồ thông minh (SmartArt/Flowchart) & Đường nối dính** *(Sticky Connectors)* | `Sau MVP` | Dựng nhanh lưu đồ, sơ đồ tổ chức, timeline; kéo hình là dây nối tự chạy theo. |
| **6.8** | **Phép toán hình học Boolean & Vẽ tay** *(Union/Subtract/Intersect/Exclude & Pen)* | `Sau MVP` | Cắt/ghép hình khối cơ bản thành icon/shape tùy biến và vẽ đường Bézier tự do. |
| **6.9** | **Chỉnh sửa ảnh nâng cao** *(Shape Mask, Bộ lọc màu, Tách nền)* | `Sau MVP` | Cắt ảnh theo hình khối, chỉnh màu không phá hủy gốc và tách nền đối tượng. |

---

## 2. Bản chất dữ liệu (Mở rộng `ELEMENT`, `DECK` & `ASSET`)

VietSlide **không tạo thêm bảng rời rạc cho từng loại đối tượng mới**. Mọi phần tử nội dung nâng cao tiếp tục nằm chung trong bảng `ELEMENT` (vẫn hỗ trợ nhóm lồng nhau qua `ELEMENT.parent_id` và biến đổi `local_transform` affine 2D 6 hệ số chuẩn theo `DATABASE_ERD.md` và `TECHNICAL.md`, Mục 5).

- **Mở rộng enum `ELEMENT.type`:**
  - Giữ nguyên 8 loại cốt lõi: `"group" | "text" | "image" | "shape" | "table" | "chart" | "video" | "audio"`
  - Bổ sung 4 loại nâng cao: `"math" | "code" | "diagram" | "connector"`
- **Mở rộng cột cấu hình trên `DECK` (lưu trong `DECK.editor_guides` JSON):** lưu cấu hình Thước kẻ, Lưới và các Đường dẫn cố định (Guides) dùng chung theo deck hoặc theo từng `SLIDE_MASTER` (tôn trọng quan hệ `DECK 1–N SLIDE_MASTER`).
- **Ví dụ cấu trúc `ELEMENT.content` (JSON):**

```json
// 1. Công thức Toán/Khoa học (type = "math") — [Sau MVP]
{
  "format": "latex",
  "source": "E = mc^2 + \\frac{1}{2}mv^2",
  "displayMode": "block",
  "color": "THEME_TEXT",
  "fontSize": 32,
  "mathmlCache": "<math>...</math>"
}

// 2. Khối mã nguồn (type = "code") — [MVP-ext]
{
  "language": "rust",
  "theme": "one_dark",
  "fontFamily": "JetBrains Mono",
  "fontSize": 20,
  "showLineNumbers": true,
  "highlightLines": [2, 3],
  "code": "fn main() {\n    println!(\"Xin chao VietSlide\");\n}"
}

// 3. Đường nối dính thông minh (type = "connector") — [Sau MVP]
{
  "routing": "orthogonal",
  "stroke": "#2563EB",
  "strokeWidth": 3,
  "startArrow": "none",
  "endArrow": "triangle",
  "from": { "elementId": 101, "anchor": "right" },
  "to": { "elementId": 102, "anchor": "left" },
  "waypoints": []
}

// 4. Sơ đồ thông minh / SmartArt (type = "diagram") — [Sau MVP]
{
  "diagramKind": "process",
  "direction": "horizontal",
  "themePalette": "primary_gradient",
  "nodes": [
    { "id": "n1", "label": "Phân tích", "parentId": null },
    { "id": "n2", "label": "Thiết kế", "parentId": "n1" },
    { "id": "n3", "label": "Triển khai", "parentId": "n2" }
  ]
}

// 5. Hình khối tùy biến từ Boolean / Vẽ tay (type = "shape") — [Sau MVP]
{
  "shapeKind": "custom_path",
  "svgPath": "M 0 0 L 120 0 C 140 20 140 80 120 100 L 0 100 Z",
  "fill": "#0EA5E9",
  "stroke": "#0369A1",
  "strokeWidth": 2
}

// 6. Ảnh nâng cao (type = "image", asset_id = "sha256_orig...") — [Sau MVP]
{
  "fit": "cover",
  "maskShape": { "kind": "hexagon" },
  "filters": { "brightness": 1.05, "contrast": 1.1, "saturation": 0.9, "blurPx": 0, "grayscale": false },
  "bgRemoval": { "enabled": true, "processedAssetId": "sha256_cutout_png..." }
}

// 7. Siêu liên kết / Nút hành động (gắn trên ELEMENT hoặc Text Run) — [MVP-ext]
{
  "action": { "kind": "goto_slide", "targetSlideId": 12 }
  // Hoặc: { "kind": "open_url", "url": "https://vietslide.vn", "tooltip": "Mở tài liệu" }
  // Hoặc: { "kind": "next_slide" | "prev_slide" | "first_slide" | "last_slide" }
}
```

### Kiến trúc luồng render dùng chung (`SlideDisplayList`)

Mọi đối tượng nâng cao (công thức LaTeX, khối code tô màu, hình Boolean, ảnh có mask/filter) đều biên dịch ra chung cấu trúc **`SlideDisplayList`** trên CPU để cả Màn hình (`wgpu`/`egui`) và Xuất PDF vector dùng chung tọa độ và font, không tạo đường vẽ song song:

```mermaid
flowchart LR
    Model["ELEMENT (math / code / diagram / connector / custom_path / image)"] --> Layout["crates/layout + text (Bien dich SlideDisplayList)"]
    Layout --> Screen["crates/render (Hien thi Man hinh)"]
    Layout --> PDF["crates/pdf (Xuat PDF Vector)"]
    Model --> PPTX["crates/pptx (Xuat OOXML + Fallback)"]
```

---

## 3. Luồng sử dụng chi tiết

### Luồng 6.1 — Thước kẻ, Lưới & Đường dẫn cố định (`MVP-ext`)
1. Người dùng vào menu **Hiển thị (View)** → bật/tắt **Thước kẻ (`Shift + R`)**, **Lưới (`Ctrl + '`)**, **Đường dẫn cố định (Guides)** và tùy chọn **Bắt dính lưới (Snap to Grid)**.
2. **Tạo Guide mới:** Kéo chuột từ thanh thước ngang (trên cùng) hoặc thước dọc (bên trái) thả vào vùng slide → tạo 1 đường kẻ đứt màu cam/xanh cố định.
3. **Di chuyển / Xóa Guide:** Kéo trực tiếp đường guide để đổi tọa độ (hiện nhãn tọa độ logic `px` theo hệ chuẩn `1920 × 1080`), hoặc kéo trả ngược lại thanh thước để xóa. Chuột phải vào guide để **Khóa/Mở khóa** hoặc **Nhập tọa độ chính xác**.
4. **Cơ chế bắt dính (Snap):** Khi kéo đối tượng, hệ thống ưu tiên bắt dính vào Guide cố định và Snap Guides động (Chức năng 2) trong ngưỡng `±6px` logic, sau đó mới tới mắt lưới (`grid_size_px`, mặc định `20px`).

### Luồng 6.2 — Hút màu Eyedropper (`MVP-ext`)
1. Người dùng chọn một đối tượng → mở bảng chọn màu (Màu nền, Màu viền, Màu chữ) → bấm biểu tượng **Ống hút màu (Eyedropper)**.
2. Con trỏ đổi thành kính lúp phóng to lưới pixel xung quanh đầu chuột kèm mã `#HEX` thời gian thực.
3. Click chuột trái tại bất kỳ vị trí nào trên Canvas (ảnh logo, biểu đồ, hình nền) → cập nhật ngay thuộc tính màu của đối tượng đang chọn và thêm vào mục **Màu dùng gần đây** của bài.
4. *Khác biệt nền tảng:* Native Desktop có thể hút màu cả trên Canvas và ngoài cửa sổ (nếu OS cấp quyền screen sampling); WASM ưu tiên `window.EyeDropper` (Chromium) và fallback đọc trực tiếp pixel từ framebuffer của Canvas VietSlide trên Firefox/Safari.

### Luồng 6.3 — Tìm & Thay thế toàn bài `Ctrl + H` (`MVP-ext`)
1. Nhấn `Ctrl + F` (chỉ tìm) hoặc `Ctrl + H` (tìm & thay thế) → mở hộp thoại nổi góc trên phải.
2. Nhập từ khóa cần tìm và từ thay thế; chọn bộ lọc: *Phân biệt HOA/thường*, *Khớp nguyên từ*, *Tìm cả trong Ghi chú diễn giả (`SLIDE.notes`)*, và *Khớp tiếng Việt có dấu / không phân biệt dấu*.
3. Hệ thống quét tuần tự các `SLIDE` theo `order` → quét `ELEMENT` loại `text`, `shape` (chữ trong hình), `table` (từng ô), `code`, `diagram` (nhãn node) và `SLIDE.notes`.
4. Bấm **Tiếp theo / Trước đó** để nhảy đúng slide và tô sáng vùng khớp. Bấm **Thay thế** (1 vị trí) hoặc **Thay thế tất cả** (cập nhật toàn bộ vị trí khớp trong **1 giao dịch Command duy nhất**, giữ nguyên định dạng đậm/nghiêng/màu của từng `run` văn bản).

### Luồng 6.4 — Siêu liên kết & Nút hành động (`MVP-ext`)
1. **Gắn liên kết lên chữ hoặc đối tượng:** Bôi đen đoạn chữ hoặc chọn hình/ảnh → nhấn `Ctrl + K` (hoặc Chuột phải → *Chèn liên kết*).
2. Chọn đích đến:
   - **Trang web / Email:** Nhập URL (`https://...`, `mailto:...`).
   - **Slide trong bài:** Chọn đích cụ thể (*Slide đầu, Slide trước, Slide tiếp, Slide cuối*, hoặc chọn 1 slide theo tiêu đề — lưu theo `targetSlideId` chứ không lưu số thứ tự cứng).
3. **Action Buttons dựng sẵn:** Menu **Chèn → Nút hành động** cung cấp sẵn các nút chuẩn (*Trang chủ, Quay lại, Tiếp theo, Thông tin*) đã gán sẵn `action` tương ứng.
4. **Hành vi:** Khi đang soạn thảo, click chuột chỉ chọn đối tượng (giữ `Ctrl + Click` để thử mở liên kết). Khi trình chiếu, di chuột vào hiện con trỏ bàn tay và click sẽ thực thi hành động ngay.

### Luồng 6.5 — Khối mã nguồn có syntax highlight (`MVP-ext`)
1. Bấm **Chèn → Khối mã nguồn (Code Block)** → xuất hiện hộp soạn code với font monospace (`JetBrains Mono` / `Fira Code` nhúng sẵn).
2. Chọn ngôn ngữ lập trình (*Rust, Python, TypeScript, JavaScript, Go, Java, SQL, JSON, YAML, Bash, C/C++*), chọn bảng màu (*Dark / Light / Theo Theme*), bật/tắt **Số dòng**.
3. Nhập danh sách dòng cần nhấn mạnh (`highlightLines`, VD: `4, 7-9`) → các dòng khác tự hạ độ sáng nhẹ để khán giả tập trung đúng đoạn code quan trọng.
4. Hỗ trợ dán code từ IDE giữ nguyên thụt lề (indent); khi xuất `.pptx`, render thành hộp chữ rich-text đã tô màu từng token để PowerPoint hiển thị đúng 100% mà không cần plugin ngoài.

### Luồng 6.6 — Công thức Toán/Khoa học LaTeX & MathML (`Sau MVP`)
1. Bấm **Chèn → Công thức Toán (`Alt + =`)** → mở khung nhập cú pháp LaTeX kèm thanh chèn nhanh các ký hiệu phổ biến (*Phân số, Tích phân, Tổng Sigma, Ma trận, Căn bậc, Ký tự Hy Lạp*).
2. Vùng xem trước (preview) cập nhật trực tiếp ngay khi gõ; báo lỗi cú pháp nhẹ bằng gạch chân đỏ nếu thiếu ngoặc `{}` (không làm treo app).
3. Công thức được biên dịch sang cây bố trí toán học vector (tương đương MathML/TeX layout) và đưa vào `SlideDisplayList` → phóng to 400% hay xuất PDF đều sắc nét, không bị vỡ hạt như dán ảnh PNG.
4. Khi xuất `.pptx`, chuyển đổi sang chuẩn **OMML (`m:oMath`)** cho các toán tử phổ biến; với macro LaTeX đặc thù không có trong OMML, xuất kèm ảnh vector SVG/PNG độ phân giải cao làm fallback và báo rõ cho người dùng (không âm thầm làm mất công thức).

### Luồng 6.7 — Sơ đồ thông minh (SmartArt / Flowchart) & Đường nối dính (`Sau MVP`)
1. **Sơ đồ thông minh (SmartArt):** Bấm **Chèn → Sơ đồ** → chọn 1 trong 4 nhóm: *Quy trình (Process)*, *Lưu đồ (Flowchart)*, *Sơ đồ tổ chức (Org Chart)*, *Dòng thời gian (Timeline)*.
   - Người dùng chỉnh sửa nhanh bằng **khung danh sách cây (Text Pane)** bên cạnh: nhấn `Enter` thêm bước, `Tab` thụt cấp nhánh con → sơ đồ tự tính lại vị trí, kích thước node và dây nối đồng bộ theo Theme của `SLIDE_MASTER`.
   - Có nút **Chuyển thành Hình khối rời (Convert to Shapes)** để tách thành các `shape` + `connector` chỉnh sửa tự do từng chi tiết.
2. **Đường nối dính thông minh (Sticky Connectors):**
   - Chọn công cụ **Đường nối** (*Thẳng, Gấp khúc vuông góc — Orthogonal, Cong — Curved*).
   - Khi rê đầu dây lại gần bất kỳ đối tượng nào, hiện 4–8 **điểm neo (anchor points)** ở các cạnh (Trên, Dưới, Trái, Phải). Thả chuột vào điểm neo để dính chặt (`from.elementId`, `to.elementId`).
   - Khi kéo di chuyển, xoay hoặc đổi cỡ đối tượng được nối, hệ thống tự động tính lại đường đi dây nối ngay trong frame hiện tại (`SlideDisplayList`) để không bị đứt rời.

### Luồng 6.8 — Phép toán hình học Boolean & Vẽ tay (`Sau MVP`)
1. **Phép toán Boolean trên Hình khối:**
   - Chọn `≥ 2` hình khối (`type = "shape"`) → bấm menu **Hình dạng → Hợp nhất hình (Merge Shapes)** → chọn 1 trong 4 phép toán:
     - **Hợp (Union):** Gộp toàn bộ diện tích thành 1 hình duy nhất.
     - **Trừ (Subtract):** Lấy hình chọn đầu tiên cắt bỏ phần giao với các hình sau.
     - **Giao (Intersect):** Chỉ giữ lại phần chồng lấn chung của các hình.
     - **Loại trừ (Exclude):** Giữ phần không chồng lấn, đục rỗng phần giao nhau.
   - Kết quả thay thế các hình cũ bằng **1 dòng `ELEMENT (type = "shape", shapeKind = "custom_path")`** giữ style màu nền/viền của hình gốc đầu tiên (ghi vào 1 bước Undo để `Ctrl + Z` khôi phục nguyên các hình ban đầu).
2. **Vẽ tay (Freeform / Pen Tool):**
   - Bấm **Chèn → Vẽ đường cong (Pen)** → click đặt điểm gấp khúc hoặc click-kéo để tạo tay cầm đường cong Bézier; double-click hoặc `Enter` để kết thúc (click vào điểm đầu để đóng kín hình).
   - Chọn hình `custom_path` → bấm **Sửa điểm neo (Edit Points)** để kéo từng đỉnh hoặc tay cầm cong.

### Luồng 6.9 — Chỉnh sửa ảnh nâng cao (`Sau MVP`)
1. **Mask hình dạng (Crop to Shape):** Chọn ảnh → bấm **Cắt theo hình** → chọn mẫu (*Hình tròn, Bo góc, Lục giác, Mũi tên, Ngôi sao* hoặc `custom_path`). Lưu vào `content.maskShape`, **không cắt hủy file ảnh gốc trong `ASSET`**, người dùng có thể đổi hình mask hoặc kéo chỉnh vùng lấy ảnh (pan/zoom bên trong mask) bất cứ lúc nào.
2. **Bộ lọc màu không phá hủy (Non-destructive Filters):** Thanh trượt *Độ sáng, Tương phản, Độ bão hòa, Làm mờ, Đen trắng / Tông màu Theme (Duotone)*. Áp dụng lúc render (shader trên màn hình / rasterize vùng ảnh khi xuất PDF), có nút **Đặt lại ảnh gốc** 1 click.
3. **Tách nền ảnh (Remove Background):**
   - Bấm **Tách nền** → hệ thống chạy mô hình phân đoạn nền cục bộ (ONNX/Rust hoặc gọi tác vụ AI ở Chức năng 10 nếu bật) sinh ra ảnh PNG nền trong suốt lưu vào bảng `ASSET` mới (`processedAssetId`), đồng thời vẫn giữ nguyên `asset_id` gốc để người dùng bật/tắt tách nền hoặc `Ctrl + Z` hoàn tác.

---

## 4. Bảng tra nhanh CRUD (Thao tác ↔ Bảng & Cột bị thay đổi)

| Thao tác người dùng | Bảng bị tác động | Lệnh SQL tương đương |
| :--- | :--- | :--- |
| **Thêm/sửa/xóa Guide hoặc bật Lưới** | `DECK` (hoặc `SLIDE_MASTER`) | `UPDATE DECK SET editor_guides = ? WHERE id = ?` |
| **Hút màu & áp dụng màu** | `ELEMENT` | `UPDATE ELEMENT SET content = json_set(content, '$.fill', '#...') WHERE id = ?` |
| **Thay thế tất cả (`Ctrl + H`)** | `ELEMENT`, `SLIDE` | `BEGIN; UPDATE ELEMENT SET content = ? WHERE id IN (...); UPDATE SLIDE SET notes = ? WHERE id IN (...); COMMIT;` *(1 bước Undo)* |
| **Gắn/gỡ Siêu liên kết** | `ELEMENT` | `UPDATE ELEMENT SET content = json_set(content, '$.action', ?) WHERE id = ?` |
| **Chèn/sửa Code Block hoặc Công thức Toán** | `ELEMENT` | `INSERT INTO ELEMENT (slide_id, type, content, ...) VALUES (?, 'code'|'math', ?, ...)` |
| **Chèn/sửa Sơ đồ hoặc Đường nối dính** | `ELEMENT` | `INSERT INTO ELEMENT (slide_id, type, content, ...) VALUES (?, 'diagram'|'connector', ?, ...)` |
| **Thực hiện phép Boolean (Union/Subtract...)** | `ELEMENT` | `BEGIN; DELETE FROM ELEMENT WHERE id IN (old_ids); INSERT INTO ELEMENT (type='shape', content=custom_path); COMMIT;` *(1 bước Undo)* |
| **Áp dụng Mask / Bộ lọc màu ảnh** | `ELEMENT` | `UPDATE ELEMENT SET content = json_merge(content, ?) WHERE id = ?` *(không sửa `ASSET` gốc)* |
| **Tách nền ảnh** | `ASSET`, `ELEMENT` | `INSERT OR IGNORE INTO ASSET (id, data) VALUES (sha256_cutout, ?); UPDATE ELEMENT SET content = json_set(content, '$.bgRemoval', ?) WHERE id = ?` |

---

## 5. Các tình huống biên cần xử lý (Edge Cases)

| Tình huống | Cách hệ thống xử lý đúng |
| :--- | :--- |
| **Xóa 1 hình đang có Đường nối dính (Sticky Connector) gắn vào** | Không làm crash hoặc xóa ngầm dây nối; tự động **tháo neo** đầu dây đó chuyển về tọa độ tĩnh `(x, y)` hiện tại (`from.elementId = null`) để người dùng dễ kéo nối sang hình khác. |
| **Đổi vị trí hoặc xóa Slide đích của Siêu liên kết nội bộ** | Vì liên kết lưu theo `targetSlideId` (không lưu số trang), việc kéo đổi thứ tự slide **không bao giờ làm sai đích**. Nếu slide đích bị xóa, hiện cảnh báo nhẹ *"Liên kết đích đã bị xóa"* trên Inspector thay vì nhảy lỗi khi chiếu. |
| **Phép Boolean giữa 2 hình không giao nhau** | • `Union` / `Exclude`: tạo thành 1 `custom_path` gồm 2 sub-path rời nhau hợp lệ.<br>• `Intersect`: kết quả rỗng → hủy lệnh và hiện thông báo *"Hai hình không có vùng giao nhau"* thay vì xóa mất cả 2 hình. |
| **Thay thế tất cả (`Ctrl + H`) trên đoạn văn có nhiều màu/font khác nhau** | Thay thế chuỗi ngay bên trong từng `run` (hoặc gộp biên ranh giới run khi từ khóa bắc ngang 2 run) nhưng **giữ nguyên định dạng** của ký tự đầu tiên trong đoạn khớp; toàn bộ thao tác hoàn tác trọn vẹn chỉ bằng **1 lần `Ctrl + Z`**. |
| **Gõ công thức LaTeX sai cú pháp hoặc quá sâu (lồng 50 tầng phân số)** | Parser giới hạn độ sâu đệ quy (VD: tối đa 16 tầng) và chạy có timeout ngắn; khi lỗi cú pháp vẫn giữ nguyên công thức hợp lệ trước đó trên slide và hiện dòng báo lỗi ngay dưới ô nhập LaTeX. |
| **Áp dụng Mask/Filter hoặc Tách nền trên ảnh dung lượng lớn (4K)** | Hiển thị bản preview đã giảm độ phân giải tạm khi kéo thanh trượt (đảm bảo khung hình tương tác `p95 ≤ 16.7ms` trên cấu hình tham chiếu), chỉ render độ phân giải đích khi thả chuột hoặc khi xuất PDF/`.pptx`. |
| **Mở liên kết URL ngoài khi đang trình chiếu** | Chỉ cho phép scheme an toàn (`http://`, `https://`, `mailto:`); chặn `file://`, `javascript:` và hiện xác nhận ngắn nếu URL trỏ tới domain lạ để tránh rủi ro bảo mật. |
| **Nhóm lồng nhau (`parent_id`) chứa Connector nối ra hình ngoài nhóm** | Tính điểm neo theo `world_transform = parent_world × local_transform` chuẩn của `TECHNICAL.md` Mục 5; khi di chuyển hoặc xoay nhóm cha, đầu dây nối vẫn bám chính xác mép hình con. |

---

## 6. Ghi chú kỹ thuật ngắn cho Dev

- **Lệnh CRUD & Undo:** Toàn bộ thao tác ở Chức năng 6 đều đi qua Command Bus tại `crates/engine/src/cmd/` (`InsertMath`, `UpdateCodeBlock`, `ApplyBooleanOp`, `BatchReplaceText`, `UpdateImageEffects`, `SetHyperlink`, `AttachConnector`, `UpdateGuides`).
- **Thư viện Rust gợi ý (cần kiểm chứng PoC ở Sau MVP):**
  - Syntax highlight cho Code Block: `syntect` hoặc `tree-sitter-highlight` (thuần Rust, xuất thẳng span màu vào `cosmic-text`).
  - Phép toán Boolean trên 2D path: `lyon_geom` + thuật toán boolean polygon/Bézier (`i_overlay` hoặc `kurbo` + clipper thuần Rust).
  - LaTeX → Layout vector: parser LaTeX thuần Rust (VD: `rex` / `typst-math` adapter) xuất glyph & đường kẻ trực tiếp vào `SlideDisplayList` để đảm bảo sai lệch Màn hình ↔ PDF `< 2px` logic.
  - Tương thích `.pptx` (OOXML): tuân thủ `PackageRelGraph` (`TECHNICAL.md`, Mục 6) — xuất liên kết qua `a:hlinkClick` + `*.xml.rels`, đường nối qua `p:cxnSp`, hình tùy biến qua `a:custGeom`; với phần tử không ánh xạ trực tiếp được sang OOXML (VD: bộ lọc Duotone đặc thù hoặc macro LaTeX lạ), báo giới hạn rõ ràng trước khi lưu bản tương thích thay vì âm thầm làm phẳng mất khả năng sửa.
- **Mục tiêu hiệu năng đo được (SLO tham chiếu):**
  - Kéo node có `≤ 10` đường nối dính hoặc kéo thanh trượt bộ lọc ảnh: `p95 ≤ 16.7ms` trên slide tham chiếu (cấu hình chuẩn tại `TECHNICAL.md`, Mục 9).
  - `Ctrl + H` tìm kiếm toàn bài 50 slide tham chiếu: `p95 ≤ 50ms`.
  - Render lại công thức LaTeX / tô màu khối Code `≤ 100 dòng`: `p95 ≤ 30ms`.

---

## 7. Checklist nghiệm thu Chức năng 6

- [ ] **(MVP-ext)** Bật/tắt Thước kẻ, Lưới, kéo tạo/xóa Guide cố định; kéo đối tượng bắt dính mượt vào Guide và Lưới.
- [ ] **(MVP-ext)** Hút màu Eyedropper lấy đúng mã `#HEX` từ ảnh/shape trên slide (cả Native và WASM fallback).
- [ ] **(MVP-ext)** Tìm & Thay thế (`Ctrl + H`) tìm đúng tiếng Việt có dấu trên Văn bản, Hình khối, Bảng, Code Block và Ghi chú; *Thay thế tất cả* hoàn tác trọn vẹn bằng 1 lần `Ctrl + Z`.
- [ ] **(MVP-ext)** Gắn Hyperlink URL & nhảy Slide nội bộ (`targetSlideId`) hoạt động đúng khi trình chiếu; đổi thứ tự slide không làm hỏng liên kết.
- [ ] **(MVP-ext)** Chèn Code Block chọn được ngôn ngữ, số dòng, highlight dòng trọng tâm; xuất PDF và `.pptx` giữ nguyên màu cú pháp.
- [ ] **(Sau MVP)** Nhập công thức LaTeX hiển thị sắc nét trên màn hình và PDF (`< 2px` sai lệch), không vỡ chữ khi phóng to.
- [ ] **(Sau MVP)** Tạo SmartArt (Process/Flowchart/Org Chart/Timeline) sửa qua danh sách cây tự dàn trang; Đường nối dính tự chạy theo khi kéo hoặc xoay đối tượng (kể cả trong nhóm lồng nhau `parent_id`).
- [ ] **(Sau MVP)** Thực hiện đủ 4 phép Boolean (Union/Subtract/Intersect/Exclude) và vẽ tay Pen/Freeform; `Ctrl + Z` khôi phục nguyên các hình gốc.
- [ ] **(Sau MVP)** Cắt ảnh theo Mask hình dạng, chỉnh bộ lọc màu không phá hủy ảnh gốc và Tách nền lưu asset mới an toàn với Undo/Redo GC.
