# Chức năng 4: Hiệu ứng Chuyển slide & Hoạt ảnh Đối tượng

> **Phạm vi:** Thiết lập hiệu ứng chuyển cảnh giữa các slide và hoạt ảnh cho từng đối tượng; tùy chỉnh thứ tự, thời lượng, độ trễ và phương thức kích hoạt.

---

## 1. Tổng quan chức năng

Chức năng 4 giúp bài thuyết trình sinh động và dẫn dắt người xem theo từng ý:
- **Hiệu ứng chuyển slide (Slide Transition):** Cách lật từ Trang A sang Trang B (mờ dần, trượt ngang, phóng to, lật trang...).
- **Hoạt ảnh đối tượng (Object Animation):** Làm từng chữ, ảnh, hình, bảng hoặc biểu đồ **Xuất hiện**, **Nhấn mạnh** hoặc **Biến mất** theo đúng thứ tự diễn giả muốn.
- **Bảng quản lý hoạt ảnh (Animation Pane):** Tùy chỉnh **thứ tự**, **thời lượng**, **độ trễ**, **cách kích hoạt** và bấm **Xem trước (Preview)** ngay khi soạn.

---

## 2. Bản chất dữ liệu (Cột trên `SLIDE` + Bảng `ANIMATION`)

- **Chuyển slide:** Lưu trực tiếp bằng 2 cột trên bảng **`SLIDE`**:
  - `transition_type`: `"none" | "fade" | "push_left" | "push_right" | "push_up" | "push_down" | "wipe" | "zoom" | "flip"`
  - `transition_ms`: thời lượng chuyển cảnh tính bằng mili-giây (VD: `500` = 0.5 giây).
- **Hoạt ảnh đối tượng:** Lưu trong bảng **`ANIMATION`** (quan hệ `SLIDE 1–N ANIMATION` và `ELEMENT 1–N ANIMATION`):

```json
[
  { "id": 1, "slideId": 2, "elementId": 201, "category": "entrance", "effect": "fade_in",  "trigger": "on_click",   "durationMs": 500, "delayMs": 0,   "order": 0 },
  { "id": 2, "slideId": 2, "elementId": 202, "category": "entrance", "effect": "fly_in",   "trigger": "with_prev",  "durationMs": 600, "delayMs": 100, "order": 1 },
  { "id": 3, "slideId": 2, "elementId": 202, "category": "emphasis", "effect": "pulse",    "trigger": "after_prev", "durationMs": 400, "delayMs": 200, "order": 2 },
  { "id": 4, "slideId": 2, "elementId": 201, "category": "exit",     "effect": "fade_out", "trigger": "on_click",   "durationMs": 400, "delayMs": 0,   "order": 3 }
]
```

*(Một đối tượng có thể gắn **nhiều dòng `ANIMATION` nối tiếp nhau** — ví dụ: vừa bay vào, sau đó nhấn mạnh rung nhẹ, cuối cùng mờ biến mất).*

---

## 3. Luồng sử dụng chi tiết

### Luồng 4.1 — Thiết lập Hiệu ứng chuyển slide (Transition)
1. Người dùng chọn 1 slide → mở panel **Chuyển cảnh (Transitions)**.
2. Chọn 1 hiệu ứng (`Không có`, `Mờ dần`, `Đẩy trái/phải/lên/xuống`, `Quét`, `Phóng to`, `Lật`) và kéo thanh chỉnh **Thời lượng** (VD: `0.5s` – `2.0s`).
3. Hệ thống chạy xem thử hiệu ứng ngay trên trang hiện tại.
4. *(Tùy chọn)* Bấm nút **`Áp dụng cho tất cả slide`** → cập nhật đồng loạt `transition_type` và `transition_ms` cho mọi slide trong bài.

---

### Luồng 4.2 — Gán Hoạt ảnh & Tùy chỉnh trên Animation Pane

#### 3 nhóm hiệu ứng hoạt ảnh
| Nhóm (`category`) | Hiệu ứng hỗ trợ | Hành vi hiển thị |
| :--- | :--- | :--- |
| **1. Xuất hiện (`entrance`)** | `Fade In` (Hiện dần), `Fly In` (Bay vào), `Zoom In` (Phóng to vào), `Bounce` (Nảy vào) | Khi mới mở slide, đối tượng **bị ẩn sẵn**; đến lượt chạy mới hiện ra. |
| **2. Nhấn mạnh (`emphasis`)** | `Pulse` (Nhấp nháy nhẹ), `Shake` (Lắc), `Grow` (Phóng lớn nhẹ) | Đối tượng đang hiện sẵn trên trang, đến lượt sẽ tạo chuyển động gây chú ý. |
| **3. Biến mất (`exit`)** | `Fade Out` (Mờ dần), `Fly Out` (Bay ra), `Zoom Out` (Thu nhỏ biến mất) | Sau khi chạy xong, đối tượng **ẩn khỏi trang**. |

#### 4 thông số tùy chỉnh cho mỗi dòng hoạt ảnh trên Animation Pane
1. **Thứ tự (`order`):** Kéo thả dòng hoạt ảnh lên/xuống (hoặc bấm mũi tên `↑` / `↓`) để đổi thứ tự chạy; trên canvas hiện số thứ tự nhỏ (`1`, `2`, `3`...) ở góc đối tượng.
2. **Phương thức kích hoạt (`trigger`):**
   - **Khi bấm (`on_click`):** Đứng chờ người thuyết trình bấm chuột / nhấn `Space` mới chạy.
   - **Cùng lúc với trước (`with_prev`):** Tự chạy song song cùng thời điểm với dòng liền trên.
   - **Sau hiệu ứng trước (`after_prev`):** Chờ dòng liền trên chạy xong mới tự động chạy tiếp.
