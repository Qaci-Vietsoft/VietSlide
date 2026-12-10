# Chức năng 3: Chế độ Trình chiếu & Màn hình Người thuyết trình

> **Phạm vi:** Trình chiếu toàn màn hình, điều hướng slide, hiển thị ghi chú diễn giả, đồng hồ, thời gian trình chiếu và xem trước slide kế tiếp.

---

## 1. Tổng quan chức năng

Khi soạn xong bài và bấm **Trình chiếu (`F5`)**, VietSlide tách làm **2 màn hình chạy song song**:
- **Màn hình cho khán giả (Audience View):** Phóng toàn màn hình (máy chiếu / TV), chỉ hiện slide sạch đẹp, chạy mượt hiệu ứng và video/âm thanh.
- **Màn hình cho người thuyết trình (Presenter View):** Hiện trên màn hình laptop riêng của diễn giả, gồm 4 khu vực: **Slide đang chiếu**, **Xem trước slide kế tiếp**, **Ghi chú diễn giả** và **Đồng hồ + Thời gian trình chiếu**.

---

## 2. Bản chất dữ liệu (Lưu vĩnh viễn vs Tạm trên RAM)

Chức năng 3 **không tạo thêm bảng mới trong file `.pptx`**, mà tách rõ 2 loại dữ liệu:

### 2.1 Dữ liệu lưu trong ERD (đã có sẵn trên bảng `SLIDE`)
- `SLIDE.notes` *(text)*: Ghi chú nhắc bài của diễn giả cho từng slide (nhập sẵn ở khung Ghi chú phía dưới màn hình soạn thảo).
- `SLIDE.hidden` *(boolean)*: Slide nào `hidden = true` sẽ bị bỏ qua khi trình chiếu.

### 2.2 Trạng thái tạm trên RAM (`PresentationSession` — tắt trình chiếu là hủy)
```json
{
  "visibleSlideIds": [1, 2, 4, 5],
  "currentSlideIndex": 1,
  "clickStepIndex": 0,
  "blankScreen": null,
  "notesFontScale": 1.2,
  "timer": { "running": true, "elapsedSeconds": 145 }
}
```
- **Native Desktop:** Mở 2 cửa sổ OS độc lập (Audience + Presenter) đọc chung đúng 1 object `PresentationSession` trên RAM (ngưỡng đồng bộ mục tiêu `≤ 33ms`).
- **Trình duyệt WASM:** Mở tab thứ 2 đồng bộ `PresentationSession` qua `BroadcastChannel` (ngưỡng đồng bộ mục tiêu `≤ 100ms`; nếu trình duyệt chặn pop-up sẽ tự chuyển sang chế độ **Presenter Overlay** dự phòng).

---

## 3. Luồng sử dụng chi tiết

### Luồng 3.1 — Khởi chạy & Điều hướng Slide

| Thao tác | Phím tắt / Nút bấm | Hệ thống xử lý & Kết quả |
| :--- | :--- | :--- |
| **Bắt đầu từ đầu** | Bấm **Trình chiếu** hoặc `F5` | Lọc bỏ các trang `hidden = true`, tạo `PresentationSession` tại trang đầu tiên, mở toàn màn hình. |
| **Bắt đầu từ trang hiện tại** | `Shift + F5` | Mở trình chiếu bắt đầu ngay tại trang đang chọn trong Editor. |
| **Mở kèm Presenter View** | Bấm **Trình chiếu → Màn hình người thuyết trình** | Mở đồng thời cửa sổ Audience (toàn màn hình) và cửa sổ Presenter (màn hình điều khiển). |
| **Bước tiếp theo (`Next`)** | `Space`, `Enter`, `→`, `PageDown`, Click chuột | Nếu trang hiện tại còn bước hoạt ảnh chưa chạy → chạy hoạt ảnh bước kế; nếu đã hết → chạy hiệu ứng chuyển sang trang kế tiếp (hoặc màn hình kết thúc). |
| **Quay lại (`Prev`)** | `←`, `PageUp`, `Backspace` | Lùi 1 bước hoạt ảnh hoặc quay về trang trước. |
| **Nhảy nhanh trang bất kỳ** | Click thumbnail dưới đáy Presenter View hoặc gõ `<số trang> + Enter` | Chuyển thẳng `currentSlideIndex` tới trang đó. |
| **Tạm che màn hình** | Phím `B` (màn đen) / `W` (màn trắng) | Audience View chuyển sang đen/trắng để khán giả tập trung nghe diễn giả; bấm lại để hiện slide. |
| **Thoát trình chiếu** | Phím `Esc` hoặc nút **Kết thúc** | Dừng toàn bộ video/âm thanh đang phát, đóng cửa sổ trình chiếu và hủy `PresentationSession`. |

---

### Luồng 3.2 — 4 khu vực trên Màn hình Người thuyết trình (Presenter View)

