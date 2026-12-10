# VietSlide — Luồng hoạt động chi tiết 5 tính năng cốt lõi

Tài liệu mô tả luồng xử lý đầu-cuối (end-to-end operational flows) của 5 nhóm tính năng cốt lõi trong **VietSlide** trên nền tảng **Rust (`egui` + `eframe` + `wgpu` + `cosmic-text`), với chính sách codec theo `TECHNICAL.md`**.

---

## 0. Luồng dữ liệu chuẩn dùng chung (Shared Command Pipeline)

Mọi thao tác chỉnh sửa từ giao diện hoặc phím tắt đều đi qua cùng một vòng đời:

```text
User Input (UI / Canvas / Shortcut)
  -> Tạo Command (vietslide-core)
  -> CommandHistory::execute() (lưu Undo/Redo stack)
  -> Cập nhật PresentationDeck State
  -> Đánh dấu Dirty Flag -> Re-render (wgpu / egui)
```

---

## 1. Feature 1: Slide, bố cục, mẫu chủ đề (`Slide master, bố cục có sẵn`)

### Chuỗi kế thừa 4 tầng

```mermaid
flowchart LR
    Theme["ThemeDefinition (Bảng màu & Font)"] --> Master["SlideMaster (Nền, Logo, Footer, Số trang)"]
    Master --> Layout["SlideLayout (Danh sách Placeholders)"]
    Layout --> Slide["Slide (Override & Nội dung riêng)"]
```

### Luồng 1.1 — Tạo Slide & Áp dụng Bố cục có sẵn (Slide Layouts)
1. Người dùng chọn **Thêm Slide** và chọn 1 bố cục có sẵn (`Title`, `Title & Content`, `Two Columns`, `Comparison`, `Section Header`, `Image + Caption`, `Blank`).
2. `Command::AddSlide` tạo `Slide` mới gắn `layout_id` và sinh các khung nội dung (placeholders) kế thừa đúng tọa độ, cỡ chữ, căn lề từ `SlideLayout`.
3. Khi **đổi Layout** trên một slide đã có dữ liệu:
   - Hệ thống ánh xạ placeholder theo `(idx, role)` trong layout liên quan; khi đổi sang layout khác, dùng quy tắc ánh xạ rõ ràng theo role và thứ tự, không giả định idx có cùng nghĩa giữa mọi layout. Nội dung không khớp được giữ thành đối tượng tự do.
   - Các đối tượng người dùng tự chèn thêm (không thuộc placeholder) được giữ nguyên vị trí.

### Luồng 1.2 — Chỉnh sửa Slide Master
1. Người dùng bật chế độ **Master View** từ thanh điều hướng.
2. Mọi chỉnh sửa trên `SlideMaster` (đổi màu/ảnh nền, đặt vị trí logo thương hiệu, chỉnh footer, bật/tắt số trang tự động, sửa style mặc định của tiêu đề/nội dung) được ghi bằng `Command`.
3. Ngay khi cập nhật, toàn bộ các `Slide` đang kế thừa tự động đánh dấu `dirty` và render lại lớp `MasterLayer`.
4. Những slide có thiết lập nền riêng (`background_override = Some(...)`) vẫn giữ nền riêng, không bị ghi đè bởi nền mới của Master.
5. Người dùng thoát **Master View** để quay lại soạn thảo slide bình thường.

### Luồng 1.3 — Đổi Mẫu chủ đề (Theme)
1. Người dùng chọn một **Theme** mới trong danh sách mẫu chủ đề.
2. `Command::ApplyTheme { target_master_ids, theme_id }` cập nhật liên kết theme của các Master được chọn; theme từng Master nhập từ PPTX được giữ nguyên cho đến khi có lệnh đổi rõ ràng. Theme chứa (bảng màu `primary`, `secondary`, `accent`, `background`, `text` và cặp font tiếng Việt `heading`/`body`).
3. Các thành phần đang dùng `ThemeToken` (kế thừa từ theme) tự động đổi màu và font đồng bộ trên các slide thuộc Master được chọn; các chữ/hình đã được người dùng gán màu/font thủ công (`Explicit`) được giữ nguyên.

---

## 2. Feature 2: Văn bản, ảnh, hình, bảng, biểu đồ trên slide

