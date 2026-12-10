from pathlib import Path
from collections import Counter
import json, re, html

ROOT=Path('D:/VietSlide'); OUT=ROOT/'reports/feature-audit-2026-12-08'
# Có lõi = implementation found, not end-to-end GUI acceptance.
rows=[
('File mới/mẫu, mở/lưu, PPT/ODP, PDF/ảnh/handout','Một phần','file-io; workspace','Native/PPTX và PDF/PNG/JPEG/handout có lõi; PPT import có giới hạn. ODP không có. Save As đặt mặc định PPTX trong code, chưa nghiệm thu dialog GUI.','crates/engine/src/cmd/file.rs; crates/ui-egui/src/backstage.rs','A01, A02, A19, A20, N01, N02'),
('Nhúng font khi giấy phép cho phép','Một phần','Chưa đặc tả đầy đủ','Có đọc/giữ font nhúng khi round-trip; chưa tìm thấy luồng chọn font để nhúng mới và kiểm tra quyền embedding.','crates/engine/src/fonts.rs; crates/pptx/src/convert.rs','Cần integration embedded_fonts_round_trip và test UI bổ sung'),
('Xuất video kèm thuyết minh','Chưa có','Ngoài change hiện tại','MP4 bị từ chối; GIF hiện chỉ là khung theo slide, không tương đương video có thuyết minh.','crates/engine/src/cmd/file.rs','N02'),
('Version history và in handout/notes','Một phần','file-io một phần','Có recovery và in qua xuất PDF mở bằng PDF viewer; chưa có lịch sử snapshot phiên bản đầy đủ. Không gọi đây là in trực tiếp tới máy in.','crates/ui-egui/src/backstage/print.rs; crates/ui-egui/src/app/files.rs','A20; chưa test máy in thật'),
('New Slide, Layout, Reset, Section','Có lõi','slide-design','Có 11 layout trong fixture, lệnh slide và Section; các luồng cơ bản CLI đạt.','crates/engine/src/cmd/slide.rs','A03, A04, A05, A06'),
('Reuse/Import slide từ file khác','Có lõi','Chưa scenario riêng trong spec mới','Có reuseList/reuse, chuyển nội dung từ bài khác; cần test GUI chọn slide và formatting.','crates/engine/src/cmd/reuse.rs','A07'),
('Font, Paragraph, Drawing và bộ 134 chữ Việt','Một phần','slide-content','Có lõi định dạng và chữ Việt round-trip. Chưa xác nhận mọi theme font đủ 134 chữ; font pack chưa được cấp. IME hệ điều hành phải test tay.','crates/engine/src/cmd/format.rs; crates/fonts/build.rs','A08, P01'),
('Dictate qua hệ điều hành','Phụ thuộc OS','Chưa đặc tả','Chưa có luồng Dictate tích hợp trong Ribbon; có thể thử nhập giọng nói OS nhưng đó không chứng nhận tính năng app.','crates/ui-egui/src/ribbon/home.rs','Chưa chạy'),
('AI gợi ý bố cục','Một phần','AI ngoài change hiện tại','Có Design Ideas chạy luật offline, không phải model AI tạo bố cục theo yêu cầu mới.','crates/engine/src/cmd/ideas.rs; crates/ui-egui/src/panels/designer.rs','Có source, cần test GUI; không gọi AI'),
('AI tạo bài từ dàn ý Việt/VietWord','Chưa có','AI ngoài change hiện tại','Có CLI/MCP cho automation nhưng chưa thấy workflow AI người dùng cấu hình/preview/apply hoặc tích hợp VietWord.','crates/ui-egui/src/agents.rs','Chưa chạy; MCP không thay cho tính năng AI'),
('Table, Pictures, Shapes, Text Box, WordArt, Header/Footer','Một phần','slide-content; slide-design','Các thao tác lõi có; WordArt và các kiểu chữ nâng cao cần kiểm tra riêng, không đánh dấu cả nhóm hoàn tất.','crates/engine/src/cmd/insert.rs','A08, A09, A10, A12'),
('Chart chỉnh dữ liệu, dán từ VietCell','Một phần','slide-content','Có chart.data, dữ liệu 10→20 ghi vào PPTX; chưa thấy bridge VietCell giữ dữ liệu.','crates/engine/src/cmd/insert/chart.rs','A13, P02'),
('SmartArt/Diagram','Có lõi','Chưa scenario riêng trong spec mới','Có insert.smartArt, chỉnh text/layout và round-trip trong test nguồn; phạm vi layout còn giới hạn.','crates/engine/src/cmd/insert.rs','A21; cần GUI'),
('Icons, 3D Models, Stock images, Cameo','Một phần','Ảnh ghi không yêu cầu','Có icon vector tự dựng; stock/camera và 3D authoring đầy đủ chưa có. Cameo disabled. Nhóm này được ghi Không trong ảnh, không coi là lỗi scope.','crates/engine/src/cmd/insert.rs; crates/ui-egui/src/ribbon/slide_show.rs','A26 chỉ icon; chưa test GUI'),
('Summary/Section/Slide Zoom','Có lõi','Chưa scenario riêng trong spec mới','Có insert.zoom cho ba loại và điều hướng; cần nghiệm thu trực tiếp presentation.','crates/engine/src/cmd/zoom.rs','Có command, chưa chạy GUI'),
('Link, Action, Comment','Có lõi','Chưa bao phủ đủ trong spec mới','Có liên kết URL/slide và action; comment có thêm/trả lời/resolve. Không mở link mạng trong đợt audit.','crates/engine/src/cmd/insert/links.rs; crates/engine/src/cmd/review.rs','A15 chỉ chứng nhận comment'),
('Video/audio máy, H.264/HEVC/VP9/AV1/Opus','Một phần','media','Có decoder/backend và import audio; đã test chèn WAV, chưa chứng nhận video từng codec hoặc phát ra thiết bị thật/PPTX playback round-trip.','crates/media/Cargo.toml; crates/engine/src/cmd/media.rs','A23; unit media riêng; cần media fixture thật'),
('Screen Recording và Photo Album','Một phần','Ngoài/chưa nêu trong spec mới','Photo Album đã có code và dialog, khác chữ Chưa có trong ảnh. Screen Recording chưa có.','crates/engine/src/cmd/insert/album.rs; crates/ui-egui/src/dialogs/photo_album.rs','A25; chưa test GUI album'),
('Draw và ink khi soạn/trình chiếu','Một phần','Chưa đặc tả riêng','Có draw tools, pen/highlighter và ink to shape; cần test chuột/bút thật, lưu nét và Undo.','crates/ui-egui/src/ribbon/draw.rs; crates/ui-egui/src/show.rs','Source; không chứng nhận chỉ từ tab'),
('Themes, Variants, Slide Size, Background','Có lõi','slide-design','Có bộ theme, variants, kích thước và nền; cần kiểm 8 theme và mọi kiểu nền qua GUI.','crates/model/src/theme.rs; crates/ui-egui/src/ribbon/design.rs','A14, P04 theme Harbor sau lưu/mở'),
('Transitions, Morph, timing, sound, advance','Có lõi','effects một phần','Có transition gallery, Morph, timing và sound. Smoke xác nhận Fade 500 ms; các kiểu khác có unit test, không suy toàn bộ GUI đã đạt.','crates/engine/src/cmd/transition.rs; crates/anim/src/transition_tests.rs','A16; unit anim'),
('Animations vào/nhấn/ra/path và Animation Pane','Một phần','effects','Có animation engine, pane và motion path; số effect không phủ toàn bộ chuẩn tham chiếu. Smoke mới kiểm cấu hình Fade.','crates/engine/src/cmd/animation.rs; crates/ui-egui/src/ribbon/animations.rs','A17; unit anim'),
('Slide Show từ đầu/hiện tại, Custom Show, Setup','Có lõi','presentation một phần','Có lệnh engine và show UI. CLI request không chứng minh fullscreen và phím điều hướng; để ca trình chiếu riêng ở đợt sau.','crates/engine/src/cmd/review.rs; crates/ui-egui/src/show.rs','Chưa nghiệm thu GUI lượt này'),
('Presenter View và màn hình thứ hai','Một phần','presentation','Có current/next/notes/timer và cửa sổ Presenter. Chưa chứng nhận đặt đúng màn hình thứ hai; đoạn viewport chưa chỉ ra chọn monitor.','crates/ui-egui/src/show/presenter.rs; crates/ui-egui/src/presenter_tests.rs','Cần máy hai màn hình, không nằm trong 20 ca hôm nay'),
('Rehearse timings và Record thuyết minh','Một phần','Chưa đặc tả đủ; record ngoài scope','Record tab hiện dùng rehearsal. Có timing, chưa có ghi âm thuyết minh thật.','crates/ui-egui/src/ribbon/slide_show.rs; crates/ui-egui/src/show.rs','Source; chưa test microphone'),
('Present Online, Live Subtitles, Audience Q&A','Ngoài phạm vi','Ảnh ghi không yêu cầu','Không tìm thấy workflow sản phẩm tương ứng; ảnh ghi Không nên không đưa vào 20 ca.','crates/ui-egui/src/ribbon/slide_show.rs','Không chạy'),
('Điều khiển điện thoại cùng Wi-Fi bằng QR','Chưa có','Chưa đặc tả mới','Kênh control/MCP developer không phải web remote QR có xác thực cho điện thoại. Chưa tìm thấy workflow đó.','crates/ui-egui/src/control.rs','Không có bằng chứng luồng QR/LAN'),
('Chính tả tiếng Việt và Thesaurus','Một phần','Chưa đặc tả chuyên biệt','Có Hunspell/thesaurus nhưng không đóng gói từ điển Việt. Máy audit trả available:false cho vi-VN.','crates/engine/src/spell.rs; crates/engine/src/thesaurus.rs','A24 FAIL do thiếu dependency dữ liệu'),
('Accessibility và AI Alt Text','Một phần','AI ngoài change hiện tại','Có checker và sửa Alt Text thủ công; chưa có AI sinh alt text.','crates/engine/src/cmd/review.rs; crates/ui-egui/src/dialogs/alt_text.rs','Source; AI chưa có'),
('AI Translate và đặt Language','Một phần','AI ngoài change hiện tại','Có format.language; nút Translate bị disabled vì không kèm language model.','crates/ui-egui/src/ribbon/review.rs','Source enabled(false)'),
('Comments trên slide/đối tượng','Có lõi','Chưa scenario riêng trong spec mới','comment.add nhận shape id hoặc tọa độ, có reply/resolve/delete. Cần test bám đúng đối tượng khi GUI chỉnh sửa.','crates/engine/src/cmd/review.rs','A15'),
('Compare','Có lõi','Chưa scenario riêng trong spec mới','Có compare/revisions/accept/reject và UI; so sánh bài không tương đương version history hoặc real-time collaboration.','crates/engine/src/cmd/review.rs; crates/ui-egui/src/ribbon/review.rs','Source; chưa smoke Compare'),
('Normal, Outline, Sorter, Notes Page, Reading View','Có lõi','workspace; presentation một phần','Đã có command và UI view, cần kiểm chuyển chế độ và không sửa tài liệu.','crates/ui-egui/src/ribbon/view.rs','Source, cần GUI'),
('Slide Master, Handout Master, Notes Master','Có lõi','slide-design một phần','Cả ba có view/lệnh và test nguồn, khác tài liệu gaps cũ; chưa nghiệm thu toàn bộ editor/PDF qua GUI.','crates/ui-egui/src/ribbon/view.rs; crates/ui-egui/src/ribbon/masters.rs; crates/engine/src/tests.rs','Test nguồn handout_master_view_edits_and_round_trips, notes_master_view_edits_and_saves'),
('Ruler, Gridlines, Guides, Zoom','Có lõi','workspace một phần','Có điều khiển, grid options và zoom; cần kiểm trực tiếp snap/scale.','crates/ui-egui/src/ribbon/view.rs','Source; không tính render CLI là GUI zoom'),
('Speaker notes và AI viết ghi chú','Một phần','presentation; AI ngoài change','Notes thủ công có và lưu được; chưa có sinh note bằng AI/voice type tích hợp.','crates/engine/src/cmd/slide.rs','A18 chỉ notes/hide model'),
('Arrange: order, align, distribute, rotate, group','Có lõi','slide-content','Có nhóm/biến đổi, sắp lớp và căn/phân bố; smoke xác nhận rotate và group/ungroup.','crates/engine/src/cmd/arrange.rs','A10, A11'),
('Skip slide và đổi theme','Có lõi','slide-design; presentation','Có hidden và design.theme; cần kiểm trình chiếu bỏ qua slide ẩn.','crates/engine/src/cmd/slide.rs; crates/engine/src/cmd/design.rs','A18 model và A14; trình chiếu ẩn để đợt sau'),
('Slide từ Markdown như Marp','Một phần','Chưa đặc tả riêng','Có nhập outline Markdown: heading→slide, bullet→nội dung; không phải đầy đủ syntax/theme/render Marp.','crates/engine/src/cmd/slide.rs','A22'),
('Share/cùng sửa, gộp slide, khóa/giao slide','Một phần','Cộng tác cloud ngoài change','Reuse file phục vụ gộp thủ công; chưa có realtime, khóa phân tán hoặc giao slide cho thành viên.','crates/engine/src/cmd/reuse.rs; crates/ui-egui/src/control.rs','A07 chỉ gộp, không chứng nhận cùng sửa'),
]
manual_previous=[
('Tạo bài trống','File → New → Blank Presentation.','Có một slide, canvas và thumbnail tương ứng; không crash.'),
('Tạo bài từ mẫu','File → New → chọn Briefing.','Có 5 slide của mẫu; sửa bài mới không thay mẫu gốc.'),
('Thêm slide','Home → New Slide → Title and Content.','Tăng một slide đúng layout; thumbnail/slide đang chọn khớp nhau.'),
('Đổi layout giữ nội dung','Nhập tiêu đề và nội dung; Home → Layout → Title Only.','Chữ đã nhập vẫn còn, kể cả nội dung không khớp placeholder mới; Ctrl+Z khôi phục.'),
('Reset placeholder','Ở slide Title, kéo ô tiêu đề lệch vị trí; Home → Reset.','Ô về vị trí layout, chữ còn nguyên; Ctrl+Z khôi phục lần Reset.'),
('Tạo Section','Home → Section → Add Section; đặt tên “Phần 1”.','Hiện tên Section, slide vẫn đủ và thứ tự không đổi.'),
('Reuse slide','Home → New Slide/menu → Reuse Slides; mở roundtrip.pptx trong thư mục audit và chọn một slide.','Thêm đúng một slide đã chọn; chữ/ảnh có thể sửa, file nguồn không đổi. Nếu không tìm thấy đường GUI thì ghi Bị chặn.'),
('Chữ Việt và định dạng','Insert → Text Box; gõ “Bài thuyết trình tiếng Việt”; chọn từ “tiếng Việt”, bật Bold/Italic.','Dấu không mất/nhân đôi; chỉ vùng chọn đổi kiểu; Ctrl+Z/Ctrl+Y đúng. Dùng bộ gõ thực, không chỉ paste.'),
('Chèn ảnh','Insert → Picture → sample-picture.png; kéo ảnh.','Ảnh hiển thị và di chuyển được, không mất khi đổi slide rồi quay lại.'),
('Chèn và xoay hình','Insert → Shapes → Rectangle; kéo đổi kích thước và xoay.','Hình thay đổi đúng con trỏ; chọn lại vẫn đúng vị trí, Ctrl+Z phục hồi.'),
('Nhóm đối tượng','Chọn hai hình bằng Ctrl; Arrange → Group; di chuyển rồi Ungroup.','Hai hình đi cùng nhau khi nhóm; bỏ nhóm giữ vị trí hiển thị.'),
('Bảng chỉnh sửa được','Insert → Table 2×2; nhập “Ô tiếng Việt”; thêm một hàng.','Có 3 hàng, nội dung ô cũ còn nguyên, không biến thành ảnh.'),
('Sửa dữ liệu biểu đồ','Insert → Chart → Column; Edit Data, đổi một giá trị 10 thành 20.','Cột thay đổi theo 20; mở Edit Data lại vẫn là 20; không chỉ đổi nhãn.'),
('Áp dụng theme','Design → Themes → Harbor.','Màu/font liên kết theme cập nhật; không mất chữ/ảnh; Undo khôi phục.'),
('Comment và reply','Review → New Comment; ghi “Cần sửa”; reply “Đã xem”; Resolve.','Thread có đủ hai nội dung và chuyển trạng thái resolved, không chèn comment vào chữ slide.'),
('Chuyển cảnh Fade','Chọn slide 2; Transitions → Fade, Duration 0,5 giây; Preview.','Có chuyển cảnh nhìn thấy; không chỉ thay tên trong ô chọn.'),
('Hoạt ảnh Fade','Chọn một hình; Animations → Fade, On Click; chạy Preview/trình chiếu.','Hình xuất hiện theo trigger và thời lượng; thoát rồi chạy lại không giữ trạng thái cuối của lần trước.'),
('Trình chiếu và slide ẩn','Chuẩn bị 3 slide; ẩn slide 2; Slide Show → From Beginning; Next rồi Escape.','Chuyển 1→3, không qua slide 2; Escape về editor, nội dung không đổi. Không yêu cầu màn hình phụ hôm nay.'),
('Lưu/mở lại PPTX','File → Save As → chọn .pptx, tên test-tay.pptx trong thư mục audit; đóng bài rồi mở lại.','Slide, chữ Việt, ảnh và kiểu chữ cơ bản giữ nguyên. Nếu có prompt chưa hỗ trợ thì ghi rõ, không bấm ghi đè file nguồn.'),
('Xuất PDF','File → Export → PDF bài test; mở PDF bằng trình xem.','PDF mở được, thứ tự/trang đúng lựa chọn export, chữ Việt nhìn đúng và tìm/copy được; đây không chứng nhận artwork vector.'),
]
manual=[
('Tạo bài trống','File → New → Blank Presentation.','Có một slide và thumbnail tương ứng, canvas sử dụng được.'),
('Tạo bài từ mẫu','File → New → chọn Briefing; sau khi kiểm tra, tạo lại bài trống để test các ca tiếp.','Mẫu tạo được bài 5 slide độc lập, không sửa mẫu gốc.'),
('Thêm slide','Home → New Slide → Title and Content.','Thêm đúng một slide, chọn được slide mới.'),
('Nhân bản slide','Nhập tiêu đề “Trang thử”; chọn thumbnail rồi dùng Duplicate Slide trong menu chuột phải hoặc Home.','Có bản sao cùng nội dung; sửa bản sao không làm đổi bản gốc.'),
('Xóa slide','Chọn bản sao vừa tạo và dùng Delete Slide.','Chỉ slide được chọn bị xóa; các slide còn lại giữ nội dung.'),
('Đổi thứ tự slide','Tạo đủ 3 slide, đặt tiêu đề A/B/C; kéo thumbnail C lên trước B.','Thumbnail và canvas phản ánh thứ tự A/C/B.'),
('Đổi layout','Chọn slide có tiêu đề và nội dung; Home → Layout → Title Only.','Layout đổi, nội dung đã nhập không mất; Ctrl+Z khôi phục.'),
('Gõ tiếng Việt','Insert → Text Box; dùng bộ gõ gõ “Bài thuyết trình tiếng Việt”, xóa rồi nhập lại một từ.','Dấu và caret đúng, không nhân đôi ký tự hoặc mất phần chữ khác.'),
('Định dạng chữ','Chọn từ “tiếng Việt”; đổi cỡ chữ, Bold và Italic trên Home.','Chỉ vùng chọn đổi định dạng; các từ còn lại giữ kiểu.'),
('Chèn ảnh','Insert → Picture → chọn sample-picture.png ở cùng thư mục checklist.','Ảnh hiện đúng, đổi slide rồi quay lại vẫn còn.'),
('Chèn hình','Insert → Shapes → Rectangle; vẽ một hình trên slide.','Hình được tạo, chọn lại được, không thay đối tượng khác.'),
('Di chuyển đối tượng','Chọn hình vừa tạo và kéo sang phải.','Hình đi theo con trỏ, thả chuột giữ vị trí mới; đổi slide rồi quay lại vẫn đúng.'),
('Đổi kích thước','Chọn hình hoặc ảnh, kéo tay nắm ở góc.','Kích thước thay đổi, khung chọn khớp đối tượng, không biến mất.'),
('Đổi màu hình','Chọn hình; Shape Format hoặc Home → Shape Fill; chọn màu đỏ.','Hình được tô đỏ; chữ, ảnh và hình khác không bị đổi màu theo.'),
('Undo và Redo','Sau lần đổi màu, Ctrl+Z rồi Ctrl+Y.','Undo trả màu cũ; Redo trả màu đỏ, không tạo đối tượng trùng.'),
('Áp dụng theme','Design → Themes → Harbor.','Thiết kế theo theme cập nhật; nội dung chữ/ảnh giữ nguyên. Font thiếu hoặc thay thế thì ghi lại.'),
('Ghi chú slide','Mở Notes bên dưới slide; nhập “Ghi chú riêng của trang A”; chuyển slide rồi quay lại.','Ghi chú nằm ở đúng slide, không trở thành chữ trên canvas.'),
('Lưu PPTX','File → Save As → chọn .pptx; lưu tên mvp-co-ban.pptx trong thư mục audit.','Có file PPTX được tạo, ứng dụng báo lưu thành công; không ghi đè file làm việc khác.'),
('Mở lại PPTX','Đóng bài vừa lưu rồi File → Open → mvp-co-ban.pptx.','Thứ tự slide, chữ Việt, định dạng cơ bản, ảnh, hình và ghi chú giữ nguyên.'),
('Xuất PDF','File → Export → PDF; mở file xuất bằng trình xem PDF.','PDF mở được, trang đúng lựa chọn xuất, chữ Việt nhìn đúng và copy/tìm được. Không cần kiểm artwork vector hôm nay.'),
]
assert len(rows)==40 and len(manual)==20
smoke=json.loads((OUT/'smoke-results.json').read_text(encoding='utf8'))
counts=Counter(r[1] for r in rows);sc=Counter(x['status'] for x in smoke['results'])
intro='''# Rà soát tính năng VietSlide — 08/12/2026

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
'''
def clean(s):return s.replace('|','/').replace('\n',' ')
for i,row in enumerate(rows,1):intro+='| '+str(i)+' | '+' | '.join(clean(x) for x in row)+' |\n'
intro+='\nPhân bố theo 40 nhóm: '+', '.join(f'{k}: {v}' for k,v in counts.items())+'. Không dùng các số này làm phần trăm sản phẩm hoàn tất.\n'
intro+='\n## Kiểm tra tự động\n\n'
intro+='CLI smoke: '+', '.join(f'{k}: {v}' for k,v in sc.items())+'. A24 là cổng kiểm tra từ điển Việt chưa đạt. Hai EXPECTED_REJECTION xác nhận giới hạn ODP/MP4, không phải tính năng export đã làm.\n\n'
intro+='CLI là binary nền đã build trước, cùng phiên bản engine; SHA-256 ghi trong smoke-results.json. Unit tests chạy source hiện tại được ghi riêng trong cargo-core-tests.log. Kết quả CLI không chứng nhận UI của executable desktop.\n'
log=OUT/'cargo-core-tests.log';exitfile=OUT/'cargo-core-exit.txt'
if exitfile.exists():
    text=log.read_text(encoding='utf8',errors='replace')
    intro+='\nCargo core exit: '+exitfile.read_text().strip()+'.\n\n```text\n'+'\n'.join(re.findall(r'test result:.*',text))+'\n```\n'
