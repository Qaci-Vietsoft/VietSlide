# Chức năng 2: Văn bản, Ảnh, Hình, Bảng & Biểu đồ trên Slide

> **Phạm vi:** Thêm, chỉnh sửa, di chuyển, xoay, thay đổi kích thước, căn chỉnh, nhóm và sắp xếp thứ tự hiển thị của các đối tượng trên slide.

---

## 1. Tổng quan chức năng

Chức năng 2 là phần người dùng thao tác nhiều nhất khi làm bài thuyết trình:
- **Chèn & chỉnh sửa 5 loại đối tượng nội dung:** Văn bản, Ảnh, Hình khối, Bảng và Biểu đồ.
- **Sắp xếp & trình bày trực quan trên trang:** Chọn đơn/nhiều đối tượng, kéo thả di chuyển (có đường căn tự động), phóng to/thu nhỏ, xoay góc, căn chỉnh thẳng hàng, nhóm thành cụm và đưa lên trên/xuống dưới lớp hiển thị.

---

## 2. Bản chất dữ liệu (2 bảng `ELEMENT` & `ASSET`)

Thay vì tạo 5 bảng riêng biệt gây rối khi kéo thả/xoay/sắp xếp lớp, **cả 5 loại đối tượng đều lưu chung trong bảng `ELEMENT`** (thuộc quan hệ `SLIDE 1 – N ELEMENT`):

- **Các cột hình học dùng chung (đối tượng nào cũng có):**
  - `id` (PK), `slide_id` (FK), `parent_id` *(FK tự tham chiếu tới `ELEMENT` có `type = "group"` để hỗ trợ **nhóm lồng nhau**, mặc định `null`)*
  - `type` (`"group" | "text" | "image" | "shape" | "table" | "chart"`)
  - `local_transform` affine là dữ liệu transform chuẩn; geometry width/height là kích thước nội tại. `x`, `y` *(giá trị UI suy ra: vị trí trên khung chuẩn `1920 × 1080`, hoặc **tọa độ tương đối** trong không gian của nhóm cha nếu nằm trong `group`)*, `w`, `h` *(rộng, cao)*, `rotation` *(góc xoay `0°–360°`)*
  - `z_index` *(thứ tự nằm trên/dưới trong cùng cấp cha)*, `opacity` *(độ mờ `0..1`)*
- **Cột dữ liệu riêng (`content` JSON + `asset_id` FK sang `ASSET`):**

```json
// 1. Văn bản (type = "text")
{ "paragraphs": [ { "level": 0, "align": "left", "runs": [ { "text": "Doanh thu Q4", "bold": true, "size": 36, "color": "THEME_PRIMARY" } ] } ] }

// 2. Ảnh (type = "image", asset_id = "sha256_abc...")
{ "fit": "cover", "borderRadius": 12, "borderColor": "#E5E7EB", "borderWidth": 2, "crop": null }

// 3. Hình khối (type = "shape")
{ "shapeKind": "arrow_right", "fill": "#2563EB", "stroke": "#1E3A8A", "strokeWidth": 2, "shadow": true, "text": "Bước 2" }

// 4. Bảng (type = "table")
{ "rows": 3, "cols": 3, "headerRow": true, "colWidths": [300, 300, 300], "cells": [ { "r": 0, "c": 0, "text": "Quý", "bg": "#1E3A8A" } ] }

// 5. Biểu đồ (type = "chart")
{ "chartKind": "bar", "title": "Tăng trưởng 2026", "showLegend": true, "labels": ["Q1", "Q2", "Q3"], "series": [ { "name": "Doanh thu", "values": [120, 180, 240] } ] }
```

---

## 3. Luồng sử dụng chi tiết

### Luồng 2.1 — Thêm & Chỉnh sửa 5 loại đối tượng

