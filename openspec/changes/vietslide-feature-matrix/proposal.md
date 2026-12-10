# Why

Chuẩn hóa lại toàn bộ đặc tả tính năng VietSlide theo đúng bảng đối chiếu 40 hàng (hàng 4–43), tách rõ **Tính năng ở Microsoft / Google** và **Phạm vi triển khai của VietSlide** kèm **Mã phân loại** (`C`, `M`, `C + M`, `C + V`, `C?`, `Không`) và **Đợt phát hành** (`MVP`, `Beta`, `GA`, `—`).

# What Changes

Tạo đặc tả đầy đủ cho 40 nhóm tính năng (từ hàng 4 đến hàng 43) thuộc các nhóm tab:
- **File (4–7):** Định dạng lưu/xuất & mẫu FPT, Nhúng font, Xuất video kèm thuyết minh (GA), Lịch sử phiên bản & In.
- **Home (8–13):** Slide/Layout/Section, Reuse Slides, Font/Paragraph/Drawing/Editing (134 chữ có dấu), Dictate (OS), Designer (AI bố cục), Copilot (AI dàn ý & báo cáo VietWord/DOCX).
- **Insert (14–21):** Bảng/Ảnh/Hình/WordArt/Header-Footer/Equation/Symbol, Chart (+ dán VietCell Beta), Diagram (upstream), Icons/3D/Stock/Cameo (Không), Zoom, Link/Action/Comment, Video/Audio cục bộ, Screen Recording & Photo Album (GA).
- **Draw (22), Design (23), Transitions (24), Animations (25):** Bút trình chiếu & ink khi soạn (GA), 8 Theme/Variants/Size/Background, Transitions (gồm Morph), Animations (vào/nhấn/ra/đường đi, Pane, Trigger, Timing, Painter).
- **Slide Show (26–30):** From Beginning/Current/Custom Show/Set Up/Hide Slide, Presenter View (màn hình thứ hai), Rehearse Timings (Beta) & Record thuyết minh (GA), Present Online/Live Subtitles/Audience Q&A (Không), Điều khiển bằng điện thoại qua QR LAN (Beta).
- **Review (31–35):** Spelling/Thesaurus tiếng Việt, Accessibility & Alt Text gợi ý AI, Translate AI & đặt ngôn ngữ, Comments, Compare (GA).
- **View (36–38), Google (39–41), Khác (42), Góc phải (43):** Các chế độ xem, Masters, Ruler/Gridlines/Guides/Zoom, Speaker notes + AI viết ghi chú, Arrange, Skip slide/Change theme, Slide từ Markdown/Marp (GA), Share & cùng sửa (MVP–GA).

# Impact

- Nguồn sản phẩm: `D:\VietSlide\deckcraft-base` (Rust native `egui`/`eframe` trên nền DeckCraft).
- Chỉ tạo tài liệu quy hoạch OpenSpec, không sửa code sản phẩm trong bước này.
- Phân tách rõ ranh giới giữa tính năng đã có trong upstream (`C`), tính năng VietSlide tự phát triển (`M`), tính năng không làm (`Không`), và lộ trình `MVP` / `Beta` / `GA`.
