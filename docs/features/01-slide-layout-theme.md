# Chức năng 1: Slide, Bố cục & Mẫu chủ đề

> **Phạm vi:** Màn hình khởi đầu & **Thư viện mẫu (Template Gallery)**, quản lý slide, **Slide Master (Trang gốc)**, **Bố cục có sẵn (Layouts)** và **Mẫu chủ đề (Themes)**.

---

## 1. Tổng quan chức năng

Chức năng 1 giúp người tạo bài thuyết trình:
- Khởi tạo nhanh bài trình bày mới từ **Bản trình bày trống (`+`)** hoặc chọn từ **Thư viện mẫu (Template Gallery)** giống Google Slides.
- Tạo mới, nhân bản, sắp xếp, ẩn hoặc xóa các trang slide trong bài.
- Chọn nhanh **Bố cục có sẵn** (Trang bìa, Chia 2 cột, Ảnh + Chú thích...) để điền chữ và ảnh vào đúng vị trí mà không cần tự căn khung từ đầu.
- Chọn **Mẫu chủ đề (Theme)** để đổi toàn bộ màu sắc và kiểu chữ tiếng Việt chỉ với 1 cú bấm chuột.
- Chỉnh **Trang gốc (Slide Master)** 1 lần (logo, chân trang, số trang, nền mặc định) để tự động áp dụng cho toàn bộ bài thuyết trình.

---

## 2. Phân biệt 5 khái niệm cốt lõi

| Khái niệm | Nó là gì? | Ví dụ dễ nhớ | Phạm vi ảnh hưởng |
| :--- | :--- | :--- | :--- |
| **Thư viện mẫu (Template)** | Cả 1 bài thuyết trình mẫu đã thiết kế sẵn nhiều trang kèm chữ/ảnh gợi ý. | Chọn mẫu *"Ý tưởng lớn"*, *"Album ảnh"*, *"Danh mục đầu tư"* lúc tạo bài mới. | Dùng lúc bấm **"Bắt đầu bản trình bày mới"** để tạo bản sao và sửa lại nội dung. |
| **Mẫu chủ đề (Theme)** | Bộ màu sắc + cặp font chữ chuẩn đi kèm nhau. | Chọn chủ đề *"Doanh nghiệp Xanh"* → tiêu đề dùng font `Be Vietnam Pro`, màu xanh navy. | Toàn bộ bài thuyết trình. |
| **Trang gốc (Slide Master)** | Trang mẫu đứng sau lưng mọi slide; chứa phần lặp lại cố định. | Đặt logo công ty ở góc trên bên phải và số trang ở góc dưới. | Toàn bộ slide dùng chung Master đó. |
| **Bố cục có sẵn (Slide Layout)** | Khung sườn sắp xếp sẵn vị trí các ô chữ, ô ảnh trên 1 trang. | Layout *"Chia 2 cột"* có sẵn 1 ô Tiêu đề ở trên và 2 ô Nội dung trái/phải. | Những slide chọn bố cục này. |
| **Trang trình chiếu (Slide)** | Từng trang nội dung cụ thể mà người xem sẽ nhìn thấy. | Trang 1 ghi *"Báo cáo Quý 4"*, Trang 2 chứa biểu đồ doanh thu. | Chỉ riêng trang đó. |

**Quy tắc ưu tiên khi có chỉnh sửa chồng lên nhau:**  
`Chỉnh tay trên từng Slide` **>** `Bố cục (Layout)` **>** `Trang gốc (Slide Master)` **>** `Mẫu chủ đề (Theme)`

*(Nghĩa là: nếu người dùng tự tô màu đỏ cho riêng Trang 3, thì dù đổi nền trên Trang gốc hay đổi Mẫu chủ đề, nền Trang 3 vẫn giữ màu đỏ đã chỉnh tay).*

> **Mẹo phân biệt nhanh Template vs Theme:** **Template (Thư viện mẫu)** là *cả bài nhiều trang dựng sẵn* chọn lúc bắt đầu tạo file; còn **Theme (Mẫu chủ đề)** là *bộ màu + font* để đổi phong cách khi đang sửa bài.

---

## 3. Luồng sử dụng chi tiết

### Luồng 1.0 — Bắt đầu bản trình bày mới & Thư viện mẫu (Màn hình khởi đầu)