3. **Thời lượng (`duration_ms`):** Hiệu ứng kéo dài bao lâu (VD: `0.5 giây`).
4. **Độ trễ (`delay_ms`):** Chờ thêm bao lâu sau mốc kích hoạt mới bắt đầu chạy (VD: chờ `0.3 giây`).

---

### Luồng 4.3 — Cách gom thành "Bước bấm" (`ClickStep`) khi Trình chiếu & Preview
Từ bảng `ANIMATION` sắp xếp theo `order`, hệ thống tự gom thành các **Bước bấm (`ClickStep`)**:
- Mỗi dòng có `trigger = "on_click"` mở đầu **1 Bước bấm mới**.
- Các dòng `with_prev` và `after_prev` nằm ngay sau nó được gom chung vào **cùng Bước bấm đó**.
- Nhờ vậy:
  - Khi bấm **Xem trước (Preview)** trong Editor: chạy lần lượt toàn bộ các bước để diễn giả kiểm tra nhịp điệu.
  - Khi **Trình chiếu (Chức năng 3)**: mỗi lần nhấn `Space`, chạy đúng 1 Bước bấm; và Presenter View biết chính xác bước tiếp theo là chạy hiệu ứng nào hay sang slide mới.

---

## 4. Bảng tra nhanh CRUD (Thao tác ↔ Bảng & Cột)

| Thao tác người dùng | Bảng tác động | Lệnh SQL tương đương |
| :--- | :--- | :--- |
| **Chọn hiệu ứng chuyển slide** | `SLIDE` | `UPDATE SLIDE SET transition_type = ?, transition_ms = ? WHERE id = ?` |
| **Áp dụng chuyển slide cho tất cả** | `SLIDE` | `UPDATE SLIDE SET transition_type = ?, transition_ms = ? WHERE deck_id = ?` |
| **Thêm hoạt ảnh cho đối tượng** | `ANIMATION` | `INSERT INTO ANIMATION (slide_id, element_id, category, effect, trigger, duration_ms, delay_ms, order)` |
| **Kéo đổi thứ tự trên Animation Pane** | `ANIMATION` | `UPDATE ANIMATION SET order = ? WHERE id = ?` |
| **Đổi thời lượng / độ trễ / kích hoạt** | `ANIMATION` | `UPDATE ANIMATION SET trigger = ?, duration_ms = ?, delay_ms = ? WHERE id = ?` |
| **Xóa 1 dòng hoạt ảnh** | `ANIMATION` | `DELETE FROM ANIMATION WHERE id = ?` |

---

## 5. Các tình huống biên cần xử lý (Edge Cases)

| Tình huống | Cách hệ thống xử lý đúng |
| :--- | :--- |
| **Xóa 1 đối tượng trên slide khi đối tượng đó đang có hoạt ảnh** | Tự động xóa kèm (`CASCADE DELETE`) toàn bộ dòng `ANIMATION` có `element_id` tương ứng; bấm `Ctrl + Z` khôi phục lại cả đối tượng lẫn hoạt ảnh. |
| **Chạy hoạt ảnh có làm lệch tọa độ gốc `x, y` của đối tượng không?** | **Không.** Trong lúc chạy hiệu ứng bay/phóng/mờ, Lớp 3 chỉ cộng độ lệch tạm thời lúc vẽ — dữ liệu gốc trong `ELEMENT` giữ nguyên 100%. |
| **Hiệu ứng đầu tiên trên trang là `with_prev` hoặc `after_prev`** | Tự động chạy ngay khi kết thúc hiệu ứng chuyển slide vào trang (không cần người dùng bấm chuột). |
| **Nhân bản 1 slide có nhiều hoạt ảnh (`Ctrl + D`)** | Clone toàn bộ `ANIMATION` của slide đó và ánh xạ lại `element_id` sang ID của các đối tượng mới trên trang bản sao. |

---

## 6. Ghi chú kỹ thuật ngắn cho Dev

- Logic gom `ClickStep` và tính độ lệch theo thời gian `t` nằm ở `crates/anim`; lệnh CRUD nằm ở `crates/engine/src/cmd/`; vẽ hiệu ứng chuyển cảnh 2 slide & hoạt ảnh đạt ngưỡng mục tiêu `p95 ≤ 16.7ms/frame` nằm ở `crates/render`.
- Lưu/mở `.pptx` ánh xạ sang `<p:transition>` và `<p:timing>` trong `ppt/slides/slide*.xml` (`crates/pptx`).

---

## 7. Checklist nghiệm thu Chức năng 4

- [ ] Thiết lập được đầy đủ hiệu ứng chuyển slide, chỉnh thời lượng và bấm **Áp dụng cho tất cả slide**.
- [ ] Gán được 3 nhóm hoạt ảnh (*Xuất hiện, Nhấn mạnh, Biến mất*) cho từng đối tượng (kể cả gắn nhiều hoạt ảnh lên cùng 1 đối tượng).
- [ ] Chỉnh được thứ tự (kéo thả), thời lượng, độ trễ và 3 kiểu kích hoạt (`Khi bấm`, `Cùng lúc`, `Sau đó`) trên Animation Pane.
- [ ] Nút **Preview** trong Editor và chế độ **Trình chiếu** chạy khớp 100% đúng thứ tự, nhịp thời gian và không làm lệch tọa độ gốc của đối tượng.
- [ ] Xóa đối tượng tự xóa sạch hoạt ảnh đi kèm; `Ctrl + Z` hoàn tác chính xác.