> *Phạm vi tương tác:* Thêm, chỉnh sửa, di chuyển, xoay, thay đổi kích thước, căn chỉnh, nhóm và sắp xếp thứ tự hiển thị của các đối tượng trên slide.

### Vòng đời tương tác trên Canvas

```mermaid
flowchart TD
    Hit["Hit-Test theo z_index từ trên xuống"] --> Select["Select đơn / Multi-Select (Shift hoặc kéo khung)"]
    Select --> Action{"Thao tác người dùng"}
    Action -->|"Double-Click / Inspector"| Edit["Chỉnh sửa nội dung hoặc Style"]
    Action -->|"Drag / Resize / Rotate"| Preview["Cập nhật Transform tạm (60fps) + Snap Guides"]
    Preview -->|"PointerUp"| Commit["Đẩy 1 Command vào CommandHistory (Undo/Redo)"]
    Edit --> Commit
```

### Luồng 2.1 — Thêm & Chỉnh sửa 5 loại đối tượng

| Loại đối tượng | Luồng Thêm (Insert) | Luồng Chỉnh sửa (Edit) |
| :--- | :--- | :--- |
| **Văn bản (Text)** | Chọn công cụ Text → click hoặc kéo khung trên canvas → tạo `TextElement` và tự động focus con trỏ. | Double-click vào khung → `vietslide-text` nhận `egui::Event::Ime` (hỗ trợ Telex/VNI từ UniKey/EVKey) và layout bằng `cosmic-text`. Text đã commit cập nhật ngay qua `Command::UpdateRichText` vào model và revision; chỉ gộp mục Undo trong 500ms, không chờ mất focus. Preedit không lưu; autosave lấy model đã commit. |
| **Ảnh (Image)** | Chọn file local qua `rfd` → băm SHA-256 lưu binary vào `AssetStore` → tạo `ImageElement` giữ đúng tỉ lệ gốc. | Kéo 8 điểm resize, kéo khung crop, chỉnh bo góc/viền/độ mờ trên Inspector, hoặc bấm **Thay ảnh** (trỏ sang `AssetId` mới). |
| **Hình khối (Shape)** | Chọn preset shape (chữ nhật, tròn, tam giác, mũi tên, ngôi sao, callout, đường nối) → kéo thả kích thước → `lyon` tạo vector mesh. | Đổi màu nền (`fill`), viền (`stroke`), đổ bóng (`shadow`); double-click để nhập và căn chữ trực tiếp bên trong hình. |
| **Bảng (Table)** | Chọn số hàng × số cột (`N × M`) → sinh `TableElement` với kích thước ô đều nhau. | Click vào từng ô để sửa văn bản; kéo đường chia cột/hàng để chỉnh kích thước; menu chuột phải hỗ trợ thêm/xóa hàng-cột, gộp/tách ô và bật `header_row`. |
| **Biểu đồ (Chart)** | Chọn loại (`Bar`, `Line`, `Pie`, `Area`) → sinh `ChartElement` kèm bộ dữ liệu mẫu. | Mở bảng dữ liệu inline để thêm/sửa nhãn và giá trị chuỗi số; dữ liệu thay đổi cập nhật tức thì đồ thị vector trên canvas; đổi màu series theo theme. |

### Luồng 2.2 — Di chuyển, Xoay, Thay đổi kích thước
1. Tọa độ con trỏ chuột từ viewport được quy đổi về tọa độ logic của slide (`1920 × 1080` hoặc `1440 × 1080`) qua `Transform2D::inverse()`.
2. **Di chuyển (Move):** Trong lúc kéo (`PointerDrag`), hệ thống tính **Snap Guides** — so khớp 3 cạnh ngang (`left`, `centerX`, `right`) và 3 cạnh dọc (`top`, `centerY`, `bottom`) với khung slide và các đối tượng khác trong ngưỡng `±6 UI points` (không đổi theo zoom slide; xem quy tắc tại Chức năng 2), vẽ đường gióng màu nổi bật.
3. **Thay đổi kích thước (Resize):** Kéo 1 trong 8 điểm neo quanh bounding box; giữ `Shift` để khóa tỉ lệ (`aspect ratio`), giữ `Alt` để co giãn đối xứng qua tâm.
4. **Xoay (Rotate):** Kéo tay cầm xoay phía trên bounding box; tính góc theo tâm đối tượng; giữ `Shift` để bắt bước góc `15°`.
5. Trong suốt quá trình kéo, chỉ cập nhật trạng thái preview ở 60fps; khi nhả chuột (`PointerUp`), đẩy duy nhất **1 `Command::UpdateTransform` chứa local_transform before/after và geometry nếu resize nội dung** vào Undo stack.