Bố cục màn hình khi vừa mở **VietSlide** (theo phong cách Google Slides):
- **Hàng trên (*Bắt đầu bản trình bày mới*):** Thẻ **`+ Bản trình bày trống`**, dải các mẫu nổi bật (*Ý tưởng lớn / Pitch Deck*, *Báo cáo công việc*, *Album ảnh*, *Sự kiện*, *Danh mục đầu tư*, *Sáng tạo*) và nút **`Thư viện mẫu`** ở góc phải để mở rộng xem toàn bộ mẫu theo danh mục.
- **Hàng dưới:** Danh sách **File mở gần đây** + nút **Mở file `.pptx` từ máy**.

| Thao tác giao diện | Engine/Model và đọc file PPTX | Layout/Render và giao diện |
| :--- | :--- | :--- |
| Bấm **`+ Bản trình bày trống`** | Tạo `PresentationDeck` mới với 1 trang bìa trắng mặc định (`CreateBlankDeck`). | Mở ngay màn hình soạn thảo với trang bìa trống. |
| Bấm chọn **1 mẫu trong Thư viện mẫu** | Module PPTX đọc file mẫu `.pptx` có sẵn trong `assets/templates/*.pptx` → Engine nhân bản thành bài mới độc lập (`CreateDeckFromTemplate`), **không làm thay đổi file mẫu gốc**. | Mở màn hình soạn thảo chứa sẵn toàn bộ trang, bố cục, ảnh/chữ gợi ý của mẫu để sửa. |
| Bấm nút **`Thư viện mẫu`** | Mở giao diện xem tất cả mẫu, lọc theo nhóm (*Công việc, Giáo dục, Cá nhân, Album ảnh, Pitch Deck*). | Hiển thị lưới mẫu theo danh mục kèm ảnh xem trước. |
| Bấm **Mở file `.pptx` từ máy** | Module PPTX đọc file `.pptx` người dùng chọn → nạp vào Model. | Hiển thị toàn bộ bài thuyết trình vừa mở để chỉnh sửa. |

---

### Luồng 1.1 — Quản lý danh sách Slide (Thanh bên trái)

| Thao tác | Người dùng bấm gì? | Hệ thống làm gì & Kết quả |
| :--- | :--- | :--- |
| **Thêm slide mới** | Bấm nút **`+ Thêm slide`** (hoặc `Ctrl + M`), có mũi tên nhỏ để chọn bố cục mong muốn. | Chèn 1 trang mới ngay bên dưới trang đang chọn, tự động mở sẵn các ô nhập liệu của bố cục vừa chọn. Nếu bấm thẳng `+` (không mở menu), dùng bố cục của slide đang chọn; nếu chưa có lựa chọn hợp lệ thì dùng *Tiêu đề & Nội dung* của Master chính. |
| **Nhân bản slide** | Chuột phải vào slide → **Nhân bản** (hoặc `Ctrl + D`). | Tạo bản sao y hệt trang đang chọn (bao gồm chữ, ảnh, ghi chú, hiệu ứng) ngay phía dưới. |
| **Xóa slide** | Chọn 1 hoặc nhiều slide → bấm `Delete` (hoặc chuột phải → **Xóa**). | Xóa các slide đã chọn, tự chuyển focus sang slide kế cận. Bấm `Ctrl + Z` để khôi phục lại nguyên vẹn. |
| **Đổi thứ tự slide** | Kéo thả thumbnail slide lên/xuống ở cột bên trái. | Hiện vạch ngang chỉ vị trí sẽ thả; khi thả chuột, cập nhật thứ tự và đánh lại số trang tự động. |
| **Ẩn / Hiện slide** | Chuột phải vào slide → **Ẩn slide** (hoặc bấm lại để **Hiện slide**). | Thumbnail slide bị làm mờ kèm biểu tượng mắt gạch chéo; vẫn sửa được bình thường nhưng **bị bỏ qua khi trình chiếu**. |
| **Đổi tỉ lệ khung hình** | Vào menu **Thiết kế → Kích thước slide** → chọn **`16:9` (Màn hình rộng)** hoặc **`4:3` (Chuẩn cũ)**. | Cập nhật kích thước khung vẽ toàn bộ các trang trong bài. |

---

### Luồng 1.2 — Sử dụng & Đổi Bố cục có sẵn (Slide Layouts)

#### 7 bố cục chuẩn mặc định

