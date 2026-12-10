# Proposal

## Why

Người dùng chốt PowerPoint 2016 Windows bản desktop làm chuẩn để VietSlide phát triển tương đương chức năng và trải nghiệm Ribbon. Code hiện tại là subset PoC; cần một hợp đồng parity và kiểm thử, không thể coi việc có tab/nút là đã sao chép chức năng.

## What Changes

- Đặt baseline Office PowerPoint 2016 perpetual Windows, ghi cụ thể edition/build khi tạo fixture. Ảnh người dùng định hướng bố cục, không phải danh sách chức năng được coi đã làm.
- Bổ sung các hành vi editor, thiết kế, trình chiếu, media, review và print bên dưới; kế thừa nền tảng Command/Undo/PPTX/PDF của change Phase 0 chưa hoàn tất.
- Thiết lập bảng kiểm kê và giới hạn tại docs/POWERPOINT_2016_PARITY.md và docs/POWERPOINT_2016_LIMITATIONS.md, theo dõi UI/engine/IO/kiểm thử độc lập.
- Chuẩn hoàn thành mỗi mục: có đường UI hoặc shortcut, engine thật, Undo khi sửa tài liệu, save/reopen nếu có dữ liệu bền vững, kiểm thử fixture theo baseline; không dùng placeholder thành công giả.
- In-Scope: tái triển khai hành vi PowerPoint 2016 và giao diện cùng cách tổ chức. Không lấy nhãn hiệu, binary runtime hoặc thư viện mẫu Microsoft làm dependency mặc định.
- Giới hạn cần công bố: VBA/COM/ActiveX/OLE và dịch vụ cloud/plugin Office không tự chạy trong app Rust/WASM; có thể giữ nguyên dữ liệu hoặc dùng adapter được thiết kế/kiểm chứng riêng. Không tự loại bỏ khỏi danh sách giới hạn để báo 100%.
- Out-of-Baseline: Copilot, chức năng chỉ có ở bản mới hơn, các nút WPS/AI bên thứ ba trong ảnh. Các ý tưởng AI của VietSlide vẫn là roadmap độc lập sau core.

## Capabilities

### New Capabilities
- `ribbon-workspace`: Giao diện Start/Ribbon, điều hướng và các chế độ làm việc.
- `slide-design`: Quản lý slide, Master, Layout, Theme và bố cục kế thừa.
- `text-formatting`: Biên tập văn bản tại chỗ, định dạng ký tự/đoạn và clipboard.
- `visual-authoring`: Ảnh, hình học, bảng, biểu đồ, sơ đồ và thao tác đối tượng.
- `presentation-effects`: Trình chiếu, Presenter, transition và animation timeline.
- `media-production`: Audio/video, ghi âm, ghi hình và xuất video bài thuyết trình.
- `review-and-print`: Tìm kiếm, phản biện, trợ năng và in tài liệu thuyết trình.
- `compatibility-reporting`: Ma trận tương thích theo từng hành vi và báo cáo giới hạn trung thực.

### Modified Capabilities
Không có main spec đã phát hành. Không khai báo lại editor-session, document-interoperability, slide-output, vietnamese-text-editing và platform-presentation đang ở change Phase 0; change này phụ thuộc các capability nền đó và không sửa/xóa task kiểm chứng còn mở.

## Impact

App UI và crates model/engine/render/pptx được mở rộng; tách text/layout/pdf/anim/media/print khi có ranh giới thực. ERD tác động DECK, THEME, SLIDE_MASTER, SLIDE_LAYOUT, PLACEHOLDER, SLIDE, ELEMENT, ASSET, ANIMATION, và bổ sung COMMENT/print/presentation settings versioned. Không tạo database SQL bắt buộc. Save/IO lõi phải giữ package gốc và quy tắc GC. Đây là kế hoạch lớn chia nhóm thực thi, không tuyên bố tính năng đã triển khai và không reset trạng thái Phase 0.
