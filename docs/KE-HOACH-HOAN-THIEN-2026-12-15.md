# VietSlide — kế hoạch hoàn thiện 2026-12-15

## Phạm vi và độ tin cậy
Giữ deckcraft-base. Đợt này đọc source và đối chiếu evidence v2 ngày 14/12; chưa chạy lại EXE/tests, chưa gọi API. Source tồn tại không chứng minh runtime đạt. Không sử dụng số PASS v2 như kết quả chạy ngày 15/12.
Root openspec/specs chỉ có .gitkeep: phải xác định và chuẩn hóa nơi chứa spec hiện hành trước khi tuyên bố độ phủ toàn dự án.

## Phạm vi đã chốt bổ sung
Người dùng yêu cầu tạm hoãn giao/khóa/cùng sửa slide và AI tạo/sửa/dịch/ghi chú/bố cục. Giữ nguyên code hiện có; không phát triển hoặc gọi API cho các nhóm này. Các phần còn lại được phép triển khai và kiểm thử. Thiết bị thật thiếu thì ghi BLOCKED, không bỏ tính năng.

## Phân loại tồn đọng
| Mục | Kết luận hiện tại | Căn cứ / bước tiếp |
|---|---|---|
| Xuất MP4 | Xác nhận chưa hỗ trợ | crates/engine/src/cmd/assistant.rs: export_video trả Err; phải chốt encoder, codec, audio và phân phối trước |
| Version history | Chưa xác nhận đầy đủ | v2 chỉ nghiệm thu AutoRecover; kiểm luồng snapshot/list/restore/retention trước khi viết mới |
| Giao/khóa/cùng sửa slide | Chưa xác nhận triển khai hoàn chỉnh | reuse/comment đã kiểm; cần truy vết contract, lưu metadata và xung đột |
| Ghi thuyết minh/quay màn hình/Dictate | Chưa nghiệm thu | Tab Record hiện không chứng minh capture hoạt động; cần inventory command, UI và OS adapters |
| Photo Album | Có triển khai | cmd/insert/album.rs và ribbon/insert.rs; nghiệm thu create/edit/save/reopen, không viết lại |
| Compare | Có triển khai | cmd/review.rs: review.compare/revisions/accept/reject/endCompare; nghiệm thu file khác và Undo |
| Markdown | Có đường nhập | cmd/file.rs gọi markdown_to_slides; chưa đồng nghĩa hỗ trợ đầy đủ Marp/CSS |
| AI thật, dịch, alt text, ghi chú, bố cục | Có nền tảng; chưa nghiệm thu provider thật | v2 dùng kế hoạch tổng hợp; cần khóa mới, model và ngân sách được xác nhận |
| Presenter hai màn hình, DPI | Bị giới hạn môi trường | v2 F24/U04 BLOCKED; không tự coi là chưa làm |
| Remote điện thoại, media, in | Thiếu kiểm thiết bị thật | loopback/WAV/PDF đã kiểm; chưa chứng nhận LAN/codec/loa/micro/printer |
| Việt hóa | Chưa hoàn toàn | v2 vẫn thấy Preserve/Footers/Title Slide; kiểm lại nhãn hiện tại trước sửa |
| PPTX/ODP | Có hỗ trợ cơ bản, thiếu corpus | cần file PowerPoint thật, giữ đối tượng chỉnh được và không mất dữ liệu |

## Thứ tự thực thi và điều kiện hoàn thành

### P0 — Chốt baseline và backlog (ước lượng 1–2 ngày làm việc)
- [ ] Ghi hash EXE/source revision/dirty diff và lệnh build; giữ bản demo hiện tại.
- [ ] Xác định bộ spec hiện hành; ánh xạ từng yêu cầu với command/UI/test/evidence; không tự coi archive là spec hiện hành.
- [ ] Inventory chi tiết version history, collaboration, capture, dictate để phân biệt absent/partial/unverified.
- [ ] Chạy riêng các luồng có sẵn nhưng chưa nghiệm thu: Album, Compare, Markdown; giữ lỗi thực thi kèm fixture.
DoD: mỗi mục có trạng thái và bằng chứng, không còn quyết định viết lại chỉ dựa trên ghi chú cũ.

