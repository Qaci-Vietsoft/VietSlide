# Báo cáo PoC DisplayList CPU & Headless Vector PDF (`phase-0-editor-foundation`, Tasks 4.1–4.3)

> **Trạng thái tổng quan:**
> - **Task 4.1 (CPU `SlideDisplayList` + `screen` consumer + font provenance):** **PASS** (Windows x86_64)
> - **Task 4.2 (Headless `pdf` consumer `krilla`, không GPU/window, atomic save khi lỗi font):** **PASS** (Windows x86_64)
> - **Task 4.3 (Raster PDF 1920x1080, đối chiếu line breaks & sai số geometry `< 2.0` đơn vị, benchmark 30 slide release):** **PASS** trên Windows x86_64 (`pypdfium2` + `pypdf`); macOS/Linux **UNVERIFIED** (chưa chạy trên máy macOS/Linux).

---

## 1. Môi trường phần cứng, hệ điều hành & toolchain

| Hạng mục | Giá trị ghi nhận |
|---|---|
| **OS** | Microsoft Windows 11 Home Single Language 24H2 (`10.0.26100`, Build `26100.9711`, 64-bit) |
| **CPU** | 12th Gen Intel(R) Core(TM) i7-12700H (14C / 20T) |
| **RAM** | 31.63 GB (~32 GB) |
| **GPU** | NVIDIA GeForce RTX 3060 Laptop (`32.0.15.9200`) / Intel(R) Iris(R) Xe (`32.0.101.6790`) — **không sử dụng trong headless PDF** |
| **DPI** | `AppliedDPI = 120` (125%, `1920x1080 @ 144Hz`) |
| **Toolchain** | `rustc 1.100.1`, `cargo 1.100.1`, target `x86_64-pc-windows-msvc` |
| **Thư viện chính** | `cosmic-text 0.19.0`, `krilla 0.8.2` (`raster-images`, `simple-text`), `egui 0.38.0` (chỉ bật dưới feature `screen`) |
| **Công cụ raster/kiểm tra PDF ngoài** | Python `3.11.9`, `pypdfium2` (PDFium raster 1920x1080 & glyph/object bounds), `pypdf` (trích xuất text tiếng Việt) |

---

## 2. Manifest Fixture & Font Provenance (SHA-256)

Tất cả font được nạp tường minh qua `render::font::FontRegistry` khởi tạo từ `fontdb::Database::new()` rỗng (không quét ngầm font hệ thống, không fallback ẩn).

| Thành phần | Đường dẫn / Nguồn | Kích thước | SHA-256 | Ghi chú bản quyền / Provenance |
|---|---|---|---|---|
| **Font Regular** | `C:\Windows\Fonts\segoeui.ttf` (`Segoe UI`, Weight 400) | 960,076 B | `704eada12961a27fd271f7d3b09e2066520e758390c1776744eff430fee30f6e` | Font hệ thống Microsoft Windows 11; chỉ dùng cục bộ làm test fixture PoC có ghi hash/provenance, không phân phối lại trong repo. |
| **Font Bold** | `C:\Windows\Fonts\segoeuib.ttf` (`Segoe UI`, Weight 700) | 947,364 B | `b169e636719880976a97e94e3b1cb3dbe5f4a38eabc037bf9f2a9165154c3ad2` | Font hệ thống Microsoft Windows 11; chỉ dùng cục bộ làm test fixture PoC có ghi hash/provenance, không phân phối lại trong repo. |
| **Ảnh PNG fixture** | `crates/render/tests/fixtures/sample.png` (`160x120` RGB) | 458 B | `cababbdb75e0b4c7511c48140ad52210a7274668871ae8aa524e0b1e1b60e51f` | Ảnh kiểm thử tạo xác định bằng Pillow (RGB solid/card). |
| **Ảnh JPEG fixture** | `crates/render/tests/fixtures/sample.jpg` (`160x120` RGB, q=90) | 4,304 B | `8177ccad5f0dfa751401a4a111858b298eb6030411d52178a45a08326a0de7b9` | Ảnh kiểm thử tạo xác định bằng Pillow (JPEG q=90). |
| **Fixture 1-slide JSON** | `build_vietnamese_fixture_deck()` (16:9, 2 Rectangle gồm 1 xoay 10°, 1 Text tiếng Việt 3 đoạn, 1 PNG, 1 JPEG) | — | `164282731907c11537c99d09306df3aa03a7cd93e7ea1e58dc87f3cfb8ed67a2` | Deck chuẩn `schema_version = 1`. |
| **Fixture 30-slide JSON** | `build_30_slide_benchmark_deck()` (30 slide 16:9, mỗi slide gồm Rectangle + Text tiếng Việt 2 đoạn + ảnh PNG/JPEG dùng chung) | — | `2a9f49da8325f198140f9c222517e03367faa759a83e57c645a0039282f4008d` | Deck chuẩn `schema_version = 1`. |

