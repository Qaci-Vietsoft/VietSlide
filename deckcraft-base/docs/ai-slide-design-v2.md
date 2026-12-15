# API thiết kế slide v2

Trạng thái: engine/headless hoạt động; giao diện chat hiện vẫn dùng hợp đồng v1.
Các API dưới đây không tự gọi provider, không dùng khóa và không xác nhận chất lượng
thẩm mỹ. Thư viện mẫu hiện có 8 recipe × 3 theme; đích 15 × 7 chưa hoàn thành.

## Commands

Gọi qua `Session::execute(id, params)` hoặc command/control API của ứng dụng.

| ID | Params | Kết quả |
|---|---|---|
| `ai.designCapabilities` | `{}` | Version, thao tác, giới hạn, recipe/theme và hạn chế thực tế |
| `ai.designContext` | `{scope?: "slide" \| "selection" \| "deck", notes?: false}` | Context cấp bởi engine, có `contextId` |
| `ai.designPreview` | `{contextId, plan}` | `draftId`, `planHash`, `slideIds`, thay đổi; `applied:false` |
| `ai.designRender` | `{draftId, slideId, stage?: "before" \| "after", width?: 1024}` | PNG base64 và kích thước; trang mới không có ảnh trước |
| `ai.designCheck` | `{draftId}` | Báo cáo theo slide/object, bounds, overflow/glyph/outside/overlap candidates |
| `ai.designApply` | `{draftId}` | Kiểm tra lại rồi commit một bước Undo/Redo |
| `ai.designCancel` | `{draftId?}` | Bỏ một draft; bỏ tất cả draft/context nếu không truyền ID |

Mặc định scope là slide hiện tại; notes chỉ có khi người dùng bật. Scope selection
gồm đối tượng chọn và con của nhóm được chọn. Không cung cấp notes hoặc ảnh toàn
slide trong scope selection. Không tự gửi ảnh hay lấy thêm slide để bổ sung context.

Context gồm kích thước trang, ID/layout, chữ, vai trò, hình học local/world, thứ tự,
lock/hidden kế thừa, định dạng chữ/fill/stroke sau resolve master/layout/theme,
text-box và binding slot. Hình học dùng đơn vị tài liệu (pt), không phải pixel ảnh;
`worldBounds` là `[x0,y0,x1,y1]`, `localTransform` gồm vị trí/kích thước/xoay.
`styles[].range` đếm Unicode scalar trong từng đoạn. Chữ trường động là giá trị lưu,
không bảo đảm giống giá trị hiển thị theo ngày/giờ. Bảng/biểu đồ chưa xuất dữ liệu
phức tạp qua context này; hãy đọc capability thay vì đoán khả năng.

Asset chỉ có ID, MIME, số byte và SHA-256 của tài sản đã dùng trong scope; không
gửi binary, file name/path hay URL. `assetDigest` bao gồm revision môi trường font.
Snapshot lưu trong engine; client không được gửi một snapshot tự dựng để mở rộng quyền.

## Kế hoạch có kiểu

Plan bắt buộc `{version:2, summary, operations:[...]}`. Decoder từ chối trường lạ,
version lạ, ID/recipe/version/slot không hợp lệ và raw command. Tối đa 100.000 byte
cho request plan/context, 1–50 operations, summary 4.000 byte. Context tối đa 1.000
đối tượng, độ sâu nhóm 64. Lưu tối đa 8 context và 4 draft FIFO mỗi session.

| `kind` | Các trường còn lại |
|---|---|
| `compose_slide` | `slideId` **hoặc** `append:true`, `recipeId`, `recipeVersion`, `themeId`, `slotValues?`, `slotStyles?`, `slotBounds?`, `notes?` |
| `set_text` | `slideId`, `shapeId`, `text` |
| `set_notes` | `slideId`, `text` (chỉ khi notes đã được duyệt) |
| `set_style` | `slideId`, `shapeId`, `style` |
| `set_bounds` | `slideId`, `shapeId`, `bounds` |
| `set_fill` | `slideId`, `shapeId`, `fill` |
| `set_asset` | `slideId`, `shapeId`, `assetRef` (ảnh có sẵn, được duyệt và đọc được) |
| `align_objects` | `slideId`, `shapeIds`, `edge`, `relativeTo: "slide" \| "selection"` |

