# Design

## Context

Xem `proposal.md` để biết lý do và phạm vi. Source sản phẩm là `deckcraft-base/`, kế thừa DeckCraft 0.20.0 tại commit `27dd4570b7e34c4479d46fe5371df72c17aa83a7`; ứng dụng đích là `dist/VietSlide.exe`. Workspace PoC cha vẫn được giữ để tham chiếu.

Các artifact cũ và `openspec/config.yaml` còn mô tả năm crate, egui 0.38 và cosmic-text. Quyết định đã có của người dùng là dùng nguyên DeckCraft làm nền. Thiết kế này dùng kiến trúc và bộ phụ thuộc pin của nền mới; không tự ghép hai frontend. Task triển khai phải đồng bộ tài liệu cũ trước khi dùng chúng để hướng dẫn AI code.

Bằng chứng hiện tại được lưu ở `docs/DECKBASE_MIGRATION.md`, `deckcraft-base/VIETSLIDE_FORK.md` và `docs/poc/artifacts/deckbase/`. Đã build desktop, chạy fmt/Clippy, kiểm tra tầng/asset và smoke CLI hai slide tiếng Việt, vòng native–PPTX, PDF hai trang. Kiểm tra riêng 17 test profile và một test định danh đạt; không có kết luận đã chạy lại toàn bộ 37 test sau sửa fixture. GUI/Ribbon, IME thực, đa màn hình, media và hiệu ứng chưa có nghiệm thu đầy đủ. `design-qa.md` ghi giới hạn chụp GUI, không phải bằng chứng đạt giao diện.

## Goals / Non-Goals

**Goals:** giữ giao diện và engine đồng bộ; xác lập ranh giới UI/model/I/O; truy vết requirement đến test và bằng chứng theo nền tảng; ưu tiên Windows trước khi mở cổng nền tảng khác.

**Non-Goals:** dựng lại năm lớp View/Controller/Service/Repository/Model cho đủ tên; chuyển RAM sang SQL; dùng việc kế thừa code làm bằng chứng tương thích toàn bộ PowerPoint. Phạm vi chức năng xem proposal và tám spec capability.

## Decisions

### 1. Giữ nguyên nền theo crate và tầng phụ thuộc

Tái sử dụng frontend `deckcraft-ui-egui` cùng engine/model/render/text/pptx/pdf/anim/media và app desktop của upstream. Registry lệnh trong engine là điểm nối Ribbon với nghiệp vụ; tổ chức tính năng bên trong các ranh giới crate đã có. Đây là kiến trúc phân tầng theo trách nhiệm kết hợp tổ chức theo tính năng, không phải ép mọi thao tác đi qua repository khi không cần.

Lý do: copy riêng Ribbon về PoC sẽ phải viết lại adapter, selection, history và hệ render. Giữ cả nền tận dụng được xử lý thật và tránh lỗi lệch phiên bản egui. Không nâng thư viện hay thay engine chữ chỉ để khớp tài liệu cũ; mọi nâng cấp sau cần change và kiểm tra tương thích riêng.

### 2. Mọi sửa tài liệu qua command có giao dịch

Luồng: Ribbon/canvas → command → Session/validation → model/history → render và trạng thái giao diện. Dùng `Session::execute` và cơ chế lệnh trong `crates/engine/src/cmd/`; kiểm tra từng đường sửa trước khi đánh dấu đạt. Một hành động người dùng là một transaction Undo, kể cả kéo nhiều khung hình, Apply All, paste và đổi layout.

Selection, zoom, trạng thái Ribbon và IME preedit là trạng thái editor; không làm dirty hoặc ghi vào nội dung lưu. Lỗi validation phải xảy ra trước commit. Asset còn được tham chiếu bởi Undo/Redo, snapshot đang lưu hoặc thành phần passthrough không được thu gom. Không sửa model trực tiếp từ nút GUI vì dễ bỏ qua history và validation.

### 3. Ánh xạ dữ liệu logic sang model có sẵn

Deck/Presentation chứa slide, master, theme, tài nguyên và thiết lập; slide tham chiếu layout và chứa shape/element. Layout chứa placeholder theo `(idx, role)`; nhóm dùng biến đổi tương đối, tài nguyên dùng định danh. Tên trong ERD là khái niệm nghiệp vụ, không yêu cầu tạo bảng SQL hoặc struct trùng tên nếu model upstream đã biểu diễn được.

Giải quyết kiểu hiệu lực theo theme → master → layout → override. Đổi layout phải ghép placeholder và giữ nội dung không ghép được dưới dạng tự do. Reset chỉ thay thuộc tính do layout/master quản lý. Nhân bản và paste tạo ID mới, chuyển đủ asset và cập nhật tham chiếu.

### 4. Kết xuất chung, PDF chạy CPU

Giữ bộ render/text của nền; đối chiếu đường dựng nội dung giữa canvas, thumbnail, trình chiếu và PDF. PDF dùng bộ xuất CPU/vector của nền, không chụp framebuffer hoặc cần cửa sổ GPU. Kiểm tra glyph tiếng Việt, fallback font, clipping và transforms bằng fixture cùng dữ liệu nguồn; văn bản PDF cần trích xuất được ở các trường hợp spec nêu.

Không thay ngay bằng SlideDisplayList tự viết của PoC: cần kiểm tra khả năng biểu diễn đang có trước. Nếu có sai khác screen/PDF, sửa điểm dùng chung hoặc adapter nhỏ và bổ sung regression, không duy trì hai phép layout chữ độc lập.

### 5. File I/O có ranh giới commit và bảo toàn

