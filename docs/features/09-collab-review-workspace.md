# Chức năng 9: Cộng tác, Phản biện, Quản lý Phiên bản & Trợ năng

> **Phạm vi:** Bình luận & gắn thẻ `@mention` trên từng slide/đối tượng, Lịch sử phiên bản (Diff, Milestone, Khôi phục), Cộng tác thời gian thực (Sau MVP: CRDT/WebSocket, Con trỏ nhiều người, Phân quyền), Thư viện thương hiệu dùng chung (Brand Kit), Quản lý không gian làm việc (Thư mục, Tag, Tìm kiếm toàn văn tiếng Việt), và Kiểm tra Trợ năng tự động (WCAG, Alt Text, Reading Order).

---

## 1. Tổng quan chức năng

Chức năng 9 nâng cấp VietSlide từ một công cụ soạn thảo cá nhân thành nền tảng làm việc nhóm có kiểm soát chất lượng và khả năng tiếp cận toàn diện:

| Nhóm tính năng | Khả năng chính | Giai đoạn |
| :--- | :--- | :---: |
| **Kiểm tra Trợ năng tự động (Accessibility Checker)** | Kiểm tra độ tương phản chữ WCAG 2.1, thiếu Alt Text, thứ tự đọc Screen Reader, cỡ chữ quá nhỏ, thiếu tiêu đề slide. | MVP–2 (Chạy 100% cục bộ) |
| **Quản lý không gian làm việc cục bộ** | Tổ chức Thư mục, gắn Tag, Tìm kiếm toàn văn (Full-Text Search) hỗ trợ tiếng Việt có dấu & không dấu trong nội dung slide/notes. | MVP–2 (Local) / Sau MVP (Cloud) |
| **Bình luận & Phản biện (Comments)** | Gắn comment vào slide/đối tượng/tọa độ, trả lời theo luồng (Thread), `@mention`, Resolve/Reopen; tương thích comment `.pptx`. | Sau MVP |
| **Lịch sử phiên bản (Version History)** | Tự động lưu mốc & đặt tên mốc thủ công, xem Diff trực quan giữa 2 bản, khôi phục an toàn toàn bài hoặc từng slide. | Sau MVP |
| **Cộng tác thời gian thực (Realtime Collab)** | Đồng bộ nhiều người sửa đồng thời qua CRDT + WebSocket, hiển thị con trỏ & vùng chọn trực tiếp, phân quyền Xem/Bình luận/Sửa. | Sau MVP `[Cần PoC CRDT]` |
| **Thư viện thương hiệu (Brand Kit)** | Quản lý tập trung Logo, Bảng màu, Font tiếng Việt và Slide mẫu công ty; tùy chọn khóa tuân thủ thương hiệu. | Sau MVP |

---

## 2. Mở rộng Mô hình dữ liệu & ERD (Sau MVP)

Chức năng 9 giữ nguyên 10 bảng cốt lõi ở [DATABASE_ERD.md](../DATABASE_ERD.md) và mở rộng thêm các bảng Sau MVP (`COMMENT`, `VERSION_SNAPSHOT`, `BRAND_KIT`, cùng bảng hỗ trợ phân quyền/không gian làm việc `DECK_PERMISSION`, `WORKSPACE_TAG`) kèm 2 trường trợ năng nhẹ trên `ELEMENT` (`alt_text`, `reading_order`). File lưu cục bộ tăng `schema_version` để bản MVP mở lên vẫn an toàn (bỏ qua trường mở rộng chưa hiểu).

