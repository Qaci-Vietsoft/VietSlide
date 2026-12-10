# Rà soát tính năng VietSlide — 08/12/2026

Phạm vi: 40 dòng yêu cầu đọc từ hai ảnh người dùng gửi. Một số ô trong ảnh bị cắt; không tự đoán phần chữ bị khuất. Kiểm tra source `D:/VietSlide/deckcraft-base` và executable `D:/VietSlide/dist/VietSlide.exe`; PoC cũ không dùng để chứng nhận sản phẩm mới.

“Có lõi” nghĩa là có xử lý thật được tìm thấy trong code; chưa đồng nghĩa nghiệm thu GUI. “Một phần” nghĩa là chỉ đáp ứng một phần nhóm yêu cầu. “Chưa có” là không tìm thấy luồng sản phẩm hoàn chỉnh trong phạm vi rà soát, không phải chứng minh không tồn tại mọi dòng code liên quan.

## Kết quả quan trọng

- Nhiều chức năng được kế thừa DeckCraft; phần VietSlide riêng hiện chủ yếu là nhận diện/profile và tắt dịch vụ upstream. Không nên báo cáo tất cả là chức năng tự phát triển.
- Không dùng chữ “Có” trong bảng yêu cầu hoặc task OpenSpec chưa check để kết luận code đã hoàn tất.
- Chính tả Việt chưa dùng được với cấu hình máy audit: `review.dictionary {lang:vi-VN}` trả `available:false`. Không tự cài từ điển hay model trong lượt này.
- Chưa có workflow AI tạo bài/tích hợp VietWord, AI dịch/Alt Text/ghi chú, QR remote và cộng tác realtime đáp ứng ảnh. MCP/control developer không thay cho các chức năng đó.
- Không hỗ trợ ODP hoặc xuất MP4; GIF không tương đương video có thuyết minh. Screen Recording và ghi âm Record cũng chưa có luồng hoàn chỉnh.
- Có code Photo Album, icon, Handout/Notes Master, Compare và in qua PDF; tài liệu gaps/parity upstream cũ có mục không còn khớp code.
- PDF hiện render artwork thành ảnh và thêm text layer. CPU không đồng nghĩa PDF artwork vector. Yêu cầu vector trong tài liệu đích vẫn là khoảng trống.
- Có Presenter window nhưng chưa xác nhận tự đặt đúng màn hình thứ hai. Media codec cần fixture/phát thật; chưa chứng nhận từ Cargo feature.

## Tài liệu cần đồng bộ sau review

`openspec/changes/vietslide-deckcraft-product-spec/` là kế hoạch mới, chưa triển khai/verify. AI và cộng tác đang được ghi ngoài change đó; ảnh lại yêu cầu một số phần ở MVP/Beta. Cần change riêng hoặc điều chỉnh scope rõ ràng trước khi code. Không tự tick task cũ hoặc đổi release phase trong lượt audit.

Các mục chưa có scenario riêng hoặc cần mở rộng: reuse, SmartArt, zoom navigation, link/action, comment, Compare, các master và view, chính tả Việt, nhập Markdown và tích hợp VietCell/VietWord. Các tài liệu cũ `docs/features/06..10` mới mô tả định hướng, không chứng nhận implementation.

## Ma trận tài liệu và code

Đường dẫn source bên dưới tính từ `deckcraft-base/`. Các mã A/P/N trỏ đến log và command fixture trong cùng thư mục audit.

