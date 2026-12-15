# Design

## Context

Xem `proposal.md` về mục tiêu. Mã đích thực tế là `deckcraft-base/`; các tài liệu kiến trúc giai đoạn đầu tại root không đồng nghĩa toàn bộ codec, kho mẫu hay Agent vision đã được triển khai.

Đã kiểm tra từ source:
- `engine/src/templates.rs` có bài mẫu tự tạo bằng theme/layout có sẵn; đây chưa phải catalog recipe thiết kế 15 dạng.
- `cmd/ai_chat.rs` có snapshot UID/revision và bốn operation v1, preview trên trial session, apply nguyên tử. Snapshot chưa chứa hình học/định dạng hoặc ảnh.
- `cmd/ai_chat/transport.rs` chỉ dùng message dạng chữ; có policy thiết kế ngắn nhưng chưa có adapter ảnh.
- Engine rộng hơn có `shape.setBounds`, `shape.fill`, `shape.insert`, `file.render`, `file.export`; các lệnh này không tự trở thành công cụ của in-app chat.
- `model::Shape` có transform, fill, text, lock; placeholder có thể kế thừa từ layout/master. Đọc raw fields không đủ để biết diện mạo hiệu lực.
- Nguồn MIT của skill Rich627 đã ghi commit `db697da83e97c4498e9ea1d2abbab7869308534c` trong `docs/ai-slide-skills.json`. Chưa chuyển thành layout Rust, chưa xác nhận 105 tổ hợp render hoặc chất lượng với model thật.

## Goals / Non-Goals

**Goals:**
- Dựng slide native từ recipe ổn định; Agent chọn recipe/slot/theme thay vì đoán mọi tọa độ.
- Giữ cơ chế áp dụng đang có và cung cấp kiểm tra có bằng chứng trước khi sửa tài liệu.
- Tách catalog/render offline khỏi kết nối AI theo provider/model và ngân sách.

**Non-Goals:**
- Thay renderer, chuyển app sang HTML/Node, thêm database server hoặc nạp nguyên skill bên ngoài vào mỗi request.
- Coi việc qua test JSON, ảnh đẹp trên website hoặc số lượng template là bằng chứng nghiệm thu hình thức.

## Decisions

### 1. Kho nhỏ được duyệt trước, rồi mở rộng

Mốc đầu gồm bìa, tiêu đề/nội dung, hai cột, chữ/ảnh, so sánh, thẻ nội dung, quy trình và số liệu nổi bật. Ba hướng thị giác dự kiến: sáng gọn, tối tương phản và báo cáo trang trọng. Tên/màu cụ thể chốt từ contact sheet thật, không tự cho rằng hợp gu người dùng.

Mốc đầy đủ bổ sung phân cách phần, agenda, bảng, timeline, biểu đồ, trích dẫn, kết thúc: tổng 15 dạng; hoàn thiện 7 theme. Đây là danh sách VietSlide dự kiến, không khẳng định trùng nguyên 15 tên của upstream. Không nhân các màu thành số layout.

Thay vì sao chép kho thương mại hoặc bê toàn bộ bộ sinh JavaScript, chuyển các nguyên tắc/recipe được phép của nguồn MIT sang dữ liệu/hàm Rust. Đọc chuẩn clean-room/licences, giữ bản quyền và lập manifest cho từng tài nguyên trước khi chuyển. Ảnh/font kèm mẫu không mặc nhiên mang giấy phép của code. Slidev là nguồn tham khảo bổ sung sau khi bộ đầu đạt, không là runtime mới.

### 2. Recipe tách theme và nội dung

Dữ liệu dự kiến: `LayoutRecipe{id,version,aspect,slots,geometry,limits,source}`, `ThemePreset{id,version,colors,fonts,typeScale}`, `SlotValue{text|assetRef|tableData|chartData}`. Bounds recipe dùng tỷ lệ theo kích thước trang, chuyển sang đơn vị tài liệu; font/đo chữ dùng pipeline hiện có.

Materializer tạo model objects với slot/tag ổn định, ID do engine cấp và tài nguyên trong AssetStore; không thay cả trang bằng PNG. Catalog là dữ liệu cục bộ, chưa cần DB. Gallery và Agent dùng chung ID/version/metadata. Thumbnail lazy-load, cache RAM có giới hạn, không tải cả kho vào GPU khi khởi động.

Giữ các layout/master đã nhập; không đổi ID hoặc ghi đè chúng bằng tên tương tự. Áp dụng layout mới lên nội dung cũ phải lập ánh xạ, chỉ rõ phần dư và không xóa đối tượng ngoài phạm vi/đang khóa. Thiếu ảnh dùng vùng trống có giải thích; không tự tìm mạng hoặc tạo minh họa như thể là bằng chứng thật.

### 3. Giao thức thiết kế mới bên cạnh v1

