# Kiểm tra bản dịch Antigravity — 08/12/2026

## Kết quả

- Catalog hiện tại: `D:/VietSlide/deckcraft-base/crates/ui-egui/locales/vi.tsv`, 641 dòng dữ liệu hợp lệ.
- Không phát hiện dòng sai số cột, khóa trùng hoặc khác bộ biến `{...}` giữa nguồn và bản dịch.
- Bộ kiểm thử `i18n::tests::`: 9 passed, 0 failed. Các test thuộc crate khác chỉ bị lọc theo tên; đây không phải lượt chạy lại toàn bộ chức năng.
- `cargo fmt --all --check`: đạt.
- Trong 525 chuỗi literal `tl!` lấy từ các file UI không mang tên test, 520 có khóa trùng chính xác trong catalog. Các ngoại lệ còn lại gồm tên sản phẩm, mẫu chữ và dòng giấy phép; chỉ số này không đại diện cho toàn bộ giao diện/framework.
- Còn 27 nhãn nhóm Ribbon viết dạng literal chưa có khóa tương ứng trong catalog. Xem `missing-ribbon-captions.json`, bao gồm Presentation Views, Master Views, Proofing, Playback, Media Options, Rows & Columns, Cell Size. Cần bổ sung bản dịch và xác nhận đường hiển thị dùng i18n; chưa gọi là Việt hóa hoàn toàn.

## Bản chạy chưa đồng bộ source

`dist/VietSlide.exe` và executable cache release đang là bản build lúc 19:08 ngày 08/12/2026. Catalog cập nhật lúc 21:23 cùng ngày. Vì vậy executable cũ chưa chứa các bản dịch Antigravity bổ sung. Lượt kiểm tra này chưa build hoặc thay executable và chưa nghiệm thu GUI của catalog mới.

## Chạy bản mới trên Windows

1. Lưu bài đang làm và đóng VietSlide đang mở để script có thể cập nhật file trong `dist`.
2. Mở PowerShell, chạy:

```powershell
cd D:\VietSlide
$env:CARGO_BUILD_JOBS = '12'
.\build-vietslide.ps1 -TargetDir 'D:\VietSlide-reference-deckcraft\target'
if ($?) { Start-Process .\dist\VietSlide.exe }
```

Tham số TargetDir sử dụng lại cache đã có. Chờ build thành công và dòng `Built: .../VietSlide.exe`. Sau lần cập nhật này, các lần sau chỉ cần mở `D:\VietSlide\dist\VietSlide.exe`.

Nếu thiết lập đã lưu là English, chọn Preferences → Interface language → Tiếng Việt.

Source sản phẩm nằm trong `deckcraft-base`; workspace Rust ở thư mục gốc là PoC cũ được giữ lại để đối chiếu.
