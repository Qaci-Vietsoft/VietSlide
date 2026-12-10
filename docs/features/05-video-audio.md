# Chức năng 5: Chèn Video & Âm thanh

> **Phạm vi:** Chèn và quản lý video, âm thanh; tùy chỉnh kích thước, vị trí, âm lượng, thời điểm phát, tự động phát và phát lặp.

---

## 1. Tổng quan chức năng

Chức năng 5 giúp người dùng đưa đa phương tiện vào bài thuyết trình và kiểm soát chính xác cách phát khi chiếu:
- **Chèn Video** *(định dạng theo Chính sách Codec ở [TECHNICAL.md](../TECHNICAL.md): WebM/AV1 là ứng viên thuần Rust cần PoC; VP9 chưa có decoder được chọn, hoặc thêm `MP4 H.264` nếu bật feature-flag FFmpeg native)* và **Âm thanh (`MP3`, `WAV`, `OGG`)** từ máy tính (hoặc đường dẫn).
- **Tùy chỉnh trực quan:** Vị trí, kích thước khung hiển thị, âm lượng (hoặc tắt tiếng), điểm bắt đầu/kết thúc phát (trim), cách kích hoạt phát (*Tự động khi vào trang* hoặc *Khi bấm*), phát lặp lại và phát nhạc nền xuyên nhiều slide.

---

## 2. Bản chất dữ liệu (Dùng chung bảng `ELEMENT` + `ASSET`)

Video và Âm thanh **tái sử dụng hoàn toàn** 2 bảng đã có trong ERD:
- **File nhị phân (`MP4`/`MP3`...):** Lưu 1 bản duy nhất trong bảng **`ASSET`** theo mã băm **SHA-256** (nhân bản slide không làm nhân đôi dung lượng file).
- **Cấu hình hiển thị & phát:** Lưu thành 1 dòng trong bảng **`ELEMENT`** với `type = "video"` hoặc `type = "audio"`, có đầy đủ cột `x, y, w, h, rotation, z_index` giống Chức năng 2, kèm `asset_id` và cột `content` JSON:

```json
// 1. Video (type = "video", asset_id = "sha256_vid01")
{
  "volume": 0.8,
  "muted": false,
  "startTimeMs": 5000,
  "endTimeMs": 35000,
  "playTrigger": "auto",
  "loop": false,
  "showControls": true
}

// 2. Âm thanh (type = "audio", asset_id = "sha256_aud01")
{
  "volume": 0.6,
  "muted": false,
  "startTimeMs": 0,
  "endTimeMs": null,
  "playTrigger": "auto",
  "loop": true,
  "playAcrossSlides": true,
  "hideIconInShow": true
}
```

---

## 3. Luồng sử dụng chi tiết

### Luồng 5.1 — Chèn & Quản lý Video, Âm thanh
1. Người dùng bấm **Chèn → Video** (container/codec đã vượt PoC trên backend hiện tại; MP4 chỉ khi backend hỗ trợ) hoặc **Chèn → Âm thanh** (`MP3`, `WAV`, `OGG`) và chọn file từ máy.
2. Hệ thống đọc file → lưu vào bảng `ASSET` → lấy thông tin thời lượng tổng và khung hình đầu tiên (làm ảnh đại diện cho Video).
3. Tạo dòng mới trong `ELEMENT` và đặt lên trang hiện tại:
   - **Video:** Hiện khung hình đại diện kèm thanh bấm nghe/xem thử ngay trên trang soạn thảo.
   - **Âm thanh:** Hiện biểu tượng chiếc loa nhỏ kèm thanh bấm nghe thử.
4. Di chuyển, phóng to/thu nhỏ, căn chỉnh và sắp xếp lớp trên/dưới (`z_index`) y hệt mọi đối tượng ở Chức năng 2.

---

### Luồng 5.2 — Tùy chỉnh các thông số phát (Thanh thuộc tính bên phải)

