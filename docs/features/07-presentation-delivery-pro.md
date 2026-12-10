# Chức năng 7: Trình chiếu chuyên nghiệp & Tương tác Khán giả (Pro Delivery & Audience Tools)

> **Phạm vi:** Các công cụ hỗ trợ diễn giả thuyết trình sống động trước khán giả (Con trỏ Laser, Bút vẽ trực tiếp, Phóng to/Spotlight, Phụ đề tiếng Việt thời gian thực), công cụ chuẩn bị & tự động hóa trình chiếu (Ghi hình thành Video, Diễn tập canh giờ & Kiosk Mode, Bộ trình chiếu tùy chỉnh) và Điều khiển từ xa qua điện thoại bằng mã QR.

---

## 1. Tổng quan & Kiến trúc Runtime vs. Dữ liệu lưu trữ

Khác với các chức năng soạn thảo, phần lớn thao tác trong lúc trình chiếu là **trạng thái phiên chạy tạm trên RAM (`PresentationSession`)** để không làm thay đổi file `.pptx` ngoài ý muốn. Chỉ những dữ liệu người dùng chủ động xác nhận lưu (như *Bộ trình chiếu tùy chỉnh*, *Thời gian diễn tập* hoặc *Giữ lại nét bút vẽ sau buổi chiếu*) mới đi qua Command Bus để ghi vào `DECK` / `SLIDE` / `ELEMENT`.

| # | Tính năng con | Lưu xuống `.pptx`? | Phạm vi chính |
| :---: | :--- | :---: | :--- |
| **7.1** | **Con trỏ Laser** *(Laser Pointer)* | Không *(RAM only)* | Chỉ điểm trực tiếp, đồng bộ từ Presenter → Audience. |
| **7.2** | **Bút vẽ & Bút dạ quang** *(Live Ink Annotations)* | Tùy chọn *(Hỏi khi kết thúc)* | Vẽ chú thích/khoanh tròn trực tiếp khi chiếu; giữ thành `ELEMENT` hoặc xóa bỏ. |
| **7.3** | **Phóng to chi tiết & Đèn rọi** *(Zoom-in / Spotlight)* | Không *(RAM only)* | Phóng to `2x–4x` vùng bảng/code nhỏ hoặc làm tối xung quanh con trỏ. |
| **7.4** | **Phụ đề trực tiếp tiếng Việt** *(Live Captions)* | Không *(có thể xuất `.srt`)* | Nhận diện giọng nói tiếng Việt và hiện phụ đề thời gian thực trên slide. |
| **7.5** | **Ghi hình thuyết trình thành Video** *(Record Slideshow)* | Xuất file rời *(WebM/MP4)* | Ghi đồng bộ màn hình slide + laser/ink + giọng nói + webcam PiP. |
| **7.6** | **Diễn tập canh giờ & Kiosk Mode** *(Rehearse Timings)* | Có *(`SLIDE.auto_advance_ms`)* | Đo thời lượng từng slide khi tập nói và cho chạy lặp tự động tại quầy triển lãm. |
| **7.7** | **Bộ trình chiếu tùy chỉnh** *(Custom Slide Shows)* | Có *(`DECK.custom_shows`)* | Chọn lọc và sắp xếp lại danh sách slide cho từng đối tượng khán giả từ 1 bài gốc. |
| **7.8** | **Điều khiển từ xa qua điện thoại** *(QR Remote Control)* | Không *(RAM / Session)* | Quét mã QR trên màn hình Presenter để chuyển slide, xem ghi chú và bật laser từ điện thoại. |

---

## 2. Bản chất dữ liệu (Runtime `PresentationSession` & Mở rộng ERD)

### 2.1 Trạng thái tạm trên RAM (`PresentationSession`)
Không ghi xuống cơ sở dữ liệu trừ khi được commit rõ ràng:

