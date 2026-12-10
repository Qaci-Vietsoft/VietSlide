# Proposal

## Why

VietSlide đã chọn DeckCraft làm nền nhưng các đặc tả hiện có vẫn gắn với PoC năm crate và cách tự dựng Ribbon. Cần một hợp đồng yêu cầu theo OpenSpec cho nền mới, phân biệt chức năng phải có với phần đã được kiểm chứng.

## What Changes

- Xác lập nền Rust/DeckCraft tại `deckcraft-base/`, giữ frontend/Ribbon và engine cùng phiên bản phụ thuộc upstream đã pin; không trộn egui 0.38 của PoC vào frontend egui fork 0.37.
- Đặc tả hành vi workspace, năm nhóm chức năng gốc và lưu/xuất tài liệu bằng Requirement có SHALL/MUST, Scenario có WHEN/THEN và tình huống lỗi.
- **BREAKING**: source và executable sản phẩm chuyển sang `deckcraft-base/` và `dist/VietSlide.exe`; các crate PoC ở workspace cha chỉ giữ để tham chiếu, kết quả test của chúng không chứng nhận nền mới.
- Theo dõi truy vết requirement → task → bằng chứng; không dùng việc có tab/nút hoặc build thành công để kết luận chức năng đạt.
- Chuẩn nghiệm thu đầu tiên là Windows desktop. macOS/Linux/WASM giữ mục tiêu riêng và phải công bố khả năng, không suy từ kết quả Windows.

**In-Scope:** nền fork và nhận diện, Ribbon/Start, slide–master–layout–theme, văn bản/ảnh/hình/bảng/biểu đồ, trình chiếu/Presenter, transition/animation, video/audio và đọc/ghi native/PPTX/PDF. Đây là phạm vi yêu cầu đích; không khẳng định tất cả đã triển khai hoặc kiểm chứng.

**Out-of-Scope của change này:** hoàn tất mọi chức năng PowerPoint 2016, VBA/COM/ActiveX/OLE execution, cộng tác cloud, AI tạo slide, ghi hình/xuất video và bán sản phẩm. Các mục đó không bị hủy: tiếp tục theo lộ trình/parity và change chuyên biệt khi được chọn.

## Capabilities

### New Capabilities

Chưa có main spec trong `openspec/specs/`; các capability bên dưới là hợp đồng cho nền DeckCraft mới. Không ghi đè delta trong hai change PoC/parity đang mở.

- `vietslide-platform`: nhận diện, cô lập dữ liệu, nguồn phụ thuộc và bằng chứng nghiệm thu theo nền tảng.
- `vietslide-workspace`: Start, Ribbon, capability state, vùng soạn thảo và bảo vệ tài liệu chưa lưu.
- `vietslide-slide-design`: chức năng 1, quản lý slide, master, layout, placeholder, theme và template.
- `vietslide-slide-content`: chức năng 2, nội dung chỉnh sửa được và thao tác đối tượng trên canvas.
- `vietslide-presentation`: chức năng 3, trình chiếu, Presenter và điều hướng.
- `vietslide-effects`: chức năng 4, transition và animation có thứ tự/timing/trigger.
- `vietslide-media`: chức năng 5, chèn và điều khiển video/audio theo codec đã kiểm chứng.
- `vietslide-file-io`: native/PPTX/PDF, an toàn lưu, recovery và bảo toàn dữ liệu chưa hỗ trợ.

### Modified Capabilities

Không có main capability đã phát hành cần sửa trực tiếp. `phase-0-editor-foundation` và `powerpoint-2016-functional-parity` vẫn giữ checklist/bằng chứng cũ; không tự archive, reset hoặc chuyển số task đã xong sang nền mới.

## Impact

- Source đích: các crate L0–L6 trong `deckcraft-base/`, trọng tâm `deckcraft-ui-egui`, `deckcraft-engine`, `deckcraft-model`, `deckcraft-render`, `deckcraft-text`, `deckcraft-pptx`, `deckcraft-pdf`, `deckcraft-anim`, `deckcraft-media` và app desktop.
- Dữ liệu bị tác động: Presentation/Deck, Theme, Master, Layout, Placeholder, Slide, Shape/Element, Asset/Media, animation, transition và presentation settings. ERD là mô hình logic; không thêm SQL hoặc gọi mọi cấu trúc RAM là bảng CSDL.
- Cần đối chiếu/cập nhật sau duyệt: `openspec/config.yaml`, `docs/TECHNICAL.md`, `docs/DATABASE_ERD.md`, danh mục tính năng và ma trận nền tảng. Quyết định người dùng dùng DeckCraft thay điều kiện năm crate cũ; các yêu cầu Command/Undo, an toàn tệp và PDF CPU vẫn phải được kiểm chứng trên nền mới.
- Văn bản Word/PDF là bản trình bày. Nguồn đặc tả là bộ artifact Markdown trong change này; trạng thái tạo đủ artifact không đồng nghĩa phần mềm đã nghiệm thu.