### Luồng 2.3 — Căn chỉnh, Nhóm & Sắp xếp thứ tự hiển thị (Z-Order)
- **Căn chỉnh & Phân bổ (Align & Distribute):**
  - Nếu chọn **1 đối tượng:** căn (Trái, Giữa ngang, Phải, Trên, Giữa dọc, Dưới) theo **khung Slide**.
  - Nếu chọn **≥ 2 đối tượng:** căn theo **bounding box chung** của vùng chọn; từ **3 đối tượng trở lên** kích hoạt thêm nút phân bổ đều khoảng cách ngang/dọc (`Distribute`).
- **Nhóm & Bỏ nhóm (Group / Ungroup):**
  - *Group:* Chọn nhiều đối tượng → tạo `ELEMENT type=group`, gán `parent_id` và quy đổi `local_transform` theo cha mới → mọi thao tác di chuyển, resize, xoay tác động đồng bộ lên khung bao của cả nhóm.
  - *Ungroup:* Chuyển con về cha của group; tính `new_local = inverse(new_parent_world) × old_world`, giữ nguyên hình hiển thị rồi xóa group. Xem quy tắc affine/shear trong `TECHNICAL.md`, Mục 5.
- **Sắp xếp thứ tự hiển thị (Z-Order):**
  - Cung cấp 4 thao tác: `Bring to Front` (lên trên cùng), `Bring Forward` (lên 1 lớp), `Send Backward` (xuống 1 lớp), `Send to Back` (xuống dưới cùng).
  - Sau mỗi lệnh, chuẩn hóa lại dãy `z_index` để `SlideContentLayer` vẽ và thực hiện Hit-Test chính xác từ trên xuống dưới.

---

## 3. Feature 3: Chế độ trình chiếu và màn hình người thuyết trình

> *Phạm vi tương tác:* Trình chiếu toàn màn hình, điều hướng slide, hiển thị ghi chú diễn giả, đồng hồ, thời gian trình chiếu và xem trước slide kế tiếp.

### Luồng đồng bộ 2 màn hình

```mermaid
sequenceDiagram
    actor User as Người thuyết trình
    participant Presenter as "Presenter Window (Màn hình phụ)"
    participant Session as "PresentationSession (RAM / BroadcastChannel)"
    participant Audience as "Audience Window (Fullscreen)"

    User->>Presenter: Bấm "Trình chiếu kèm Presenter View"
    Presenter->>Session: Khởi tạo slide_index=0, lọc slide ẩn, gom ClickSteps
    Session-->>Audience: Mở toàn màn hình + hiển thị Slide 1
    Session-->>Presenter: Hiển thị Slide hiện tại, Next Preview, Notes, Đồng hồ
    User->>Presenter: Nhấn Space / Click Next
    Presenter->>Session: Dispatch StepNext
    Session-->>Audience: Chạy Animation bước tiếp hoặc Slide Transition
    Session-->>Presenter: Cập nhật Next Preview & giữ Timer chạy liên tục
    User->>Audience: Nhấn B (đen) / W (trắng) / Esc (thoát)
    Audience->>Session: Cập nhật BlankScreen hoặc EndSession
    Session-->>Presenter: Đồng bộ trạng thái & đóng viewport khi kết thúc
```

### Luồng 3.1 — Khởi tạo phiên trình chiếu
1. Khi nhấn **Trình chiếu (`F5`)** hoặc **Trình chiếu từ slide hiện tại (`Shift + F5`)**:
   - Hệ thống tạo `PresentationSession`, loại bỏ các slide có `hidden = true`, và tiền xử lý danh sách `ClickStep` cho từng slide.
   - **Trên Native Desktop:** Dùng `egui` Multi-Viewport (`ctx.show_viewport_immediate`) mở đồng thời cửa sổ **Audience** (Fullscreen) và cửa sổ **Presenter** (tại màn hình laptop), chia sẻ trực tiếp `PresentationSession` trong RAM (mục tiêu cập nhật hiển thị ≤ 33ms theo phép đo trong `TECHNICAL.md`).
   - **Trên Web WASM:** Mở tab thứ 2 đồng bộ qua `BroadcastChannel` (nếu trình duyệt chặn pop-up sẽ tự chuyển sang chế độ Presenter Overlay).