```json
{
  "sessionId": "sess_9f2a",
  "activeCustomShowId": "show_exec_5m",
  "currentSlideId": 14,
  "currentAnimStep": 2,
  "pointerMode": "laser",
  "laserPos": { "x": 1240.5, "y": 512.0, "visible": true },
  "viewportZoom": { "scale": 2.5, "centerX": 960.0, "centerY": 540.0, "spotlight": false },
  "liveCaptions": { "enabled": true, "lang": "vi-VN", "latestText": "Doanh thu quy 4 tang 28 phan tram..." },
  "inkStrokesBySlide": {
    "14": [
      { "id": "ink_1", "tool": "highlighter", "color": "#FACC15", "width": 24, "opacity": 0.45, "points": [[320, 410], [580, 415]] }
    ]
  },
  "remotePairing": { "enabled": true, "pin": "482910", "connectedDevices": 1 }
}
```

### 2.2 Dữ liệu bền vững lưu trong `.pptx` (Mở rộng `DECK`, `SLIDE`, `ELEMENT`)
- **Bảng `DECK`:** Bổ sung `custom_shows` (JSON hoặc bảng logic `CUSTOM_SHOW`) và `kiosk_config` (`{ "enabled": true, "loop": true, "lockEscWithPin": false }`).
- **Bảng `SLIDE`:** Bổ sung `auto_advance_ms` (`int | null` — thời gian tự động chuyển trang sau khi kết thúc hoạt ảnh, dùng cho Rehearse Timings & Kiosk Mode).
- **Bảng `ELEMENT`:** Khi người dùng chọn **Giữ nét vẽ** sau buổi chiếu, từng nét trong `inkStrokesBySlide` được commit thành `ELEMENT (type = "shape", shapeKind = "ink_stroke")` thuộc `slide_id` tương ứng (hỗ trợ `parent_id` nhóm toàn bộ nét vẽ của slide đó thành 1 `group` để dễ di chuyển/xóa sau này).

```json
// DECK.custom_shows — Bộ trình chiếu tùy chỉnh
[
  { "id": "show_exec_5m", "name": "Bản tóm tắt 5 phút (Ban Giám Đốc)", "slideIds": [1, 3, 7, 12, 20] },
  { "id": "show_tech_30m", "name": "Bản chi tiết Kỹ thuật", "slideIds": [1, 2, 4, 5, 6, 8, 9, 10, 20] }
]
```

### Kiến trúc đồng bộ Presenter ↔ Audience ↔ Điện thoại Remote

```mermaid
flowchart LR
    Phone["Dien thoai (Trinh duyet quet QR)"] <-->|"WebSocket + PIN (LAN hoac Relay)"| Session["PresentationSession (RAM)"]
    Presenter["Man hinh Presenter (Dieu khien + Ghi chu)"] <-->|"Command / Event"| Session
    Session -->|"SlideDisplayList + Overlay (Laser / Ink / Zoom / Caption)"| Audience["Man hinh Audience (May chieu)"]
    Session -.->|"Ghi hinh (Tuy chon)"| Recorder["Video Recorder (Pure Rust WebM / optional FFmpeg / WASM MediaRecorder)"]
```

---

## 3. Luồng sử dụng chi tiết

### Luồng 7.1 — Con trỏ Laser (Laser Pointer)
1. Trong lúc trình chiếu, diễn giả giữ phím `Ctrl + Chuột trái` (hoặc nhấn `L` để bật/tắt cố định chế độ Laser) và di chuyển chuột trên màn hình Presenter hoặc Audience.
2. Hệ thống chuyển đổi tọa độ chuột về hệ tọa độ logic `1920 × 1080` của slide và vẽ lớp phủ (overlay) chấm tròn đỏ phát sáng kèm vệt đuôi mờ ngắn (~150ms) trên **cả 2 màn hình**.
3. Khi thả chuột hoặc nhấn `L` lần nữa, chấm Laser biến mất ngay, không để lại dấu vết trên slide.

