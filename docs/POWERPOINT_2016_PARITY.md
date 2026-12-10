# VietSlide — Checklist tương đương PowerPoint 2016 Windows

## Baseline và cách đọc

Người dùng chốt PowerPoint 2016 Windows dạng desktop/Ribbon như ảnh, không phải Microsoft 365. Mục tiêu là hành vi tương đương bằng code VietSlide. Edition/build/chính sách cập nhật phải ghi khi tạo fixture; không có một trang Microsoft nào chứng minh đây là danh sách tuyệt đối đầy đủ mọi build. Checklist khởi đầu dưới đây phải bổ sung khi kiểm chứng baseline.

Trạng thái lấy từ code tại ngày 2026-12-07, không coi task được tick là bằng chứng UI end-to-end. Code hiện có 5 crate, UI Ribbon subset, engine có các Command biên tập; các test cũ không chứng minh parity. P1–P8 ở đây là work package parity, KHÔNG đổi milestone Phase 0–6 của SCOPE.md.

**Hoàn tất một hàng:** UI/shortcut hoạt động + engine có validation + Undo/Redo nếu đổi bài + lưu/mở lại nếu có dữ liệu + fixture PowerPoint 2016 và test + giới hạn được công bố. Menu/nút bị disabled hoặc placeholder không được tính là chức năng đã có.

> Tiến độ luồng cơ bản và bằng chứng ngày 2026-12-07: [BASIC_EDITOR.md](BASIC_EDITOR.md). Các trạng thái này chưa đồng nghĩa hoàn tất parity với PowerPoint 2016.

## 01. Giao diện và tài liệu

| ID | Chức năng | Hiện tại | Gói | Điều kiện nghiệm thu chính |
|---|---|---|---|---|
| PP16-01-01 | Start, bài trống, file gần đây | Một phần UI | P1 | Tạo/mở bài, lỗi mở giữ bài cũ |
| PP16-01-02 | Ribbon theo tab và nhóm | Một phần UI | P1 | Đổi tab không sửa nội dung |
| PP16-01-03 | Quick Access, tùy biến Ribbon | Chưa có | P1 | Lưu tùy biến local và reset |
| PP16-01-04 | Tìm lệnh kiểu Tell Me | Chưa có | P1 | Tìm lệnh đã hỗ trợ, không giả dịch vụ tìm kiếm |
| PP16-01-05 | New/Open/Save/Save As/Close | Có subset, chưa chạy lại GUI | P1 | Cancel/IO lỗi giữ dữ liệu chưa lưu |
| PP16-01-06 | Nhiều tài liệu/cửa sổ | Chưa có | P1 | Mỗi bài có selection/history riêng |
| PP16-01-07 | Properties, recent folders, options | Chưa có | P1 | Ghi/mở metadata theo phạm vi đã định |
| PP16-01-08 | AutoRecover/unsaved recovery | Core có, UI thiếu | P1 | Crash khi còn focus text phục hồi đúng |
| PP16-01-09 | PPTX/POTX/PPSX | PPTX subset | P1 | Tạo template và slideshow giữ semantics |
| PP16-01-10 | PPT/POT/PPS cũ, PPTM | Chưa có | P8 | Import bảo toàn hoặc báo giới hạn |

## 02. Quản lý slide và thiết kế

