# Tasks

## 1. Workspace và khả năng build

- [x] 1.1 Kiểm kê rustup/cargo/MSVC và target WASM; ghi phiên bản cùng lỗi thiếu công cụ trong docs/poc/environment.md; xác minh bằng rustc --version, cargo --version và rustup target list --installed.
- [x] 1.2 Tạo 5 crate theo design, compile probe và pin toolchain/dependency, commit Cargo.lock; xác minh cargo check --workspace --locked và dependency tree không kéo egui vào model.
- [x] 1.3 Tạo feature headless PDF và harness WASM dùng chung core; xác minh core/PDF build không cần GPU feature và cargo check --target wasm32-unknown-unknown cho harness.

## 2. Model và engine tối thiểu

- [x] 2.1 Định nghĩa subset Deck/Slide/Theme/Master/Layout/Text/Image/Rectangle, affine và asset references với serde/schema_version; cargo test model kiểm tra reference lỗi, số không hữu hạn, geometry <=0 và round-trip Unicode.
- [x] 2.2 Tạo session revision, saved revision và Command transactions; cargo test engine kiểm tra add/duplicate/delete, ID mới, xóa slide cuối bị chặn, lỗi lệnh giữ nguyên state.
- [x] 2.3 Thêm Undo/Redo và lịch sử giao dịch; cargo test engine kiểm tra một drag một bước, Undo/Redo tăng revision, tạo lệnh mới xóa redo branch và asset còn được history dùng.
- [x] 2.4 Dựng canvas chọn/drag/resize text/ảnh/rectangle; kiểm thử nhả chuột commit và Escape hủy, ghi demo cùng kết quả tại docs/poc/editor.md.

## 3. IME và recovery khi đang sửa text

- [x] 3.1 Nối bridge text với preedit/commit và selection/clipboard; test NFC/NFD, grapheme Backspace, IME cancel không đổi committed text bằng cargo test và ghi hành vi event thực tế.
- [x] 3.2 Áp dụng text commit ngay vào model, coalesce Undo 500ms; cargo test engine kiểm tra paste/selection/focus cắt nhóm và không chia IME commit.
- [x] 3.3 Tạo recovery snapshot revisioned bằng ghi an toàn; test chụp trong lúc text còn focus, crash/reopen không chứa preedit, schema mới không được ghi đè; ghi docs/poc/recovery.md.
- [ ] 3.4 Chạy thủ công UniKey/EVKey x Telex/VNI, caret và clipboard theo spec; ghi fixture, cấu hình, p95 text latency tại docs/poc/ime.md, không đánh pass nếu chỉ chạy test synthetic.
- [ ] 3.5 Kiểm thử IME macOS và smoke text WASM trên môi trường có thật; lưu bằng chứng hoặc ghi unverified và giữ task mở nếu chưa có môi trường, không tuyên bố gate đa nền tảng đã đạt.

## 4. DisplayList và PDF

- [x] 4.1 Tạo fixture text tiếng Việt/ảnh/rectangle và font có provenance; dựng layout CPU và screen consumer; cargo test so sánh glyph positions, transform và clip.
- [x] 4.2 Viết PDF consumer không phụ thuộc GPU; chạy headless test không tạo device/window, xác minh font nhúng và text còn đọc được; lỗi font không ghi đè PDF cũ.
- [x] 4.3 Raster PDF fixture về kích thước chuẩn, đối chiếu line breaks và sai số geometry <2 đơn vị; đo export 30 slide theo design, lưu manifest/hash và kết quả tại docs/poc/display-list-pdf.md.

## 5. PPTX và lưu an toàn

- [x] 5.1 Tạo reader/writer subset cùng package graph; cargo test pptx kiểm tra relationships/content types, giới hạn ZIP/path/size và external reference không tự fetch.
- [x] 5.2 Patch text/geometry trên XML gốc; test fixture có extension lạ và media riêng/chung, so sánh nội dung bảo toàn và không dangling part; không hỗ trợ thì trả lỗi hoặc lưu bản sao được chọn.
- [x] 5.3 Nối GC với model/history/passthrough/in-flight snapshots; test xóa ảnh, xuất, Undo/Redo và snapshot đồng thời giữ đủ binary; export graph không xóa nhầm asset trong RAM.
- [x] 5.4 Triển khai atomic save theo OS và serialize save cùng đích; fault-injection write/finalize/sync/replace, file khóa và hết đĩa giữ bản gốc; test sửa revision mới trong lúc lưu không mất dirty.
- [ ] 5.5 Mở file output bằng PowerPoint thực, kiểm tra repair và text/ảnh/vị trí; đo mở đến frame đầu, nạp hết và lưu riêng, ghi docs/poc/pptx.md kèm fixture/hash. Không có PowerPoint thì ghi chưa kiểm chứng và giữ task mở.
- [ ] 5.6 Chạy fault-injection trên Windows/macOS/Linux theo filesystem thực tế; ghi ma trận docs/poc/safe-save.md, task vẫn mở cho nền tảng chưa chạy.

## 6. Gate cửa sổ và media

- [ ] 6.1 Native harness hai viewport dùng cùng session; kiểm tra chuyển hai slide, đóng cửa sổ và p95 sync, ghi docs/poc/presentation.md.
- [ ] 6.2 WASM harness cửa sổ phụ, đồng bộ sequence/revision và fallback khi bị chặn; chạy browser thật, đo active-window sync và lưu giới hạn/thử nghiệm background tab.
- [ ] 6.3 Lập ma trận codec/demux/audio theo feature/version, thử WebM/AV1 và optional FFmpeg Native; compile cùng harness và ghi backend chưa hoạt động, không ghi VP9 supported khi chưa có decoder.
- [ ] 6.4 Chạy clip fixture play/pause/seek/volume/loop/start-end và stop khi thoát trên Native/WASM; đo A/V timestamp lệch mục tiêu <=80ms; ghi docs/poc/media.md và quyết định backend, giữ gate mở nếu thiếu bằng chứng.

## 7. Kết luận tích hợp

- [x] 7.1 Chạy cargo fmt --all --check, cargo clippy --workspace --all-targets -- -D warnings, cargo test --workspace và build harness WASM với dependency đã pin; ghi kết quả thực, không bỏ lỗi để hoàn tất gate.
- [x] 7.2 Đối chiếu cả năm capability và bốn PoC gate, manifest benchmark, tạo docs/poc/RESULTS.md với pass/fail/unverified theo OS/browser; chỉ đề xuất triển khai M1/M2 đầy đủ khi bốn gate có bằng chứng đạt hoặc có change điều chỉnh rõ.

## Workflow follow-up

- Sau triển khai và kiểm chứng mới xem xét archive/sync spec chính; hiện tất cả task chưa thực hiện.
- M1/M2 đầy đủ được lập change tiếp theo, chốt schema rich text/table/chart và các tương tác ngoài subset Phase 0 trước khi code.