### Luồng 7.2 — Bút vẽ & Bút dạ quang chú thích trực tiếp (Live Ink Annotations)
1. Nhấn `P` (Bút vẽ nét đặc — Pen), `H` (Bút dạ quang bán trong suốt — Highlighter), hoặc `E` (Cục tẩy xóa từng nét); chọn nhanh màu mực (*Đỏ, Xanh dương, Vàng, Đen, Trắng*) trên thanh công cụ mờ góc dưới trái (hoặc bảng điều khiển Presenter).
2. Diễn giả vẽ khoanh tròn biểu đồ, gạch chân chữ trực tiếp trên slide đang chiếu. Các điểm tọa độ được làm mượt (smoothing) và lưu tạm vào `PresentationSession.inkStrokesBySlide[slide_id]`.
3. Chuyển sang slide khác rồi quay lại slide cũ → các nét vẽ vẫn còn nguyên trong suốt phiên chiếu đó (có nút `Ctrl + E` hoặc nút **Xóa mực trang này** để lau sạch nhanh).
4. **Khi nhấn `Esc` kết thúc trình chiếu** *(nếu có ít nhất 1 nét vẽ)*: Hệ thống hiện hộp thoại xác nhận:
   - **Giữ lại nét vẽ (Keep):** Chuyển các nét vẽ của từng slide thành 1 nhóm `ELEMENT (type = "group")` chứa các `ink_stroke` và commit qua Command Bus (có thể `Ctrl + Z` hoàn tác ngay trong Editor).
   - **Xóa bỏ (Discard):** Hủy toàn bộ `inkStrokesBySlide` trên RAM, file `.pptx` giữ nguyên trạng thái sạch ban đầu.

### Luồng 7.3 — Phóng to vùng chi tiết & Đèn rọi (Zoom-in / Spotlight)
1. **Phóng to (Zoom-in):** Nhấn phím `Z` (hoặc bấm biểu tượng kính lúp trên Presenter View) → khung chọn vùng sáng hiện ra theo con trỏ → click chuột vào vùng bảng số liệu/khối code cần xem rõ → màn hình Audience phóng to mượt (`2x`, có thể lăn chuột lên tối đa `4x`).
2. Kéo chuột để lia (pan) sang các vùng lân cận trên slide; nhấn `Esc` hoặc chuột phải để thu về toàn trang `100%` (không thoát trình chiếu khi đang ở trạng thái zoom).
3. **Đèn rọi (Spotlight):** Nhấn `S` (hoặc bật từ thanh công cụ Presenter) → phủ lớp nền tối bán trong suốt (`opacity = 0.65`) lên toàn bộ slide, chỉ đục sáng một vùng tròn/chữ nhật di chuyển theo con trỏ chuột (có thể chỉnh bán kính bằng `Ctrl + Cuộn chuột`).

### Luồng 7.4 — Phụ đề trực tiếp tiếng Việt (Live Captions)
1. Trước hoặc trong khi chiếu, bấm nút **Bật Phụ đề (`C`)** → chọn nguồn Micro, ngôn ngữ nói (*Tiếng Việt `vi-VN`*, *Tiếng Anh `en-US`*), vị trí hiển thị (*Mép dưới đè lên slide*, *Dưới khung slide — co nhẹ nội dung*, hoặc *Mép trên*) và cỡ chữ.
2. Luồng âm thanh micro được gửi theo từng đoạn nhỏ (chunk) tới bộ nhận diện giọng nói (STT):
   - **Chế độ Mặc định (WASM / Online):** Dùng Web Speech API của trình duyệt (khi được hỗ trợ) hoặc endpoint STT cấu hình sẵn.
   - **Chế độ Ngoại tuyến / Riêng tư (Native Desktop — Sau MVP):** Hỗ trợ kết nối mô hình STT cục bộ (VD: Whisper local server) để không gửi âm thanh cuộc họp nội bộ ra ngoài Internet.
3. Văn bản nhận diện hiện tối đa 2 dòng chữ có nền đen mờ độ tương phản cao; tự động cuộn dòng cũ khi diễn giả nói tiếp. Kết thúc buổi chiếu có tùy chọn **Xuất biên bản phụ đề (`.srt` / `.txt`)**.

