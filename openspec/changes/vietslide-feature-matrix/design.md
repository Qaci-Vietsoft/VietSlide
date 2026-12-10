# Decisions

1. **Tách cột đối chiếu rõ ràng:** Mọi yêu cầu đều ánh xạ 1-1 với bảng đối chiếu gốc (hàng 4–43), giữ nguyên 2 cột riêng: **Tính năng ở Microsoft / Google** (tham chiếu nghiệp vụ) và **VietSlide** (phạm vi thực tế của sản phẩm, không dùng tên thương hiệu bên thứ ba trên UI).
2. **Quy ước mã (`Mã`):**
   - `C`: Có sẵn từ nền DeckCraft upstream.
   - `M`: VietSlide phát triển/bổ sung mới.
   - `C + M` / `C + V`: Nền upstream kết hợp mở rộng VietSlide hoặc Việt hóa/font tiếng Việt (134 chữ có dấu).
   - `C?`: Cần rà soát/kiểm chứng mức độ đáp ứng của upstream.
   - `Không`: Ngoài phạm vi VietSlide (không xây dựng, không tạo nút giả).
3. **Quy ước đợt (`Đợt`):**
   - `MVP`: Tính năng cốt lõi cần hoàn thiện và ổn định trước.
   - `Beta`: Tính năng mở rộng (AI trợ lý, nhúng font, điều khiển điện thoại LAN, Diagram, Zoom, Rehearse Timings, dán Chart từ VietCell, khóa theo slide L2).
   - `GA`: Tính năng giai đoạn hoàn thiện sau (Xuất video kèm thuyết minh, Screen Recording, Photo Album, ink khi soạn, ghi thuyết minh, Compare mở rộng, Marp Markdown, cùng sửa 1 slide realtime).
4. **Kiến trúc thực thi:** Giữ nguyên kiến trúc thuần Rust (`deckcraft-base`), không thêm Electron/webview/JS. Các tính năng AI đi qua bản nháp duyệt trước khi áp dụng (có Undo và neo UID/revision/slide). Các mục `Không` và `GA` chưa triển khai không được đánh dấu hoàn tất.

# Validation Boundaries

- Mỗi hàng `MVP` và `Beta` phải có bằng chứng kiểm thử tách biệt theo loại (`unit`, `control/CLI`, `GUI`, `device`).
- Các hạng mục phụ thuộc phần cứng (loa thật, 2 màn hình thật, micro thật, điện thoại thật cùng Wi-Fi) được ghi nhận riêng trạng thái nghiệm thu thiết bị.

# Full Comparison Matrix (Rows 4–43)