```text
┌────────────────────────────────────────────────────────────────────┐
│  [Đồng hồ: 14:35:10]   [Đã nói: 02:25] [Tạm dừng] [Đặt lại]   [X]  │
├───────────────────────────────────┬────────────────────────────────┤
│                                   │  XEM TRƯỚC KẾ TIẾP             │
│         SLIDE HIỆN TẠI            │  (Bước hoạt ảnh kế hoặc        │
│       (Khán giả đang thấy)        │   Slide tiếp theo)             │
│                                   ├────────────────────────────────┤
│                                   │  GHI CHÚ DIỄN GIẢ    [A-] [A+] │
│                                   │  • Nhấn mạnh doanh thu Q4      │
│                                   │  • Hỏi khán giả câu số 2       │
├───────────────────────────────────┴────────────────────────────────┤
│  [< Trước]   Trang 2 / 12   [Tiếp >]   [Đen (B)] [Trắng (W)]       │
│  [Thumb 1] [Thumb 2*] [Thumb 3] [Thumb 4] ...                      │
└────────────────────────────────────────────────────────────────────┘
```

1. **Slide hiện tại:** Hiển thị đồng bộ y hệt màn hình khán giả.
2. **Xem trước kế tiếp (Next Preview):** Nếu trang hiện tại còn bước hoạt ảnh tiếp theo → chiếu trước trạng thái sau bước đó; nếu đã hết hoạt ảnh → chiếu trước trang kế tiếp.
3. **Ghi chú diễn giả (Speaker Notes):** Đọc `SLIDE.notes` của trang hiện tại, có thanh cuộn riêng và nút `A+` / `A-` phóng to/thu nhỏ chữ cho dễ nhìn từ xa.
4. **Đồng hồ & Thời gian trình chiếu:**
   - **Đồng hồ hệ thống:** Giờ thực tế (`HH:MM:SS`).
   - **Thời gian trình chiếu (Timer):** Tự đếm từ `00:00` lúc bắt đầu, có nút **Tạm dừng / Tiếp tục** và **Đặt lại `00:00`**.

---

## 4. Bảng tra nhanh CRUD (Tác động lên dữ liệu)

| Thao tác | Bảng / Object tác động | Hành động |
| :--- | :--- | :--- |
| **Gõ ghi chú diễn giả trong lúc soạn bài** | `SLIDE` | `UPDATE SLIDE SET notes = '...' WHERE id = ?` |
| **Bấm Trình chiếu (`F5`)** | `SLIDE` *(chỉ đọc)* + `PresentationSession` *(RAM)* | `SELECT * FROM SLIDE WHERE hidden = false ORDER BY order` |
| **Chuyển trang / Chạy bước / Che màn hình / Bấm giờ** | `PresentationSession` *(RAM)* | Cập nhật trạng thái tạm (không sửa dữ liệu bài thuyết trình) |

---

## 5. Các tình huống biên cần xử lý (Edge Cases)

| Tình huống | Cách hệ thống xử lý đúng |
| :--- | :--- |
| **Tất cả các trang trong bài đều bị đánh dấu Ẩn (`hidden = true`)** | Hiển thị thông báo *"Không có slide nào khả dụng để trình chiếu"* thay vì mở màn hình đen trống. |
| **Diễn giả bấm `Next` liên tục khi hiệu ứng đang chạy dở** | Nhảy nhanh (`fast-forward`) hoàn tất ngay bước đang chạy rồi mới chuyển bước tiếp theo, không làm kẹt/lệch trạng thái 2 màn hình. |
| **Đóng cửa sổ Audience hoặc Presenter giữa chừng** | Tự động đóng cửa sổ còn lại và dừng toàn bộ âm thanh/video đang chạy. |
| **Máy chỉ cắm 1 màn hình nhưng bấm Presenter View** | Vẫn cho mở cửa sổ Presenter (dạng cửa sổ thường) để diễn giả tập dượt (rehearse) thử bài trước khi lên thuyết trình. |

---

## 6. Ghi chú kỹ thuật ngắn cho Dev

- `PresentationSession` quản lý trong `crates/engine`; giao diện 2 cửa sổ dùng `egui` Multi-Viewport (`ctx.show_viewport_immediate`) ở `apps/vietslide-desktop` và `BroadcastChannel` ở `apps/vietslide-web`.
- Ghi chú diễn giả ánh xạ sang `ppt/notesSlides/notesSlide*.xml` trong `crates/pptx`.

---

## 7. Checklist nghiệm thu Chức năng 3

- [ ] `F5` / `Shift + F5` mở toàn màn hình đúng tỉ lệ `16:9` / `4:3`, bỏ qua đúng các slide bị ẩn.
- [ ] Điều hướng mượt bằng phím `Space`, `Enter`, `←`/`→`, `B` (đen), `W` (trắng), `Esc` (thoát).
- [ ] Presenter View đồng bộ trong ngưỡng mục tiêu (`≤ 33ms` Native / `≤ 100ms` WASM); hiện đúng Slide hiện tại, Next Preview (bước hoạt ảnh kế hoặc slide kế), Ghi chú diễn giả (`A+`/`A-`), Đồng hồ thực & Timer (Tạm dừng/Đặt lại).
- [ ] Lưu `.pptx` và mở lại vẫn giữ nguyên toàn bộ `SLIDE.notes`.