else:intro+='\nCargo core đang chạy; chưa đưa vào số đạt.\n'
intro+='\nLỗi đã thấy: `golden_tests::a_save_writes_the_golden_package_bytes` thất bại (6334 byte so với 6334 byte, nội dung byte khác). Chưa chốt nguyên nhân; không tự bless golden, sửa implementation hoặc kết luận dữ liệu người dùng bị hỏng. Engine có một long soak được upstream ignore sẵn, không thay đổi ignore trong lượt này.\n'
intro+='\n### Test bổ sung theo package\n\n'
for tag in ['deckcraft-media','deckcraft-pdf','deckcraft-pptx','engine-integration']:
    ef=OUT/(tag+'-exit.txt');lf=OUT/(tag+'-tests.log')
    if ef.exists():
        txt=lf.read_text(encoding='utf8',errors='replace')
        intro+=f'**{tag}**, exit {ef.read_text().strip()}:\n\n```text\n'+'\n'.join(re.findall(r'test result:.*',txt))+'\n```\n\n'
    else:intro+=f'{tag}: chưa có kết quả hoàn tất.\n\n'
intro+='\nKhông chạy GUI tự động, IME OS thật, audio/video ra thiết bị, hai màn hình, máy in, benchmark hoặc tất cả test workspace. Theo điều chỉnh của người dùng, TEST_TAY_20.html chỉ gồm 20 ca MVP cơ bản. Bảng/biểu đồ, hiệu ứng, media, Presenter và các luồng khó được lùi sang đợt test sau; không đổi nhãn release MVP/Beta/GA của yêu cầu. Không sửa product code trong lượt audit.\n'
totals={'passed':0,'failed':0,'ignored':0}; test_runs=[]
for logfile in ['cargo-core-tests.log','deckcraft-media-tests.log','deckcraft-pdf-tests.log','deckcraft-pptx-tests.log','engine-integration-tests.log']:
    p=OUT/logfile
    if not p.exists():continue
    for match in re.finditer(r'test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored;',p.read_text(encoding='utf8',errors='replace')):
        values=dict(zip(totals,map(int,match.groups())))
        for k,v in values.items():totals[k]+=v
        test_runs.append({'log':logfile,**values})
