# VietSlide — Sơ đồ Cơ sở dữ liệu (Database ERD)

Tài liệu mô tả toàn bộ **10 thực thể (bảng logic)** của **VietSlide** dùng chung cho cả 5 tính năng.  
Trong lúc người dùng đang soạn thảo, dữ liệu được giữ trên **RAM thành 1 object lớn (`PresentationDeck`)**; khi bấm **Lưu**, `crates/pptx` ghi theo cơ chế **Atomic Save** (file tạm → `fsync` → đổi tên) thành file **`.pptx`** (ZIP chứa XML + thư mục `media/`).

---

## 1. Sơ đồ ERD tổng thể (đầy đủ PK / FK & cột)

```mermaid
erDiagram
    TEMPLATE {
        string id PK
        string name
        string category
        string thumbnail_path
        string pptx_file_path
    }

    DECK {
        int id PK
        int schema_version
        string title
        enum slide_size "16:9 | 4:3"
        string default_theme_id FK "mac dinh cho Master moi"
        string primary_master_id FK
        datetime created_at
        datetime updated_at
    }

    THEME {
        string id PK
        string name
        string color_primary
        string color_secondary
        string color_bg
        string color_text
        string font_heading
        string font_body
    }

    SLIDE_MASTER {
        string id PK
        int deck_id FK
        string theme_id FK
        string background
        string logo_asset_id FK "nullable"
        string footer_text "nullable"
        boolean show_page_num
        json list_levels "Cap 1 -> Cap 9"
    }

    SLIDE_LAYOUT {
        string id PK
        string master_id FK
        string name
    }

    PLACEHOLDER {
        int id PK
        string layout_id FK
        int idx "OOXML placeholder idx"
        enum role "title | subtitle | body | image | caption"
        float x
        float y
        float w
        float h
        json default_style "override style cap layout"
    }

    SLIDE {
        int id PK
        int deck_id FK
        string layout_id FK
        int order
        boolean hidden
        string custom_bg "nullable"
        string transition_type "none | fade | push..."
        int transition_ms
        text notes "Ghi chu dien gia"
    }

    ELEMENT {
        int id PK
        int slide_id FK
        int parent_id FK "nullable - tro toi ELEMENT type=group"
        int placeholder_idx "nullable - neu sinh tu placeholder"
        enum type "group | text | image | shape | table | chart | video | audio"
        json local_transform "affine 2D 6 he so, tuong doi theo parent"
        float x "thong so UI, local_transform la chuan"
        float y "UI derived"
        float w "geometry width"
        float h "geometry height"
        float rotation "UI derived"
        int z_index
        float opacity
        string asset_id FK "nullable - anh/video/audio"
        json content "chu / bang / bieu do / playback"
    }

    ANIMATION {
        int id PK
        int slide_id FK
        int element_id FK
        enum category "entrance | emphasis | exit | media_play"
        string effect
        enum trigger "on_click | with_prev | after_prev"
        int duration_ms
        int delay_ms
        int order
    }

    ASSET {
        string id PK "SHA-256 hash"
        int deck_id FK
        string file_name
        string mime_type
        int size_bytes
        bytes data "file anh / video / audio"
    }

    TEMPLATE ||--o{ DECK : "clone tao bai moi"
    THEME ||--o{ DECK : "default_theme_id"
    THEME ||--o{ SLIDE_MASTER : "theme_id theo Master"
    DECK ||--|{ SLIDE_MASTER : "1-N co (MVP sua 1 Master chinh)"
    SLIDE_MASTER ||--|{ SLIDE_LAYOUT : "1-N gom"
    SLIDE_LAYOUT ||--o{ PLACEHOLDER : "1-N chua"
    DECK ||--|{ SLIDE : "1-N gom"
    SLIDE_LAYOUT ||--o{ SLIDE : "1-N ap dung cho"
    SLIDE ||--o{ ELEMENT : "1-N chua"
    ELEMENT ||--o{ ELEMENT : "1-N nhom long nhau (parent_id)"
    SLIDE ||--o{ ANIMATION : "1-N co"
    ELEMENT ||--o{ ANIMATION : "1-N duoc gan"
    DECK ||--o{ ASSET : "1-N luu media"
    ASSET ||--o{ ELEMENT : "1-N tham chieu"
    ASSET ||--o{ SLIDE_MASTER : "1-N lam logo/nen"
```