| Tên bố cục | Các ô mẫu (Placeholder) có sẵn | Mục đích sử dụng |
| :--- | :--- | :--- |
| **1. Trang bìa (Title Slide)** | Tiêu đề chính (căn giữa lớn) + Tiêu đề phụ | Trang mở đầu bài thuyết trình. |
| **2. Tiêu đề & Nội dung** | Tiêu đề trên cùng + 1 khung nội dung lớn | Bố cục phổ biến nhất cho gạch đầu dòng, bảng, biểu đồ. |
| **3. Hai cột (Two Columns)** | Tiêu đề + 2 khung nội dung song song trái/phải | Trình bày 2 ý lớn hoặc chữ bên trái – ảnh/biểu đồ bên phải. |
| **4. So sánh (Comparison)** | Tiêu đề + 2 tiêu đề nhỏ + 2 khung nội dung | So sánh ưu/nhược điểm, Trước/Sau, Phương án A/B. |
| **5. Tiêu đề phần (Section Header)** | Tiêu đề lớn + mô tả ngắn | Ngăn cách các chương/phần lớn trong bài dài. |
| **6. Ảnh & Chú thích** | Tiêu đề + khung đặt ảnh lớn + khung chú thích | Trình bày hình ảnh sản phẩm, ảnh chụp màn hình. |
| **7. Trang trống (Blank)** | Không có ô mẫu nào | Tự do vẽ hình, chèn ảnh toàn trang theo ý muốn. |

#### Cách luồng Đổi bố cục & Đặt lại bố cục hoạt động
1. **Đổi bố cục cho trang đang có nội dung:**
   - Người dùng bấm **Bố cục (Layout)** → chọn bố cục mới (VD: từ *Tiêu đề & Nội dung* sang *Hai cột*).
   - Hệ thống **không xóa chữ/ảnh cũ**: tự giữ nguyên tiêu đề vào ô Tiêu đề mới, đưa nội dung đang có vào cột trái, và mở thêm cột phải trống để gõ tiếp.
2. **Đặt lại bố cục (Reset Layout):**
   - Khi người dùng lỡ kéo lệch vị trí hoặc đổi sai cỡ chữ các ô mẫu trên 1 trang, bấm **Đặt lại (Reset)**.
   - Toàn bộ các ô mẫu trên trang đó quay về đúng vị trí, kích thước và font chữ chuẩn của Layout (nhưng **vẫn giữ nguyên nội dung chữ/ảnh** bên trong).

---

### Luồng 1.3 — Chỉnh sửa Trang gốc (Slide Master)

```text
[Đang sửa slide]
   │
   ▼ Bấm "Xem -> Trang gốc (Slide Master)"
[Màn hình Master View]
   │  • Phía trên: Trang gốc tổng (Master)
   │  • Phía dưới: Các mẫu Bố cục con (7 Layouts)
   │
   ├─► Đặt Logo / Thanh trang trí / Footer / Số trang / Đổi nền chung
   ├─► Sửa Font & Cỡ chữ mặc định cho Tiêu đề và Nội dung
   │
   ▼ Bấm "Đóng Master View"
[Quay lại chế độ soạn thảo]
   └─► Toàn bộ slide trong bài tự động cập nhật theo Trang gốc mới
```

- **Quy tắc bảo vệ khi soạn thảo bình thường:** Những thứ được đặt trên Slide Master (như logo góc trang, dải màu chân trang, số trang) sẽ **bị khóa click** ở màn hình soạn slide bình thường để tránh người dùng vô tình kéo lệch; muốn sửa thì mở lại **Master View**.
- **Số trang tự động:** Khi bật tùy chọn **Số trang** trên Master, mỗi trang hiển thị đúng số thứ tự hiện tại và tự nhảy lại số nếu kéo đổi vị trí slide.

---

### Luồng 1.4 — Chọn & Đổi Mẫu chủ đề (Theme) và Nền Slide

#### 6 bộ mẫu chủ đề tiếng Việt gợi ý (nhúng sẵn font không lỗi dấu)

| Tên chủ đề | Phong cách | Tông màu chủ đạo | Cặp font tiếng Việt |
| :--- | :--- | :--- | :--- |
| **1. Tối giản Sáng** | Gọn gàng, hiện đại | Nền trắng ngà, chữ than chì, nhấn xanh dương | `Be Vietnam Pro` + `Inter` |
| **2. Công nghệ Đậm** | Nổi bật, trình chiếu hội thảo | Nền xanh đậm, chữ trắng, nhấn xanh ngọc | `Be Vietnam Pro` + `JetBrains Mono` |
| **3. Doanh nghiệp Chuẩn** | Báo cáo công ty, tài chính | Nền trắng, xanh navy + xám bạc | `Roboto` + `Inter` |
| **4. Học thuật Cổ điển** | Luận văn, giảng dạy | Nền kem nhạt, đỏ đô / nâu trầm | `Merriweather` + `Lora` |
| **5. Sáng tạo Năng động** | Pitch deck, marketing | Nền sáng, cam san hô + tím than | `Be Vietnam Pro` + `Roboto` |
| **6. Bảng đen Tối** | Dễ đọc trong phòng tối | Nền xám than `#1E293B`, vàng hổ phách | `Inter` + `Be Vietnam Pro` |

