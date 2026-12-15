# Proposal

## Why

VietSlide đã có chat Agent và skill hỗ trợ nhưng chat chỉ thấy văn bản và có bốn thao tác, nên chưa thể tự thiết kế rồi kiểm tra hình thức slide. Cần một kho layout chỉnh sửa được, công cụ thiết kế có kiểu và vòng render/kiểm tra để chuyển từ “AI viết chữ” sang “AI dựng bài thuyết trình có thể duyệt”.

## What Changes

- Kho bố cục Rust có nguồn/giấy phép rõ ràng; ưu tiên bộ `Rich627/slides-skill` đã cài, không tự đóng gói các mẫu thương mại chỉ vì tải được miễn phí.
- Mốc đầu: 8 layout và 3 phong cách; đích cuối của kế hoạch: 15 layout và 7 theme đã render kiểm tra. Phân biệt layout hình học, theme định dạng và bài mẫu có nội dung.
- Catalog cho UI và Agent, gồm vai trò placeholder, lượng nội dung phù hợp, hình xem trước và khả năng tương thích.
- Bản mở rộng kế hoạch thiết kế có kiểu, context hình học/định dạng hiệu lực và preview trên bản sao; giữ tương thích plan v1 đang có.
- Render CPU và kiểm tra tràn/đè chữ; thêm kiểm tra hình ảnh khi provider/model có hỗ trợ và người dùng đồng ý gửi ảnh. Không giả vờ model text-only đã nhìn ảnh.
- Duyệt bản trước/sau, Apply nguyên tử, Undo/Redo; lưu/mở lại PPTX và xuất PDF giữ được nội dung chỉnh sửa.

### In-Scope

MVP thiết kế ở Native: kho layout, chọn theme, tạo/sửa bài từ nội dung có sẵn, công cụ thiết kế giới hạn, kiểm tra hình học và tùy chọn vision. WASM dùng được catalog/render theo khả năng engine; mạng Agent vẫn báo chưa hỗ trợ tới khi có adapter riêng. Ảnh lấy từ tài sản người dùng chọn; không tự tải web.

### Out-of-Scope

Kho mẫu trực tuyến, mua template, sao chép mẫu hạn chế phân phối, sinh ảnh trả phí, cộng tác trực tuyến, clone toàn bộ PowerPoint, thiết kế lại toàn UI, và bảo đảm đầu ra luôn đẹp với mọi model/nội dung.

## Capabilities

### New Capabilities

- `slide-layout-catalog`: catalog layout/theme có provenance, materialize thành đối tượng native, preview và bảo toàn nội dung.
- `ai-slide-design`: kế hoạch thiết kế theo khả năng, context/vision đúng phạm vi, kiểm tra draft và áp dụng nguyên tử.

### Modified Capabilities

Không có spec chính thức trong `openspec/specs/` tại thời điểm lập kế hoạch (`openspec list --specs`). Change đang triển khai `vietslide-ai-chat-agent` là nền cần phối hợp; yêu cầu v1 ở change đó được giữ nguyên, v2 là khả năng bổ sung có khai báo, không sửa lén hợp đồng v1.

## Impact

- Mã nguồn đích: `deckcraft-base/`, đặc biệt `engine/src/templates.rs`, `engine/src/cmd/ai_chat*`, model/master/layout, render/text, UI assistant/catalog, PPTX/PDF và các test liên quan.
- Mô hình ERD khái niệm bị tác động: THEME, SLIDE_MASTER, SLIDE_LAYOUT, PLACEHOLDER, SLIDE, ELEMENT và ASSET. Catalog/provenance là dữ liệu cục bộ; không thêm server hay SQL database.
- Dùng nguồn MIT đã ghi revision trong `docs/ai-slide-skills.json`; tài nguyên ảnh/font kiểm tra riêng. Không đưa PptxGenJS/Vue vào runtime Rust.
- Cần PoC cho ánh xạ mẫu → đối tượng native, đo chữ tiếng Việt, grouped transforms, round-trip và adapter vision; không đánh dấu các phần này đã tồn tại.