Giữ native `.deckcraft` để không đổi format vì đổi thương hiệu. Parse/import vào tài liệu tạm, chỉ thay session khi thành công và đã xử lý thay đổi chưa lưu. Save dùng file tạm cùng filesystem, hoàn tất ghi trước bước thay thế đích; failure injection phải chứng minh file cũ còn đọc được trên Windows. Recovery lưu revision riêng và phục hồi có lựa chọn.

Đối chiếu khả năng giữ OOXML chưa hiểu, relationship và asset phụ thuộc. Thành phần không bảo toàn được phải vào danh sách cảnh báo trước ghi và hỗ trợ lưu bản sao. Không hứa lossless cho mọi PPTX; thực hiện round-trip và so sánh package/semantic với fixture. Xuất PDF cũng cần commit an toàn.

### 6. Presenter, hiệu ứng và media dùng phiên riêng

Tài liệu giữ cấu hình; phiên trình chiếu giữ slide hiện tại, đồng hồ, trạng thái trigger và playback. Trên Windows chọn cửa sổ/màn hình audience độc lập Presenter. Một nguồn thời gian điều khiển thứ tự hiệu ứng và media; thoát hoặc đổi slide hủy tác vụ phát liên quan. Preview không thay dữ liệu.

Dùng `deckcraft-anim`/`deckcraft-media` và backend hiện hữu trước, đo bằng fixture để biết phần thiếu. WAV PCM và MP4 H.264/AAC trong spec là cổng chấp nhận Windows cần PoC, chưa phải codec được chứng nhận. Rà dependency, feature flag và điều kiện phân phối trước đóng gói; không kéo ffmpeg-next/Symphonia vào chỉ vì đề xuất cũ. WASM cần adapter và giới hạn autoplay/codec riêng, không suy từ Windows.

### 7. Capability và bằng chứng thay cho lời hứa theo tab

Mỗi lệnh có trạng thái khả dụng và lý do theo nền tảng. Có thể giữ tab Record/Review quen thuộc nhưng chức năng ngoài phạm vi phải báo rõ. Start, Ribbon thu gọn, vùng canvas và ngăn phải được kiểm tra trực tiếp; không mặc định Ctrl+F1 đã hoạt động khi chưa chạy thử.

Ma trận nghiệm thu tối thiểu có requirement ID, platform/build hash, fixture, bước chạy, expected/actual, trạng thái và đường dẫn bằng chứng. Windows là cổng đầu; macOS, Linux và WASM có dòng riêng. Bằng chứng CLI chỉ chứng nhận luồng engine đã chạy, không thay cho thao tác GUI, IME hay đa màn hình.

### 8. Phương pháp đo SLO

Fixture 50 slide × 20 đối tượng, có chữ Việt, ảnh và nhóm; zoom 100%, release build, i5/R5 với 16 GB RAM. Ghi chính xác CPU/GPU, OS, màn hình/tần số, font, kích thước tài nguyên và revision fixture. Warm-up trước đo; ba lần chạy độc lập, mỗi lần ít nhất 1.000 mẫu drag, 200 lần commit IME và 1.000 lần chuyển slide. Báo p95 từng lần; tất cả phải đạt ngưỡng tương ứng ở VS-PLAT-04.

Drag đo từ nhận pointer event đến khung hình đầu phản ánh vị trí mới. IME đo từ nhận commit event đến khung hình chứa chữ đã commit, không tính thời gian người dùng đang gõ preedit. Presenter sync đo từ command chuyển slide đến khung audience phản ánh slide mới. Dùng timestamp instrumentation; không suy latency từ FPS trung bình. WASM ghi thêm browser/phiên bản và đo riêng khi triển khai.

## Risks / Trade-offs

- [Nền lớn, build nặng và dễ lệch upstream] → pin revision/lockfile, dùng cache riêng, nâng cấp có diff và regression; không hứa nhẹ hơn PowerPoint khi chưa đo.
- [Có code nhưng GUI chưa dùng được] → chạy toàn bộ scenario qua GUI thích hợp và giữ trạng thái chưa kiểm tra nếu chưa có bằng chứng đúng cửa sổ.
- [Mất dữ liệu khi đổi layout, paste hoặc GC] → transaction, ID độc lập, giữ tài nguyên của history và test save/reopen sau xóa nguồn.
- [PPTX mở được nhưng round-trip mất thành phần] → kiểm tra package, cảnh báo trước ghi và lưu bản sao.
- [Font/codec/phụ thuộc tùy chọn khác máy] → fixture và ma trận build thật, ghi fallback, kiểm tra giấy phép/notice trong gói.
- [Trùng yêu cầu với change cũ] → change này là hợp đồng nền mới; không cộng số task cũ, không archive hoặc hủy lộ trình parity toàn bộ.

## Migration Plan

1. Review bộ proposal/specs/design/tasks này; chưa sửa product code từ lượt soạn spec.
2. Trong lượt triển khai, đồng bộ config/tài liệu kiến trúc theo nền mới, giữ ghi chú lịch sử cho PoC và các change cũ.
3. Lập ma trận baseline từ fixture hiện có; ghi rõ khoảng trống GUI/IME/media/Presenter trước khi sửa.
4. Hoàn thiện theo nhóm task, dùng build helper hiện có và profile VietSlide riêng. Không nhập tự động profile upstream.
5. Đóng gói executable, giấy phép và checklist build; chạy scenario Windows cùng failure injection và benchmark.
6. Nếu regression, giữ nguyên source/profile PoC và quay về bản executable VietSlide đã kiểm chứng trước đó; không xóa dữ liệu hoặc ghi đè file người dùng để rollback.

Chỉ archive khi triển khai và verify xong trong lượt được yêu cầu sau. Việc CLI báo planning complete chỉ nghĩa bộ tài liệu đã đủ.