#### Luồng đổi Theme & Nền
1. **Đổi Theme:** Bấm chọn 1 Theme trong danh sách → nền mặc định, bảng màu và font của các slide thuộc Master được chọn đổi theo; mặc định UI chọn Master chính. Áp dụng toàn bài phải chọn rõ tất cả Master. Những đoạn chữ/hình mà người dùng đã tự tô màu riêng trước đó vẫn được tôn trọng giữ nguyên.
2. **Đổi Nền (Background):**
   - Chọn màu đơn sắc, dải chuyển màu (gradient) hoặc ảnh nền.
   - Mặc định chỉ đổi cho **trang đang chọn** (`background_override`).
   - Nếu bấm thêm nút **`Áp dụng cho tất cả slide`** → xóa nền riêng của các trang khác và đưa nền vừa chọn về dùng chung trên Slide Master.

---

## 4. Các tình huống biên cần xử lý (Edge Cases)

| Tình huống | Cách hệ thống xử lý đúng |
| :--- | :--- |
| **Xóa trang duy nhất còn lại trong bài** | Không cho bài rỗng 0 trang: vô hiệu hóa nút Xóa khi chỉ còn 1 trang. Nếu lệnh xóa nhiều trang làm bài còn 0 trang, engine từ chối toàn bộ lệnh và không thêm bước Undo. |
| **Đổi từ bố cục nhiều ô (2 cột) sang bố cục ít ô hơn (Trang trống / 1 cột) khi đã có chữ** | Tuyệt đối **không làm mất chữ** ở cột thừa: chuyển phần nội dung không có ô khớp thành khung chữ tự do trên trang để người dùng tự xử lý hoặc xóa nếu muốn. |
| **Đổi tỉ lệ khung hình `16:9` ↔ `4:3` khi trang đã có nhiều nội dung** | Hiển thị hộp thoại chọn nhanh: **Giữ tỉ lệ (tự co vừa khung)** hoặc **Cắt/mở rộng biên** để chữ và ảnh không bị kéo dãn méo hình. |
| **Sửa nền trên Slide Master khi vài trang đã tự đổi nền riêng** | Những trang có nền riêng giữ nguyên nền riêng; các trang còn lại tự cập nhật nền mới từ Master. |
| **Bấm Hoàn tác (`Ctrl + Z`) sau khi đổi Theme hoặc sửa Master** | Phải hoàn tác toàn bộ thay đổi của lần bấm đó trong 1 bước (`Ctrl + Z` 1 lần là quay về Theme/Master cũ). |
| **Ẩn slide có ảnh hưởng đến số trang tự động không?** | Giữ số trang theo thứ tự thực trong deck kể cả slide ẩn; không đánh số lại theo danh sách trình chiếu, và khi bấm trình chiếu slide bị ẩn bị bỏ qua hoàn toàn. |

---

## 5. Mô hình dữ liệu & Sơ đồ quan hệ (ERD)

Toàn bộ dữ liệu của Chức năng 1 được tổ chức như **6 bảng quan hệ cha–con** (nhưng lưu thành 1 object lớn trên RAM để vẽ 60fps và đóng gói gọn thành file `.pptx`).

### 5.1 Sơ đồ quan hệ (ERD)

```mermaid
erDiagram
    THEME ||--o{ DECK : "default_theme_id"
    THEME ||--o{ SLIDE_MASTER : "theme_id"
    DECK ||--|{ SLIDE_MASTER : "1-N có (MVP sửa 1 Master chính)"
    SLIDE_MASTER ||--|{ SLIDE_LAYOUT : "1-N có 7..11 bố cục"
    SLIDE_LAYOUT ||--o{ PLACEHOLDER : "1-N chứa các ô mẫu"
    DECK ||--|{ SLIDE : "1-N gồm nhiều trang"
    SLIDE_LAYOUT ||--o{ SLIDE : "1-N áp dụng cho nhiều trang"
```

### 5.2 Chi tiết 6 bảng & Khóa chính / Khóa ngoại (PK / FK)