| Hàng | Tab | Tính năng ở Microsoft / Google | VietSlide | Mã | Đợt |
|---:|---|---|---|---|---|
| 4 | File | New (mẫu), Open, Save (pptx, odp, pdf, ảnh, video); Google: Download (pptx, odp, pdf, txt, jpg, png, svg) | pptx mặc định, ppt (mở), odp; xuất PDF, PNG/JPEG, handout; mẫu FPT (bảo vệ đồ án, thuyết trình môn học, báo cáo tuần) | C + M | MVP |
| 5 | File | Embed fonts | Nhúng font khi license cho phép | M | Beta |
| 6 | File | Export › Create a Video | Xuất video kèm thuyết minh | M | GA |
| 7 | File | Version history, Print (handout, notes) | Như §0; in có | M; C | MVP |
| 8 | Home | New Slide, Layout, Reset, Section | Có (11 layout, master) | C | MVP |
| 9 | Home | Reuse Slides; Google: Import slides | Chèn slide từ file khác: cách nhóm làm chung khi chưa có máy chủ (mỗi người một file rồi gộp) | C? | MVP |
| 10 | Home | Font, Paragraph, Drawing (shapes, arrange, quick styles), Editing | Có; theme font đủ 134 chữ có dấu | C + V | MVP |
| 11 | Home | Dictate | Hệ điều hành | M | Beta |
| 12 | Home | Designer; Google: Help me visualize (Gemini) | Gợi ý bố cục bằng AI | M | Beta |
| 13 | Home | Copilot | Plug-in AI: tạo bài từ dàn ý tiếng Việt; tạo slide từ báo cáo VietWord | M | MVP; Beta |
| 14 | Insert | Table, Pictures, Shapes, Text Box, WordArt, Header & Footer, Slide Number, Date & Time, Equation, Symbol | Có | C | MVP |
| 15 | Insert | Chart | Có, dữ liệu sửa được; dán từ VietCell giữ dữ liệu: Beta | C; M | MVP; Beta |
| 16 | Insert | SmartArt; Google: Diagram | Có trong upstream | C | Beta |
| 17 | Insert | Icons, 3D Models, Stock images, Cameo (camera) | Không | Không | — |
| 18 | Insert | Zoom (summary zoom, slide zoom) | Theo danh mục | C? | Beta |
| 19 | Insert | Link, Action, Comment | Có | C | MVP |
| 20 | Insert | Video, Audio; Google: Video (YouTube/Drive), Audio | Video, âm thanh từ máy (H.264, HEVC, VP9, AV1, Opus); không thêm YouTube/Drive | C | MVP |
| 21 | Insert | Screen Recording, Photo Album | Chưa có | M | GA |
| 22 | Draw | Bút, ink | Có bút khi trình chiếu; ink khi soạn: GA | C; M | MVP; GA |
| 23 | Design | Themes, Variants, Slide Size, Format Background | Có (8 theme) | C | MVP |
| 24 | Transitions | Chuyển cảnh, kể cả Morph; thời lượng, âm thanh, tự chuyển | Có | C | MVP |
| 25 | Animations | Hiệu ứng vào/nhấn/ra/đường đi, Animation Pane, Trigger, Timing, Animation Painter; Google: Motion | Có | C | MVP |
| 26 | Slide Show | From Beginning, From Current, Custom Show, Set Up, Hide Slide | Có | C | MVP |
| 27 | Slide Show | Presenter View (ghi chú, slide kế, đồng hồ) | Có, màn hình thứ hai | C | MVP |
| 28 | Slide Show | Rehearse Timings, Record | Diễn tập có ghi thời gian: Beta; ghi thuyết minh: GA | C; M | Beta; GA |
| 29 | Slide Show | Present Online, Live Subtitles; Google: Audience Q&A | Không (§0) | Không | — |
| 30 | Slide Show | Điều khiển bằng điện thoại (Microsoft, Google không có sẵn trong app) | App mở trang nhỏ trong cùng Wi-Fi, điện thoại quét QR để điều khiển và xem ghi chú; không cần cloud | M | Beta |
| 31 | Review | Spelling, Thesaurus | Chính tả tiếng Việt | M | MVP |
| 32 | Review | Accessibility, Alt Text | Alt text gợi ý bằng AI | M | Beta |
| 33 | Review | Translate, Language | AI; đặt ngôn ngữ | M; C | Beta; MVP |
| 34 | Review | Comments | Có, trên slide và trên đối tượng | M | MVP |
| 35 | Review | Compare | Theo danh mục | C? | GA |
| 36 | View | Normal, Outline, Slide Sorter, Notes Page, Reading View | Có | C | MVP |
| 37 | View | Slide Master, Handout Master, Notes Master | Có | C | MVP |
| 38 | View | Ruler, Gridlines, Guides, Zoom | Có | C | MVP |
| 39 | Google | Speaker notes + Voice type speaker notes | Ghi chú có; viết ghi chú bằng AI: Beta | C; M | MVP; Beta |
| 40 | Google | Arrange: Order, Align, Distribute, Rotate, Group | Có | C | MVP |
| 41 | Google | Slide › Skip slide, Change theme | Có | C | MVP |
| 42 | Khác | Slide từ Markdown (Marp) | Cho sinh viên IT | M | GA |
| 43 | Góc phải | Share, cùng sửa | S0/S1 + gộp slide: MVP; khóa theo slide (L2): Beta; giao slide cho thành viên: MVP; cùng sửa một slide: GA | M | MVP–GA |