intro+='\nTổng các lượt Rust nêu trên: '+str(totals['passed'])+' đạt, '+str(totals['failed'])+' lỗi, '+str(totals['ignored'])+' ignore có sẵn. Không tính CLI smoke vào tổng Rust.\n'
(OUT/'test-summary.json').write_text(json.dumps({'rust_totals':totals,'runs':test_runs,'smoke_totals':dict(sc),'manual_count':20,'manual_status':'Not executed by agent'},ensure_ascii=False,indent=2),encoding='utf8')
(OUT/'RA_SOAT_TINH_NANG.md').write_text(intro,encoding='utf8')
(OUT/'feature-matrix.json').write_text(json.dumps([dict(id=i+1,request=r[0],status=r[1],spec=r[2],finding=r[3],source=r[4],evidence=r[5]) for i,r in enumerate(rows)],ensure_ascii=False,indent=2),encoding='utf8')
for row in rows:
    for path in row[4].split('; '):assert (ROOT/'deckcraft-base'/path).is_file(),path
md='# 20 ca test tay MVP cơ bản VietSlide\n\nMở `D:/VietSlide/dist/VietSlide.exe`. Ảnh sample-picture.png ở cùng thư mục checklist. Làm theo thứ tự trên một bài thử riêng. Bảng/biểu đồ, hiệu ứng, media, Presenter và các luồng khó để đợt sau; không đổi nhãn release của yêu cầu. Mọi kết quả bắt đầu Chưa test; kết quả code không thay cho GUI PASS.\n\n'
cards=[]
for i,(title,steps,expected) in enumerate(manual,1):
    ident=f'M{i:02}'
    md+=f'## {ident}. {title}\n\n- Thao tác: {steps}\n- Mong đợi: {expected}\n- Kết quả: Chưa test\n- Lỗi/ảnh: \n\n'
    cards.append(f'<article id="{ident}"><h2>{ident}. {html.escape(title)}</h2><p><b>Thao tác:</b> {html.escape(steps)}</p><p><b>Mong đợi:</b> {html.escape(expected)}</p><label>Kết quả <select data-id="{ident}"><option>Chưa test</option><option>Đạt</option><option>Lỗi</option><option>Bị chặn</option></select></label><label>Ghi chú / tên ảnh lỗi<textarea data-note="{ident}" rows="2"></textarea></label></article>')