| Thông số | Người dùng chỉnh gì? | Hành vi khi trình chiếu |
| :--- | :--- | :--- |
| **Kích thước & Vị trí** | Kéo thả trên trang hoặc nhập số `x, y, w, h` | Video hiển thị đúng khung đã đặt; Audio có thể bật **Ẩn biểu tượng loa khi chiếu**. |
| **Âm lượng (`volume` / `muted`)** | Kéo thanh trượt `0% – 100%` hoặc bấm tắt tiếng | Phát đúng mức âm lượng đã đặt (có thể tắt tiếng video minh họa để không át giọng diễn giả). |
| **Thời điểm phát (`startTimeMs`, `endTimeMs`)** | Chọn giây bắt đầu và giây kết thúc muốn phát | Bỏ qua đoạn thừa đầu/cuối của file gốc mà không cần phần mềm cắt video ngoài. |
| **Cách kích hoạt (`playTrigger`)** | Chọn **Tự động phát khi vào slide** hoặc **Phát khi bấm (`on_click`)** | • *Tự động:* tự chạy ngay sau khi chuyển cảnh vào slide xong.<br>• *Khi bấm:* nằm chung trong thứ tự **Animation Pane (Chức năng 4)** hoặc bấm trực tiếp vào khung video/loa để chạy. |
| **Phát lặp (`loop`)** | Bật / tắt công tắc **Lặp lại** | Chạy chạm tới `endTimeMs` (hoặc hết file) tự quay lại `startTimeMs` phát tiếp. |
| **Phát xuyên slide (`playAcrossSlides`)** *(riêng Audio)* | Bật / tắt **Phát xuyên nhiều slide** | Khi lật sang các trang tiếp theo, nhạc nền vẫn chạy liên tục không bị ngắt. |

---

### Luồng 5.3 — Vòng đời phát khi ở Chế độ Trình chiếu (Chức năng 3)
1. **Khi vừa vào slide (`OnSlideEnter`):** Chờ hiệu ứng chuyển slide xong → nếu `playTrigger = "auto"` thì tự phát từ `startTimeMs` với `volume` đã cài.
2. **Trong lúc đang chiếu:** Diễn giả có thể bấm **Phát / Tạm dừng / Tắt tiếng** ngay trên khung Video hoặc từ màn hình **Presenter View**.
3. **Khi rời sang slide khác (`OnSlideLeave`):**
   - Toàn bộ **Video** và **Audio thường** tự động dừng và giải phóng bộ nhớ.
   - Riêng **Audio có `playAcrossSlides = true`** được giữ lại phát liên tục trong suốt phiên trình chiếu cho đến khi hết nhạc hoặc thoát trình chiếu (`Esc`).

---

## 4. Bảng tra nhanh CRUD (Thao tác ↔ Bảng & Cột)

| Thao tác người dùng | Bảng tác động | Lệnh SQL tương đương |
| :--- | :--- | :--- |
| **Chèn file Video / Audio** | `ASSET`, `ELEMENT` | `INSERT OR IGNORE INTO ASSET (id, data)` + `INSERT INTO ELEMENT (slide_id, type, asset_id, x, y, w, h, content)` |
| **Kéo vị trí / Đổi kích thước** | `ELEMENT` | `UPDATE ELEMENT SET local_transform = ? WHERE id = ? (geometry thay đổi thì lưu cùng giao dịch)` |
| **Chỉnh âm lượng / điểm phát / tự động phát / phát lặp** | `ELEMENT` | `UPDATE ELEMENT SET content = ... WHERE id = ?` |
| **Đưa việc phát Media vào thứ tự bấm** | `ANIMATION` | `INSERT INTO ANIMATION (slide_id, element_id, category = 'media_play', trigger = 'on_click', order = ?)` |
| **Xóa Video / Audio khỏi slide** | `ELEMENT` | `DELETE FROM ELEMENT WHERE id = ?` *(xóa kèm dòng `ANIMATION` liên quan)* |

---

## 5. Các tình huống biên cần xử lý (Edge Cases)

| Tình huống | Cách hệ thống xử lý đúng |
| :--- | :--- |
| **Chèn cùng 1 file video 20MB vào 3 trang khác nhau** | Nhờ mã băm **SHA-256** trên `ASSET`, file 20MB chỉ lưu **1 lần duy nhất**, không làm file `.pptx` nặng lên 60MB và không làm nặng `undoStack`. |
| **Người dùng nhập điểm bắt đầu ≥ điểm kết thúc (`start ≥ end`)** | Tự động chặn hoặc đẩy `endTimeMs` lớn hơn `startTimeMs` tối thiểu 1 giây, không gây treo vòng lặp phát. |
| **Trình duyệt Web (WASM) chặn tự động phát video có tiếng** | Tận dụng thao tác click nút **Trình chiếu** để mở khóa âm thanh; nếu trình duyệt vẫn chặn, phát ở chế độ `muted` kèm nút bật tiếng nổi rõ trên góc video. |
| **Bấm `Esc` thoát trình chiếu khi nhạc nền xuyên slide đang chạy** | Phải dừng ngay lập tức toàn bộ luồng âm thanh/video, không để nhạc tiếp tục kêu sau khi đã quay lại màn hình soạn thảo. |
| **Chèn định dạng file không được hỗ trợ hoặc file bị lỗi** | Hiển thị thông báo lỗi rõ ràng container/codec thực sự được hỗ trợ theo capability của backend, không chỉ theo đuôi file, không làm văng app. |