---

## 3. Kiến trúc dùng chung CPU `SlideDisplayList` → `screen` & `pdf`

- **`crates/render/src/font.rs`**: `FontRegistry` + `FontProvenance` ghi SHA-256, kiểm tra dữ liệu font rỗng/hỏng (`RenderError::InvalidFont`) và trả lỗi rõ (`RenderError::MissingFont`) nếu deck yêu cầu font family chưa đăng ký.
- **`crates/render/src/layout.rs`**: `build_slide_display_list()` giải kế thừa style `Run -> Master -> Theme`, định hình chữ tiếng Việt bằng `cosmic-text` (`Shaping::Advanced`, `Wrap::WordOrGlyph`, locale `vi-VN`), xuất `SlideDisplayList` chứa `DisplayItem::{Rectangle, Image, Text}` kèm `AffineTransform`, `clip_rect`, `GlyphRun` (`glyph_id`, `x`, `y`, `x_advance`, `x_offset_em`, `y_offset_em`, `font_sha256`), và `LineBreakInfo`.
- **`crates/render/src/screen.rs`** (`feature = "screen"`): `build_screen_draw_commands()` và `paint_display_list()` tiêu thụ trực tiếp `SlideDisplayList` để dựng lệnh vẽ `egui::Painter` với cùng tọa độ glyph, tứ giác biến đổi affine và `clip_rect`.
- **`crates/render/src/pdf.rs`** (`feature = "pdf"`, **0 phụ thuộc GPU/window**): `render_display_lists_to_pdf_bytes()`, `export_deck_to_pdf_bytes()`, và `export_deck_to_pdf_file()` dùng `krilla::Surface::draw_glyphs` với đúng `glyph_id` & metric từ `cosmic-text`, cache `krilla::text::Font` và `krilla::image::Image` xuyên suốt deck, và ghi file theo quy trình **tạo đầy đủ byte trong RAM → ghi temp cùng thư mục → `sync_all()` → `rename` thay thế nguyên tử** nên lỗi font tuyệt đối không ghi đè PDF hợp lệ cũ.

---

## 4. Kết quả kiểm thử & đối chiếu hình học (Tasks 4.1, 4.2, 4.3)

### 4.1. Đối chiếu CPU `SlideDisplayList` vs `screen` consumer (`egui`)
- Kiểm tra ở 2 viewport scale (`1.0x` và `0.5x` dịch gốc `(40, 24)`):
  - Toàn bộ glyph (`> 100` glyphs), 2 hình chữ nhật (gồm hình xoay 10°), 2 ảnh (PNG/JPEG) và `clip_rect` khớp với sai số `< 0.001` đơn vị logic (ngưỡng spec `< 2.0`).

### 4.2. Đối chiếu CPU `SlideDisplayList` vs PDF thực tế (`pypdfium2` + `pypdf`)
Xuất `vietnamese_fixture.pdf` (1920x1080 pt) bằng `krilla` headless, raster về `1920x1080` px bằng PDFium (`pypdfium2`, `scale = 1.0`) và trích xuất text + bounding box:

```json
{
  "referenceSize": [1920, 1080],
  "rasterSize": [1920, 1080],
  "pypdfVietnameseReadable": true,
  "dlLineCount": 5,
  "pdfLineCount": 5,
  "lineBreaksMatch": true,
  "maxTextGeometryError": 1.659,
  "maxImageGeometryError": 0.0,
  "maxRectCenterError": 0.0,
  "maxGeometryError": 1.659
}
```

Chi tiết 5 dòng văn bản tiếng Việt trên PDF vs CPU `SlideDisplayList`:

| Dòng | Khớp text (`lineBreaksMatch`) | `dl_x` → `pdf_x` (`dx_start`) | `dl_right` → `pdf_right` (`dx_end`) |
|---:|:---:|---:|---:|
| 0 | `true` | `100.000` → `100.000` (`0.000`) | `831.135` → `830.611` (`0.524`) |
| 1 | `true` | `100.000` → `100.000` (`0.000`) | `1049.416` → `1047.884` (`1.532`) |
| 2 | `true` | `100.000` → `100.000` (`0.000`) | `1044.699` → `1043.040` (`1.659`) |
| 3 | `true` | `100.000` → `100.000` (`0.000`) | `153.252` → `153.172` (`0.080`) |
| 4 | `true` | `100.000` → `100.000` (`0.000`) | `773.816` → `772.816` (`1.000`) |

- **Ghi chú về Rectangle bounds trong PDFium:** `FPDFPageObj_GetBounds` cộng phần mở rộng nét viền (`stroke_width` = `3.0` / `2.0`) vào AABB bên ngoài (`rect 5`: `[77, 57, 1766, 116]` so với path `[80, 60, 1760, 110]`), tâm hình học khớp chính xác `0.000` đơn vị cho cả hình chữ nhật thường và hình xoay 10°.
- **Raster pixel sanity (1920x1080):** tỷ lệ pixel khác trắng tại vùng 2 Rectangle là `100.0%` / `73.08%` và vùng 2 ảnh PNG/JPEG là `76.62%` / `100.0%`.
- **Font nhúng & text đọc được:** PDF chứa `/FontFile2` (TrueType subset) và `/ToUnicode` CMap; `pypdf` đọc lại nguyên vẹn các cụm dấu tiếng Việt (`Tiếng Việt`, `ệ`, `ự`, `cosmic-text`).
- **Lỗi font không ghi đè file cũ:** test `font_error_does_not_overwrite_existing_pdf_file` xác minh file PDF sentinel giữ nguyên 100% byte khi xuất deck thiếu font, và được thay thế nguyên tử không để lại file `.tmp.*` khi xuất deck hợp lệ.

---

## 5. Benchmark xuất PDF 30 slide (Release Build)

- **Lệnh chạy:** `cargo test --release -p render --no-default-features --features pdf --locked --test pdf_benchmark_and_verify -- --ignored --nocapture`
- **Cấu hình đo theo `design.md #9`:** Release build, warm cache trong tiến trình (`FontRegistry` đã nạp sẵn 2 font fixture), **5 lượt warm-up + 30 lượt đo liên tiếp** (cold OS disk-cache reset chưa đo riêng: `UNVERIFIED` cho cold-disk; bộ nhớ/layout chạy mới mỗi lượt).
- **Kích thước PDF 30 trang đầu ra:** `59,679 bytes` (~58.3 KB nhờ subset font TrueType và tái sử dụng Image XObject).

| Chỉ số (30 slides / lượt) | Kết quả đo (ms) | Mục tiêu spec | Kết luận |
|---|---:|---:|:---:|
| `min` | **9.975 ms** | `<= 5,000 ms` | **PASS** |
| `median` | **10.500 ms** | `<= 5,000 ms` | **PASS** |
| `mean` | **10.921 ms** | `<= 5,000 ms` | **PASS** |
| `p95` | **13.602 ms** | `<= 5,000 ms` | **PASS** |
| `max` | **16.169 ms** | `<= 5,000 ms` | **PASS** |

---

## 6. Ghi nhận giới hạn / Hạng mục chưa kiểm chứng (`UNVERIFIED`)

- **Đa nền tảng (macOS / Linux):** chưa chạy kiểm thử hoặc benchmark trên macOS/Linux → **UNVERIFIED** (chặn gate đa nền tảng cho tới khi có máy chạy thực tế theo `design.md #9`).
- **Đo cold-disk reset:** benchmark ở mục 5 đo trong tiến trình đã nạp font (`warm`); cold-cache sau khi xóa OS page cache là **UNVERIFIED**.
- **Tính quyết định về thư viện PDF:** `krilla 0.8.2` hỗ trợ đầy đủ `draw_glyphs` với glyph ID từ `cosmic-text`, subset font TrueType tiếng Việt kèm `/ToUnicode`, ảnh PNG/JPEG, clip path và affine transform mà không kéo bất kỳ phụ thuộc GPU nào → **đạt gate, không cần chuyển sang `pdf-writer` thuần**.