### Luồng 7.5 — Ghi hình thuyết trình kèm giọng nói & webcam (Record Slideshow → Video)
1. Từ menu **Trình chiếu → Ghi hình thuyết trình**, mở giao diện **Recording Studio** (tương tự Presenter View nhưng có thêm nút **Ghi / Tạm dừng / Ghi lại trang hiện tại**, thanh đo âm lượng micro và khung preview Webcam).
2. Diễn giả chọn nguồn Micro, bật/tắt **Webcam PiP** (chọn vị trí 1 trong 4 góc, khung tròn hoặc chữ nhật bo góc, có thể tắt webcam riêng trên từng slide).
3. Bấm **Bắt đầu ghi** (đếm ngược `3 → 2 → 1`) → diễn giả trình bày bình thường (toàn bộ chuyển slide, hoạt ảnh, con trỏ Laser và nét bút Ink đều được thu lại đúng nhịp).
4. Cho phép **Ghi lại riêng trang hiện tại** nếu nói vấp (ghi đè phân đoạn thời gian của slide đó mà không phải thu lại từ đầu bài).
5. Bấm **Xuất Video** → kết xuất thành file video hoàn chỉnh tuân thủ chặt **Chính sách Codec (`TECHNICAL.md`, Mục 2)**:
   - **Native — Phương án A (Thuần Rust mặc định):** Xuất container `WebM` (video AV1/VP8 hoặc chuỗi frame + audio Opus/Vorbis tùy encoder thuần Rust đạt PoC).
   - **Native — Phương án B (Feature `native-ffmpeg`):** Xuất `MP4 (H.264 + AAC)` hoặc `WebM` theo bộ codec được đóng gói và xác nhận qua PoC.
   - **WASM (Trình duyệt):** Ghi trực tiếp bằng `Canvas.captureStream()` + `MediaRecorder API` xuất file `.webm` (không cần tải FFmpeg WASM nặng máy).

### Luồng 7.6 — Diễn tập canh giờ tự động (Rehearse Timings) & Kiosk Mode
1. **Diễn tập canh giờ:** Bấm **Trình chiếu → Diễn tập canh giờ** → giao diện chiếu chạy kèm đồng hồ đếm **Thời gian trang hiện tại** và **Tổng thời gian bài**.
2. Diễn giả tập nói và bấm chuyển từng bước hoạt ảnh / chuyển slide như thật (có nút *Tạm dừng* và *Đặt lại giờ trang này*).
3. Khi kết thúc slide cuối, hệ thống báo tổng thời lượng (VD: *"Tổng thời gian: 08:42. Bạn có muốn lưu thời gian tự chuyển cho từng slide không?"*). Nếu chọn **Lưu**, ghi `auto_advance_ms` vào từng `SLIDE`.
4. **Kiosk Mode (Tự chạy lặp tại quầy/màn hình sảnh):**
   - Trong **Thiết lập Trình chiếu**, chọn chế độ **Kiosk (Toàn màn hình tự chạy)** + bật **Dùng thời gian đã diễn tập** + **Lặp lại liên tục khi hết bài**.
   - Khi chạy Kiosk Mode: slide tự chuyển theo `auto_advance_ms` (nếu slide chưa có timing thì dùng mặc định, VD `5000ms`), vô hiệu hóa click chuột chuyển trang ngẫu nhiên (chỉ cho phép bấm các **Action Buttons / Hyperlinks** của Chức năng 6), và chỉ thoát được bằng phím `Esc` (hoặc nhập mã PIN nếu người dùng bật khóa).

### Luồng 7.7 — Bộ trình chiếu tùy chỉnh (Custom Slide Shows)
1. Bấm **Trình chiếu → Bộ trình chiếu tùy chỉnh → Tạo mới**.
2. Đặt tên kịch bản (VD: *"Gặp khách hàng A — 10 phút"*), tick chọn các slide cần đưa vào từ danh sách bài gốc và kéo thả sắp xếp lại thứ tự chiếu riêng (thậm chí có thể lặp lại 1 slide tóm tắt ở đầu và cuối).
3. Hệ thống chỉ lưu mảng `slideIds` tham chiếu trong `DECK.custom_shows` — **không sao chép trùng lặp dữ liệu slide hay `ASSET`**.
4. Khi bấm **Trình chiếu → Chọn kịch bản**, hệ thống chỉ nạp và đánh số trang theo danh sách `slideIds` của bộ đó (VD: `1/6` thay vì `1/40`). Sửa nội dung trên slide gốc sẽ tự động cập nhật ở mọi Custom Show.