```mermaid
erDiagram
    DECK {
        int id PK
        int schema_version
        string title
        string brand_kit_id FK "nullable - Sau MVP"
        string folder_path "nullable - Workspace"
    }

    SLIDE {
        int id PK
        int deck_id FK
        int order
    }

    ELEMENT {
        int id PK
        int slide_id FK
        string alt_text "nullable - Mo ta cho Screen Reader"
        boolean is_decorative "default false"
        int reading_order "nullable - Thu tu doc"
    }

    THEME {
        string id PK
        string name
    }

    ASSET {
        string id PK "SHA-256 hash"
        int deck_id FK
    }

    COMMENT {
        string id PK
        int deck_id FK
        int slide_id FK
        int element_id FK "nullable - null la comment ca slide"
        string parent_comment_id FK "nullable - tra loi trong thread"
        string author_id
        text body "ho tro @mention"
        json mentions "danh sach user_id duoc gan the"
        float anchor_x "nullable - toa do ghim 0..1"
        float anchor_y "nullable - toa do ghim 0..1"
        enum status "open | resolved"
        datetime created_at
        datetime updated_at
    }

    VERSION_SNAPSHOT {
        string id PK
        int deck_id FK
        string parent_snapshot_id FK "nullable"
        int revision
        string label "nullable - ten moc thu cong"
        boolean is_milestone
        string author_id
        string payload_asset_id FK "snapshot/delta nen"
        text summary "tom tat so slide them/sua/xoa"
        datetime created_at
    }

    BRAND_KIT {
        string id PK
        string org_id
        string name
        string default_theme_id FK "lien ket bang mau va font chuan"
        json palette "danh sach mau thuong hieu"
        json font_rules "font heading/body va giay phep"
        json logo_asset_ids "cac bien the logo sang/toi"
        json template_ids "danh sach TEMPLATE da duyet"
        boolean strict_lock "khoa mau/font ngoai Brand Kit"
        datetime updated_at
    }

    DECK_PERMISSION {
        string id PK
        int deck_id FK
        string principal_id "user_id hoac group_id"
        enum role "owner | editor | commenter | viewer"
        boolean allow_export
        datetime granted_at
    }

    DECK ||--o{ COMMENT : "1-N chua binh luan"
    SLIDE ||--o{ COMMENT : "1-N gan tren slide"
    ELEMENT ||--o{ COMMENT : "0-N gan tren doi tuong"
    COMMENT ||--o{ COMMENT : "1-N tra loi thread"
    DECK ||--o{ VERSION_SNAPSHOT : "1-N lich su phien ban"
    ASSET ||--o{ VERSION_SNAPSHOT : "tham chieu payload"
    BRAND_KIT ||--o{ DECK : "ap dung chuan thuong hieu"
    THEME ||--o{ BRAND_KIT : "dung bang mau/font"
    DECK ||--o{ DECK_PERMISSION : "1-N phan quyen"
```

### Ví dụ JSON dữ liệu cho 3 thực thể mở rộng

```json
// 1. COMMENT (Bình luận gắn trên 1 đối tượng kèm @mention)
{
  "id": "cmt_0192a",
  "slideId": 3,
  "elementId": 42,
  "parentCommentId": null,
  "authorId": "usr_lan",
  "body": "@minh kiem tra lai so lieu quy 3 tren bieu do nay nhe",
  "mentions": ["usr_minh"],
  "anchor": { "x": 0.62, "y": 0.35 },
  "status": "open",
  "createdAt": "2026-12-07T09:15:00Z"
}

// 2. VERSION_SNAPSHOT (Mốc phiên bản đặt tên thủ công)
{
  "id": "ver_0018",
  "deckId": 101,
  "parentSnapshotId": "ver_0017",
  "revision": 420,
  "label": "Chot noi dung gui khach hang v1.2",
  "isMilestone": true,
  "authorId": "usr_minh",
  "summary": "+2 slides, ~4 slides edited, -1 slide",
  "createdAt": "2026-12-07T10:00:00Z"
}

// 3. BRAND_KIT (Thư viện thương hiệu công ty)
{
  "id": "bk_acme_2026",
  "name": "VietSlide Brand 2026",
  "palette": ["#0F4C81", "#F26419", "#FFFFFF", "#1E293B"],
  "fontRules": {
    "heading": "Be Vietnam Pro",
    "body": "Inter",
    "allowCustomFonts": false
  },
  "logoAssetIds": {
    "lightBg": "sha256_logo_dark",
    "darkBg": "sha256_logo_light"
  },
  "strictLock": false
}
```