### Luồng 3.2 — Điều hướng Slide & Phím tắt
- **Tiến (`Space`, `Enter`, `ArrowRight`, `PageDown`, Click chuột):**
  - Nếu slide hiện tại còn `ClickStep` chưa chạy → chạy hoạt ảnh của `ClickStep` kế tiếp.
  - Nếu đã chạy hết hoạt ảnh trên slide → kích hoạt `SlideTransition` chuyển sang slide tiếp theo (hoặc màn hình kết thúc bài trình chiếu).
- **Lùi (`ArrowLeft`, `PageUp`, `Backspace`):** Lùi lại `ClickStep` trước đó hoặc quay về slide trước.
- **Nhảy nhanh slide:** Click vào thanh thumbnail ở phía dưới Presenter View hoặc gõ `<số slide> + Enter`.
- **Phím tắt điều khiển màn hình chiếu:** `B` (tạm chuyển màn hình đen), `W` (tạm chuyển màn hình trắng), `Esc` (thoát trình chiếu, dừng toàn bộ media và đóng cửa sổ Audience/Presenter).

### Luồng 3.3 — Hoạt động trên Màn hình Người thuyết trình (Presenter View)
1. **Khung Slide hiện tại (Current Slide):** Render đồng nhất với Audience View (kể cả trạng thái hoạt ảnh vừa chạy xong).
2. **Khung Xem trước Slide kế tiếp (Next Preview):**
   - Nếu slide hiện tại còn `ClickStep` kế tiếp → hiển thị trạng thái sau `ClickStep + 1` (kèm nhãn *"Bước hoạt ảnh tiếp theo"*).
   - Nếu đã ở bước cuối của slide → hiển thị slide kế tiếp (`slide_index + 1`).
3. **Ghi chú diễn giả (Speaker Notes):** Đọc `slide.speaker_notes` của slide hiện tại, hỗ trợ cuộn độc lập và nút tăng/giảm cỡ chữ (`A+` / `A-`).
4. **Đồng hồ & Thời gian trình chiếu:**
   - **Đồng hồ hệ thống:** Cập nhật giờ hiện tại theo thời gian thực (`HH:MM:SS`).
   - **Bộ đếm thời gian trình chiếu (Elapsed Timer):** Tự động chạy từ `00:00` khi bắt đầu trình chiếu, có nút **Pause / Resume** và **Reset** dành cho diễn giả kiểm soát thời lượng nói.

---

## 4. Feature 4: Hiệu ứng chuyển slide và hoạt ảnh

> *Phạm vi tương tác:* Thiết lập hiệu ứng chuyển cảnh giữa các slide và hoạt ảnh cho từng đối tượng; tùy chỉnh thứ tự, thời lượng, độ trễ và phương thức kích hoạt.

### Cơ chế lập lịch Click-Step Timeline

```mermaid
flowchart LR
    S0["Vào Slide (Ẩn các đối tượng Entrance)"] --> Auto["Nhóm Auto đầu tiên (WithPrevious / AfterPrevious)"]
    Auto --> C1["Click Step 1 (Trigger: OnClick)"]
    C1 --> C1W["WithPrevious (Chạy song song với Click 1)"]
    C1 --> C1A["AfterPrevious (Chạy nối tiếp sau Click 1 + delay)"]
    C1A --> C2["Click Step 2 (Chờ người dùng bấm Next)"]
```

### Luồng 4.1 — Hiệu ứng chuyển slide (Slide Transition)
1. Người dùng chọn slide cần thiết lập và mở bảng **Transitions**.
2. Chọn hiệu ứng (`None`, `Fade`, `Push` theo 4 hướng, `Wipe`, `Zoom`, `Flip`), nhập thời lượng `duration_ms`, và có thể bấm **Áp dụng cho tất cả slide**.
3. Khi trình chiếu chuyển từ **Slide A** sang **Slide B**:
   - Renderer vẽ Slide A vào texture `tex_a` và Slide B vào texture `tex_b`.
   - Trong khoảng `duration_ms`, `wgpu` nội suy hai texture theo `progress ∈ [0.0, 1.0]` để tạo chuyển cảnh mượt 60fps.
   - Chỉ khi transition kết thúc, `AnimationEngine` mới bắt đầu chạy nhóm hoạt ảnh tự động (nếu có) và video/audio có `play_trigger = Auto` của Slide B.

