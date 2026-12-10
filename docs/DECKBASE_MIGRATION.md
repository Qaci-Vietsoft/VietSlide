# Chuyển VietSlide sang nền DeckCraft

Người dùng chọn hướng này ngày 2026-12-08 để tránh tự dựng từng nhóm Ribbon. Đây là thay nền UI/model/engine có chủ đích, không phải adapter cho lõi cũ.

## Source và build

- Source mới: `deckcraft-base/`, clone từ upstream DeckCraft ở commit `27dd4570b7e34c4479d46fe5371df72c17aa83a7`.
- Crate model/engine/render/pptx và app 0.38 cũ vẫn còn trong workspace cha, không xóa dữ liệu hay code.
- Gói mới giữ egui fork 0.37 và craft-libs revision mà upstream pin. Không trộn các kiểu egui 0.38 của workspace cũ vào frontend mới.
- Script: `./build-vietslide.ps1`. Output: `dist/VietSlide.exe` và giấy phép/notice. Có thể truyền `-TargetDir` để tái sử dụng cache, nhưng source và app sau build không phụ thuộc checkout tham khảo ngoài dự án.

## Tiến độ

- [x] Clone source pinned và giữ giấy phép/attribution.
- [x] Build baseline upstream trong checkout mới: cargo build -p deckcraft --release --locked, exit 0 (9m15s). Baseline SHA256 8A3E1D41E27A4884B21E374B1D1BAFA0C770CE169478F63E56BFAC3D1422C569. --version trả deckcraft 0.20.0.
- [x] Thay nhận diện cửa sổ/Start/About và application icon trong source; giữ credit upstream.
- [x] Tách config, recovery và dictionary trong source. Khóa updater và tự gắn agents upstream; chưa xác nhận bằng test/runtime toàn bộ.
- [x] Build bản VietSlide có nhận diện mới: cargo build exit 0 (13m52s). `dist/VietSlide.exe --version` trả VietSlide 0.20.0; Windows ProductName=VietSlide, OriginalFilename=VietSlide.exe. SHA256 73ED8C1835857CF48A847400C61E958E4D85C5F5D09050E8530B0F234F110E55.
- [x] Test định danh/update guard: chạy test thực trong os_window.rs, 1/1 pass. Test trực tiếp 5 module profile/data-dir/launch/build-flavor với craft-nightly thật: 17/17 pass sau sửa fixture Windows. Xem chi tiết phía dưới; không coi là toàn bộ GUI test suite.
- [ ] Mở app thật, kiểm tra nguyên Ribbon/tab, tạo/sửa slide và Undo.
- [x] Kiểm tra qua CLI mới: tạo 2 slide/chữ Việt/đậm/nghiêng/Undo/Redo, lưu native và PPTX, mở PPTX sang native rồi xuất lại PPTX; PDF 2 trang được kiểm tra độc lập bằng pypdf. Đây không phải chứng minh các nút GUI đã được click.
- [x] Chạy fmt, Clippy desktop + UI lib, assets/layers và profile tests liên quan; ghi rõ phạm vi và lỗi ban đầu bên dưới.

## Phạm vi kiểm chứng

62 test của workspace cũ không được dùng làm kết quả cho nền mới. Các checkbox upstream, tên tab và tên command cũng không chứng minh mọi chức năng đã hoạt động hoặc tương đương PowerPoint. Cần kiểm lại theo từng luồng. Bộ craft-fonts chưa được cung cấp trong build phát triển này; compiler có cảnh báo, không xem font pack là đã kiểm chứng. Nền mới không tự mở inspector bên phải mặc định (`UiState.pane = None`).


## Bằng chứng bổ sung

- `cargo fmt --all --check`: pass.
- `cargo clippy -p deckcraft -p deckcraft-ui-egui --bins --lib --locked -- -D warnings`: pass. Đây là phạm vi desktop và lib UI, không phải all-targets/WASM.
- `cargo xtask assets`: 59 asset được attribution đầy đủ; `cargo xtask layers`: 19 crate, không vi phạm ranh giới lớp.
- Lần chạy `cargo test -p deckcraft --bin deckcraft --release --locked` đầu: 35/37 pass. Hai lỗi: test còn kỳ vọng ID upstream; fixture traversal dùng PathBuf::join trên đường dẫn verbatim Windows nên `..` đã bị loại trước khi tới validator.
- Đã cập nhật kỳ vọng theo danh tính VietSlide và sửa fixture để giữ raw OsString. Giữ nguyên yêu cầu ParentTraversalInProfileRoot, không xóa/ignore test. Thử độc lập xác nhận join làm mất ParentDir còn raw OsString giữ ParentDir.
- Sau sửa, 17 test trong các module thật `platform_dir`, `app_dirs`, `profile_root`, `launch_profile`, `build_flavor` được compile bằng rustc với craft-nightly pinned và LTO thin: tất cả pass, gồm cả hai test vừa sửa. Không stub implementation. Chưa chạy lại toàn bộ binary 37 test sau sửa, không ghi 37/37.
- Native app đã tạo cửa sổ VietSlide. Accessibility tree xác nhận Start có tên/icon VietSlide, danh sách Blank Presentation/themes/templates, File navigation và Quick Access. Nhấn Blank qua UIA chưa chuyển trang trong quan sát. Lần activate tiếp theo bị chặn user-input; ảnh capture trả về foreground khác trong khi accessibility tree thuộc app. Đã dừng gửi input. Chưa xác nhận ảnh Ribbon/editor và các luồng click trên bản mới.
- Chưa xác nhận mọi chức năng upstream, PPTX/PDF, codec, IME, multi-monitor hay WASM trên bản này. Không dùng kết quả cũ để thay thế.
- Dữ liệu cấu hình mặc định: %APPDATA%/VietSlide-DeckBase trên Windows. Các tên crate/format và một số env developer DECKCRAFT_* giữ cho tương thích; control flags hoặc control environment vẫn là opt-in của developer. Cơ chế tự gắn ArtCraft agents và upstream updater đã được khóa ở host/identity.


## Smoke test I/O của nền mới

- CLI build `cargo build -p deckcraft-cli --release --locked`: exit 0 (4m50s). Đây là CLI của source mới, không dùng CLI/model của PoC cũ.
- Dùng cmd-file tại `docs/poc/artifacts/deckbase/commands.txt`: chèn hình có chữ “Bài thuyết trình tiếng Việt”, cỡ 28, Bold + Italic; Undo và Redo đều trả label Italic; tạo slide thứ hai có title “Trang thứ hai”.
- Ghi smoke.deckcraft và smoke.pptx; mở PPTX sang reopened.deckcraft rồi xuất roundtrip.pptx. Parse XML độc lập xác nhận cả hai PPTX có 2 slide, nguyên chuỗi chữ Việt và b=1/i=1 trong run.
- Convert PPTX sang smoke.pdf và smoke.png thành công. pypdf đọc đúng 2 trang và cả hai chuỗi tiếng Việt. Đã xem PNG do renderer nền mới tạo: chữ Việt đầy đủ, đậm/nghiêng và hình bo góc hiển thị. PDFium tạo bản raster độc lập tại pdf-page-1.png.
- Fixture và verification.txt nằm trong docs/poc/artifacts/deckbase/. Không coi fixture này là kiểm chứng đầy đủ mọi tab, importer, PowerPoint repair, media hoặc font pack.