### Luồng 7.8 — Điều khiển từ xa qua điện thoại (QR Code Remote Control)
1. Trên màn hình Presenter View (hoặc trước khi chiếu), bấm **Kết nối Điện thoại (QR Remote)**.
2. Hệ thống sinh một **Mã QR** + **Mã PIN 6 số** (có hiệu lực theo phiên) hiển thị trên màn hình diễn giả (không lộ lên màn hình Audience).
3. Diễn giả mở camera điện thoại quét QR → trình duyệt điện thoại mở trang điều khiển gọn nhẹ (không cần cài app di động):
   - Nút lớn **Tiếp theo / Quay lại** (hỗ trợ vuốt trái/phải và bấm nút tăng/giảm âm lượng nếu trình duyệt hỗ trợ).
   - Hiển thị **Ghi chú diễn giả (`SLIDE.notes`)**, **Đồng hồ bấm giờ** và ảnh thu nhỏ slide hiện tại / tiếp theo.
   - Chế độ **Trackpad Laser:** chạm và rê ngón tay trên màn hình điện thoại để điều khiển chấm Laser Pointer trên máy chiếu.
4. Diễn giả có thể bấm **Ngắt kết nối tất cả thiết bị** ngay trên Presenter View bất kỳ lúc nào.

---

## 4. Khác biệt nền tảng: Native Desktop vs. Web Browser (WASM)

Mọi tính năng phụ thuộc phần cứng (màn hình phụ, micro, camera, mạng LAN, codec video) đều đi qua trait `PlatformHost` (`TECHNICAL.md`, Mục 7):

| Tính năng | Native Desktop (Windows / macOS / Linux) | Web Browser (WASM) |
| :--- | :--- | :--- |
| **Laser / Ink / Zoom / Spotlight** | Đồng bộ trực tiếp trong RAM giữa 2 cửa sổ `egui` Multi-Viewport (`≤ 33ms`). | Đồng bộ giữa 2 tab qua `BroadcastChannel` (`≤ 100ms`); fallback **Presenter Overlay** nếu trình duyệt chặn pop-up. |
| **Phụ đề trực tiếp (Live Captions)** | Thu micro qua OS audio API; hỗ trợ cả cloud STT và local STT (Whisper ngoại tuyến ở Sau MVP). | Dùng `Web Speech API` (chủ yếu Chromium) hoặc `MediaStream` gửi WebSocket tới dịch vụ STT; phụ thuộc quyền Micro của trình duyệt. |
| **Ghi hình thành Video** | Pure Rust (`WebM`) hoặc feature `native-ffmpeg` (`MP4 H.264/AAC`) ghi trực tiếp ra đĩa cứng không giới hạn RAM ngắn. | Dùng `Canvas.captureStream()` + `MediaRecorder` xuất `.webm`; chịu giới hạn bộ nhớ tab/OPFS cho video dài (khuyến nghị `≤ 30 phút`/lần trên Web). |
| **QR Remote Control** | Khởi chạy Local HTTP/WebSocket Server ngay trên mạng LAN (hoạt động **không cần Internet**, độ trễ thấp); tùy chọn Relay nếu điện thoại dùng 4G/5G. | Bắt buộc đi qua **WebSocket Relay / WebRTC Signaling Server** trên Internet (trình duyệt không thể tự mở TCP server lắng nghe LAN). |
| **Kiosk Mode** | Toàn màn hình thật qua OS Window API, chặn ngủ màn hình (wake lock). | Dùng Fullscreen API + Screen Wake Lock API (trình duyệt luôn giữ quyền thoát bằng `Esc` hoặc `F11` do cơ chế bảo mật web). |

---

## 5. Bảng tra nhanh CRUD / Session Mapping