---

## 2. Các điểm thiết kế quan trọng trong ERD

1. **Đa Slide Master (`DECK 1–N SLIDE_MASTER`):** Hỗ trợ đọc file `.pptx` bên ngoài có nhiều Master; giao diện MVP mặc định chỉnh sửa `primary_master_id`.
2. **Định danh Placeholder bằng `(idx, role)`:** Tránh nhập nhằng khi 1 layout có nhiều ô cùng vai trò (VD: 2 cột `body` có `idx = 1` và `idx = 2`), đồng thời hỗ trợ kế thừa style rõ ràng (`Element override` → `Placeholder.default_style` → `SlideMaster` → `Theme`).
3. **Cây đối tượng cho Nhóm lồng nhau (`ELEMENT.parent_id`):** Thay vì cột phẳng `group_id`, mỗi nhóm là 1 dòng `ELEMENT` có `type = "group"` chứa các phần tử con trỏ `parent_id` về nó với `local_transform` affine tương đối theo cha; group/ungroup tính `inverse(new_parent_world) × old_world` để giữ nguyên hình hiển thị. Xem quy tắc shear và xuất PPTX trong `TECHNICAL.md`, Mục 5.
4. **Quản lý `ASSET` an toàn với Undo/Redo:** GC chỉ dọn binary/part khi không còn được model, Undo/Redo, snapshot save/recovery hoặc bao đóng relationship của passthrough tham chiếu. Khi lưu phải xuất đủ output package graph kể cả tài nguyên chưa có AssetId. Xem `TECHNICAL.md`, Mục 8.

---

## 3. Phân bổ bảng theo 5 tính năng cốt lõi

| Tính năng | Các bảng sử dụng chính | Ghi chú |
| :--- | :--- | :--- |
| **1. Slide, bố cục, mẫu chủ đề** | `TEMPLATE`, `DECK`, `THEME`, `SLIDE_MASTER`, `SLIDE_LAYOUT`, `PLACEHOLDER`, `SLIDE` | `TEMPLATE` nằm ở màn hình Home (`assets/templates/*.pptx`), 6 bảng còn lại nằm trong mỗi bài `.pptx`. |
| **2. Văn bản, ảnh, hình, bảng, biểu đồ** | `ELEMENT`, `ASSET` | Cả 5 loại (và `group`) dùng chung bảng `ELEMENT` với `parent_id` cho nhóm lồng nhau; file ảnh lưu trong `ASSET`. |
| **3. Trình chiếu & Presenter View** | `SLIDE` (`notes`, `hidden`) + `PresentationSession` *(tạm trên RAM)* | Trạng thái đang chiếu slide mấy, đồng hồ bấm giờ không lưu xuống file `.pptx`. |
| **4. Chuyển slide & Hoạt ảnh** | `SLIDE` (`transition_*`), `ANIMATION` | Gom các dòng `ANIMATION` theo `order` và `trigger` thành từng bước bấm khi chiếu. |
| **5. Chèn video, âm thanh** | `ELEMENT` (`type = video \| audio`), `ASSET`, `ANIMATION` (`media_play`) | File media lưu trong `ASSET` theo mã băm SHA-256; hỗ trợ kích hoạt phát theo click trong Animation Pane. |

### Theme và độ bền lưu file

`default_theme_id` chỉ dùng khi tạo Master mới; theme thực tế của slide lấy qua Layout → Master.theme_id. Không ép các Master nhập từ PPTX về một theme chung. `THEME` là tài nguyên nội bộ trong deck, không hàm ý database dùng chung giữa các file. Atomic Save và phục hồi tuân theo `TECHNICAL.md`, Mục 8; không cam kết chống mọi trường hợp mất điện.

---

## 4. Mở rộng ERD cho Giai đoạn 2+ (Chức năng 06–10)

Các bảng cốt lõi MVP (10 bảng ở Mục 1) **giữ nguyên cấu trúc và không bị phá vỡ tương thích ngược**. Khi triển khai Giai đoạn 2+ (tăng `DECK.schema_version`), hệ thống bổ sung các bảng tùy chọn và trường mở rộng nhẹ sau:

### 4.1. Các bảng mới tùy chọn (Sau MVP)