| Loại đối tượng | Người dùng bấm gì để Thêm? | Người dùng Chỉnh sửa được gì? | Cập nhật Model trong RAM thế nào? |
| :--- | :--- | :--- | :--- |
| **1. Văn bản (Text)** | Bấm nút **Chèn → Hộp văn bản** rồi click/kéo khung (hoặc bấm trực tiếp vào ô mẫu có sẵn từ Layout). | Gõ tiếng Việt mượt (Telex/VNI qua UniKey/EVKey); chỉnh font, cỡ chữ, đậm/nghiêng/gạch chân/gạch ngang, màu chữ, màu nền chữ, căn lề, khoảng cách dòng, danh sách gạch đầu dòng/đánh số (bấm `Tab` nhảy Cấp 1→9). | `INSERT` vào `ELEMENT (type = 'text')`; mỗi thay đổi text đã commit cập nhật `ELEMENT.content` và revision ngay; lịch sử Undo được gộp riêng theo `TECHNICAL.md`, Mục 4. |
| **2. Ảnh (Image)** | Bấm **Chèn → Ảnh từ máy** (`PNG`, `JPG`, `WebP`, `SVG`). | Phóng to/thu nhỏ giữ tỉ lệ, cắt ảnh (crop cơ bản), bo góc, thêm viền, chỉnh độ mờ (`opacity`), hoặc bấm **Thay ảnh** (giữ nguyên vị trí cũ). | Lưu file gốc vào bảng `ASSET` theo mã băm SHA-256 → `INSERT` vào `ELEMENT (type = 'image', asset_id = ...)`. |
| **3. Hình khối (Shape)** | Bấm **Chèn → Hình** → chọn mẫu (*Chữ nhật, Bo góc, Tròn, Tam giác, Mũi tên, Ngôi sao, Khung thoại, Đường thẳng/Mũi tên nối*) rồi kéo vẽ trên trang. | Đổi màu nền (`fill`), màu/độ dày viền (`stroke`), bật đổ bóng (`shadow`); **double-click vào hình để gõ chữ** căn giữa ngay bên trong. | `INSERT` vào `ELEMENT (type = 'shape')`; sửa màu/chữ cập nhật `ELEMENT.content`. |
| **4. Bảng (Table)** | Bấm **Chèn → Bảng** → quét chọn kích thước `N × M` (VD: `4 × 3`). | Click từng ô gõ chữ; kéo đường chia cột để chỉnh độ rộng; chuột phải thêm/xóa hàng & cột, gộp/tách ô cơ bản, tô màu ô/viền, bật kiểu dòng tiêu đề (`headerRow`). | `INSERT` vào `ELEMENT (type = 'table')`; mọi thao tác ô/hàng/cột cập nhật `ELEMENT.content`. |
| **5. Biểu đồ (Chart)** | Bấm **Chèn → Biểu đồ** → chọn 1 trong 4 dạng: **Cột (Bar/Column)**, **Đường (Line)**, **Tròn (Pie/Donut)**, **Miền (Area)**. | Bấm nút **Sửa dữ liệu** để mở bảng số liệu trực quan → sửa tên cột/nhập số mới là biểu đồ tự vẽ lại ngay lập tức; bật/tắt tiêu đề, chú thích (legend), đổi màu theo Theme. | `INSERT` vào `ELEMENT (type = 'chart')`; sửa số liệu cập nhật `ELEMENT.content`. |

---

### Luồng 2.2 — 6 thao tác sắp xếp đối tượng trên trang (Canvas)

