# Design

## Context

Chưa có Cargo workspace hay code; main specs trống. Xem proposal.md cho mục tiêu và năm capability delta cho hành vi phải đạt. Mọi gate đang chưa kiểm chứng; tài liệu không thay thế bằng chứng chạy.

## Goals / Non-Goals

Goals: tạo lát cắt editor có thể kiểm thử, làm rõ ranh giới compile Native/WASM và tạo số liệu quyết định thư viện. Non-Goals: sản phẩm đầy đủ M1/M2, AI, server/database, tự công bố hỗ trợ đa nền tảng.

## Decisions

1. Workspace gọn: model không phụ thuộc UI/OS; engine quản lý session/history/commands và gọi adapter IO; pptx ánh xạ package sang model; render chứa module layout CPU, screen và pdf tách feature. App nối UI/platform với các module. Không thêm Controller/Repository rỗng chỉ để đủ lớp. Sau này tách crate layout/pdf khi cần; PDF headless phải compile không cần feature GPU.
2. Toolchain/dependency: bước đầu compile probe egui/eframe/wgpu/cosmic-text cùng serde, image, zip/quick-xml và PDF writer krilla; pin phiên bản tương thích cùng lockfile khi triển khai. Không tự khẳng định MSRV 1.85 phù hợp mọi bản mới. Nếu krilla không hỗ trợ glyph/font layout cần thiết thì ghi gate fail và đánh giá pdf-writer trong một quyết định được ghi lại, không thay behavior spec.
3. Subset Phase 0: 16:9, Blank, một theme/Master, text một hoặc nhiều đoạn với font/size/bold/color tối thiểu, PNG/JPEG và rectangle. Layout logic 1920x1080. ID ổn định trong deck, clone cấp ID mới và dùng chung asset. Text style dùng Inherit/Explicit và token; geometry nội tại tách affine [a,b,c,d,tx,ty]. Không lưu x/y/rotation như nguồn thứ hai. Group tree và bảng/biểu đồ đầy đủ thuộc change M2.
4. Command: validate trước; snapshot before/after hoặc delta rõ ràng, giao dịch lỗi không đổi state; revision đơn điệu gồm Undo/Redo. Pending drag chỉ preview; commit khi PointerUp, Escape hủy. Text commit cập nhật model ngay, history coalesce 500ms; preedit chỉ ở bridge. Recovery snapshot gồm model/asset/passthrough/revision, không phụ thuộc focus hay đóng nhóm Undo.
5. PPTX: giữ package part gốc và XML có node chưa hiểu; sửa vùng text/geometry hỗ trợ bằng patch. Graph giữ relationships, content types, tham chiếu ID nội bộ; GC roots gồm model, history, retained package và snapshot đang chạy. Export dựng output graph riêng, không làm GC model theo subset export. ZIP được giới hạn số entry, tổng kích thước giải nén và đường dẫn chuẩn hóa; không giải nén arbitrary path, không tự fetch external relationship.
6. File save: snapshot revision bất biến, temp duy nhất cùng đích, hoàn tất ZIP rồi flush/sync và replace theo OS. File tạm lỗi không được công bố là recovery; temp hoàn chỉnh được giữ khi replace thất bại. Chỉ cập nhật saved_revision của snapshot ghi thành công, không xóa dirty của revision mới hơn. Fault-injection trước/sau write/finalize/sync/replace; không cam kết mọi filesystem chống mất điện.
7. DisplayList: CPU resolve inheritance + text shaping thành glyph positions/font identity, path/image, transform, clip. Screen và PDF consume cùng kết quả; PDF không gọi screen raster hoặc GPU. Ghi metric glyph/line geometry bên cạnh ảnh raster để không nhầm anti-aliasing với layout. Font fixture có provenance và quyền nhúng.
8. Platform gate: Windows host đầu tiên; app chính vẫn 5 crate, WASM dùng harness/example feature-gated và dùng lại model/engine/render, không fork logic. Native hai viewport, web cửa sổ phụ + đồng bộ theo sequence/revision và fallback overlay. Codec spike gồm WebM/AV1 ứng viên rav1d với demux/audio cần chọn và optional FFmpeg; codec chưa đạt không được gọi hỗ trợ. Ghi clip fixture, frame/audio timestamps, seek/loop và cleanup. Giới hạn sync 80ms là mục tiêu PoC cần đo, không phải kết quả.
9. Test evidence: tạo manifest fixture 30/50 slide, font, hình và clip kèm hash/nguồn. Đo release, ghi CPU/GPU/driver/OS/browser/DPI và cold/warm cache. 5 lượt warm-up, 30 lượt thao tác/export và >=200 frame thao tác cho percentile; với đo mở cold, báo chính xác cách reset cache hoặc ghi không đo được cold. Chưa có máy khác phải ghi unverified, không chặn viết PoC Windows nhưng chặn gate đa nền tảng hoàn tất.

## Risks / Trade-offs

- IME không luôn dùng preedit trên Windows → thử cả Event::Text, key và IME theo backend, không chỉ giả định Event::Ime.
- Codec/demux hoặc dependency không compile WASM → ghi kết quả spike, chọn backend theo capability, không kéo FFmpeg vào web.
- XML patch sai extension → fixture có node lạ và media chung, so sánh nội dung/graph và mở PowerPoint thực tế.
- Yêu cầu M1/M2 lớn → không coi subset PoC là chức năng hoàn tất; schema table/chart và hành vi layout đầy đủ được chốt ở change sau theo docs/features/02.

## Migration Plan

Không có dữ liệu phát hành để migrate. Khi triển khai đặt recovery schema_version=1, reject bản tương lai không hỗ trợ thay vì ghi đè. Artifact và log test có phiên bản; rollback thử nghiệm không thay file người dùng ngoài đích đã chọn. Không archive change hoặc sync main spec cho đến khi thực thi và kiểm chứng xong.