| # | Yêu cầu trong ảnh | Trạng thái code | Bao phủ spec mới | Kết quả/giới hạn | Source | Bằng chứng chạy |
|---|---|---|---|---|---|---|
| 1 | File mới/mẫu, mở/lưu, PPT/ODP, PDF/ảnh/handout | Một phần | file-io; workspace | Native/PPTX và PDF/PNG/JPEG/handout có lõi; PPT import có giới hạn. ODP không có. Save As đặt mặc định PPTX trong code, chưa nghiệm thu dialog GUI. | crates/engine/src/cmd/file.rs; crates/ui-egui/src/backstage.rs | A01, A02, A19, A20, N01, N02 |
| 2 | Nhúng font khi giấy phép cho phép | Một phần | Chưa đặc tả đầy đủ | Có đọc/giữ font nhúng khi round-trip; chưa tìm thấy luồng chọn font để nhúng mới và kiểm tra quyền embedding. | crates/engine/src/fonts.rs; crates/pptx/src/convert.rs | Cần integration embedded_fonts_round_trip và test UI bổ sung |
| 3 | Xuất video kèm thuyết minh | Chưa có | Ngoài change hiện tại | MP4 bị từ chối; GIF hiện chỉ là khung theo slide, không tương đương video có thuyết minh. | crates/engine/src/cmd/file.rs | N02 |
| 4 | Version history và in handout/notes | Một phần | file-io một phần | Có recovery và in qua xuất PDF mở bằng PDF viewer; chưa có lịch sử snapshot phiên bản đầy đủ. Không gọi đây là in trực tiếp tới máy in. | crates/ui-egui/src/backstage/print.rs; crates/ui-egui/src/app/files.rs | A20; chưa test máy in thật |
| 5 | New Slide, Layout, Reset, Section | Có lõi | slide-design | Có 11 layout trong fixture, lệnh slide và Section; các luồng cơ bản CLI đạt. | crates/engine/src/cmd/slide.rs | A03, A04, A05, A06 |
| 6 | Reuse/Import slide từ file khác | Có lõi | Chưa scenario riêng trong spec mới | Có reuseList/reuse, chuyển nội dung từ bài khác; cần test GUI chọn slide và formatting. | crates/engine/src/cmd/reuse.rs | A07 |
| 7 | Font, Paragraph, Drawing và bộ 134 chữ Việt | Một phần | slide-content | Có lõi định dạng và chữ Việt round-trip. Chưa xác nhận mọi theme font đủ 134 chữ; font pack chưa được cấp. IME hệ điều hành phải test tay. | crates/engine/src/cmd/format.rs; crates/fonts/build.rs | A08, P01 |
| 8 | Dictate qua hệ điều hành | Phụ thuộc OS | Chưa đặc tả | Chưa có luồng Dictate tích hợp trong Ribbon; có thể thử nhập giọng nói OS nhưng đó không chứng nhận tính năng app. | crates/ui-egui/src/ribbon/home.rs | Chưa chạy |
| 9 | AI gợi ý bố cục | Một phần | AI ngoài change hiện tại | Có Design Ideas chạy luật offline, không phải model AI tạo bố cục theo yêu cầu mới. | crates/engine/src/cmd/ideas.rs; crates/ui-egui/src/panels/designer.rs | Có source, cần test GUI; không gọi AI |
| 10 | AI tạo bài từ dàn ý Việt/VietWord | Chưa có | AI ngoài change hiện tại | Có CLI/MCP cho automation nhưng chưa thấy workflow AI người dùng cấu hình/preview/apply hoặc tích hợp VietWord. | crates/ui-egui/src/agents.rs | Chưa chạy; MCP không thay cho tính năng AI |
| 11 | Table, Pictures, Shapes, Text Box, WordArt, Header/Footer | Một phần | slide-content; slide-design | Các thao tác lõi có; WordArt và các kiểu chữ nâng cao cần kiểm tra riêng, không đánh dấu cả nhóm hoàn tất. | crates/engine/src/cmd/insert.rs | A08, A09, A10, A12 |
| 12 | Chart chỉnh dữ liệu, dán từ VietCell | Một phần | slide-content | Có chart.data, dữ liệu 10→20 ghi vào PPTX; chưa thấy bridge VietCell giữ dữ liệu. | crates/engine/src/cmd/insert/chart.rs | A13, P02 |
| 13 | SmartArt/Diagram | Có lõi | Chưa scenario riêng trong spec mới | Có insert.smartArt, chỉnh text/layout và round-trip trong test nguồn; phạm vi layout còn giới hạn. | crates/engine/src/cmd/insert.rs | A21; cần GUI |
| 14 | Icons, 3D Models, Stock images, Cameo | Một phần | Ảnh ghi không yêu cầu | Có icon vector tự dựng; stock/camera và 3D authoring đầy đủ chưa có. Cameo disabled. Nhóm này được ghi Không trong ảnh, không coi là lỗi scope. | crates/engine/src/cmd/insert.rs; crates/ui-egui/src/ribbon/slide_show.rs | A26 chỉ icon; chưa test GUI |
| 15 | Summary/Section/Slide Zoom | Có lõi | Chưa scenario riêng trong spec mới | Có insert.zoom cho ba loại và điều hướng; cần nghiệm thu trực tiếp presentation. | crates/engine/src/cmd/zoom.rs | Có command, chưa chạy GUI |
| 16 | Link, Action, Comment | Có lõi | Chưa bao phủ đủ trong spec mới | Có liên kết URL/slide và action; comment có thêm/trả lời/resolve. Không mở link mạng trong đợt audit. | crates/engine/src/cmd/insert/links.rs; crates/engine/src/cmd/review.rs | A15 chỉ chứng nhận comment |
| 17 | Video/audio máy, H.264/HEVC/VP9/AV1/Opus | Một phần | media | Có decoder/backend và import audio; đã test chèn WAV, chưa chứng nhận video từng codec hoặc phát ra thiết bị thật/PPTX playback round-trip. | crates/media/Cargo.toml; crates/engine/src/cmd/media.rs | A23; unit media riêng; cần media fixture thật |
| 18 | Screen Recording và Photo Album | Một phần | Ngoài/chưa nêu trong spec mới | Photo Album đã có code và dialog, khác chữ Chưa có trong ảnh. Screen Recording chưa có. | crates/engine/src/cmd/insert/album.rs; crates/ui-egui/src/dialogs/photo_album.rs | A25; chưa test GUI album |
| 19 | Draw và ink khi soạn/trình chiếu | Một phần | Chưa đặc tả riêng | Có draw tools, pen/highlighter và ink to shape; cần test chuột/bút thật, lưu nét và Undo. | crates/ui-egui/src/ribbon/draw.rs; crates/ui-egui/src/show.rs | Source; không chứng nhận chỉ từ tab |
| 20 | Themes, Variants, Slide Size, Background | Có lõi | slide-design | Có bộ theme, variants, kích thước và nền; cần kiểm 8 theme và mọi kiểu nền qua GUI. | crates/model/src/theme.rs; crates/ui-egui/src/ribbon/design.rs | A14, P04 theme Harbor sau lưu/mở |
| 21 | Transitions, Morph, timing, sound, advance | Có lõi | effects một phần | Có transition gallery, Morph, timing và sound. Smoke xác nhận Fade 500 ms; các kiểu khác có unit test, không suy toàn bộ GUI đã đạt. | crates/engine/src/cmd/transition.rs; crates/anim/src/transition_tests.rs | A16; unit anim |
| 22 | Animations vào/nhấn/ra/path và Animation Pane | Một phần | effects | Có animation engine, pane và motion path; số effect không phủ toàn bộ chuẩn tham chiếu. Smoke mới kiểm cấu hình Fade. | crates/engine/src/cmd/animation.rs; crates/ui-egui/src/ribbon/animations.rs | A17; unit anim |
| 23 | Slide Show từ đầu/hiện tại, Custom Show, Setup | Có lõi | presentation một phần | Có lệnh engine và show UI. CLI request không chứng minh fullscreen và phím điều hướng; để ca trình chiếu riêng ở đợt sau. | crates/engine/src/cmd/review.rs; crates/ui-egui/src/show.rs | Chưa nghiệm thu GUI lượt này |
| 24 | Presenter View và màn hình thứ hai | Một phần | presentation | Có current/next/notes/timer và cửa sổ Presenter. Chưa chứng nhận đặt đúng màn hình thứ hai; đoạn viewport chưa chỉ ra chọn monitor. | crates/ui-egui/src/show/presenter.rs; crates/ui-egui/src/presenter_tests.rs | Cần máy hai màn hình, không nằm trong 20 ca hôm nay |
| 25 | Rehearse timings và Record thuyết minh | Một phần | Chưa đặc tả đủ; record ngoài scope | Record tab hiện dùng rehearsal. Có timing, chưa có ghi âm thuyết minh thật. | crates/ui-egui/src/ribbon/slide_show.rs; crates/ui-egui/src/show.rs | Source; chưa test microphone |
| 26 | Present Online, Live Subtitles, Audience Q&A | Ngoài phạm vi | Ảnh ghi không yêu cầu | Không tìm thấy workflow sản phẩm tương ứng; ảnh ghi Không nên không đưa vào 20 ca. | crates/ui-egui/src/ribbon/slide_show.rs | Không chạy |
| 27 | Điều khiển điện thoại cùng Wi-Fi bằng QR | Chưa có | Chưa đặc tả mới | Kênh control/MCP developer không phải web remote QR có xác thực cho điện thoại. Chưa tìm thấy workflow đó. | crates/ui-egui/src/control.rs | Không có bằng chứng luồng QR/LAN |
| 28 | Chính tả tiếng Việt và Thesaurus | Một phần | Chưa đặc tả chuyên biệt | Có Hunspell/thesaurus nhưng không đóng gói từ điển Việt. Máy audit trả available:false cho vi-VN. | crates/engine/src/spell.rs; crates/engine/src/thesaurus.rs | A24 FAIL do thiếu dependency dữ liệu |
| 29 | Accessibility và AI Alt Text | Một phần | AI ngoài change hiện tại | Có checker và sửa Alt Text thủ công; chưa có AI sinh alt text. | crates/engine/src/cmd/review.rs; crates/ui-egui/src/dialogs/alt_text.rs | Source; AI chưa có |
| 30 | AI Translate và đặt Language | Một phần | AI ngoài change hiện tại | Có format.language; nút Translate bị disabled vì không kèm language model. | crates/ui-egui/src/ribbon/review.rs | Source enabled(false) |
| 31 | Comments trên slide/đối tượng | Có lõi | Chưa scenario riêng trong spec mới | comment.add nhận shape id hoặc tọa độ, có reply/resolve/delete. Cần test bám đúng đối tượng khi GUI chỉnh sửa. | crates/engine/src/cmd/review.rs | A15 |
| 32 | Compare | Có lõi | Chưa scenario riêng trong spec mới | Có compare/revisions/accept/reject và UI; so sánh bài không tương đương version history hoặc real-time collaboration. | crates/engine/src/cmd/review.rs; crates/ui-egui/src/ribbon/review.rs | Source; chưa smoke Compare |
| 33 | Normal, Outline, Sorter, Notes Page, Reading View | Có lõi | workspace; presentation một phần | Đã có command và UI view, cần kiểm chuyển chế độ và không sửa tài liệu. | crates/ui-egui/src/ribbon/view.rs | Source, cần GUI |
| 34 | Slide Master, Handout Master, Notes Master | Có lõi | slide-design một phần | Cả ba có view/lệnh và test nguồn, khác tài liệu gaps cũ; chưa nghiệm thu toàn bộ editor/PDF qua GUI. | crates/ui-egui/src/ribbon/view.rs; crates/ui-egui/src/ribbon/masters.rs; crates/engine/src/tests.rs | Test nguồn handout_master_view_edits_and_round_trips, notes_master_view_edits_and_saves |
| 35 | Ruler, Gridlines, Guides, Zoom | Có lõi | workspace một phần | Có điều khiển, grid options và zoom; cần kiểm trực tiếp snap/scale. | crates/ui-egui/src/ribbon/view.rs | Source; không tính render CLI là GUI zoom |
| 36 | Speaker notes và AI viết ghi chú | Một phần | presentation; AI ngoài change | Notes thủ công có và lưu được; chưa có sinh note bằng AI/voice type tích hợp. | crates/engine/src/cmd/slide.rs | A18 chỉ notes/hide model |
| 37 | Arrange: order, align, distribute, rotate, group | Có lõi | slide-content | Có nhóm/biến đổi, sắp lớp và căn/phân bố; smoke xác nhận rotate và group/ungroup. | crates/engine/src/cmd/arrange.rs | A10, A11 |
| 38 | Skip slide và đổi theme | Có lõi | slide-design; presentation | Có hidden và design.theme; cần kiểm trình chiếu bỏ qua slide ẩn. | crates/engine/src/cmd/slide.rs; crates/engine/src/cmd/design.rs | A18 model và A14; trình chiếu ẩn để đợt sau |
| 39 | Slide từ Markdown như Marp | Một phần | Chưa đặc tả riêng | Có nhập outline Markdown: heading→slide, bullet→nội dung; không phải đầy đủ syntax/theme/render Marp. | crates/engine/src/cmd/slide.rs | A22 |
| 40 | Share/cùng sửa, gộp slide, khóa/giao slide | Một phần | Cộng tác cloud ngoài change | Reuse file phục vụ gộp thủ công; chưa có realtime, khóa phân tán hoặc giao slide cho thành viên. | crates/engine/src/cmd/reuse.rs; crates/ui-egui/src/control.rs | A07 chỉ gộp, không chứng nhận cùng sửa |