| ID | Chức năng | Hiện tại | Gói | Điều kiện nghiệm thu chính |
|---|---|---|---|---|
| PP16-02-01 | Thêm/xóa/nhân bản/chuyển slide | Có subset | P2 | ID mới, xóa hết bị chặn, Undo |
| PP16-02-02 | Kéo đổi thứ tự, copy slide liên bài | Chưa có | P2 | Remap master/theme/assets không mất dữ liệu |
| PP16-02-03 | Sections, ẩn slide | Chưa có | P2 | Trình chiếu bỏ slide ẩn, editor giữ |
| PP16-02-04 | Slide size, 4:3, custom size | Model/UI giới hạn 16:9 | P2 | Giữ tỉ lệ hoặc mở rộng biên theo lựa chọn |
| PP16-02-05 | Title, content, two-column và layout chuẩn | Có 4 layout và placeholder; còn thiếu layout chuẩn khác và kiểm chứng PowerPoint thật | P2 | Placeholder có nội dung thật, không xuất hint |
| PP16-02-06 | Reset layout và đổi layout | Có engine/UI và test roundtrip cho subset layout, chưa parity đầy đủ | P2 | Giữ nội dung dư thành free element |
| PP16-02-07 | Slide Master đa Master | Model subset | P2 | Thay Master chỉ ảnh hưởng slide kế thừa |
| PP16-02-08 | Theme, variants, màu và font | Model subset | P2 | Không ghi đè style explicit |
| PP16-02-09 | Background solid/gradient/picture/texture | Nền theo theme từ CPU DisplayList; thiếu công cụ đổi nền | P2 | Screen/PPTX/PDF đồng nhất |
| PP16-02-10 | Header/footer/date/slide number | Chưa có | P2 | Số trang thay theo thứ tự thực |
| PP16-02-11 | Photo album và template người dùng | Chưa có | P2 | Ảnh thật, bố cục và save template |

## 03. Văn bản và clipboard

| ID | Chức năng | Hiện tại | Gói | Điều kiện nghiệm thu chính |
|---|---|---|---|---|
| PP16-03-01 | Sửa text tại chỗ và caret | Có editor tại chỗ; test egui preedit/commit, chưa kiểm UniKey/EVKey thật | P3 | Click/double click sửa trực tiếp trong slide |
| PP16-03-02 | Font, size, bold, italic, underline, strike | Font/size/bold toàn hộp; thiếu italic/underline/định dạng theo vùng | P3 | Theo selection nhiều run, không reset style khác |
| PP16-03-03 | Màu chữ/highlight, ký tự, superscript/subscript | Có màu toàn hộp; thiếu các mục còn lại | P3 | Round-trip run styles |
| PP16-03-04 | Align, indent, spacing, bullet/number 9 cấp | Chưa có | P3 | Đoạn, Tab/Shift Tab đúng level |
| PP16-03-05 | Columns, vertical text, direction, autofit | Chưa có | P3 | Wrap và clip sau resize, UI/PDF nhất quán |
| PP16-03-06 | Text trong shape/table/placeholder | Text box subset | P3 | Dùng chung rich text và IME |
| PP16-03-07 | Cut/Copy/Paste văn bản và đối tượng | Chưa tích hợp object clipboard | P3 | Internal rich payload + plain text fallback |
| PP16-03-08 | Paste Special và Format Painter | Chưa có | P3 | Dán ảnh/văn bản/style theo lựa chọn |
| PP16-03-09 | Ctrl shortcuts, text/object focus | Một phần | P3 | Undo đúng phạm vi, không xử lý sự kiện hai lần |
| PP16-03-10 | IME tiếng Việt/Unicode/RTL | Test core; IME thật chưa kiểm chứng | P3 | UniKey/EVKey, grapheme, bidi fixtures |
| PP16-03-11 | WordArt và text effects | Chưa có | P4 | Hiển thị, sửa, export trong subset công bố |

## 04. Ảnh, hình và sắp xếp