| Thao tác | Cách người dùng thao tác | Hệ thống xử lý & Kết quả |
| :--- | :--- | :--- |
| **1. Chọn đơn & Chọn nhiều** | Click chọn 1 đối tượng; giữ `Shift + Click` hoặc kéo chuột khoanh 1 hình chữ nhật bao quanh để chọn nhiều đối tượng cùng lúc. | Hiện khung viền xanh quanh vùng chọn kèm 8 chấm kéo cỡ và 1 chấm tròn xoay ở phía trên. |
| **2. Di chuyển + Căn gióng tự động** | Bấm giữ thân đối tượng rồi kéo đến vị trí mới (hoặc bấm phím mũi tên `← ↑ → ↓` nhích từng chút). | Tự động hiện **đường kẻ gióng (Snap Guides)** khi mép hoặc tâm hình thẳng hàng với khung slide hoặc hình khác trong khoảng `±6 UI points` (độc lập zoom slide; quy đổi pointer/đối tượng về cùng hệ tọa độ màn hình egui). Thả chuột mới lưu vị trí mới (`x, y`). |
| **3. Thay đổi kích thước (Resize)** | Kéo 1 trong 8 chấm vuông ở 4 góc và 4 cạnh. | Kéo góc mặc định giữ tỉ lệ với Ảnh; giữ `Shift` để khóa tỉ lệ với mọi hình; giữ `Alt` để phóng to/thu nhỏ đối xứng từ tâm. |
| **4. Xoay (Rotate)** | Kéo chấm tròn phía trên khung chọn (hoặc nhập góc trực tiếp trên thanh thuộc tính). | Xoay mượt quanh tâm đối tượng; giữ `Shift` sẽ bắt dính theo từng nấc `15°` (`0°, 15°, 30°... 90°`). |
| **5. Căn chỉnh & Chia đều (Align / Distribute)** | Bấm menu **Sắp xếp → Căn chỉnh** (*Trái, Giữa ngang, Phải, Trên, Giữa dọc, Dưới*) hoặc **Phân bổ đều** (*Ngang / Dọc*). | • Chọn **1 đối tượng:** căn theo khung Slide.<br>• Chọn **≥ 2 đối tượng:** căn thẳng hàng theo khung bao chung.<br>• Chọn **≥ 3 đối tượng:** chia đều khoảng cách giữa các hình. |
| **6. Nhóm (Group) & Thứ tự trên/dưới (Z-Order)** | • **Nhóm:** Chọn ≥ 2 hình → `Ctrl + G` (*Bỏ nhóm:* `Ctrl + Shift + G`).<br>• **Thứ tự lớp:** Chuột phải → *Lên trên cùng / Lên 1 lớp / Xuống 1 lớp / Xuống dưới cùng*. | • **Nhóm (hỗ trợ nhóm lồng nhau):** Tạo 1 `ELEMENT (type = 'group')` làm cha và gán `parent_id` của các phần tử con trỏ vào nó (quy đổi tọa độ con sang tương đối theo nhóm) → di chuyển, resize, xoay cả cụm đồng bộ.<br>• **Thứ tự lớp:** Đổi giá trị `z_index` để quyết định hình nào đè lên trên hình nào (VD: đẩy ảnh nền xuống dưới cùng để chữ nổi lên). |

*(Ngoài ra hỗ trợ đầy đủ thao tác nhanh: **Sao chép `Ctrl + C`**, **Dán `Ctrl + V`**, **Nhân bản `Ctrl + D`**, **Xóa `Delete`**, **Hoàn tác `Ctrl + Z`**, **Làm lại `Ctrl + Y`**).*

---

## 4. Bảng tra nhanh CRUD (Nút bấm ↔ Bảng & Cột bị thay đổi)

| Thao tác người dùng | Bảng bị tác động | Lệnh SQL tương đương |
| :--- | :--- | :--- |
| **Chèn Văn bản / Hình / Bảng / Biểu đồ** | `ELEMENT` | `INSERT INTO ELEMENT (slide_id, type, x, y, w, h, z_index, content) VALUES (...)` |
| **Chèn Ảnh** | `ASSET`, `ELEMENT` | `INSERT OR IGNORE INTO ASSET (id, data)` + `INSERT INTO ELEMENT (..., asset_id)` |
| **Sửa chữ / ô bảng / số liệu biểu đồ / màu hình** | `ELEMENT` | `UPDATE ELEMENT SET content = ... WHERE id = ?` |
| **Kéo di chuyển / Đổi cỡ / Xoay** | `ELEMENT` | `UPDATE ELEMENT SET local_transform = ? WHERE id = ?; nếu resize nội dung thì cập nhật geometry cùng giao dịch` |
| **Căn chỉnh / Phân bổ nhiều hình** | `ELEMENT` | `cập nhật local_transform riêng cho từng ID trong một giao dịch` *(gom vào 1 bước Undo)* |
| **Nhóm / Bỏ nhóm** | `ELEMENT` | `INSERT` dòng `type = 'group'` + `UPDATE ELEMENT SET parent_id = group.id, local_transform = inverse(group_world) × old_world` *(Bỏ nhóm: tính `new_local = inverse(new_parent_world) × old_world`, gán `parent_id = cha của group` và `DELETE` dòng `group`)* |
| **Đưa lên trên / Xuống dưới lớp** | `ELEMENT` | `UPDATE ELEMENT SET z_index = ? WHERE id = ?` *(chuẩn hóa lại dãy `z_index`)* |
| **Xóa đối tượng** | `ELEMENT` | `DELETE FROM ELEMENT WHERE id IN (...)` |