Phân bố theo 40 nhóm: Một phần: 20, Chưa có: 3, Có lõi: 15, Phụ thuộc OS: 1, Ngoài phạm vi: 1. Không dùng các số này làm phần trăm sản phẩm hoàn tất.

## Kiểm tra tự động

CLI smoke: PASS: 29, FAIL: 1, EXPECTED_REJECTION: 2. A24 là cổng kiểm tra từ điển Việt chưa đạt. Hai EXPECTED_REJECTION xác nhận giới hạn ODP/MP4, không phải tính năng export đã làm.

CLI là binary nền đã build trước, cùng phiên bản engine; SHA-256 ghi trong smoke-results.json. Unit tests chạy source hiện tại được ghi riêng trong cargo-core-tests.log. Kết quả CLI không chứng nhận UI của executable desktop.

Cargo core exit: 101.

```text
test result: ok. 115 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.00s
test result: ok. 681 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 9.74s
test result: FAILED. 64 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.64s
```

Lỗi đã thấy: `golden_tests::a_save_writes_the_golden_package_bytes` thất bại (6334 byte so với 6334 byte, nội dung byte khác). Chưa chốt nguyên nhân; không tự bless golden, sửa implementation hoặc kết luận dữ liệu người dùng bị hỏng. Engine có một long soak được upstream ignore sẵn, không thay đổi ignore trong lượt này.

### Test bổ sung theo package

**deckcraft-media**, exit 0:

```text
test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 22 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.41s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

**deckcraft-pdf**, exit 0:

```text
test result: ok. 21 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.09s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

**deckcraft-pptx**, exit 0:

```text
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.65s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.06s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.04s
test result: ok. 166 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 17.79s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

**engine-integration**, exit 0:

```text
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.67s
```


Không chạy GUI tự động, IME OS thật, audio/video ra thiết bị, hai màn hình, máy in, benchmark hoặc tất cả test workspace. Theo điều chỉnh của người dùng, TEST_TAY_20.html chỉ gồm 20 ca MVP cơ bản. Bảng/biểu đồ, hiệu ứng, media, Presenter và các luồng khó được lùi sang đợt test sau; không đổi nhãn release MVP/Beta/GA của yêu cầu. Không sửa product code trong lượt audit.

Tổng các lượt Rust nêu trên: 1124 đạt, 1 lỗi, 1 ignore có sẵn. Không tính CLI smoke vào tổng Rust.
