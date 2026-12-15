# Độ phủ đường truy cập UI — 12/12/2026

Đối chiếu source hiện tại; không dùng Computer Use, không bấm desktop, không gọi AI/API. Đây là bảng đường truy cập, không phải nghiệm thu chức năng.

Trích được 339 engine ID và 57 UI ID duy nhất. ID trực tiếp trong hai file Ribbon gọn không đăng ký: 0.

Regex chỉ nhận literal ID: không chứng minh command đang được render, params hợp lệ, menu mở được hay tính năng hoàn chỉnh. Các query/internal command không cần nút riêng. Chỉ số command không phải số tính năng.

`Nâng cao` trong bảng = tab hiện tại → nút `…` → `Mở toàn bộ công cụ nâng cao (Ribbon 2 tầng)`. Đây là đường phụ cần giữ; chưa được coi là đủ nếu không mở/đóng đúng và giữ selection.

| Hàng Excel | Nhóm yêu cầu | Đường truy cập từ source | Giới hạn/cần kiểm tra |
|---|---|---|---|
| 4 | File/templates/import/export/ODP | Tệp → Mới/Mở/Lưu thành/Xuất | ODP chỉ hỗ trợ cơ bản; không gộp xuất video vào trạng thái đạt |
| 5 | Add and embed fonts | Trang chủ → Phông chữ → hộp thoại Phông chữ → Thêm font; Trang chủ → nâng cao → Embed Editable Fonts | Thêm font và nhúng font là hai thao tác riêng; nhúng gọi font.embed qua hộp thoại embedFonts |
| 6 | MP4 capability/status | Không có đường xuất MP4 hoàn chỉnh | CHƯA HỖ TRỢ; file.exportVideo trả lỗi |
| 7 | Recovery/history/print handout notes | Tệp → In → Handouts/Notes; cơ chế AutoRecover | Lịch sử phiên bản đầy đủ chưa có; không đánh đồng AutoRecover với version history |
| 8 | Slide/layout/reset/section | Trang chủ → Trang mới/Bố cục; … → Đặt lại; nâng cao → Section | Đã sửa danh sách layout theo tài liệu, gồm bố cục nhập/tùy chỉnh |
| 9 | Reuse and merge slides | Trang chủ → nâng cao → New Slide → Reuse Slides | Cần test lại file picker và giữ định dạng nguồn |
| 10 | Text/paragraph/drawing/editing | Trang chủ; định dạng chi tiết qua nâng cao/ngăn Định dạng | Quick styles và các lệnh đoạn văn chi tiết nằm ở Ribbon nâng cao |
| 11 | Dictation capability/status | Trang chủ → nâng cao → System Dictation | Chỉ mở hướng dẫn Windows/macOS nhập giọng nói; ứng dụng không tự thu/nhận dạng âm thanh |
| 12 | AI layout | Thiết kế → Gợi ý thiết kế; … → Trợ lý AI | Có đường UI; kết quả phụ thuộc mô hình và cấu hình; không gọi API trong đợt này |
| 13 | AI deck/report import | … → Trợ lý AI | Luồng tạo bài/đọc báo cáo cần kiểm thử riêng; không đồng nghĩa liên kết trực tiếp VietWord |
| 14 | Insert table/image/shapes/text/fields/symbols | Chèn → Bảng/Ảnh/Hình dạng/Hộp văn bản/Văn bản khác | Số trang và ngày giờ trong Header/Footer; công cụ chi tiết qua tab ngữ cảnh/nâng cao |
| 15 | Charts/TSV | Chèn → Biểu đồ; tab Thiết kế biểu đồ → Sửa dữ liệu; nâng cao → dán dữ liệu | Chưa xác nhận liên kết trực tiếp VietCell |
| 16 | Editable diagrams | Chèn → Sơ đồ; tab ngữ cảnh Thiết kế sơ đồ | Đường UI tồn tại; các bố cục/kiểu chi tiết qua nâng cao |
| 17 | Icons/3D/camera capability/status | Chèn → Camera/Ảnh thư viện bị vô hiệu hóa; Biểu tượng có menu | Camera/3D/kho ảnh trực tuyến không được ghi là đã hoàn thiện |
| 18 | Slide/section/summary zoom | Cần đối chiếu riêng tính năng Summary/Slide Zoom | View Zoom chỉ phóng to canvas; không phải Slide Zoom; chưa xác nhận phủ |
| 19 | Hyperlink/action/comments | Chèn → Liên kết/Bình luận; nâng cao → Action | Cần test liên kết khi trình chiếu và bình luận theo đối tượng |
| 20 | Local audio/video | Chèn → Video/Âm thanh; tab Phát lại | Media từ máy; codec phụ thuộc backend; không có YouTube/Drive |
| 21 | Photo album/screen recording status | Chèn → Ảnh → Album ảnh | Album có đường UI; quay màn hình chưa hỗ trợ |
| 22 | Ink and presentation pen | Vẽ → Bút/Tẩy/Dạ quang; bút trong trình chiếu | Cần kiểm tra lưu nét mực và undo riêng |
| 23 | Themes/variants/size/background | Thiết kế → Chủ đề/Biến thể/Bố cục/Kích thước/Nền | Chủ đề còn lại qua menu; bố cục dùng chung danh sách tài liệu sau sửa |
| 24 | Transitions/timing/Morph | Chuyển trang; timing/âm thanh/tự chuyển qua nâng cao | Không đánh dấu toàn bộ Morph và âm thanh đã đạt chỉ vì có nút |
| 25 | Animations/pane/triggers | Hoạt ảnh → Hiệu ứng/Ngăn hoạt ảnh; nâng cao → timing/trigger/painter | Cần test thứ tự và trigger theo đối tượng |
| 26 | Slide show/setup/hide/custom | Trình chiếu → Từ đầu/Hiện tại/Tùy chỉnh/Thiết lập | Nút ẩn slide ở Trang chủ và menu Thiết lập |
| 27 | Presenter/second window | Trình chiếu → Dạng xem diễn giả | Màn hình thứ hai cần test phần cứng riêng |
| 28 | Rehearsal/narration capability | Trình chiếu → Tập thời gian; … → Ghi hình/tập thời gian | Chưa có ghi thuyết minh âm thanh hoàn chỉnh |
| 29 | Online presentation capability/status | Không bố trí hành động đang hoạt động | Ngoài phạm vi: trình chiếu online/Q&A/phụ đề trực tiếp |
| 30 | Phone remote | Trình chiếu → Thiết lập → Điều khiển bằng điện thoại | Chưa test thiết bị thật/cùng Wi-Fi trong đợt này |
| 31 | Proofreading/offline dictionary status | Xem lại → Kiểm lỗi → Chính tả/Từ đồng nghĩa/AI | Chính tả tiếng Việt offline chuyên dụng chưa hoàn chỉnh |
| 32 | Accessibility/alt text | Xem lại → Kiểm tra trợ năng; ngăn Định dạng/AI cho alt text | Không kết luận đầy đủ trợ năng từ sự tồn tại hộp thoại |
| 33 | Translate/language | Xem lại → Kiểm lỗi → Dịch; cài đặt ngôn ngữ | Dịch qua AI cần cấu hình và đồng ý gửi API ngoài |
| 34 | Slide/object comments | Xem lại → Bình luận mới/Hiện bình luận; pane Bình luận | Regression xóa một thread giữ các thread khác có sẵn |
| 35 | Compare/accept/reject | Xem lại → So sánh | Cần test nhận/từ chối thay đổi |
| 36 | View modes/notes page | Xem → Bình thường/Sắp xếp/Trang ghi chú/Đọc; nâng cao → Dàn ý | Ghi chú diễn giả khác bình luận |
| 37 | Masters | Xem → Bản cái → Slide/Handout/Notes | Chế độ master dùng Ribbon chuyên biệt |
| 38 | Ruler/grid/guides/zoom | Xem → Thước/Thu phóng/Vừa cửa sổ/Lưới | Đường căn và tùy chọn lưới trong menu Lưới |
| 39 | Speaker notes/AI notes | Xem → Ghi chú; … → Trợ lý AI → Notes | Nhập giọng nói chưa xác nhận; không gộp vào ghi chú văn bản |
| 40 | Arrange/group/rotate | Trang chủ → Sắp đặt; nâng cao → căn/phân bố/xoay/lật đầy đủ | Ribbon gọn mới có một phần lệnh căn; còn lại qua nâng cao |
| 41 | Hide slide/change theme | Trang chủ → Ẩn/hiện slide; Thiết kế → Chủ đề | Cần test trình chiếu bỏ qua slide ẩn |
| 42 | Markdown support/limits | Cần đối chiếu riêng importer Markdown | Chưa xác nhận đường tạo slide Markdown; không đánh đồng Outline TXT/RTF |
| 43 | Share/merge/assignment/locks/collaboration status | Chia sẻ → Lưu bản sao/Xuất; Trang chủ → nâng cao → Reuse Slides | Chia sẻ file/gộp slide; giao/khóa slide/cùng sửa thời gian thực chưa hỗ trợ |