Giữ nguyên bốn thao tác v1. Thêm đường thiết kế có capabilities và plan version 2, decoder có kiểu/deny-unknown-fields và UI route riêng. ID command dự kiến: `design.catalog`, `ai.designContext`, `ai.designPreview`, `ai.designApply`, `ai.designRender`, `ai.designCheck`; đây là tên đề xuất, chưa tồn tại.

Operation v2 dự kiến gồm compose recipe, sửa text style có allowlist, bounds/alignment, fill và đặt ảnh bằng assetRef. Composite `compose_slide` giúp một trang nhiều đối tượng không phải tiêu tốn hàng chục lệnh model. Không đưa command string hay JSON tùy ý từ model vào Session::execute. Giai đoạn sau mới mở slot bảng/biểu đồ khi codec/model tương ứng đã qua PoC.

Ví dụ thiết kế, chưa là API đang chạy:
```json
{"version":2,"summary":"Bố cục so sánh hai phương án","operations":[{"kind":"compose_slide","slideId":42,"recipeId":"vs.compare","recipeVersion":1,"themeId":"vs.clean","slotValues":{"title":"Hai phương án triển khai","left":"Phương án A","right":"Phương án B"}}]}
```
`42` phải lấy từ snapshot thật khi thực thi. Tham số version/recipe/theme/slot được kiểm tra toàn bộ. Object/theme/master dùng chung không được làm thay đổi các slide ngoài phạm vi: ưu tiên override cục bộ; nếu cần master riêng, tạo và rebind trong transaction, qua PoC round-trip trước khi bật.

### 4. Snapshot hiệu lực và draft biệt lập

Context mở rộng có kích thước trang, loại/vai trò đối tượng, effective style sau resolve master/layout/theme, quan hệ nhóm, local/world transform, z-order, locks, slot binding và assetRef được phép. Gửi metadata cần thiết cho layout đang xét, không nhồi mọi template hoặc binary vào prompt.

Draft lưu RAM theo UID/revision/plan hash/asset digest, bảo vệ asset khỏi GC trong khi còn dùng. Preview/materialize/render/check trên bản sao, không đổi session đang mở hoặc ghi recovery như thể đã Apply. Sau khi sửa draft, tạo preview/hash mới. Apply revalidate toàn bộ; outer command commit một lần và có Undo một bước. Release draft khi hủy/đóng/chuyển tài liệu, theo cơ chế giữ tài nguyên undo hiện có.

### 5. Kiểm tra cục bộ trước khi dùng vision

Tái sử dụng text layout để đo overflow/glyph coverage; kiểm tra canvas, kích thước, khoảng cách và overlap candidates theo transform/z-order. Phân biệt lỗi thực và overlay có chủ đích. Giao diện nêu slide/object/lý do, không chỉ báo điểm số tổng.

Mốc đầu dùng quy mô chữ mặc định tiêu đề 32–40 pt, nội dung 20–24 pt; không tự ép dưới 18 pt cho nội dung chính để làm vừa. Đây là preset thiết kế mới, không sửa font tài liệu nhập hoặc ghi đè yêu cầu nguyên văn. Khi không vừa, đề xuất đổi layout/tách trang. Cần PoC kiểm chứng Unicode, dấu tổ hợp, font fallback và nhóm xoay trước khi dùng bộ kiểm tra làm cổng chặn.

Vision bổ sung nhận xét thẩm mỹ, không thay thế kiểm tra dữ liệu/geometry. Provider/model được khai báo khả năng và thử thực tế trước khi bật. Nếu model không có vision hoặc chưa có đồng ý, chỉ local QA và báo giới hạn. Selection scope ban đầu không gửi ảnh toàn slide; vision chỉ mở cho slide/deck đã được duyệt. Muốn vision theo selection phải render layer cô lập, không chỉ crop vùng có thể chứa dữ liệu khác.

### 6. Ngân sách và dừng hữu hạn

Giữ text context tối đa 100 KB. Đề xuất vision tối đa 2 ảnh 1024×576/lần, tổng ảnh đã encode ≤4 MB, toàn request ≤5 MB; vượt thì giảm/chọn ít ảnh trước khi gửi, không âm thầm bỏ dữ liệu quan trọng. Mỗi job có tối đa 1 lượt sinh + 2 lượt sửa bằng model, nằm trong giới hạn công cụ hiện có; lỗi nhà cung cấp không tự retry/fallback.

Đầu ra v1 giữ 2048 token. Đề xuất v2 có lựa chọn 2048/4096 token được người dùng chọn trước job; không tự tăng. Token/ảnh/lượt gọi là các giới hạn độc lập, hiển thị riêng. Dừng hoặc tài liệu thay đổi vô hiệu kết quả muộn; chưa có cơ sở hứa hoàn phí hoặc ngắt socket tức thời.

### 7. Giao diện và tính di động