| Bảng mới | Thuộc chức năng | Phạm vi lưu trữ | Mục đích chính |
| :--- | :--- | :--- | :--- |
| `COMMENT` | [Chức năng 9](./features/09-collab-review-workspace.md) | `.pptx` / Workspace | Luồng bình luận theo slide hoặc `element_id`, hỗ trợ trả lời lồng (`parent_comment_id`), `@mention`, trạng thái `open \| resolved`. |
| `VERSION_SNAPSHOT` | [Chức năng 9](./features/09-collab-review-workspace.md) | Local / Cloud | Mốc lịch sử phiên bản có đặt tên, so sánh diff trực quan và khôi phục an toàn (tham chiếu `ASSET` dùng chung). |
| `BRAND_KIT` | [Chức năng 9](./features/09-collab-review-workspace.md), [Chức năng 10](./features/10-ai-in-slides.md) | Workspace / Team | Chuẩn thương hiệu dùng chung (Logo, Bảng màu, Font qua `THEME`, Slide mẫu công ty) áp dụng cho `DECK`. |
| `DECK_PERMISSION` | [Chức năng 9](./features/09-collab-review-workspace.md) | Cloud *(Phase 3)* | Phân quyền cộng tác (`owner \| editor \| commenter \| viewer`) khi bật chế độ CRDT/WebSocket. |
| `AI_SESSION` | [Chức năng 10](./features/10-ai-in-slides.md) | **Chỉ lưu Local** *(không ghi vào `.pptx`)* | Quản lý phiên làm việc AI, dàn ý trung gian (Editable Outline), Q&A diễn giả và cache ngữ cảnh Prompt Caching. |
| `AI_ACTION_LOG` | [Chức năng 10](./features/10-ai-in-slides.md) | **Chỉ lưu Local** *(không ghi vào `.pptx`)* | Nhật ký gọi Model Router (Groq/OpenRouter/Gemini/Ollama), token/chi phí và ánh xạ sang `CompositeCommand` để kiểm soát & Undo. |

### 4.2. Trường mở rộng nhẹ trên bảng MVP hiện có

| Bảng MVP | Trường / Giá trị mở rộng (tùy chọn) | Chức năng sử dụng |
| :--- | :--- | :--- |
| `DECK` | `custom_shows` *(JSON mảng `slideIds` tham chiếu, không nhân bản slide)*, `kiosk_config`, `brand_kit_id` *(FK nullable)* | [Chức năng 7](./features/07-presentation-delivery-pro.md), [Chức năng 9](./features/09-collab-review-workspace.md) |
| `SLIDE` | `auto_advance_ms` *(int nullable — dùng cho Rehearse Timings & Kiosk Mode)* | [Chức năng 7](./features/07-presentation-delivery-pro.md) |
| `ELEMENT` | Mở rộng `type` thêm `math \| code \| diagram \| connector`; Live Ink khi chọn *Giữ nét vẽ* lưu dạng `type = "shape"` (`shapeKind = "ink_stroke"`) gom nhóm qua `parent_id`; thêm trường trợ năng `alt_text`, `reading_order` | [Chức năng 6](./features/06-advanced-content-design.md), [Chức năng 7](./features/07-presentation-delivery-pro.md), [Chức năng 9](./features/09-collab-review-workspace.md) |

### 4.3. Sơ đồ quan hệ phần mở rộng Sau MVP

```mermaid
erDiagram
    DECK ||--o{ COMMENT : "1-N binh luan"
    SLIDE ||--o{ COMMENT : "1-N gan tren slide"
    ELEMENT ||--o{ COMMENT : "0-N gan tren doi tuong"
    COMMENT ||--o{ COMMENT : "1-N tra loi thread"
    DECK ||--o{ VERSION_SNAPSHOT : "1-N lich su phien ban"
    ASSET ||--o{ VERSION_SNAPSHOT : "tham chieu media"
    BRAND_KIT ||--o{ DECK : "ap dung thuong hieu"
    THEME ||--o{ BRAND_KIT : "bang mau va font"
    DECK ||--o{ DECK_PERMISSION : "1-N phan quyen"
    DECK ||--o{ AI_SESSION : "1-N phien AI local"
    AI_SESSION ||--o{ AI_ACTION_LOG : "1-N lich su lenh AI"
    SLIDE ||--o{ AI_ACTION_LOG : "0-N slide tac dong"
```