| ID | Chức năng | Hiện tại | Gói | Điều kiện nghiệm thu chính |
|---|---|---|---|---|
| PP16-04-01 | Insert/replace picture PNG/JPEG | Có UI subset | P4 | Đọc ảnh thật, không sample giả |
| PP16-04-02 | BMP/GIF/TIFF/EMF/WMF | Chưa có | P4 | Decode theo capability, GIF version behavior cần fixture |
| PP16-04-03 | Crop, fit/fill, crop to shape | Chưa có | P4 | Không sửa binary gốc mất Undo |
| PP16-04-04 | Corrections/recolor/transparency/remove background | Chưa có | P4 | Ảnh export khớp preview, thuật toán tự triển khai |
| PP16-04-05 | Picture styles, border, shadow, reflection | Chưa có | P4 | Clipping và effect stack rõ |
| PP16-04-06 | Preset shapes, line, arrow, freeform | Chỉ rectangle | P4 | Geometry/edit handles và hit-test đúng |
| PP16-04-07 | Edit points, connectors glued to shapes | Chưa có | P4 | Kéo shape giữ đầu nối và Undo |
| PP16-04-08 | Fill/stroke/dash/gradient/pattern/effects | Fill/stroke subset core | P4 | Theme token được giữ |
| PP16-04-09 | Multi-select/marquee, rotate, 8-handle resize | Chọn đơn + resize góc phải dưới | P4 | Zoom/DPI không làm lệch thao tác |
| PP16-04-10 | Align/distribute, snap, guides, ruler/grid | Chưa có | P4 | Snap 6 UI points và spacing kiểm chứng |
| PP16-04-11 | Group/ungroup lồng nhau, Selection Pane | Chưa có | P4 | Giữ world transform, z-order cùng cha |
| PP16-04-12 | Z-order, object name/visibility | Chưa đầy đủ | P4 | Canvas và PPTX thứ tự khớp |
| PP16-04-13 | Merge shapes, geometry boolean | Chưa có | P4 | Union/intersect/subtract trên fixture |

## 05. Bảng, biểu đồ và sơ đồ

| ID | Chức năng | Hiện tại | Gói | Điều kiện nghiệm thu chính |
|---|---|---|---|---|
| PP16-05-01 | Tables insert/delete/resize rows/columns | Chưa có | P4 | Schema typed và kích thước hợp lệ |
| PP16-05-02 | Merge/split cells, table styles/borders | Chưa có | P4 | Nội dung không mất khi merge và Undo |
| PP16-05-03 | Chart column/bar/line/pie/area/scatter | Chưa có | P4 | Dữ liệu typed, null khác 0 |
| PP16-05-04 | Các chart family khác/combo/3D | Chưa có | P4 | Chốt catalog từ baseline fixture, không tự nhận mọi chart Excel |
| PP16-05-05 | Axes/legend/labels/trendlines/series styles | Chưa có | P4 | Sửa dataset cập nhật hình và file |
| PP16-05-06 | Chart workbook embedded/edit data | Chưa có | P8 | Workbook+cache cùng giá trị sau reopen |
| PP16-05-07 | SmartArt hierarchy/process/cycle | Chưa có | P4 | Sơ đồ editable riêng, subtype chưa hỗ trợ giữ nguyên |
| PP16-05-08 | SmartArt convert to shapes/text | Chưa có | P4 | Bảo toàn nội dung, rollback một bước |
| PP16-05-09 | Equation và Symbol | Chưa có | P4 | Subset OMML/Unicode rõ, không đồng nhất LaTeX với Office math |
| PP16-05-10 | Hyperlink/action buttons | Chưa có | P5 | Slide target remap sau reorder, URL cần thao tác người dùng |
| PP16-05-11 | Screenshot/screen clipping | Chưa có | P4 | OS permission và undo tài nguyên |

## 06. Chuyển cảnh và hoạt ảnh