---

## 3. Luồng sử dụng chi tiết

### Luồng 9.1 — Bình luận & Phản biện (`COMMENT` Threads & `@mention`)
1. **Tạo bình luận:** Người dùng (quyền `Editor` hoặc `Commenter`) chọn 1 đối tượng trên slide (hoặc click chuột phải vào nền slide) → chọn **Thêm bình luận** (`Ctrl+Alt+M`).
2. **Gắn thẻ `@mention`:** Khi gõ `@`, hiện danh sách gợi ý thành viên trong không gian làm việc. Sau khi gửi, người được nhắc nhận thông báo kèm liên kết nhảy thẳng tới đúng slide & đối tượng.
3. **Trao đổi & Đóng luồng:**
   - Thành viên khác bấm vào ghim bình luận trên slide (hoặc thanh **Bình luận** bên phải) để trả lời trong cùng thread (`parent_comment_id`).
   - Khi đã xử lý xong góp ý, bấm **Đã giải quyết (Resolve)** → ẩn ghim khỏi canvas để tránh rối mắt, nhưng vẫn lưu trong bộ lọc *Đã giải quyết* và cho phép **Mở lại (Reopen)** nếu cần.
4. **Tương thích `.pptx`:** Khi xuất `.pptx`, các bình luận đang mở được ánh xạ sang `ppt/comments/comment*.xml` (và ngược lại khi mở file PowerPoint có sẵn comment).

---

### Luồng 9.2 — Lịch sử phiên bản (Version History, Diff & Khôi phục)
> **Lưu ý phân biệt:** *Autosave / Crash Recovery* ([TECHNICAL.md](../TECHNICAL.md), Mục 8) chỉ dùng để cứu bản nháp tạm khi sập app. *Version History* là lịch sử có chủ đích giúp theo dõi tiến hóa tài liệu theo thời gian.

1. **Tạo mốc phiên bản:**
   - **Tự động:** Hệ thống tự tạo snapshot gọn sau mỗi phiên chỉnh sửa có thay đổi đáng kể (hoặc định kỳ khi có người sửa xong).
   - **Thủ công (Named Milestone):** Người dùng bấm **Tệp → Lịch sử phiên bản → Đặt tên phiên bản hiện tại** (VD: *"Bản trình duyệt Ban Giám Đốc"*). Có công tắc lọc *Chỉ hiện các mốc đã đặt tên*.
2. **Xem Diff trực quan giữa 2 bản:**
   - Chọn 2 mốc bất kỳ (`Bản A` vs `Bản B`) để xem:
     - **Mức tổng quan slide:** Gắn nhãn màu các slide *Mới thêm* (xanh), *Đã xóa* (đỏ), *Có chỉnh sửa* (vàng), *Đổi vị trí*.
     - **Mức chi tiết trong 1 slide:** Xem *Song song (Side-by-side)* hoặc *Phủ lớp (Overlay)*, tô sáng rõ đoạn chữ thêm/xóa và đối tượng thay đổi vị trí/ảnh/style.
3. **Khôi phục an toàn (Non-destructive Restore):**
   - **Khôi phục toàn bài:** Tạo một `VERSION_SNAPSHOT` mới mang nội dung của mốc cũ (tuyệt đối không xóa các phiên bản mới hơn để vẫn có thể quay lại nếu đổi ý).
   - **Tạo bản sao từ mốc cũ:** Tách mốc cũ thành 1 `DECK` độc lập.
   - **Khôi phục 1 slide đơn lẻ:** Copy riêng 1 slide từ bản cũ chèn vào bản hiện tại.

---