### P1 — Hoàn thiện MVP dùng hàng ngày (ước lượng 1–3 tuần, điều chỉnh sau P0)
- [ ] Sửa lỗi thực tế phát hiện từ P0, Việt hóa nhãn còn sót, kiểm IME Telex/VNI với UniKey và bộ gõ Windows.
- [ ] Nếu inventory xác nhận thiếu: làm lịch sử cục bộ snapshot/list/restore/retention, tách AutoRecover, atomic write, không mất file khi đầy đĩa.
- TẠM HOÃN theo người dùng: giao slide.
- [ ] Nghiệm thu PPTX bằng PowerPoint thật; notes/handout PDF; link trong show; lưu/mở lại/Undo.
DoD: bộ luồng công việc đã chốt chạy được trên profile sạch, không mất dữ liệu; thiếu tính năng phải hiển thị rõ.

### P2 — AI và phần cứng thực (ước lượng 1–2 tuần sau khi có điều kiện)
- TẠM HOÃN theo người dùng: phát triển/nghiệm thu AI.
- [ ] Không dùng khóa cũ từng gửi chat; không gọi API trước khi xác nhận khóa mới/model/ngân sách hiện hành.
- [ ] Presenter hai màn hình; DPI 100/125/150%; điện thoại thật trên LAN với token sai/hết hạn.
- [ ] Codec media thực, loa/micro và printer; ghi rõ hỗ trợ theo OS.
DoD: ảnh/log mới cho từng luồng; phần thiếu thiết bị vẫn BLOCKED, không đánh PASS.

### P3 — Mở rộng sau MVP (phải chốt thiết kế trước, chưa cam kết thời gian)
- [ ] MP4: PoC encoder, kiểm license/phụ thuộc, render timeline, mux audio; chọn Windows-first nếu cần.
- [ ] Ghi thuyết minh/quay màn hình: permission, device loss, A/V sync, persistence; chỉ triển khai phần còn thiếu sau inventory.
- TẠM HOÃN theo người dùng. Khóa slide: xác định nguồn lock có thẩm quyền, lease/expiry/offline/conflict; file metadata đơn thuần không đủ.
- TẠM HOÃN theo người dùng. Cùng sửa: thiết kế transport, revision và conflict/CRDT nếu thực sự cần; không gộp với giao slide.
- [ ] Nâng tương thích PPTX/ODP qua corpus; Marp đầy đủ là scope riêng với Markdown cơ bản.
DoD: acceptance cụ thể từng tính năng; không dùng số nút Ribbon hay số unit tests làm % hoàn thành.

## Bằng chứng tham chiếu
- reports/spec-audit-2026-12-14-v2/feature-matrix.json
- reports/spec-audit-2026-12-14-v2/group-verification.json
- deckcraft-base/crates/engine/src/cmd/assistant.rs
- deckcraft-base/crates/engine/src/cmd/insert/album.rs
- deckcraft-base/crates/engine/src/cmd/review.rs
- deckcraft-base/crates/engine/src/cmd/file.rs

Các ước lượng là effort dự kiến, chưa phải deadline; không bao gồm chờ thiết bị/API hoặc mở rộng scope.


## Đợt triển khai 1 — Lịch sử phiên bản cục bộ
- Đã viết command `file.versions.snapshot/list/open/delete`, giao diện tại Tệp > Thông tin và nhãn tiếng Việt.
- Sau khi lưu file thành công, chụp đúng snapshot đã lưu; các chỉnh sửa xuất hiện sau khi bắt đầu save vẫn dirty.
- Khôi phục mở thành bản sao; không ghi đè tài liệu gốc/bài đang sửa. Kiểm SHA-256 trước khi đọc snapshot.
- Lưu riêng thư mục Versions, không dùng AutoRecover. Lịch sử gắn với đường dẫn file; đổi tên/di chuyển hoặc Save As không tự chuyển lịch sử. Yêu cầu lưu file trước khi dùng.
- Giới hạn 50 snapshot / 512 MiB mỗi tài liệu; trùng nội dung không lưu lặp; có lệnh/nút xóa phiên bản. Hết dung lượng lịch sử không biến thành báo lưu tài liệu thất bại: báo rõ lỗi lịch sử riêng.
- Phạm vi Windows desktop; không tuyên bố đồng bộ cloud, full version history kiểu Office, timeline diff hoặc phục hồi theo từng thao tác.
- Log kiểm thử đang cập nhật: reports/engine-implementation-2026-12-15.log, ui-implementation-2026-12-15.log, clippy-implementation-2026-12-15.log. Chỉ kết luận đạt sau khi đọc kết quả cuối.
- Bổ sung bản dịch cho Preserve / Footers / Title Slide từ backlog v2.
- Các hạng mục MP4, capture, Dictate, kiểm phần cứng và corpus PPTX/ODP vẫn chưa hoàn thành trong đợt này; không đánh dấu toàn bộ kế hoạch hoàn tất.