Giữ shell và pane AI đã thống nhất. Thêm gallery layout/theme, xem trước lựa chọn, trạng thái tạo/đang kiểm tra/còn lỗi/chờ duyệt và trước/sau theo từng slide. Tách đồng ý gửi ảnh khỏi chữ. Nút Áp dụng không mang nghĩa mọi nhận xét thẩm mỹ đã đạt; lỗi nghiêm trọng chưa xử lý cần được chỉ rõ và chặn theo loại, cảnh báo thông thường cho phép người dùng quyết định.

WASM dùng catalog/materializer/render theo khả năng CPU hiện có; chưa bật mạng Agent bằng một nút giả. PDF không phụ thuộc GPU. Đo PPTX round-trip bằng reopen trong engine và kiểm tra PowerPoint khi môi trường kiểm thử có sẵn; không suy ra tương thích tuyệt đối chỉ từ một parser.

### 8. Cổng chất lượng và hiệu năng đề xuất

- 3 PoC mẫu (bìa, so sánh, chữ/ảnh) phải chỉnh sửa được, Undo được và lưu/mở lại trước khi mở rộng.
- 24 ảnh từ 8×3 cho mốc nền; 105 ảnh từ 15×7 cho mốc đủ. Tự động kiểm tra cấu trúc/overflow, xem toàn bộ contact sheet và ảnh đáng ngờ ở full size.
- Ba bài kiểm chứng 5–10 trang: bảo vệ đồ án, báo cáo số liệu, giới thiệu sản phẩm. Có ca tiếng Việt dài, nguyên văn, thiếu ảnh/font, nhóm xoay, đối tượng khóa và file nhập tỷ lệ khác.
- Không còn lỗi P0/P1 được xác nhận: mất nội dung, tràn nghiêm trọng, glyph lỗi, asset hỏng, sai phạm vi hoặc Undo hỏng. Đánh giá thẩm mỹ bằng phân cấp, khoảng trắng, dễ đọc, đồng nhất; mức đề xuất ≥4/5 mỗi mục trên bài người dùng duyệt. Đây là tiêu chí dự kiến, chưa phải kết quả đo.
- Trên i5/R5, RAM 16 GB với bài 10 trang/≤30 đối tượng mỗi trang: mục tiêu PoC render CPU 1280×720 p95 ≤2 giây/trang, catalog mở không gọi mạng, cache preview mục tiêu ≤128 MB. Đo trước khi cam kết tối ưu; không tính thời gian provider vào số render. Nếu không đạt, xử lý PoC và cập nhật đánh giá, không âm thầm hạ tiêu chí.

## Risks / Trade-offs

- [Mẫu đẹp với chữ ngắn nhưng hỏng tiếng Việt dài] → kiểm thử nội dung dài/nguyên văn, đo chữ thật, tách trang thay vì co font vô hạn.
- [Ảnh/font phụ không cùng giấy phép code] → manifest từng tài nguyên, dùng tài sản riêng/được cấp phép rõ trước khi đóng gói.
- [Giới hạn schema không đủ cho layout/bảng/biểu đồ] → PoC nhỏ; chỉ công bố recipe đạt và không tính placeholder giả là feature hoàn thành.
- [Renderer cục bộ khác PowerPoint hoặc thiếu font] → kiểm tra reopen/ảnh đối chiếu và báo giới hạn theo mẫu.
- [Vision tốn phí hoặc lộ dữ liệu ngoài lựa chọn] → preview phạm vi, quyền riêng cho ảnh, giới hạn cứng, model text-only có đường xử lý riêng.
- [Thay theme/master gây ảnh hưởng ngoài scope] → clone/override có kiểm thử hoặc từ chối thay đổi, không mở rộng scope ngầm.
- [Thay đổi chồng change chat/UI đang làm] → giữ v1, không sửa checklist change cũ, triển khai theo module/API đã thống nhất và review từng mốc.

## Migration Plan

1. Bổ sung catalog nội bộ và cổng PoC, chưa bật route thiết kế cho tất cả người dùng.
2. Hoàn thiện 8×3 cùng preview offline và round-trip.
3. Mở v2 theo capabilities; giữ v1 mặc định cho hội thoại thường và model chưa hỗ trợ.
4. Bật local QA, rồi adapter vision đã kiểm chứng với đồng ý/ngân sách riêng.
5. Hoàn thiện 15×7, thử model thật, nghiệm thu UI/đầu ra rồi phát hành bản riêng.
6. Rollback bằng tắt route/capability thiết kế mới; giữ file người dùng và đường mở/sửa v1, không xóa master/asset đã lưu. Không đổi schema persistence không tương thích chỉ để rollback tính năng.

## Open Questions

Chỉ còn chi tiết có thể chọn trong triển khai mà không đổi hợp đồng: tên hiển thị/màu của bảy theme sau contact sheet và model vision cụ thể được người dùng cấu hình để chạy kiểm thử có ngân sách. Không phụ thuộc vào một tên model cố định hoặc gói thuê bao chat.