| Thao tác người dùng | Phạm vi tác động | Hành động dữ liệu tương đương |
| :--- | :--- | :--- |
| **Bật Laser / Zoom / Spotlight / Phụ đề** | `PresentationSession` *(RAM)* | Cập nhật trạng thái tạm trên RAM + phát sự kiện render overlay sang Audience *(không sửa DB)*. |
| **Vẽ bút Ink trong lúc chiếu** | `PresentationSession` *(RAM)* | `inkStrokesBySlide[slideId].push(stroke)` *(chưa đánh dấu file `.pptx` dirty)*. |
| **Chọn "Giữ lại nét vẽ" khi thoát chiếu** | `ELEMENT` *(DB)* | `BEGIN; INSERT INTO ELEMENT (type='group', ...); INSERT INTO ELEMENT (type='shape', parent_id=group.id, content=ink_stroke); COMMIT;` *(1 bước Undo)*. |
| **Lưu thời gian diễn tập (Rehearse Timings)** | `SLIDE` *(DB)* | `UPDATE SLIDE SET auto_advance_ms = ? WHERE id = ?` *(gom mọi slide đã diễn tập vào 1 bước Undo)*. |
| **Bật/sửa cấu hình Kiosk Mode** | `DECK` *(DB)* | `UPDATE DECK SET kiosk_config = ? WHERE id = ?` |
| **Tạo / Sửa / Xóa Custom Slide Show** | `DECK` *(DB)* | `UPDATE DECK SET custom_shows = ? WHERE id = ?` *(chỉ lưu mảng `slideIds` tham chiếu)*. |
| **Xuất Video thuyết trình / File phụ đề** | Hệ thống file ngoài | Ghi file `.webm` / `.mp4` / `.srt` qua `PlatformHost` *(không làm thay đổi file `.pptx` đang mở)*. |

---

## 6. Các tình huống biên cần xử lý (Edge Cases)

| Tình huống | Cách hệ thống xử lý đúng |
| :--- | :--- |
| **Xóa một Slide đang nằm trong Custom Slide Show** | Tự động lọc bỏ `slideId` đã xóa khỏi mọi `DECK.custom_shows` trong cùng giao dịch Command (khi `Ctrl + Z` hoàn tác xóa slide thì khôi phục lại đúng vị trí trong Custom Show). |
| **Mất kết nối Wi-Fi / 4G khi đang dùng QR Remote Control** | Màn hình trình chiếu tiếp tục chạy hoàn toàn bình thường (không đóng/treo); điện thoại tự động thử kết nối lại (`exponential backoff`), đồng thời diễn giả luôn dùng được bàn phím/chuột máy tính làm phương án dự phòng tức thì. |
| **Người lạ quét trộm mã QR hoặc đoán URL phòng điều khiển** | Mã QR chỉ hiện trên màn hình Presenter (ẩn trên màn hình máy chiếu Audience), kèm mã PIN 6 số ngẫu nhiên theo phiên và giới hạn số lần nhập sai (khóa IP/thiết bị sau 5 lần sai). |
| **Bấm `Esc` khi đang Zoom-in `3x` hoặc đang vẽ Bút Ink** | Phím `Esc` hoạt động theo tầng: đang Zoom → thoát Zoom về `100%`; đang cầm Bút/Laser → trả về con trỏ thường; đang ở trạng thái thường → mới thoát chế độ trình chiếu (tránh vô tình tắt slide trước mặt khán giả). |
| **Ghi hình thuyết trình gặp hết dung lượng ổ đĩa hoặc rút micro giữa chừng** | Tự động tạm dừng ghi, bảo toàn phần phân đoạn đã ghi hợp lệ tính đến giây gần nhất và hiện thông báo rõ nguyên nhân (không để mất trắng toàn bộ buổi thu 20 phút). |
| **Phụ đề trực tiếp nhận diện chậm hoặc mất mạng (với chế độ cloud STT)** | Hiện nhãn trạng thái nhỏ *"Phụ đề đang tạm ngắt"* ở góc Presenter View, tự ẩn thanh phụ đề trên Audience thay vì treo cứng câu nói cũ suốt 5 phút. |
| **Kiosk Mode chạy slide có video dài hơn `auto_advance_ms`** | Ưu tiên chờ video phát xong (hoặc theo cấu hình *"Chờ media kết thúc"*) rồi mới tự động chuyển sang slide tiếp theo, tránh cắt ngang video giữa chừng. |

