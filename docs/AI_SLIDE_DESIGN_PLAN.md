# Plan: Agent thiết kế slide trong VietSlide

Ngày lập: 13/12/2026. Đã bắt đầu triển khai; trạng thái nghiệm thu từng việc nằm trong Tasks và báo cáo tiến độ, không suy ra hoàn tất từ bản kế hoạch.

## Kết quả mong muốn

Người dùng nhập nội dung hoặc yêu cầu sửa bài, chọn phong cách rồi nhận bản nháp 5–10 trang đồng nhất, đọc được và chỉnh sửa tiếp được. Agent chọn bố cục, dựng trang, xem kết quả bằng render, đề xuất sửa lỗi và chờ người dùng Áp dụng. Một lần Undo hoàn tác cả kế hoạch. Bài lưu/mở lại PPTX và xuất PDF được trong phạm vi đã kiểm chứng.

```mermaid
flowchart LR
    A[Nội dung và phạm vi] --> B[Chọn bố cục và theme]
    B --> C[Dựng bản nháp native]
    C --> D[Render và kiểm tra]
    D --> E{Còn lỗi và còn lượt?}
    E -- Có --> C
    E -- Không --> F[Xem trước và báo lỗi còn lại]
    F --> G[Người dùng Áp dụng]
    G --> H[Chỉnh sửa tiếp / Undo / Lưu PPTX-PDF]
```

## Điểm xuất phát thực tế

Đã có: engine Rust, theme/layout nền và bài mẫu, chat AI với 4 thao tác, Preview/Apply/Undo và renderer rộng hơn. Đã cài 5 skill ngoài và skill riêng VietSlide. Chat hiện chỉ thấy chữ; chưa có kho recipe mới, công cụ hình thức hoặc vision. Thêm skill không tự tạo các khả năng còn thiếu.

