# Báo cáo PoC Tương thích PPTX — Phase 0 (`phase-0-editor-foundation`)

> **Trạng thái Task 5.5:** **OPEN (`UNVERIFIED` cho bước mở kiểm tra trực quan bằng Microsoft PowerPoint GUI)**.  
> Đã hoàn tất bộ đọc/ghi subset Phase 0, `PackageRelGraph`, XML patcher bảo toàn extension & media, Asset GC roots + isolated export, sinh fixture `.pptx` tất định và đo hiệu năng release mở/lưu riêng biệt. Bước mở file trực tiếp trong Microsoft PowerPoint GUI để xác nhận không có repair prompt và đối chiếu trực quan vẫn chưa chạy thủ công nên giữ trạng thái `UNVERIFIED`.

---

## 1. Môi trường đo & cấu hình

- **OS:** Microsoft Windows 11 Home Single Language 24H2 (`10.0.26100`, Build `26100.9711`, 64-bit, NTFS)
- **CPU / RAM:** Intel Core i7-12700H (14C/20T), 32 GB RAM
- **Toolchain:** `rustc 1.100.1`, `cargo 1.100.1`, profile `--release --locked`
- **Thư viện PPTX:** `zip 9.9.0` (`deflate-flate2-zlib-rs`), `quick-xml 0.42.0`, `image 0.25.10` (`png`, `jpeg`)
- **Lệnh tái lập:** `cargo run -p pptx --example poc_bench --release --locked`

---

## 2. Manifest Fixture tất định & Hash SHA-256

| Fixture | Nội dung | Kích thước (bytes) | SHA-256 | Đường dẫn sinh cục bộ |
|---|---|---:|---|---|
| `basic-v1.pptx` | 1 slide 16:9 (`1920x1080` / `12192000x6858000` EMU), Theme/Master/Blank Layout, text tiếng Việt NFC + NFD (2 đoạn), 1 Rectangle (fill + stroke), 1 ảnh PNG, 1 ảnh JPEG | `7,149` | `bf018ac4dfc2eef54e413d8c50732fdc596b543032cafb83d4b520bd72630948` | `%TEMP%\vietslide_poc_pptx\basic-v1.pptx` |
| `bench-30-slides.pptx` | 30 slide 16:9, mỗi slide gồm text tiếng Việt 2 đoạn, 1 Rectangle, 1 ảnh PNG, 1 ảnh JPEG (dùng chung 5 PNG + 5 JPEG qua deduplicated `ppt/media/`) | `53,095` | `5af094734bfd838565d9fa1c9aeb8c0d15a7c8584e693514031bbe1317c9e911` | `%TEMP%\vietslide_poc_pptx\bench-30-slides.pptx` |

---

## 3. Kết quả kiểm thử tự động (`cargo test -p pptx --locked`)

- **Task 5.1 (Subset IO & `PackageRelGraph`):** `PASS`
  - Round-trip 16:9 Blank deck (Theme/Master/Layout, Vietnamese NFC/NFD text, PNG/JPEG, Rectangle) với sai số tọa độ `< 1e-6` đơn vị logic (`6350 EMU / unit`).
  - Giới hạn ZIP: `TooManyEntries`, `UncompressedSizeLimitExceeded`, `SingleEntrySizeLimitExceeded`.
  - Chặn path traversal (`../`, `/abs`, `C:\`, backslash, NUL, rel target thoát package root) và từ chối dangling internal relationship.
  - External relationship (`TargetMode="External"` / `https://...`) được ghi nhận và **không bao giờ** tự fetch mạng.
- **Task 5.2 (XML Patch & Bảo toàn extension/media):** `PASS`
  - Sửa text + geometry trên slide chứa `<p:graphicFrame>` lạ (dùng chung media với `<p:pic>` hỗ trợ và dùng media riêng `ext_private.png`) cùng `<p:extLst>` cấp slide.
  - Xóa `<p:pic>` dùng chung media vẫn giữ nguyên `ppt/media/image1.png` và `ppt/media/ext_private.png`; xóa `<p:pic>` có media riêng không dùng bởi extension sẽ dọn sạch part & relationship, không còn dangling part.
  - Xóa slide chứa nội dung chưa hỗ trợ với `SaveMode::PreserveInPlace` trả lỗi `PptxError::UnsupportedPreservation { lost_features, can_save_copy: true }` (không ghi đè bản gốc); `SaveMode::SaveCopyDropUnsupported` tạo bản sao và liệt kê đầy đủ `lost_features`.
- **Task 5.3 (Asset GC Roots & Isolated Export):** `PASS`
  - GC gom đủ 4 nhóm root: `Deck`, history asset roots, retained passthrough package dependencies, và `InFlightSnapshotRegistry`.
  - Xóa ảnh -> export isolated PPTX -> RAM `AssetStore` không bị mutate/GC -> Undo/Redo & snapshot đồng thời vẫn đọc đủ binary; export output loại bỏ media không còn tham chiếu.

---

## 4. Kết quả đo hiệu năng mở và lưu riêng (Release, 30 slide)

Theo `design.md` (5 lượt warm-up, 30 lượt đo thực tế, báo cáo riêng mở đến frame đầu / nạp đầy đủ / lưu hoàn tất):

| Chỉ số | Chế độ cache | p50 (ms) | p95 (ms) | Ngưỡng mục tiêu | Ghi chú |
|---|---|---:|---:|---|---|
| **Mở đến slide đầu** (`open_to_first_slide`) | Warm (n=30) | `1.65` | `2.39` | `<= 1500 ms` | Đạt (đo file I/O + parse ZIP + parse slide 1) |
| **Nạp đầy đủ 30 slide** (`open_full_load`) | Warm (n=30) | `2.84` | `3.86` | Báo cáo riêng | Bao gồm giải nén & dựng đủ `Deck` + `SlideBinding` |
| **Lưu nguyên tử** (`atomic_save` + `sync_all`) | Warm (n=30) | `12.09` | `14.69` | Báo cáo riêng | Bao gồm patch XML + nén ZIP + `sync_all()` + `MoveFileExW` |
| **Lượt mở đầu tiên trong tiến trình** | Warm OS page cache | `27.47` (tổng) / `3.54` (slide 1) / `5.65` (full) | — | — | **Cold OS cache: `UNVERIFIED`** (không purge OS standby list do không chạy quyền Administrator) |

---

## 5. Kiểm tra thủ công bằng Microsoft PowerPoint GUI

| Hạng mục | Trạng thái | Ghi chú |
|---|---|---|
| Mở `basic-v1.pptx` trên Microsoft PowerPoint `v16.0.4266.1001` không hỏi repair | **`UNVERIFIED`** | Chưa thực hiện mở GUI thủ công; giữ Task 5.5 mở |
| Đối chiếu trực quan text tiếng Việt NFC/NFD, ảnh PNG/JPEG, Rectangle và sai số vị trí `< 2` đơn vị logic | **`UNVERIFIED`** | Cần mở thủ công và ghi nhận `repairPrompt`, `missingParts`, `unsupportedPreserved` thực tế |