`style` cho phép font, size, bold, italic, color RGBA `[r,g,b,a]` 0–255 và align
`left/center/right/justify`. Không nhận style rỗng. Cỡ chữ chính 18–200 pt, phần phụ
được nhận diện theo slot/placeholder 8–200 pt; không tự co chữ để che overflow.
Style/text chỉ áp dụng shape/connector; không thay font/theme/master dùng chung.

`bounds` gồm x/y/width/height, rotation tùy chọn (độ); tọa độ local so với cha.
Các số phải hữu hạn, width/height dương, trị tuyệt đối tọa độ/kích thước ≤50.000,
rotation ≤3.600 độ. Geometry hỗ trợ shape/picture/connector/group; bảng/chart
chưa hỗ trợ qua thao tác này. Căn chỉnh dùng AABB world, không nhầm tọa độ con
trong nhóm xoay; không cho chọn đồng thời cả cha và con làm mục tiêu căn chỉnh.
`fill` là `{kind:"none"}` hoặc `{kind:"solid",color:[r,g,b,a]}`; chỉ override cục bộ.
`edge` nhận left/center/right/top/middle/bottom.

`slotValues` lấy đúng kiểu từ `design.catalog`: text hoặc `{assetRef:<ID>}` cho ảnh.
`slotStyles/slotBounds` ánh xạ key slot sang style/bounds, giúp chỉnh đối tượng mới
do engine cấp ID. `compose_slide` không dùng trong selection scope; append chỉ
thêm trang, không ghi đè trang ngoài context. Đối tượng khóa, cha hoặc con khóa
đều được kiểm tra; lỗi ở cuối kế hoạch không commit các thao tác trước đó.

## Ví dụ v2 đã chạy

```rust
let context = session.execute("ai.designContext", &json!({"scope":"slide"}))?;
let request = json!({"contextId":context["contextId"],"plan":{
    "version":2,"summary":"Thêm trang so sánh","operations":[{
        "kind":"compose_slide","append":true,
        "recipeId":"vs.compare","recipeVersion":1,"themeId":"vs.clean",
        "slotValues":{"title":"Hai phương án","left":"Phương án A","right":"Phương án B"}
    }]
}});
let draft = session.execute("ai.designPreview", &request)?;
let evidence = session.execute("ai.designCheck", &json!({"draftId":draft["draftId"]}))?;
// Chỉ gọi sau khi người dùng đã xem bản nháp và chọn Áp dụng.
session.execute("ai.designApply", &json!({"draftId":draft["draftId"]}))?;
```

Ví dụ đầy đủ `crates/engine/examples/design_draft.rs` đã chạy với nội dung tổng hợp
tiếng Việt: render trước/sau, giữ slide thật nguyên vẹn, Apply/Undo/Redo một bước,
PPTX mở lại còn text/objects, xuất PDF. Chạy:

```powershell
$env:CARGO_TARGET_DIR='D:/VietSlide-reference-deckcraft/target'
$env:CRAFT_FONTS_DIR='D:/VietSlide/craft-fonts'
cargo run -j2 -p deckcraft-engine --example design_draft -- D:/VietSlide/reports/slide-design-v2
```

Đây là fixture kế hoạch có kiểu, **không phải đầu ra model thật**. Bằng chứng còn có
ca đổi title/body sang compare: text `body` chưa có slot tương ứng được giữ tại
vị trí cũ, gây chồng chữ (`unmapped/retained-content.png`). Không tự xóa để làm ảnh
đẹp hơn; `preservedObjectIds/reviewRequired` và overlap candidates yêu cầu duyệt/sửa.
Ca ánh xạ cùng key (two-column → compare) được kiểm tra riêng. Thay theme không có
nghĩa mọi đối tượng nhập/giữ lại tự được thiết kế hoàn chỉnh.

## V1 giữ nguyên

Không gửi version 2 vào `ai.chatPreview/Apply`. V1 vẫn nhận `{snapshot,plan}` từ
`ai.chatContext` với bốn thao tác set_text/set_notes/set_layout/add_slide:

```json
{"snapshot":"<Snapshot thật từ ai.chatContext>","plan":{"version":1,"summary":"Ghi chú","operations":[{"kind":"set_notes","slideId":42,"text":"Nhắc nội dung chính"}]}}
```

Snapshot và slideId trong ví dụ phải thay bằng giá trị thật, bật `notes:true` khi
đọc context. Test `cmd::ai_chat::tests::batch_is_atomic_and_undoes_in_one_step`
thực thi ví dụ v1, kiểm tra atomic/Undo; toàn bộ 11 test v1 đã chạy lại.

## Draft, kiểm tra và giới hạn

Draft giữ hai document bất biến cùng asset; không thay live document/revision/dirty/history.
Apply kiểm tra UID/revision, fingerprint scope, asset bytes và revision font, sau đó
dựng lại trên document mới nhất và commit một transaction. Sửa tay, đổi tài liệu,
thay asset hoặc refresh font làm draft hết hạn; đóng/chuyển tài liệu/hủy dọn draft.
Assets của Undo không bị mất khi bỏ draft. Hash dùng SHA-256; không phải chữ ký
bảo mật và không có ý nghĩa cho phép client sửa nội dung đã cấp quyền.

Render width 160–1280, mặc định 1024; dùng `file::render_png`, chung DisplayList/text
với CPU/PDF, không dựa GPU. Local QA đo layout chữ thật, glyph ID 0, object ngoài
canvas, bounds world và cặp chồng lấp. `shapeId` chỉ vị trí báo cáo; text overflow
giữ nguyên chữ/số và gợi ý đổi bố cục/tách trang. Overlap chỉ là ứng viên cần xem,
vì panel nền/ảnh nhãn cố ý chồng nhau. Không xác nhận thẩm mỹ/ngữ nghĩa/crop ảnh,
không suy ra tương thích font ở mọi trình đọc PDF/PowerPoint.

Chưa có route chat v2, UI trước/sau, vision hay nghiệm thu bằng model thật.
Không tự gửi ảnh, retry/fallback hay tiêu ngân sách qua các command này.

## Worker Agent Native đang triển khai

`ai_design::agent::Job::capture(&session, contextId)` chỉ nhận grant có sẵn trong
engine rồi giữ một session biệt lập. `Job::run(config, prompt, options, allowExternal,
credential, cancel)` trả `Outcome {calls_used, result}` kể cả khi lỗi/Dừng. Không
commit vào document thật. Pane chat chưa gọi worker này; hội thoại thường vẫn đi v1.

Caller phải chốt `Options {output_tokens:2048|4096, max_repairs:0..2}` trước khi chạy;
mặc định một lượt, không sửa tự động. Nếu cho phép sửa, worker dùng local QA và render
CPU rồi tối đa hai lượt sửa toàn kế hoạch trên **context gốc**, không coi draft cũ
là đã áp dụng. Overflow/glyph/outside hoặc nội dung giữ lại cần duyệt có thể kích hoạt
sửa; panel/text overlap đơn thuần không tự kích hoạt. Hết lượt trả bản nháp kèm lỗi
còn lại; không gắn nhãn đã đạt. Sai schema/ID/plan trả lỗi; không tự nới hợp đồng.

Lỗi transport dừng ngay, không retry/fallback; response lỗi vẫn tính lượt. Dừng
trước call không gửi request; Dừng khi đang chờ loại bỏ kết quả muộn và ngăn call
tiếp. HTTP hiện có timeout 120 giây; không hứa ngắt socket tức thì hay hoàn phí.
Caller/UI vẫn phải revalidate và chặn kết quả khi document thay đổi. Worker Native
chưa có adapter ảnh; model chỉ thấy chữ/hình học và được thông báo chưa thấy ảnh.

Fake-provider tests kiểm tra phạm vi, plan/preview/check hợp lệ, ngân sách 1+2,
token không tự tăng, overflow còn được báo khi hết lượt, lỗi transport và kết quả
muộn. Chúng không chứng minh kết nối thật, chất lượng model hoặc timeout mạng thật.