---

## 5. Các tình huống biên cần xử lý (Edge Cases)

| Tình huống | Cách hệ thống xử lý đúng |
| :--- | :--- |
| **Kéo chuột di chuyển mất 2 giây (120 khung hình)** | Trong lúc đang giữ chuột chỉ vẽ preview 60fps; **chỉ khi thả chuột** mới ghi đúng **1 dòng** vào `undoStack` → bấm `Ctrl + Z` 1 lần là hình nhảy thẳng về chỗ cũ (không phải bấm 120 lần). |
| **Chèn cùng 1 ảnh vào 10 trang khác nhau** | Bảng `ASSET` dùng mã băm **SHA-256** làm khóa chính → file ảnh chỉ lưu **1 lần duy nhất**, 10 dòng `ELEMENT` cùng trỏ về `asset_id` đó (tránh phình file `.pptx`). |
| **Gõ tiếng Việt (Telex/VNI) bằng UniKey / EVKey** | Không bị mất chữ cái cuối, không bị nhảy dấu hoặc nhân đôi ký tự khi gõ nhanh trong hộp văn bản, trong hình khối hoặc trong ô bảng. |
| **Gộp 2 ô bảng mà cả 2 ô đều đang có chữ** | Ghép nối nội dung các ô lại (ngăn cách bằng dấu cách/xuống dòng), **không tự ý xóa mất chữ** ở ô thứ 2. |
| **Dữ liệu biểu đồ có ô trống hoặc chữ không phải số** | Ô trống lưu `null`, không tự đổi thành 0: Line/Area ngắt đoạn tại điểm thiếu; Bar/Column không vẽ cột; Pie/Donut bỏ lát thiếu hoặc bằng 0. Số 0 vẫn là số hợp lệ. Ô có chữ không phải số bị từ chối, giữ giá trị hợp lệ trước và hiển thị lỗi tại ô; không commit dữ liệu sai. |
| **Nhóm nhiều hình rồi xoay hoặc thu nhỏ cả nhóm** | Biến đổi tọa độ và kích thước tương đối của từng hình con theo khung bao của nhóm; khi Bỏ nhóm (`Ctrl + Shift + G`) mọi hình giữ nguyên đúng vị trí/góc xoay hiện tại. |

---

## 6. Ghi chú kỹ thuật ngắn cho Dev

- **Dữ liệu & Lệnh CRUD:** Định nghĩa `Element` và `Asset` tại `crates/model`; các lệnh `InsertElement`, `UpdateElementContent`, `UpdateTransform`, `AlignElements`, `GroupElements`, `ReorderZIndex`, `DeleteElements` nằm tại `crates/engine/src/cmd/`.
- **Hiển thị & Tiếng Việt:** `crates/text` (`cosmic-text` + `egui::Event::Ime`) xử lý chữ tiếng Việt; `crates/render` vẽ vector shape (`lyon`), bảng và 4 loại biểu đồ; `crates/pptx` đọc/ghi chuẩn OOXML (`p:sp`, `p:pic`, `p:graphicFrame` cho bảng/biểu đồ).

---

## 7. Checklist nghiệm thu Chức năng 2