---

## 6. Ghi chú kỹ thuật ngắn cho Dev

- `crates/media` định nghĩa trait `MediaBackend` dùng chung: Native Desktop dùng `rodio` + `symphonia` (Audio) và `VideoDecoder` (ứng viên WebM/AV1 dùng rav1d, demuxer và audio decoder cần chốt qua PoC; chưa cam kết VP9, hoặc tùy chọn feature-flag `native-ffmpeg` cho `MP4 H.264`); Web WASM dùng `HtmlVideoElement` / `HtmlAudioElement` (`web-sys`).
- GC giữ tài nguyên model, Undo/Redo, snapshot save/recovery và bao đóng relationship của các part passthrough. Khi lưu PPTX phải đóng gói đủ output package graph, kể cả binary chưa được model hiểu; chỉ bỏ asset Undo nếu output graph không tham chiếu. Xem `TECHNICAL.md`, Mục 8.

---

## 7. Checklist nghiệm thu Chức năng 5

- [ ] Chèn được file Video (container/codec đã vượt PoC trên backend hiện tại; MP4 chỉ khi backend hỗ trợ) và Âm thanh (`MP3`, `WAV`, `OGG`), xem/nghe thử trực tiếp trên Editor.
- [ ] Kéo vị trí, đổi kích thước khung video, chỉnh âm lượng/tắt tiếng, chọn mốc bắt đầu–kết thúc (`start`/`end`), bật/tắt tự động phát và phát lặp hoạt động chính xác khi trình chiếu.
- [ ] Chọn phát theo click (`on_click`) đồng bộ đúng thứ tự trên Animation Pane.
- [ ] Audio bật **Phát xuyên slide** chạy liền mạch khi lật trang và tắt ngay khi bấm `Esc` thoát trình chiếu.
- [ ] Lưu `.pptx` chứa video/audio rồi mở lại vẫn giữ nguyên file media và toàn bộ cấu hình phát.

## Điều kiện công bố codec

Theo `TECHNICAL.md`, Mục 2: rav1d chỉ giải mã AV1. Mỗi tổ hợp container/video codec/audio codec phải có demuxer, decoder, feature/version và kết quả PoC theo OS/browser. MP4/WebM/MOV là container, không bảo đảm phát được chỉ dựa vào đuôi file. Trình duyệt cũng phải kiểm tra khả năng phát; không mặc định hỗ trợ mọi MP4. FFmpeg chỉ hỗ trợ codec được bật trong bản đóng gói. Checklist chèn/phát/lưu lại áp dụng cho tổ hợp đã kiểm chứng, kể cả audio Vorbis/Opus trong OGG.

## Nguồn chuẩn kích hoạt media

Model dùng duy nhất `play_trigger: Auto | OnClick` (JSON: `playTrigger: "auto" | "on_click"`). `autoplay` chỉ là giá trị adapter suy ra khi cấu hình backend, không lưu thành cờ độc lập và không được phát lần hai bởi browser lẫn session. `OnClick` đăng ký một media action trong timeline; `Auto` chỉ được scheduler kích hoạt sau transition. Click trực tiếp là lệnh điều khiển thủ công cùng controller, không tạo player trùng. Chuyển trigger phải thêm/xóa timeline action trong cùng giao dịch Undo.

Migration recovery cũ: nếu có playTrigger hợp lệ thì dùng nó; nếu chỉ có autoplay thì true → Auto, false → OnClick. Nếu hai trường mâu thuẫn, ưu tiên playTrigger và ghi chẩn đoán migration. Precedence này chỉ áp dụng dữ liệu nội bộ cũ; import PPTX phải đọc timing và chuyển thành model. Kiểm thử round-trip cả hai trigger, chuyển trigger + Undo và đảm bảo một lần vào slide chỉ khởi chạy một player.