| ID | Chức năng | Hiện tại | Gói | Điều kiện nghiệm thu chính |
|---|---|---|---|---|
| PP16-06-01 | Transition gallery/effect options | Chưa có | P5 | Danh mục 2016 được fixture xác nhận |
| PP16-06-02 | Duration/sound/advance click hoặc time | Chưa có | P5 | Clock đơn điệu, không phụ thuộc frame rate |
| PP16-06-03 | Apply transition to all | Chưa có | P5 | Một Undo cho cả bài |
| PP16-06-04 | Entrance/emphasis/exit/motion paths | Chưa có | P5 | Animated state không sửa transform gốc |
| PP16-06-05 | Animation Pane/reorder/preview | Chưa có | P5 | Same scheduler editor và slideshow |
| PP16-06-06 | OnClick/WithPrevious/AfterPrevious | Chưa có | P5 | Mốc start/end/delay tính xác định |
| PP16-06-07 | Repeat/auto-reverse/text build by paragraph | Chưa có | P5 | Quay lại step không cộng dồn sai |
| PP16-06-08 | Object/media bookmark triggers | Chưa có | P5 | Định danh đích và cancellation hợp lệ |

## 07. Trình chiếu và chế độ xem

| ID | Chức năng | Hiện tại | Gói | Điều kiện nghiệm thu chính |
|---|---|---|---|---|
| PP16-07-01 | Normal/Outline/Slide Sorter/Notes/Reading | Chỉ Normal subset | P5 | Chọn/reorder đồng nhất giữa view |
| PP16-07-02 | Slide/Notes/Handout Master views | Chưa có | P2 | Output notes/handout khớp Master |
| PP16-07-03 | Fullscreen F5/Shift F5 và navigation | Đã code fullscreen, F5/Shift F5 và điều hướng; chưa đầy đủ hidden/page jump/B/W | P5 | Ẩn slide, page jump, B/W/Escape |
| PP16-07-04 | Presenter notes/timer/current/next | Session core, UI chưa đầy đủ | P5 | Một nguồn state cho hai cửa sổ |
| PP16-07-05 | Monitor selection/resolution/swap displays | Chưa có | P5 | DPI và hot-plug không mất bài |
| PP16-07-06 | Laser/pen/highlighter/erase/save ink | Chưa có | P5 | Ink temporary hoặc lưu theo lựa chọn |
| PP16-07-07 | Custom show và kiosk/loop | Chưa có | P5 | Subset slide order và stop cleanup |
| PP16-07-08 | Rehearse/record timings | Chưa có | P6 | Nhịp thời gian save/reopen |
| PP16-07-09 | Zoom/Fit/ruler/guides/window arrangements | Zoom/Fit subset | P1 | Viewport state không tăng dirty |

## 08. Media, recording và xuất

| ID | Chức năng | Hiện tại | Gói | Điều kiện nghiệm thu chính |
|---|---|---|---|---|
| PP16-08-01 | Audio insert/play/trim/bookmark/fade | Chưa có | P6 | Codec thật, loop đoạn không vượt end |
| PP16-08-02 | Audio across slides/volume/mute | Chưa có | P6 | Session giữ stream, Escape dừng sạch |
| PP16-08-03 | Video insert/play/poster/crop/trim | Chưa có | P6 | Frame upload và timestamp sync |
| PP16-08-04 | Online video | Chưa có | P6 | URL/provider khả dụng và offline báo giới hạn |
| PP16-08-05 | Compress/optimize media | Chưa có | P6 | Không phá bản gốc, báo quality/dung lượng |
| PP16-08-06 | Record audio/narration/screen | Chưa có | P6 | Device permission và A/V timestamps |
| PP16-08-07 | Export video MP4/WMV | Chưa có | P6 | Tiến trình, Cancel, codec/encoder thực; không hứa 4K của bản mới |
| PP16-08-08 | Export PDF | Có đường xuất và test roundtrip/PDF độc lập; chưa đối chiếu PowerPoint 2016 | P7 | Text selectable, font/glyph không mất |
| PP16-08-09 | Export images PNG/JPEG/TIFF/BMP | Chưa có | P7 | DPI/size và nhiều slide |
| PP16-08-10 | Print preview/slides/notes/handouts/outline | Chưa có | P7 | Printer, margins, page range và grayscale |
| PP16-08-11 | Package presentation and fonts | Chưa có | P8 | Chỉ đóng gói tài nguyên được phép, không kèm Microsoft Viewer binary |

