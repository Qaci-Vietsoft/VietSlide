# VietSlide — sửa phản hồi test MVP, 08/12/2026

Nguồn được sửa: `D:/VietSlide/deckcraft-base`. Bản PoC cũ không dùng để xác nhận các thay đổi này.

## Thay đổi

- Thêm ba mẫu tiếng Việt vào File → New: Bảo vệ đồ án, Thuyết trình môn học, Báo cáo tuần. Nội dung và ghi chú được tạo mới; không sử dụng logo hoặc mẫu FPT chính thức.
- Nhúng catalog tiếng Việt vào build, không phụ thuộc checkout dịch bên ngoài. Auto ưu tiên tiếng Việt khi máy dùng tiếng Anh hoặc ngôn ngữ chưa hỗ trợ; lựa chọn English thủ công vẫn giữ nguyên. Chuỗi chưa dịch tiếp tục dùng tiếng Anh.
- Home → Section có Rename Section cho phần chứa slide hiện tại, gọi lại lệnh đổi tên sẵn có và hỗ trợ Undo.
- Hộp thoại bình luận giữ ID tài liệu, slide và đối tượng ở thời điểm mở. Không gắn nhầm đối tượng khi lựa chọn thay đổi. Bình luận cả slide dùng anchor rỗng rõ ràng. Bấm bình luận đối tượng chọn lại đúng đối tượng còn tồn tại.
- Notes Page dùng bản xem trước lấy định dạng vùng ghi chú từ Notes Master; nội dung riêng và định dạng trực tiếp của từng slide được giữ. Bấm vào vùng ghi chú để sửa; bấm ra ngoài để xem định dạng bản cái. PDF Notes dùng cùng cách kế thừa và bố trí chữ.
- Symbol tạo hộp chữ nếu chưa có con trỏ, tiếp tục nhập tại hộp vừa tạo, và có Undo. Trên Windows, giao diện dùng Segoe UI và Segoe UI Symbol đã cài trong hệ thống để bổ sung ký tự; không sao chép font vào bộ cài.
- Hiện tên các nhóm Ribbon, bao gồm Variants, giúp tìm đúng nhóm công cụ.
- Thêm adapter ODP cơ bản ở `crates/odp`, nối vào engine, Open, Save As và Export. Dùng package ODF có giới hạn của craft-libs và đọc XML theo namespace. Nội dung cơ bản là đối tượng/văn bản có thể sửa, không phải ảnh chụp trang chiếu.

## Giới hạn cần biết

- Chưa dịch toàn bộ các thông báo, tooltip và cửa sổ nâng cao.
- Chưa có bộ mẫu FPT chính thức.
- ODP hỗ trợ trao đổi chữ, hình chữ nhật/ellipse, ảnh nhúng và nội dung ghi chú cơ bản. Một số định dạng đoạn văn và bố cục có thể khác; giữ bản PPTX/VietSlide gốc.
- ODP không xuất bảng, biểu đồ, nhóm, xoay/lật, hoạt ảnh, chuyển cảnh, comment, đồ họa bản cái và một số kiểu nội dung nâng cao; báo lỗi trước khi ghi thay vì âm thầm làm mất các mục đó.
- Chưa nghiệm thu ODP bằng phiên LibreOffice/PowerPoint bên ngoài. Chưa chạy bộ kiểm tra WASM trong đợt này.
- Việc sửa chữ trong Notes Page dùng editor ghi chú hiện có; bản xem trước và PDF mới là nơi áp dụng đầy đủ định dạng bản cái.

## Kiểm chứng

- Bốn kiểm thử UI mới đã qua: catalog Việt; bình luận chọn lại đối tượng; bình luận giữ đối tượng lúc mở form; đổi tên Section qua Home và hộp thoại.
- Các kiểm thử engine ban đầu cho Symbol/Undo, anchor bình luận và kế thừa định dạng ghi chú đã qua.
- Bộ ODP ban đầu đã qua thử lưu/mở chữ tiếng Việt và vị trí, từ chối ảnh liên kết ngoài/tệp hỏng/kích thước sai, từ chối xuất đối tượng phức tạp.
- Kết quả cuối trên sáu crate đã sửa: **1.443 passed, 2 failed, 2 ignored có sẵn**. Hai ca thất bại là `interface_text_in_every_shipped_script_has_ink` và `ui_soak_random_input_keeps_the_app_sound`, đều tái hiện trên executable test cũ trước đợt sửa. Bộ font đa ngôn ngữ chưa đầy đủ; không gọi toàn bộ suite là xanh.
- Engine: 685 passed, 1 ignored; model: 109 passed; ODP: 5 passed; PDF: 21 passed; render: 236 passed; UI: 387 passed, 2 failed nêu trên, 1 ignored.
- Clippy của sáu crate với `--all-targets -- -D warnings`: đạt. `cargo fmt --all --check`: đạt.
- Ca kiểm thử canvas được sửa để so sánh với **tọa độ pixel thực theo DPI**, chính xác tới 0,001 điểm, thay vì loại bỏ cả sai số làm tròn đúng 0,5 pixel. Không thay lệnh render và không bỏ qua ca này.
- Hai setup test mới đã sửa: thêm slide trước khi chèn nội dung ODP; đổi prefix XML mà giữ nguyên URI namespace. Không thay parser để chấp nhận URI sai.
- Không coi kết quả này là nghiệm thu mọi tính năng PowerPoint. Xem `regression-verified.log`, `clippy-verified.log`, các log baseline và `verification.json`.

## Bản chạy

- `D:/VietSlide/dist/VietSlide.exe` và `VietSlide-Updated.exe` cùng bản mới, 155.509.760 byte.
- SHA-256: `A39DA9C259E7B6A6866F0E80D8D11222D53C3E91E389FB2102233EEC1558834F`.
- `--version`: `VietSlide 0.20.0`; ProductName của executable: `VietSlide`.
- Bản trước khi sửa: `VietSlide-before-mvp-fixes.exe` trong thư mục báo cáo này.

## Ghi chú build

`Cargo.lock` giữ `gpu-allocator 0.28.0` dùng `windows 0.62.2`, nằm trong khoảng phiên bản thư viện cho phép và cùng phiên bản với `wgpu-hal 30.0.1`. Đây là sửa xung đột kiểu Direct3D trong bộ test Windows; không đổi phiên bản các crate đó và không vá source registry.

Kiểm thử UI dùng opt-level 0 cho riêng crate UI; bộ hồi quy cũng dùng opt-level 0 cho crate engine để giảm thời gian biên dịch. Các thư viện còn lại giữ profile hiện có. Bản chạy sản phẩm vẫn được build bằng profile release tối ưu của dự án.

Hướng dẫn thao tác: [TEST_LAI.md](TEST_LAI.md). Mẫu ODP tự tạo độc lập: [BASIC_ODP_TEST.odp](BASIC_ODP_TEST.odp).
