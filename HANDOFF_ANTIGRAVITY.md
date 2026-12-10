# Bàn giao Antigravity — VietSlide Ribbon

> Cập nhật 2026-12-08: người dùng yêu cầu Codex tiếp tục triển khai. Nội dung dưới đây là mốc bàn giao cũ, không phải trạng thái kiểm chứng mới nhất.

Người dùng yêu cầu tạm dừng Codex và chuyển task cho Antigravity. Không coi các chỉnh sửa giao diện dưới đây là đã hoàn tất.

## Mục tiêu
Chỉnh trực tiếp ứng dụng Rust/egui tại D:/VietSlide để Ribbon giống ảnh người dùng, giữ các chức năng đã nối. Không tạo website thay thế. Ảnh mới nhất: C:/Users/Admin/AppData/Local/Temp/codex-clipboard-d10bc6e7-6d6d-4fb7-b10d-f19acf03e9d7.png.

Ảnh có thanh trên nền sáng, nút nhanh bên trái, tên tài liệu giữa, Present màu cam bên phải; hàng tab Home/Insert/Draw/Design/Transitions/Animations/Slide Show/Record/Review/View; Ribbon trắng bo góc, công cụ gọn chia Clipboard/Slides/Font/Paragraph/Drawing. Dùng icon thực, không chỉ nút chữ. Tính năng chưa có phải disabled rõ ràng. Người dùng muốn giao diện sát mẫu, không chỉ có tên tab.

## Trạng thái trước đợt giao diện
- Core có layout Blank/Title/TitleContent/TwoContent, Reset, Clipboard đối tượng, font/căn đoạn cơ bản, Find/Replace, Section, ẩn slide, trình chiếu cơ bản, PPTX và PDF.
- Bản đã build trước: target/release/VietSlide-Sections.exe. Đây KHÔNG chứa đợt sửa giao diện mới nhất.
- Trước đợt UI: 62 test pass, 1 benchmark ignored, fmt/Clippy pass. Không áp dụng kết quả này cho code UI đang sửa.
- Kiểm tra GUI của Section còn thiếu do công cụ mất kết nối cửa sổ. OpenSpec 11.4 còn mở. Chưa hoàn tất toàn bộ chức năng PowerPoint.

## Code UI đang sửa, chưa xác minh build
- apps/vietslide-desktop/src/chrome.rs: nền title/tabs sáng, tên tài liệu vẽ giữa, Present cam, thêm tên Draw/Record disabled (index 9/10), active underline, Ribbon trắng bo góc, giảm kích thước nhóm/tile; tile dùng icon SVG cho slide/ảnh/chữ/hình. Một số nhóm/nhãn tiếng Anh để sát ảnh. Font khi chưa chọn đối tượng có ô font và style disabled.
- apps/vietslide-desktop/src/ribbon_tools.rs: nút Paste có SVG, Cut/Copy đổi nhãn.
- apps/vietslide-desktop/Cargo.toml và Cargo.lock: thêm egui_extras 0.38, feature svg để nạp icon.
- apps/vietslide-desktop/assets/ribbon/: SVG tải từ Microsoft Fluent UI System Icons. text.svg hiện là Text Field. Một số icon đã tải chưa sử dụng.
- licenses/fluentui/LICENSE và THIRD_PARTY_NOTICES.md: giữ MIT attribution.
- cargo fmt đã chạy. cargo check CHƯA hoàn tất, chưa biết có lỗi compile hay không. Hai phiên check đã được dừng theo yêu cầu người dùng, không còn phiên Codex chạy.
- .apply-current.json là output tạm của OpenSpec, không phải source ứng dụng.

## Việc cần làm tiếp
1. Đọc code hiện tại, build/check để sửa mọi lỗi API egui 0.38. Đặc biệt kiểm tra Button::image, Image::from_bytes/paint_at và cách bố trí Panel.
2. Kiểm tra UI thực ở cùng viewport với ảnh. Title không được chồng lên nút nhanh/Present. Ribbon hiện vẫn có bố trí cũ nhiều hàng; cần chỉnh mật độ và thứ tự nhóm cho sát mẫu, tránh tràn chiều cao/chiều ngang. Chưa có bằng chứng độ giống đạt.
3. Đưa font family/size, style row, paragraph row về bố trí ngang gọn; đưa thao tác phụ vào menu hợp lý. Giữ các command/Undo đã có. Không giả vờ bật chức năng chưa triển khai.
4. Xem lại theme mặc định, disabled/hover/focus và các viewport nhỏ. Không thay chức năng chỉ để khớp ảnh.
5. Chạy cargo fmt --all --check; cargo clippy --workspace --all-targets -- -D warnings; cargo test --workspace; build release tên riêng để không đụng file exe đang chạy.
6. Chụp và đối chiếu UI với ảnh mẫu, kiểm tra Save/Undo/Redo/Present, các tab và menu chính. Chỉ báo hoàn tất sau kiểm tra thực. Ghi design-qa.md; nếu không chụp/so sánh được thì ghi blocked, không tuyên bố pixel perfect.

## Môi trường và lưu ý
- Luôn workdir D:/VietSlide; cwd C:/Users/Admin/Desktop/VietSlide cũ không còn đáng tin.
- Cargo: C:/Users/Admin/.cargo/bin/cargo.exe. Rust 1.100.1, egui/eframe 0.38.
- Đang có build DeckCraft do tiến trình khác chạy: cargo build -p deckcraft --release (PID 2036/4776 lúc bàn giao). Không dừng tiến trình đó. Nó giữ package-cache lock của C:/Users/Admin/.cargo.
- Đã tạo D:/VietSlide-ui-cargo-cache, có junction registry trỏ tới C:/Users/Admin/.cargo/registry để phiên check dùng CARGO_HOME riêng. Phiên đó tải dependency xong một phần và đã dừng. Có thể dùng $env:CARGO_HOME='D:/VietSlide-ui-cargo-cache' trong PowerShell nếu vẫn bị khóa, nhưng cần cân nhắc chia sẻ registry khi build khác đang tải.
- Source DeckCraft tham khảo: D:/VietSlide-reference-deckcraft, upstream storytold/deckcraft, revision 27dd4570b7e34c4479d46fe5371df72c17aa83a7; giấy phép đã có trong dự án. Không thêm craft runtime vào VietSlide chỉ để dựng Ribbon.
- Kiến trúc workspace: model / engine / render / pptx / apps/vietslide-desktop. Không phá command transaction, Undo hay bảo toàn OOXML.
- Xem docs/DECKCRAFT_PORT.md, docs/BASIC_EDITOR.md và openspec/changes/powerpoint-2016-functional-parity. Không tick checklist chỉ vì đã vẽ nút.
- Không đóng hoặc ghi đè cửa sổ/file người dùng đang sửa chưa lưu.
