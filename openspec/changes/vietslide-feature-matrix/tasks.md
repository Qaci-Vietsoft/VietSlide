# Tasks

## 1. MVP — Đã xác nhận & cần hoàn thiện
- [x] **Hàng 8, 10, 14, 19, 20, 23–26, 34, 36–38, 40, 41:** Các tính năng nền DeckCraft (Slide/Layout/Section, Font/Paragraph/Drawing, Insert cơ bản, Link/Action/Comment, Video/Audio cục bộ, 8 Theme, Transitions + Morph, Animations, Slide Show, Comments, View/Masters/Guides, Arrange, Skip slide/Change theme).
- [x] **Hàng 19 (Bugfix):** Sửa lỗi `show/ui.rs` bỏ quên `reply.urls` khiến click URL web trong Slide Show không mở trình duyệt (đã build lại `.exe` `88AE1E999B0E` và test tự động `L2-LINK` PASS).
- [ ] **Hàng 4:** Hoàn thiện bộ mẫu FPT (bảo vệ đồ án, thuyết trình môn học, báo cáo tuần) và kiểm tra xuất ODP/handout.
- [ ] **Hàng 7:** Xác nhận luồng Print (handout, notes) và phạm vi Version history (theo §0).
- [ ] **Hàng 9:** Kiểm thử thực tế Reuse Slides / gộp slide giữa nhiều file của nhóm.
- [x] **Hàng 27 (1 màn hình):** Đã thêm nút `Open Presenter View` (`show.start {presenter: true}`) trên tab Trình chiếu và kiểm chứng tự động (`L2-PRESENTER-1MON` PASS); riêng bố trí trên **2 màn hình thật** vẫn chờ nghiệm thu phần cứng.
- [ ] **Hàng 31:** Triển khai/tích hợp từ điển chính tả tiếng Việt offline (hiện mới có AI proofreading, chưa có từ điển Hunspell `vi-VN` cài sẵn).
- [ ] **Hàng 43 (MVP):** Hoàn thiện luồng S0/S1 + gộp slide + giao slide cho thành viên.

## 2. Beta — Đã kiểm thử & hạng mục còn lại
- [x] **Hàng 5 (`D3-01`):** Nhúng font TTF/OTF editable/installable, từ chối restricted/preview-only/TTC, giữ trong PPTX.
- [x] **Hàng 12, 13, 32, 33, 39 (`D3-03`..`D3-05`, `D3-11`..`D3-16`):** Trợ lý AI (Ollama + Gemini): tạo slide từ dàn ý/DOCX, gợi ý bố cục, Alt Text (có Vision), dịch, sửa chính tả AI, viết ghi chú; đã sửa Việt hóa nhãn radio trong `assistant.rs`.
- [x] **Hàng 16 (`D3-06`), Hàng 18 (`D3-07`), Hàng 28 (`D3-08` & `L2-REHEARSE`):** Diagram, Zoom (slide/section/summary), Rehearse Timings (đã bổ sung thông báo tiếng Việt số slide & tổng thời gian lưu sau khi tập).
- [x] **Hàng 30 (`D3-09`, `D3-10`):** Điều khiển bằng điện thoại LAN (QR, bảo mật token 403, escape HTML, thu hồi phiên); đã sửa TCP shutdown trong `phone.rs`.
- [ ] **Hàng 11 (`D3-02`), Hàng 30 (`D3-09`):** Nghiệm thu thiết bị thật (micro `Windows + H` và quét QR trên điện thoại thật cùng Wi-Fi).
- [ ] **Hàng 15 (Beta):** Dán Chart từ VietCell giữ dữ liệu.
- [ ] **Hàng 43 (Beta):** Khóa theo slide (L2).

## 3. GA — Giai đoạn sau (chưa triển khai)
- [ ] **Hàng 6:** Export › Create a Video (xuất video kèm thuyết minh).
- [ ] **Hàng 21:** Screen Recording, Photo Album.
- [ ] **Hàng 22 (GA):** Draw ink khi soạn thảo.
- [ ] **Hàng 28 (GA):** Record thuyết minh.
- [x] **Hàng 35 (`L2-COMPARE`):** Lệnh và giao diện `Xem lại -> So sánh` (`review.compare`, `revisions`, `accept`, `endCompare`) đã kiểm chứng tự động PASS; các mở rộng theo danh mục GA giữ ở giai đoạn sau.
- [ ] **Hàng 42:** Slide từ Markdown (Marp) cho sinh viên IT.
- [ ] **Hàng 43 (GA):** Cùng sửa một slide (realtime collaboration).