### Luồng 4.2 — Thiết lập & Tùy chỉnh Hoạt ảnh đối tượng (Object Animations)
1. Người dùng chọn 1 đối tượng trên slide → chọn hiệu ứng từ 3 nhóm:
   - **Xuất hiện (Entrance):** `Fade In`, `Fly In`, `Zoom In`, `Bounce`.
   - **Nhấn mạnh (Emphasis):** `Pulse`, `Shake`, `Grow`.
   - **Biến mất (Exit):** `Fade Out`, `Fly Out`, `Zoom Out`.
2. Trên **Animation Pane**, người dùng cấu hình 4 thuộc tính cho mỗi dòng hoạt ảnh:
   - **Thứ tự (`order`):** Kéo thả dòng hoạt ảnh lên/xuống hoặc bấm mũi tên sắp xếp thứ tự thực thi.
   - **Phương thức kích hoạt (`trigger`):**
     - `OnClick`: Mở một bước chờ click mới.
     - `WithPrevious`: Chạy đồng thời cùng lúc với hoạt ảnh liền trước.
     - `AfterPrevious`: Tự động chạy ngay sau khi hoạt ảnh liền trước kết thúc.
   - **Thời lượng (`duration_ms`):** Tổng thời gian diễn ra chuyển động.
   - **Độ trễ (`delay_ms`):** Khoảng chờ trước khi bắt đầu chạy tính từ thời điểm kích hoạt.
3. Nhấn **Preview** để xem thử toàn bộ chuỗi hoạt ảnh ngay trên canvas Editor mà không cần bật toàn màn hình.

### Luồng 4.3 — Thực thi Runtime khi trình chiếu
1. Khi vừa vào slide, mọi đối tượng có hoạt ảnh `Entrance` tự động ẩn (`visible = false`).
2. `AnimationEngine` tính `AnimatedOverlay { dx, dy, scale, rotation, opacity }` mỗi frame (`dt`) và cộng dồn vào lúc vẽ, **không làm thay đổi transform gốc** trong `PresentationDeck`.
3. Khi hoạt ảnh `Exit` kết thúc → đánh dấu ẩn đối tượng (`visible = false`). Nếu người dùng nhấn Next khi một bước đang chạy dở → nhảy nhanh về trạng thái kết thúc của bước đó (`fast-forward`).

---

## 5. Feature 5: Chèn video, âm thanh

> *Phạm vi tương tác:* Chèn và quản lý video, âm thanh; tùy chỉnh kích thước, vị trí, âm lượng, thời điểm phát, tự động phát và phát lặp.

### Vòng đời Media từ lúc chèn đến lúc trình chiếu

```mermaid
flowchart TD
    Insert["Chọn file Video/Audio (rfd) hoặc URL"] --> Store["Lưu binary vào AssetStore (SHA-256) + Đọc metadata"]
    Store --> Config["Tùy chỉnh trên Editor: Vị trí, Kích thước, Âm lượng, Thời điểm phát, Autoplay, Loop"]
    Config --> Enter["OnSlideEnter (sau khi xong Slide Transition)"]
    Enter --> Check{"Autoplay hay OnClick?"}
    Check -->|"play_trigger = Auto"| PlayNow["MediaBackend::play(start_time_ms, volume, loop)"]
    Check -->|"Theo ClickStep / Click trực tiếp"| WaitClick["Chờ trigger kích hoạt"]
    WaitClick --> PlayNow
    PlayNow --> Leave["OnSlideLeave"]
    Leave --> Cross{"Audio có play_across_slides?"}
    Cross -->|"Có"| KeepAudio["Giữ phát nền trong PresentationSession"]
    Cross -->|"Không"| StopMedia["Dừng & giải phóng decoder / texture"]
```