Nguồn ưu tiên: [Rich627/slides-skill](https://github.com/Rich627/slides-skill), revision đã ghi trong [manifest](ai-slide-skills.json). Bố cục cần được chuyển thành đối tượng Rust và kiểm tra, không phải chép JavaScript vào app. [Slidev](https://github.com/slidevjs/themes) là nguồn bổ sung. Mẫu tải miễn phí từ website thương mại chỉ được đóng gói sau khi xác nhận quyền phân phối cho trường hợp này.

## Các bước đến kết quả

| Bước | Việc làm | Đầu ra / điều kiện qua bước |
|---|---|---|
| 1 | Chốt mẫu nguồn và làm thử 3 dạng: bìa, so sánh, chữ/ảnh | Ba trang native sửa trực tiếp được, Undo và lưu/mở lại PPTX được; có ảnh thật để xem phong cách |
| 2 | Tạo kho nền 8 layout × 3 phong cách | 24 bản render, nội dung tiếng Việt vừa trang, có gallery để chọn; người dùng xem trước phong cách |
| 3 | Cho Agent đọc vị trí, kiểu chữ, màu, loại đối tượng và catalog trong phạm vi chọn | Hiểu được cấu trúc thật; không đọc rộng hơn hoặc sửa nhầm đối tượng khóa |
| 4 | Bổ sung công cụ thiết kế có kiểu và dựng bản nháp biệt lập | Chọn recipe, điền chữ/ảnh được phép, chỉnh style/căn chỉnh; Preview không sửa bài thật, giữ chat v1 hoạt động |
| 5 | Cho ứng dụng render và kiểm tra lỗi cục bộ | Báo được tràn chữ, glyph thiếu, ngoài trang, overlap cần kiểm tra; không chỉ dựa vào JSON hợp lệ |
| 6 | Thêm model nhìn ảnh và vòng sửa có giới hạn, hoàn thiện pane duyệt | Chỉ gửi ảnh khi model hỗ trợ và có đồng ý; tối đa 1 lượt sinh + 2 lượt sửa, thấy trước/sau và lỗi còn lại, có Apply/Cancel/Undo |
| 7 | Mở rộng kho thành 15 layout × 7 theme | 105 tổ hợp render được, bố cục bảng/biểu đồ giữ chỉnh sửa được; không tính mẫu lỗi là hoàn thành |
| 8 | Kiểm tra bằng ba bài thật và build bàn giao | Bài đồ án, báo cáo số liệu, giới thiệu sản phẩm; mỗi bài 5–10 trang, có ảnh, PPTX/PDF và kiểm tra model thật; người dùng đánh giá phong cách |

Tám layout đầu: bìa; tiêu đề/nội dung; hai cột; chữ/ảnh; so sánh; thẻ nội dung; quy trình; số liệu nổi bật. Bảy dạng mở rộng: phân cách phần; agenda; bảng; timeline; biểu đồ; trích dẫn; kết thúc. Mỗi theme là một bộ màu/font riêng, không phải một layout khác.

## Bốn cột mốc

- **M1 — Kho mẫu dùng tay được:** bước 1–2; mở app và dựng bài từ 8×3 mà không cần gọi AI.
- **M2 — Agent thiết kế được bản nháp:** bước 3–4; công cụ có kiểu và đúng phạm vi, giữ cơ chế duyệt/Undo.
- **M3 — Agent kiểm tra và đề xuất sửa được:** bước 5–6; local QA và vision đúng khả năng, dừng khi hết lượt/ngân sách.
- **M4 — Bộ đầy đủ được nghiệm thu:** bước 7–8; 15×7, ba bài thực tế, kiểm tra xuất file và người dùng thấy hợp phong cách.

Hoàn thành M1 không đồng nghĩa Agent đã tự thiết kế; có vision không đồng nghĩa mọi slide đều đẹp. Mỗi mốc cần bằng chứng riêng.

## Tiêu chí hoàn thành

- Chữ, hình, bảng và biểu đồ vẫn chỉnh sửa được; không thay cả slide bằng ảnh phẳng.
- Đủ nội dung/số liệu theo brief, tiếng Việt đúng dấu, không có lỗi tràn nghiêm trọng hoặc asset/font hỏng đã xác nhận.
- Phân cấp, khoảng trắng, dễ đọc và tính đồng nhất được xem bằng ảnh thật; mục tiêu đề xuất ≥4/5 mỗi tiêu chí trên bài người dùng duyệt.
- Preview không sửa bài; Cancel không làm bẩn tài liệu; Apply/Undo/Redo toàn kế hoạch đúng và đề xuất cũ bị từ chối sau khi sửa tay.
- Model text-only hoặc chưa được phép gửi ảnh phải báo giới hạn; không giả vờ đã xem slide, tự đổi model hoặc tự tăng chi phí.
- PPTX mở lại giữ các đối tượng đã nghiệm thu, PDF theo render CPU; ghi rõ sai khác được phát hiện và phạm vi đã kiểm tra.
- Có bản EXE riêng, hướng dẫn chạy, báo cáo test và các hạn chế còn lại. Không báo xong chỉ vì build hoặc kiểm tra schema qua.

## Phân công gợi ý cho ba AI

| AI | Phần chính | Bàn giao cần có |
|---|---|---|
| Claude | Nội dung, lựa chọn phong cách, recipe và contact sheet | Mẫu/slot/token và tiêu chí thị giác; không tự sửa giao thức engine |
| Codex | Catalog/materializer, context và plan thiết kế, transaction, render/QA, review tích hợp | Command/schema có kiểu, test scope/Undo/round-trip và báo cáo kỹ thuật |
| Antigravity | Gallery/pane AI theo thiết kế đã chọn, automation UI | Ảnh bản chạy thật, test bàn phím/trạng thái/Apply/Cancel và lỗi tái hiện được |

Đây là đề xuất phân công, chưa khởi chạy agent khác. Thống nhất schema/catalog trước khi làm song song; giữ quyền sửa theo module để tránh ghi đè thay đổi của nhau.

## Bắt đầu triển khai từ đâu

Đã vượt cổng ba layout PoC và kho nền 8×3. Hiện hoàn tất **15/33 đầu việc OpenSpec**:
context/giao thức thiết kế v2, draft biệt lập, CPU render và local QA đã có bằng chứng.
Tiếp tục UI duyệt trước/sau, nối Agent, quyền xem ảnh và vòng sửa; sau đó mở rộng 15×7
và nghiệm thu ba bài bằng model thật. Chưa coi backend qua test là hoàn tất cả tám bước.

## Bộ OpenSpec đi kèm

Change: `vietslide-agent-slide-design`.

- [Proposal](../openspec/changes/vietslide-agent-slide-design/proposal.md): mục tiêu, phạm vi và phần bị tác động.
- [Design](../openspec/changes/vietslide-agent-slide-design/design.md): dữ liệu, giao thức, cách dựng và các cổng PoC.
- [Spec catalog](../openspec/changes/vietslide-agent-slide-design/specs/slide-layout-catalog/spec.md): hành vi kho mẫu.
- [Spec Agent](../openspec/changes/vietslide-agent-slide-design/specs/ai-slide-design/spec.md): hành vi thiết kế, render, duyệt và giới hạn.
- [Tasks](../openspec/changes/vietslide-agent-slide-design/tasks.md): 33 việc có đầu ra/kiểm tra, cập nhật theo bằng chứng thực tế.
- [Tiến độ triển khai](../reports/SLIDE_DESIGN_PROGRESS_2026-12-13.md): kết quả PoC, kho nền và phần chưa nghiệm thu.