### Luồng 9.3 — Cộng tác thời gian thực (Sau MVP: CRDT / WebSocket & Phân quyền)
1. **Chia sẻ & Phân quyền (`DECK_PERMISSION`):**
   - Chủ sở hữu (`Owner`) bấm nút **Chia sẻ**, mời theo email/nhóm hoặc bật link chia sẻ với 1 trong 3 vai trò:
     - **Người sửa (`Editor`):** Chỉnh sửa toàn bộ slide, bình luận, tạo mốc phiên bản.
     - **Người phản biện (`Commenter`):** Xem, tạo/trả lời/resolve bình luận; không được sửa nội dung slide.
     - **Người xem (`Viewer`):** Chỉ xem và trình chiếu; có tùy chọn tắt nút tải/xuất file (`allow_export = false`).
2. **Đồng bộ thời gian thực (CRDT + WebSocket):**
   - Khi nhiều người cùng mở 1 bài, mọi thao tác (sửa chữ, kéo đối tượng, thêm slide) được biểu diễn thành phép toán CRDT truyền qua WebSocket.
   - **Tách bạch Undo cục bộ:** Bấm `Ctrl+Z` chỉ hoàn tác thao tác của chính mình, không vô tình xóa công việc người khác vừa làm.
   - **Làm việc Offline & Tự hòa giải:** Nếu mất mạng giữa chừng, người dùng vẫn soạn thảo bình thường; khi có mạng trở lại, CRDT tự động đồng bộ các thay đổi (xung đột thuộc tính cùng một ô áp dụng quy tắc Last-Write-Wins theo logical clock, còn văn bản hòa giải theo vị trí ký tự).
3. **Hiện diện trực tiếp (Presence):**
   - Thanh trên cùng hiện avatar những người đang mở bài; bấm vào avatar để **Đi theo màn hình của người đó (Follow)**.
   - Trên canvas hiện **con trỏ chuột kèm tên** của từng người và viền màu quanh đối tượng đang có người khác chọn/nhập chữ.

---

### Luồng 9.4 — Thư viện thương hiệu dùng chung (Brand Kit)
1. **Thiết lập (Brand Admin):** Tạo `BRAND_KIT` gồm Logo chuẩn (bản nền sáng/nền tối), Bảng màu chính/phụ, Bộ Font tiếng Việt (đính kèm file font hợp lệ để dùng được trên cả Desktop lẫn Web WASM) và bộ `TEMPLATE` công ty.
2. **Áp dụng vào bài thuyết trình:**
   - Người dùng chọn **Thiết kế → Áp dụng Brand Kit** → hệ thống thực thi lệnh `ApplyTheme { target_master_ids, theme_id }` cập nhật `THEME` và `SLIDE_MASTER` được chọn (tuân thủ quy tắc đa Master ở [TECHNICAL.md](../TECHNICAL.md), Mục 5).
   - Bảng chọn màu (Color Picker), danh sách Font và thư viện Logo hiển thị nhóm **Thương hiệu của tôi** ngay đầu danh sách.
3. **Kiểm soát tuân thủ (Brand Lock):**
   - Nếu `strict_lock = true`: Khóa các tùy chọn màu/font ngoài Brand Kit (hoặc hiển thị cảnh báo vàng khi người dùng dán nội dung từ nguồn ngoài có font/màu lệch chuẩn kèm nút **Chuẩn hóa theo Brand Kit**).

---

### Luồng 9.5 — Quản lý không gian làm việc (Thư mục, Tag & Tìm kiếm toàn văn)
1. **Tổ chức bài thuyết trình:**
   - Tại màn hình Home/Workspace, tạo cây **Thư mục** (VD: `Kinh doanh / 2026 / Q4`) và gắn nhiều **Tag** linh hoạt (`#BaoCao`, `#DaDuyet`, `#KhachHangA`).
   - Lọc nhanh theo Thư mục, Tag, Người tạo, Vai trò của tôi, Brand Kit hoặc thời gian chỉnh sửa gần nhất.