### Luồng 5.1 — Chèn & Quản lý Video, Âm thanh
1. Người dùng chọn **Chèn → Video** (container/codec đã qua PoC của backend hiện tại; MP4 chỉ khi được hỗ trợ, URL theo khả năng backend) hoặc **Chèn → Âm thanh** (`MP3`, `WAV`, `OGG`).
2. Hệ thống đọc file qua `rfd`, băm SHA-256 lưu một bản duy nhất vào `AssetStore` (tránh phình dung lượng khi nhân bản slide), đồng thời tách metadata: thời lượng tổng (`total_duration_ms`), kích thước khung hình (với video) và thumbnail frame đầu tiên.
3. Trên Canvas Editor:
   - **Video:** Hiển thị khung preview với thanh điều khiển cơ bản (Play/Pause thử, kéo tua).
   - **Âm thanh:** Hiển thị biểu tượng loa (kèm tùy chọn *"Ẩn biểu tượng khi trình chiếu"* nếu phát tự động).

### Luồng 5.2 — Tùy chỉnh thuộc tính Media trên Inspector
- **Kích thước & Vị trí:** Dùng chung hệ tọa độ, resize 8 điểm, xoay, snap guides và `z_index` như các đối tượng ở Feature 2.
- **Âm lượng (`volume: 0..100%` & `muted`):** Điều chỉnh thanh trượt âm lượng hoặc tắt tiếng cho từng media.
- **Thời điểm phát (`start_time_ms` / `end_time_ms` & `play_trigger`):**
  - Cắt điểm bắt đầu/kết thúc phát trong media (`trim`).
  - Chọn cách kích hoạt phát: **Tự động khi vào slide (`Auto`)** hoặc **Theo thứ tự bấm (`OnClick`)** — khi chọn `OnClick`, media được đưa vào danh sách trên **Animation Pane** để sắp xếp thứ tự chung với hoạt ảnh chữ/hình.
- **Kích hoạt (`play_trigger`) & Phát lặp (`loop`):** `play_trigger` là nguồn chuẩn duy nhất (`Auto` hoặc `OnClick`), `loop` độc lập; riêng Audio có thêm cờ **`play_across_slides`** (tiếp tục phát nhạc nền khi chuyển qua các slide tiếp theo).

### Luồng 5.3 — Thực thi khi trình chiếu (`MediaBackend`)
1. **Khi vào slide (`OnSlideEnter`):** Sau khi `SlideTransition` hoàn tất, nếu `play_trigger = Auto`, `MediaBackend` bắt đầu phát tại `start_time_ms` với `volume` đã cấu hình.
   - *Native Desktop:* Audio phát qua `rodio` + `symphonia`; Video giải mã frame RGBA đẩy lên `wgpu::Texture` mỗi nhịp frame.
   - *Browser WASM:* Ủy quyền qua `HtmlVideoElement` / `HtmlAudioElement` (`web-sys`). Nếu trình duyệt chặn autoplay có tiếng, hiển thị nút bật tiếng nhanh trên màn hình chiếu.
2. **Trong lúc phát:** Nếu `loop = true`, khi chạm `end_time_ms` (hoặc hết file) sẽ tự tua lại `start_time_ms`; thanh điều khiển trên Video/Presenter View cho phép Play/Pause/Seek thủ công bất kỳ lúc nào.
3. **Khi rời slide (`OnSlideLeave`):** Toàn bộ Video và Audio thông thường được dừng (`stop`) và giải phóng decoder; riêng Audio có `play_across_slides = true` được giữ trong `PresentationSession.active_audio_controller` để phát xuyên suốt cho đến hết bài hoặc hết file.

---

## 6. Ma trận liên kết giữa 5 Features

| Feature nguồn | Tác động sang Feature khác |
| :--- | :--- |
| **F1 (Master, Layout, Theme)** | Cung cấp nền, placeholder, bảng màu và cặp font mặc định cho **F2**; đồng bộ cách render nền/placeholder trong **F3**. |
| **F2 (Objects & Transform)** | Hệ tọa độ logic, resize, xoay, snap và `z_index` của F2 được dùng chung cho khung Video & Audio ở **F5**. |
| **F4 (Transitions & Animations)** | Gom các bước `ClickStep` để **F3** tính trạng thái **Next Preview**, đồng thời điều phối thời điểm phát `OnClick` của Video/Audio trong **F5**. |
| **F5 (Video & Audio)** | Gắn vào `PresentationSession` của **F3** để đồng bộ Play/Pause từ Presenter View và duy trì nhạc nền xuyên slide. |