### Làm rõ các mục còn lại sau khi đọc source
- Dictate đã có nút System Dictation mở hướng dẫn bộ gõ giọng nói hệ điều hành (ribbon/home.rs); chưa chứng nhận mic và nhận dạng tiếng Việt, không viết lại nhận dạng giọng nói từ đầu.
- Record hiện chỉ hỗ trợ rehearsal timings; ribbon/slide_show.rs báo rõ audio/camera recording chưa hỗ trợ. Nhóm ghi thuyết minh/capture vẫn cần triển khai, không coi tab hiện được là hoàn tất.
- EXE hiện có tại dist ngày 15/12 có SHA-256 470C87457CE292BDBBB9C2F9219F2BF81658824C3779A925039F1B03DBDAD41F, khác build audit v2 ngày 14/12. Đợt này chưa thay EXE; kết quả source tests mới không chứng nhận lại bản phân phối đó.

### Kết quả cuối đợt 1
- Engine: 736 PASS / 0 FAIL / 1 ignored có sẵn.
- UI: 427 PASS / 0 FAIL / 1 ignored có sẵn; gồm ca local_history_buttons_restore_a_copy_without_discarding_current_edits.
- Clippy engine + UI --all-targets -D warnings: PASS (manifest vẫn có warning cấu hình baseline do Cargo, không phải lỗi Clippy).
- rustfmt kiểm các file triển khai chính: PASS; git diff --check: PASS. Không tuyên bố cargo fmt toàn workspace xanh vì baseline còn file chưa định dạng.
- Chưa build/phát hành EXE từ thay đổi này; chưa có ảnh/runtime audit trên EXE mới. Các phần còn lại trong kế hoạch vẫn mở.

## Mốc đóng gói/QA mới sau báo cáo nguồn
- Đã build release và tạo dist/VietSlide-Stage1.exe; giữ nguyên dist/VietSlide.exe.
- Hash mới: 3336009F07ED22BEDB46B67F9AACCC0B4E4E2DEE6756AE26891FACFC6F758EC8.
- QA native profile sạch: 48/49 ca editor/UI PASS, F24 chụp Presenter riêng timeout; lịch sử phiên bản runtime riêng PASS. U04 kích thước cửa sổ PASS lần này.
- Bốn ca lỗi do minimized/focus đã chạy lại PASS; giữ log lần đầu. Đã dừng tiến trình QA.
- Báo cáo chi tiết cập nhật: reports/BAO-CAO-DOT-1-2026-12-15.md. Báo cáo đợt 2 vẫn là bản theo dõi chưa có kết quả; không tuyên bố mốc 50% toàn dự án.

## Đợt 2 — bản QA ghi mic cho từng slide
Đã có dist/VietSlide-Stage2-QA.exe (dev QA), SHA E72B72F4C416389698977A5B6FF8075E179E9BEE6B4C7004B8E7B865EBCF33AF. Engine 736 PASS, UI 430 PASS, native WAV 1 PASS; Engine/UI mỗi bộ giữ 1 ignored có sẵn. Clippy/check/build đạt. Native UI/consent guard PASS; không mở mic thật; QA thoát tự nhiên.
Chưa hoàn thành toàn bộ đợt 2: WAV từng slide chưa phải narration track/timeline toàn bài, còn MP4/quay màn hình và nghiệm thu thiết bị. Giới hạn buffer, hủy bản thu dở và cách thử nằm trong reports/BAO-CAO-DOT-2-2026-12-15.md.