2. **Tìm kiếm toàn văn trong slide (Full-Text Search):**
   - Gõ từ khóa vào ô tìm kiếm toàn cục (`Ctrl+K`) để tìm đồng thời trong: Tiêu đề bài (`DECK.title`), toàn bộ văn bản trong `ELEMENT` (khung chữ, shape, bảng, biểu đồ), `SLIDE.notes` và nội dung `COMMENT`.
   - **Hỗ trợ tiếng Việt có dấu & không dấu:** Chuẩn hóa chỉ mục để gõ `"doanh thu quy 3"` vẫn tìm chính xác `"Doanh thu Quý 3"`.
   - Kết quả hiển thị tên bài + số trang + đoạn trích tô đậm từ khóa; bấm vào sẽ mở bài và nhảy thẳng tới đúng slide đó.

---

### Luồng 9.6 — Kiểm tra Trợ năng tự động (Accessibility Checker)
Người dùng mở **Xem lại → Kiểm tra Trợ năng** (hoặc bật chấm cảnh báo nhỏ ở thanh trạng thái dưới cùng). Hệ thống quét toàn bài dựa trên model và kết quả màu/bố cục thực tế từ `SlideDisplayList`:

| Quy tắc kiểm tra | Tiêu chuẩn / Điều kiện phát hiện | Gợi ý sửa nhanh (Quick Fix) |
| :--- | :--- | :--- |
| **Độ tương phản màu chữ (WCAG 2.1)** | Tính Contrast Ratio giữa màu chữ và màu nền thực tế (sau khi kế thừa `Element → Placeholder → Master → Theme`): báo lỗi nếu `< 4.5:1` (chữ thường) hoặc `< 3.0:1` (chữ lớn `>= 18pt` hoặc `>= 14pt` đậm). | Nút **1-click tối ưu màu** (chọn màu sáng/tối gần nhất trong `THEME` đạt chuẩn AA) hoặc mở Color Picker kèm chỉ số tỷ lệ trực tiếp. |
| **Thiếu Alt Text (Văn bản thay thế)** | Phát hiện `image`, `chart`, `video`, hoặc `shape` không có `alt_text` và `is_decorative = false`. | Ô nhập nhanh Alt Text ngay trên bảng kiểm tra, hoặc tick **Ảnh trang trí** (`is_decorative = true`) để Screen Reader bỏ qua. |
| **Thứ tự đọc Screen Reader** | Phát hiện slide có nhiều phần tử nhưng `reading_order` bị đảo lộn so với bố cục trực quan (VD: tiêu đề đọc sau chân trang). | Mở bảng **Reading Order Pane** cho kéo thả lại thứ tự đọc hoặc bấm **Tự sắp xếp (Trên → Dưới, Trái → Phải)**. |
| **Cỡ chữ quá nhỏ** | Cảnh báo văn bản có cỡ chữ nhỏ hơn ngưỡng trình chiếu (mặc định `< 14pt`, tùy chỉnh được). | Nút **Tăng lên 14pt** cho các khung chữ bị chọn. |
| **Thiếu hoặc trùng tiêu đề slide** | Slide không có placeholder `role = "title"` (hoặc tiêu đề rỗng) hoặc 2 slide liên tiếp trùng y hệt tiêu đề. | Nhảy tới slide để bổ sung hoặc phân biệt tiêu đề (VD: thêm `(Phần 2)`). |

- **Liên kết với Chức năng 8 (Xuất PDF):** Khi xuất PDF (Sau MVP), thông tin `alt_text`, `is_decorative` và `reading_order` được dùng để tạo **Tagged PDF** hỗ trợ trình đọc màn hình.

---

## 4. Bảng tra nhanh CRUD (Thao tác ↔ Bảng & Cột)