| # | Tên bảng | Khóa chính (PK) & Khóa ngoại (FK) | Lưu thông tin gì? |
| :-: | :--- | :--- | :--- |
| 1 | **`DECK`** *(Bài thuyết trình)* | `id` (PK), `default_theme_id` (FK), `primary_master_id` (FK) | `schema_version`, tên bài, tỉ lệ khung hình (`16:9` / `4:3`), ngày tạo/sửa. |
| 2 | **`THEME`** *(Mẫu chủ đề)* | `id` (PK) | Tên chủ đề, bảng màu (`primary`, `secondary`, `bg`, `text`), cặp font tiếng Việt. |
| 3 | **`SLIDE_MASTER`** *(Trang gốc)* | `id` (PK), `deck_id` (FK), `theme_id` (FK) | Nền mặc định, logo/footer cố định, bật/tắt số trang, style 9 cấp gạch đầu dòng. |
| 4 | **`SLIDE_LAYOUT`** *(Bố cục có sẵn)* | `id` (PK), `master_id` (FK) | Tên bố cục (*Trang bìa, Hai cột, So sánh, Trống...*). |
| 5 | **`PLACEHOLDER`** *(Ô mẫu trong bố cục)* | `id` (PK), `layout_id` (FK) | Cặp định danh `(idx, role)` (`title`, `body`, `image`...) + tọa độ `x, y, w, h` + `default_style`. |
| 6 | **`SLIDE`** *(Từng trang chiếu)* | `id` (PK), `deck_id` (FK), **`layout_id` (FK)** | Thứ tự trang (`order`), `hidden` (ẩn/hiện), `custom_bg` (nền riêng nếu có, mặc định `null`). |

### 5.3 Tóm tắt các mối quan hệ
- **Theme theo Master:** Deck giữ tập theme; `default_theme_id` dùng khi tạo Master mới. Mỗi Master có `theme_id` riêng; slide kế thừa qua Layout → Master → Theme. Import không ép các Master về cùng theme.
- **`DECK` 1 – N `SLIDE_MASTER`:** Schema hỗ trợ nhiều Trang gốc để đọc đúng file `.pptx` bên ngoài; giao diện MVP mặc định chỉnh sửa 1 Master chính (`primary_master_id`).
- **`SLIDE_MASTER` 1 – N `SLIDE_LAYOUT`:** 1 Trang gốc có 7–11 Bố cục con (tất cả kế thừa nền & logo từ Trang gốc).
- **`SLIDE_LAYOUT` 1 – N `PLACEHOLDER`:** 1 Bố cục chứa 0 hoặc nhiều ô mẫu (Trang trống có 0 ô, Hai cột có 3 ô: tiêu đề + trái + phải).
- **`DECK` 1 – N `SLIDE`:** 1 bài gồm 1 hoặc nhiều trang slide.
- **`SLIDE_LAYOUT` 1 – N `SLIDE`:** 1 bố cục có thể dùng cho nhiều slide khác nhau; mỗi slide trỏ tới đúng 1 `layout_id`.
- *(Mở rộng sang Chức năng 2 → 5: chỉ cần gắn thêm 3 bảng con **`ELEMENT`** và **`ANIMATION`** theo quan hệ `SLIDE 1–N`, cùng bảng **`ASSET`** lưu file nhị phân ảnh/video/nhạc dùng chung).*

### 5.4 Ví dụ dữ liệu dạng JSON trên RAM

```json
{
  "title": "Báo cáo Quý 4",
  "schemaVersion": 1,
  "slideSize": "16:9",
  "defaultThemeId": "corp_blue",
  "primaryMasterId": "master_1",
  "themes": [
    {
      "id": "corp_blue",
      "primaryColor": "#1E3A8A",
      "font": "Be Vietnam Pro"
    }
  ],
  "masters": [
    {
      "id": "master_1",
      "themeId": "corp_blue",
      "background": "#FFFFFF",
      "logoAssetId": "logo_01",
      "showPageNum": true,
      "listLevels": []
    }
  ],
  "layouts": [
    {
      "id": "two_columns",
      "masterId": "master_1",
      "name": "Hai cột",
      "placeholders": [
        {
          "idx": 0,
          "role": "title",
          "x": 80,
          "y": 50,
          "w": 1760,
          "h": 120
        },
        {
          "idx": 1,
          "role": "body",
          "x": 80,
          "y": 210,
          "w": 850,
          "h": 760
        },
        {
          "idx": 2,
          "role": "body",
          "x": 990,
          "y": 210,
          "w": 850,
          "h": 760
        }
      ]
    }
  ],
  "slides": [
    {
      "id": 1,
      "order": 0,
      "layoutId": "two_columns",
      "hidden": false,
      "customBg": null,
      "elements": []
    }
  ]
}
```