## Sửa trong đợt này

Menu Bố cục ở Trang chủ/Thiết kế từng chỉ chứa 7/4 loại cố định. Đã thay bằng danh sách tất cả layout trong các master của tài liệu, dùng ID và scope riêng để bố cục trùng tên vẫn chọn đúng. Không đổi engine.

## Kiểm chứng

Đã chạy: 2 test headless đạt (`ui-coverage-headless.log`), format đạt (`ui-coverage-fmt-final.log`), Clippy --all-targets đạt (`ui-coverage-clippy-final.log`), desktop build đạt (`ui-coverage-build.log`). Test dùng egui_kittest trong bộ nhớ, không điều khiển cửa sổ thật.

Hai test: (1) chọn đúng layout nhập trùng tên ở cả Trang chủ và Thiết kế; (2) mở Ribbon nâng cao/quay lại giữ tab ngữ cảnh và bảng đang chọn, thêm hàng được. Đây là hai tình huống hồi quy, không phải nghiệm thu 40 nhóm chức năng.

Lượt format/Clippy đầu tiên có lỗi và được giữ log. Format đã sửa ở file mới. Clippy phát hiện module test master_navigation_tests cũ đứng trước production code; đã chuyển nguyên module xuống cuối file commands.rs, không bỏ/sửa assertion hay vô hiệu hóa lint.

Bản preview của lượt kiểm tra ban đầu: `D:/VietSlide/dist/VietSlide-Ribbon-Preview.exe`. Kết quả sửa lỗi, test đầy đủ và kiểm tra native tiếp theo được ghi tại [MVP_HEADLESS_2026-12-12.md](../../reports/MVP_HEADLESS_2026-12-12.md); không dùng kết quả hai test trên để kết luận toàn bộ MVP đã đạt.

Chưa nghiệm thu native toàn bộ menu/dialog/tab ngữ cảnh, picker hệ điều hành, màn hình thứ hai và thiết bị điện thoại. Không tuyên bố UI phủ 100% hoặc toàn bộ MVP hoàn thiện.

Inventory chi tiết có source:line nằm trong `reports/system-ui-audit-2026-12-11/ui-source-coverage.json`.