- [ ] Chèn và sửa mượt đủ 5 loại: Văn bản (gõ được Telex/VNI không lỗi dấu), Ảnh, Hình khối (gõ được chữ trong hình), Bảng (thêm/xóa hàng-cột, kéo rộng cột, gộp ô), Biểu đồ (đổi số liệu cập nhật ngay 4 loại Bar/Line/Pie/Area).
- [ ] Chọn đơn, chọn nhiều (`Shift+Click` & kéo khung), di chuyển có đường gióng Snap Guides, resize 8 điểm (khóa tỉ lệ với `Shift`), xoay góc (nấc `15°` với `Shift`).
- [ ] Căn chỉnh (Align), chia đều khoảng cách (Distribute), Nhóm / Bỏ nhóm (`Ctrl+G` / `Ctrl+Shift+G`), và sắp xếp thứ tự trên/dưới (`z_index`) hoạt động chính xác.
- [ ] Sao chép, dán, nhân bản, xóa và Hoàn tác (`Ctrl + Z` / `Ctrl + Y`) 1 bước cho mọi thao tác kéo thả hoặc căn chỉnh nhiều hình.
- [ ] Lưu ra `.pptx` rồi mở lại giữ nguyên đủ 5 loại đối tượng, vị trí, kích thước, góc xoay và thứ tự lớp.

## Quy tắc transform nhóm

`local_transform` affine 2D (6 hệ số) là dữ liệu chuẩn; thông số x/y/w/h/rotation phục vụ UI, không được dùng để loại bỏ shear. Group/ungroup phải giữ world transform; cấm chu kỳ, parent khác slide và ma trận cha không khả nghịch. Z-order áp dụng giữa các phần tử cùng cha. Renderer, PDF và hit-test dùng cùng ma trận. Kiểm chứng nhóm lồng ≥ 3 tầng, xoay + scale không đều, group/ungroup + Undo/Redo không đổi hình hiển thị. Trường hợp affine không xuất được sang OOXML phải báo giới hạn theo `TECHNICAL.md`, Mục 5, không âm thầm làm phẳng.

## Hợp đồng dữ liệu nội dung trước khi triển khai đầy đủ

JSON ở trên chỉ là ví dụ rút gọn, không phải schema để deserialize tùy ý. Rust model phải dùng enum phân loại rõ và serde versioned; chốt schema chi tiết trong change M2 trước khi code bảng/biểu đồ đầy đủ:
- TextData: paragraphs có id, level (0..8), alignment, line spacing, list style; runs có text và RunStyle. Thuộc tính style dùng Inherit hoặc Explicit; màu/font có thể là ThemeToken. Chỉ số cursor phải ánh xạ byte/grapheme, không cắt chuỗi UTF-8 tùy ý.
- ImageData: asset_id tham chiếu asset tồn tại; crop chuẩn hóa trong [0,1] với vùng dương; fit, border và opacity có validator.
- ShapeData: shape preset, fill/stroke và inner_text dùng TextData (không dùng chuỗi riêng làm mất rich text).
- TableData: row/column sizes hữu hạn và dương; Cell có TextData, style, row_span/col_span >=1. Ô gộp có một anchor và các ô bị phủ tham chiếu anchor; vùng gộp không chồng lấn, trong biên. Gộp nối nội dung theo hàng rồi cột, ngăn bằng xuống dòng; tách giữ nội dung ở anchor, các ô khác rỗng; Undo khôi phục nguyên trạng.
- ChartData: loại Bar/Column/Line/Pie/Donut/Area, labels và series có id, name, values: Vec<Option<f64>>. Số phần tử bằng labels; cấm NaN/Infinity. Bar/Line/Area nhận âm; Pie/Donut chỉ một series và giá trị không âm, tổng dương mới vẽ, tổng 0 hiện trạng thái không có dữ liệu.
- Giới hạn đầu vào của từng payload, trường bắt buộc, giá trị mặc định và migration phải có test trong change M2; không coi ví dụ JSON hiện tại là hợp đồng hoàn chỉnh. Phase 0 chỉ kiểm chứng subset Text/Image/Rectangle được ghi trong change riêng.

Snap được tính trong hệ UI points, ở ngưỡng <=6; sai số bằng nhau chọn đường gần nhất, rồi slide guide trước object guide, rồi ID ổn định. Tắt snap bằng modifier phải được chốt trong change canvas đầy đủ. Luồng tổng quát tuân theo quy tắc này.