---

## 7. Ghi chú kỹ thuật ngắn cho Dev

- **Không làm phình đường render:** Con trỏ Laser, nét vẽ Ink tạm, vùng Dim Spotlight và thanh Phụ đề đều vẽ như **lớp phủ nhẹ (Presentation Overlay Layer)** phía trên `SlideDisplayList` đã cache của slide hiện tại — tránh phải tính lại layout toàn slide ở mỗi khung hình khi di chuột.
- **Lệnh & Phiên:** Quản lý `PresentationSession` tại `crates/engine/src/session/`; các lệnh ghi bền vững (`CommitInkAnnotations`, `SaveRehearseTimings`, `UpsertCustomShow`, `UpdateKioskConfig`) đi qua Command Bus để đảm bảo Undo/Redo và Atomic Save (`TECHNICAL.md`, Mục 8).
- **Bảo mật QR Remote:** Trên Native, local server chỉ bind giao diện LAN được chọn và xác thực token phiên + PIN qua header/handshake WebSocket; không mở cổng công khai khi người dùng chưa chủ động bật QR Remote.
- **Mục tiêu hiệu năng đo được (SLO tham chiếu trên cấu hình chuẩn `TECHNICAL.md`, Mục 9):**
  - Đồng bộ Laser Pointer / nét vẽ Ink từ Presenter → Audience: `p95 ≤ 33ms` (Native Multi-Viewport) và `p95 ≤ 100ms` (WASM `BroadcastChannel`).
  - Độ trễ lệnh chuyển slide từ QR Remote (mạng LAN nội bộ): `p95 ≤ 150ms` tính từ lúc chạm điện thoại đến khi frame slide mới hiện trên Audience.
  - Phóng to / Pan vùng Zoom-in `2x–4x`: thời gian khung hình `p95 ≤ 16.7ms` trên slide tham chiếu.
  - Khung hình ghi Video (`1080p @ 30fps`): tỉ lệ rớt khung hình `< 2%` trên máy tham chiếu i5/Ryzen 5, 16GB RAM.

---

## 8. Checklist nghiệm thu Chức năng 7

- [ ] Con trỏ Laser (`Ctrl + Chuột trái` / `L`) hiển thị đồng bộ trên cả màn hình Presenter và Audience, không lưu rác vào `.pptx`.
- [ ] Bút vẽ (`P`), Bút dạ quang (`H`), Tẩy (`E`) hoạt động mượt khi chiếu; thoát chiếu hiện đúng hộp thoại **Giữ lại / Xóa bỏ**, chọn Giữ sẽ tạo nhóm `ELEMENT` hoàn tác được bằng `Ctrl + Z`.
- [ ] Phóng to vùng chi tiết (`Z`, `2x–4x` + pan) và Đèn rọi Spotlight (`S`) hoạt động ổn định; nhấn `Esc` thoát Zoom trước khi thoát trình chiếu.
- [ ] Phụ đề trực tiếp tiếng Việt hiển thị rõ ràng, dễ đọc, có tùy chọn tắt/bật nhanh (`C`) và xuất file `.srt`.
- [ ] Ghi hình thuyết trình thu đồng bộ slide + laser/ink + micro + webcam PiP, hỗ trợ ghi lại riêng từng trang và xuất video đúng chính sách Codec Native vs. WASM.
- [ ] Diễn tập canh giờ lưu chính xác `auto_advance_ms` vào từng `SLIDE`; Kiosk Mode tự chạy lặp liên tục và khóa thao tác click ngoài Action Buttons.
- [ ] Tạo/sửa/chiếu được nhiều Custom Slide Shows từ 1 bài gốc mà không nhân bản dữ liệu slide; xóa slide gốc tự cập nhật danh sách Custom Show.
- [ ] Quét mã QR trên Presenter View kết nối được điện thoại (có xác thực PIN), chuyển slide, xem Speaker Notes và dùng Laser Pointer từ xa; mất mạng không làm treo bài chiếu.