| Thao tác người dùng | Bảng tác động | Lệnh SQL tương đương |
| :--- | :--- | :--- |
| **Tạo bình luận / Trả lời thread** | `COMMENT` | `INSERT INTO COMMENT (id, deck_id, slide_id, element_id, parent_comment_id, body, mentions, status)` |
| **Đánh dấu Đã giải quyết / Mở lại** | `COMMENT` | `UPDATE COMMENT SET status = 'resolved' \| 'open', updated_at = NOW() WHERE id = ?` |
| **Đặt tên mốc phiên bản** | `VERSION_SNAPSHOT`, `ASSET` | `INSERT INTO VERSION_SNAPSHOT (id, deck_id, revision, label, is_milestone = true, payload_asset_id)` |
| **Khôi phục về mốc cũ** | `VERSION_SNAPSHOT`, `SLIDE`, `ELEMENT` | Nạp payload mốc cũ → tạo dòng `VERSION_SNAPSHOT` mới (không `DELETE` lịch sử) |
| **Chia sẻ / Đổi quyền thành viên** | `DECK_PERMISSION` | `INSERT ... ON CONFLICT DO UPDATE SET role = ?, allow_export = ?` |
| **Áp dụng Brand Kit cho bài** | `DECK`, `SLIDE_MASTER`, `THEME` | `UPDATE DECK SET brand_kit_id = ?` + `ApplyTheme { target_master_ids, theme_id }` |
| **Cập nhật Alt Text / Thứ tự đọc** | `ELEMENT` | `UPDATE ELEMENT SET alt_text = ?, is_decorative = ?, reading_order = ? WHERE id = ?` |
| **Tìm kiếm toàn văn tiếng Việt** | Chỉ mục FTS (`DECK`, `SLIDE`, `ELEMENT`, `COMMENT`) | `SELECT deck_id, slide_id, snippet FROM fts_slides WHERE fts_slides MATCH normalize_vi(?)` |

---

## 5. Các tình huống biên cần xử lý (Edge Cases)

| Tình huống | Cách hệ thống xử lý đúng |
| :--- | :--- |
| **Xóa một đối tượng đang có bình luận gắn vào** | Không làm mất lịch sử phản biện: giữ nguyên thread `COMMENT`, chuyển `element_id = null` kèm nhãn *"(Đối tượng đã bị xóa)"* và neo theo tọa độ `(anchor_x, anchor_y)` cũ. |
| **Hai người cùng kéo 1 hình khối hoặc sửa cùng 1 ô bảng lúc mất mạng** | CRDT hòa giải xác định khi kết nối lại (Last-Write-Wins cho `local_transform` theo logical clock; hòa giải ký tự cho văn bản) và tạo tự động 1 snapshot trước khi merge nếu phát hiện xung đột lớn. |
| **Người dùng `Viewer` mở công cụ DevTools trên Web cố gửi lệnh sửa** | Phân quyền được kiểm tra bắt buộc ở **Server (Authorization Layer)**; mọi thao tác ghi từ `Viewer`/`Commenter` (trừ tạo comment cho `Commenter`) bị từ chối với lỗi `403 Forbidden`. |
| **Chữ đặt trên ảnh nền phức tạp hoặc nền Gradient khi chạy Accessibility Checker** | Không chỉ lấy 1 màu nền phẳng; mẫu hóa (sample) vùng nền ngay sau khung chữ từ `SlideDisplayList` để tính độ tương phản tối thiểu, hoặc gắn nhãn *"Cần kiểm tra thủ công trên nền ảnh"* kèm gợi ý thêm lớp phủ tối (scrim). |
| **Lịch sử phiên bản lưu 50 mốc làm phình dung lượng ảnh/video** | Nhờ `ASSET` định danh theo mã băm **SHA-256**, tất cả `VERSION_SNAPSHOT` dùng chung binary media không bị nhân đôi; `AssetStore` GC chỉ xóa binary khi không còn được model, `undoStack`, passthrough **hoặc** bất kỳ snapshot nào còn giữ tham chiếu. |
| **Mở file `.pptx` có bình luận/Alt Text bằng bản VietSlide MVP** | Các trường mở rộng đi theo `schema_version` được bỏ qua an toàn khi đọc, bảo toàn qua `PackageRelGraph` khi lưu lại (nếu không sửa phần đó), không gây crash. |
| **Brand Kit bị Admin xóa hoặc cập nhật màu sau khi bài đã tạo** | Các bài đã tạo vẫn giữ nguyên `THEME` nội bộ (không tự vỡ giao diện bất ngờ); hiển thị thông báo nhẹ *"Brand Kit có bản cập nhật mới — Bấm để đồng bộ"*. |