## 09. Review, bảo vệ và tích hợp

| ID | Chức năng | Hiện tại | Gói | Điều kiện nghiệm thu chính |
|---|---|---|---|---|
| PP16-09-01 | Find/Replace/Replace fonts | Chưa có | P7 | Rich text/table/group, một Undo cho replace all |
| PP16-09-02 | Spelling/AutoCorrect/thesaurus/language | Chưa có | P7 | Từ điển/dịch vụ riêng theo ngôn ngữ |
| PP16-09-03 | Comments/replies/review compare/merge | Chưa có | P7 | Comment legacy 2016 và ID stable |
| PP16-09-04 | Accessibility checker/alt text/reading order | Chưa có | P7 | Kiểm tra màu thực, không phán đọc-order chỉ từ z-index |
| PP16-09-05 | Document inspector/remove metadata | Chưa có | P7 | Preview dữ liệu bị xóa, không bỏ passthrough bí mật |
| PP16-09-06 | Password/open restriction/signatures/IRM | Chưa có | P8 | Phân biệt OOXML encryption, chữ ký và IRM service |
| PP16-09-07 | Coauthor/Share/OneDrive/SharePoint | Chưa có | P8 | Backend và auth/API riêng; không giả hệ Office |
| PP16-09-08 | VBA macro/PPTM automation | Chưa có | P8 | Giữ macro bytes; execution không hỗ trợ nếu chưa có runtime |
| PP16-09-09 | COM/ActiveX/OLE/Excel linked objects | Chưa có | P8 | Windows adapter tùy chọn, không portable Rust/WASM |
| PP16-09-10 | Office add-ins/Office Store/WPS plugins | Chưa có | P8 | Không tự chạy add-in dựa trên Office host trong VietSlide |

## Giới hạn và nguồn tham chiếu

[Danh sách phần không thể copy trực tiếp và phương án](./POWERPOINT_2016_LIMITATIONS.md).

- [Microsoft: so sánh nền tảng](https://support.microsoft.com/en-us/powerpoint/compare-powerpoint-features-on-different-platforms): chỉ mục nhóm năng lực, không đủ để kết luận edition 2016 có mọi mục của Microsoft 365.
- [Microsoft: thay đổi Office 2016](https://learn.microsoft.com/en-us/office/2016/changes-windows-desktop): đối chiếu chức năng đã thay đổi/loại bỏ.
- [Microsoft: chỉ mục PowerPoint](https://support.microsoft.com/en-us/powerpoint/powerpoint-help): tham chiếu hành vi biên tập và trình chiếu; kiểm tra phiên bản ở từng bài.
- [Microsoft: add-ins](https://support.microsoft.com/en-us/powerpoint/add-or-load-a-powerpoint-add-in): add-in là phần mở rộng host riêng.
- [Microsoft: Morph](https://support.microsoft.com/en-gb/powerpoint/training/use-the-morph-transition-in-powerpoint): khả năng tạo Morph thuộc subscription/newer perpetual; không đưa vào baseline 2016 perpetual, playback theo update cần fixture.
- [Microsoft: xuất video](https://support.microsoft.com/en-gb/powerpoint/turn-your-presentation-into-a-video): chú ý tùy chọn phụ thuộc phiên bản, không lấy 4K/recording UI mới làm yêu cầu 2016.

## Trình tự thực hiện

Hoàn tất/điều chỉnh có căn cứ các gate nền Phase 0 trước khi công bố hỗ trợ. P1 workspace/UI → P2 slide design → P3 text → P4 visual content → P5 presentation → P6 media → P7 review/print → P8 interoperability/adapters. P8 có hạng mục không đạt nguyên trạng; không dùng nó để hứa tương thích tuyệt đối. AI VietSlide là phần mở rộng riêng, không phải baseline 2016.