(OUT/'TEST_TAY_20.md').write_text(md,encoding='utf8')
page='''<!doctype html><html lang="vi"><meta charset="utf-8"><title>VietSlide — 20 ca test tay</title><style>
body{max-width:920px;margin:32px auto;padding:0 20px;font:16px/1.5 system-ui;color:#182335;background:#f5f7fb}h1{font-size:28px}article{background:white;padding:20px;border:1px solid #d8deea;border-radius:10px;margin:16px 0;break-inside:avoid}h2{font-size:20px;margin:0 0 12px}label{display:block;margin-top:12px}select,textarea{font:inherit;padding:8px;border:1px solid #9caabd;border-radius:4px}textarea{display:block;width:96%}button{padding:10px 14px;font:inherit;cursor:pointer}header{position:sticky;top:0;background:#f5f7fb;padding:12px 0;border-bottom:1px solid #ddd}code{overflow-wrap:anywhere}@media print{header{position:static}button{display:none}body{background:white;margin:0}article{border-radius:0}textarea{height:40px}}
</style><h1>VietSlide — 20 ca MVP cơ bản</h1><p>Ngày 08/12/2026. Mở <code>D:\\VietSlide\\dist\\VietSlide.exe</code>. Dùng bài thử riêng, không ghi đè tài liệu của bạn.</p><p>Ảnh sample-picture.png nằm cùng thư mục này. Làm lần lượt trên bài thử riêng; ca M18 lưu file để M19 mở lại. Các mục đều bắt đầu Chưa test; kết quả tự động không đánh dấu hộ bạn. Để bảng/biểu đồ, hiệu ứng, media, Presenter và các luồng khó sang đợt sau. Đây là thứ tự test, không đổi nhãn MVP/Beta/GA. Bấm Tải kết quả JSON để giữ kết quả trước khi đóng trang; trình duyệt có thể không lưu dữ liệu trang file.</p><header><strong id="progress">0/20 đã ghi kết quả</strong> <button id="download">Tải kết quả JSON</button> <button onclick="window.print()">In checklist</button></header>'''+''.join(cards)+'''
<script>
const key='vietslide-manual-mvp-basic-v2-2026-12-08';
let saved={};try{saved=JSON.parse(localStorage.getItem(key)||'{}')}catch(e){}
const selects=[...document.querySelectorAll('[data-id]')];
const notes=[...document.querySelectorAll('[data-note]')];
for(const el of selects)el.value=saved[el.dataset.id]?.result||'Chưa test';
for(const el of notes)el.value=saved[el.dataset.note]?.note||'';
function collect(){return Object.fromEntries(selects.map(el=>[el.dataset.id,{result:el.value,note:notes.find(n=>n.dataset.note===el.dataset.id).value}]))}
function update(){const data=collect();try{localStorage.setItem(key,JSON.stringify(data))}catch(e){}document.getElementById('progress').textContent=selects.filter(e=>e.value!=='Chưa test').length+'/20 đã ghi kết quả'}
for(const el of [...selects,...notes])el.addEventListener('input',update);
document.getElementById('download').onclick=()=>{const blob=new Blob([JSON.stringify({date:'2026-12-08',build:'VietSlide 0.20.0',tests:collect()},null,2)],{type:'application/json'});const url=URL.createObjectURL(blob);const a=document.createElement('a');a.href=url;a.download='VietSlide-test-tay-20.json';a.click();setTimeout(()=>URL.revokeObjectURL(url),1000)};
update();
</script></html>'''
(OUT/'TEST_TAY_20.html').write_text(page,encoding='utf8')
assert page.count('<article id=')==20 and page.count('data-id=')==20
print(json.dumps({'matrix':len(rows),'manual_cases':len(manual),'status_counts':dict(counts),'smoke_counts':dict(sc)},ensure_ascii=False))