---

## 6. Ghi chú kỹ thuật tóm tắt cho Dev (Rust & `.pptx`)

- **Chuỗi kế thừa 4 tầng:** Khi render bất kỳ slide nào ở lớp `MasterLayer`, `crates/render` hợp nhất theo thứ tự `Slide Override` > `SlideLayout` > `SlideMaster` > `ThemeDefinition`.
- **Tập `Command` của Chức năng 1 (`crates/engine` thao tác lên `crates/model`):**
  - `CreateBlankDeck`, `CreateDeckFromTemplate { template_id }`
  - `AddSlide`, `DuplicateSlide`, `DeleteSlide`, `ReorderSlide`, `ToggleHideSlide`, `SetSlideSize`
  - `ApplyLayout`, `ResetLayout`, `UpdateMaster`, `ApplyTheme`, `SetSlideBackground`
  - Mỗi `Command` phải cài đặt `execute()` và `undo()` để đảm bảo `Ctrl + Z` 1 bước cho cả thao tác hàng loạt (như `ApplyTheme`, `UpdateMaster`).
- **Lưu trữ Thư viện mẫu:** Mỗi mẫu trong **Thư viện mẫu** được đóng gói sẵn thành 1 file `.pptx` trong `assets/templates/*.pptx` kèm ảnh thumbnail xem trước; khi người dùng chọn mẫu, Lớp 4 (`crates/pptx`) dùng chính bộ đọc `.pptx` chuẩn để nạp thành bản sao mới ở Lớp 2 (`crates/model` + `crates/engine`).
- **Ánh xạ sang chuẩn `.pptx` OOXML (`crates/pptx`):**
  - `SlideSize` ↔ `ppt/presentation.xml` (`p:sldSz`)
  - `ThemeDefinition` ↔ `ppt/theme/theme*.xml` (tra theo relationship của từng Master, không cố định theme1)
  - `SlideMaster` ↔ `ppt/slideMasters/slideMaster*.xml` (tra theo relationship)
  - `SlideLayout` ↔ `ppt/slideLayouts/slideLayout*.xml`
  - `Slide` ↔ `ppt/slides/slide*.xml` (kèm thuộc tính `show="0"` khi slide bị ẩn).

---

## 7. Checklist nghiệm thu Chức năng 1

- [ ] Màn hình khởi đầu hiển thị `+ Bản trình bày trống`, dải **Thư viện mẫu** và nút mở rộng xem theo danh mục; bấm chọn mẫu tạo ngay bản trình bày mới giữ nguyên đầy đủ trang mẫu để sửa mà không ảnh hưởng file gốc.
- [ ] Thêm, nhân bản, xóa, kéo thả đổi thứ tự slide mượt mà; `Ctrl + Z` khôi phục đúng trạng thái trước đó.
- [ ] Slide bị ẩn hiện mờ trên cột trái và bị bỏ qua khi chạy trình chiếu.
- [ ] Đổi từ Layout này sang Layout khác trên trang đã có dữ liệu không làm mất chữ/ảnh; nút **Đặt lại (Reset)** đưa đúng vị trí ô mẫu về chuẩn.
- [ ] Vào **Master View** thêm logo, bật số trang tự động → thoát ra thấy các trang thuộc Master được sửa có logo bị khóa không kéo nhầm và số trang tự cập nhật khi đảo slide.
- [ ] Đổi qua lại 6 **Theme** tiếng Việt: tất cả dấu tiếng Việt (`ă, â, đ, ê, ô, ơ, ư`, thanh điệu) hiển thị sắc nét, không lỗi font.
- [ ] Lưu ra `.pptx` rồi mở lại trong VietSlide hoặc PowerPoint vẫn giữ đúng Theme, Master, Layout và slide ẩn.

### Phạm vi lệnh đổi theme

`ApplyTheme { target_master_ids, theme_id }` đổi liên kết theme của các Master được chọn. UI MVP mặc định chọn Master chính; áp dụng toàn bài là thao tác riêng chọn tất cả Master. Giữ nguyên các giá trị explicit. Undo khôi phục liên kết từng Master trong một bước. Nghiệm thu nhập bài có ít nhất hai Master dùng hai theme khác nhau, sửa một slide rồi lưu/mở lại vẫn giữ theme còn lại.