---

## 6. Ghi chú kỹ thuật ngắn cho Dev

- **CRDT & Kiến trúc Sau MVP `[Giả định — Cần PoC]`:** Tách rõ `crates/collab` chứa adapter CRDT (ứng viên `yrs` hoặc `loro`) và giao thức WebSocket; `crates/model` và `crates/engine` MVP không bị kéo phụ thuộc mạng hay CRDT để giữ build gọn nhẹ.
- **Tương thích `AssetStore` GC với Version History:** Quy tắc Mark-and-Sweep GC tại [TECHNICAL.md](../TECHNICAL.md) (Mục 8) cần mở rộng tập gốc (GC roots) thêm danh sách `VERSION_SNAPSHOT` còn hiệu lực khi bật tính năng lịch sử phiên bản cục bộ.
- **WCAG Contrast trên `SlideDisplayList`:** Phép tính độ chói tương đối (Relative Luminance chuẩn W3C) phải chạy trên màu đã giải quyết xong chuỗi kế thừa (`Element → Placeholder → SlideMaster → Theme`) và tính đến `opacity` của phần tử.
- **Full-Text Search tiếng Việt:** Native Desktop dùng chỉ mục cục bộ (SQLite FTS5 hoặc `tantivy` trong thư mục AppData/Workspace) với bộ lọc bỏ dấu Unicode (`NFC` + `diacritic folding`) để tìm nhanh không dấu; Web WASM tìm trực tiếp trên Workspace API hoặc chỉ mục trong IndexedDB cho file cục bộ.
- **Tách biệt Native vs WASM cho Workspace:** Native Desktop hỗ trợ quét thư mục dự án trên đĩa cục bộ (`PlatformHost`); Web WASM quản lý không gian làm việc qua Cloud API (Sau MVP) hoặc danh sách file đã lưu trong OPFS.

---

## 7. Checklist nghiệm thu Chức năng 9

- [ ] Tạo, trả lời, `@mention`, Resolve và Reopen được luồng bình luận gắn trên cả slide lẫn đối tượng cụ thể; xóa đối tượng không làm mất thread bình luận.
- [ ] Tạo được mốc phiên bản thủ công (`Named Milestone`), xem Diff trực quan giữa 2 mốc (thêm/sửa/xóa slide & đối tượng) và khôi phục an toàn không xóa mất lịch sử mới hơn.
- [ ] *(Sau MVP)* Cộng tác thời gian thực đồng bộ được tối thiểu 2 client qua WebSocket/CRDT, hiển thị con trỏ nhiều người, Undo cục bộ không ảnh hưởng người khác, và phân quyền `Owner`/`Editor`/`Commenter`/`Viewer` được kiểm soát chặt ở server.
- [ ] Áp dụng Brand Kit cập nhật đúng bảng màu, font tiếng Việt, logo cho `SLIDE_MASTER` được chọn; chế độ `strict_lock` cảnh báo/chặn đúng khi dùng màu hoặc font ngoài chuẩn.
- [ ] Quản lý được Thư mục, Tag và Tìm kiếm toàn văn tiếng Việt (cả có dấu lẫn không dấu) trong nội dung slide, `SLIDE.notes` và `COMMENT`, bấm kết quả nhảy đúng trang.
- [ ] Accessibility Checker phát hiện chính xác lỗi tương phản WCAG (`< 4.5:1` / `< 3.0:1`), thiếu Alt Text, sai thứ tự đọc Screen Reader, cỡ chữ quá nhỏ (`< 14pt`) và thiếu tiêu đề slide; các nút sửa nhanh hoạt động đúng và lưu vào model.
