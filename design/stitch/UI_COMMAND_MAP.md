# VietSlide — Bảng Ánh Xạ Tính Năng → Giao Diện → Command (`UI_COMMAND_MAP.md`)

> Bảng dưới là snapshot 11/12. Đối chiếu source/UI gọn mới nhất ngày 12/12 nằm tại [UI_COVERAGE_2026-12-12.md](../../docs/ui-redesign-stitch/UI_COVERAGE_2026-12-12.md) và `reports/system-ui-audit-2026-12-11/ui-source-coverage.json`. Không dùng snapshot này làm bằng chứng nghiệm thu bản UI mới.

- **Cập nhật theo review Codex (`CODEX_REVIEW_2026-12-11.md`)**: 11/12/2026.
- **Nguồn trích xuất trực tiếp**: `D:/VietSlide/design/stitch/command_inventory.json` (trích tự động từ `crates/engine/src/cmd/*.rs`, `crates/ui-egui/src/app/catalog.rs`, `crates/ui-egui/src/ribbon/*.rs`).
- **Tổng số command trích xuất được**: **339 engine commands** (`cmd!`), **59 UI catalog commands** (`catalog.rs`), **129 command ID tham chiếu trực tiếp trong Ribbon** (`ribbon/*.rs`).
- **Trạng thái đối chiếu**: **Đã lập map đối chiếu theo ID/params thật từ source; chưa kết luận phủ 100% và chưa nghiệm thu UI mới** (chưa triển khai Giai đoạn B, không chạy test tự động).

---

## 1. Bảng Đối Chiếu Luồng Chính (4 cột trạng thái tách biệt)

| STT | Tính năng | Đường truy cập UI (Tab/Pane/Dialog) | Command ID thật & Params | Source | Engine | Mockup Stitch | Nối UI hiện có | Nghiệm thu |
|---|---|---|---|---|---|---|---|---|
| 1 | Tạo bài mới / Mẫu FPT | Backstage → Trang chủ / Mới; Chèn → Mẫu FPT | `file.new` `{theme?, template?, size?, blank?}` / `file.fptTemplate` `{kind}` | `file.rs / assistant.rs` | Có | Có (`04_backstage_file.png`) | Có (`backstage/files.rs`, `ribbon/insert.rs`) | Chưa nghiệm thu UI mới |
| 2 | Mở / Lưu / Lưu thành PPTX | Backstage → Mở / Lưu; QAT | `file.open` `{path}` / `file.save` `{path?}` / `file.saveAs` `{path}` | `file.rs` | Có | Có (`04_backstage_file.png`, `01_editor_light.png`) | Có (`backstage/files.rs`, `qat.rs`) | Chưa nghiệm thu UI mới |
| 3 | Xuất PDF / PNG / JPEG / Handout | Backstage → Xuất (`dialogs/export.rs`, giữ host Save As) | `file.export` `{path, format, layout?, ...}` | `file.rs` | Có | Có (`04_backstage_file.png`) | Có (`dialogs/export.rs`) | Chưa nghiệm thu UI mới |
| 4 | Xuất Video MP4 (không FFmpeg) | Backstage → Xuất; Trình chiếu / Ghi hình (Disabled) | `file.exportVideo` (trả lỗi chưa hỗ trợ) | `assistant.rs` | Chưa hỗ trợ | Có (trạng thái Disabled ở `04_backstage_file.png`) | Disabled (`ribbon/slide_show.rs`) | Chưa hỗ trợ |
| 5 | Nhúng phông chữ vào PPTX | Backstage → Thông tin | `font.embed` `{...}` | `font_embedding.rs` | Có | Đặc tả trong `04_backstage_file.png` | Có (`backstage/info.rs`) | Chưa nghiệm thu UI mới |
| 6 | Định dạng phông chữ & Thêm phông chữ… (TTF/OTF) | Trang đầu → Phông chữ → Hộp thoại Font (`dialogs/font.rs`) | `format.font` `{family?, size?, ...}` + `app.dialog` `{"id":"font"}` | `format.rs / catalog.rs` | Có | Có (`05_insert_smartart_font.png`) | Có (`ribbon/home.rs`, `dialogs/font.rs`) | Chưa nghiệm thu UI mới |
| 7 | Chèn Hình / Hộp chữ / WordArt / Ảnh / Bảng | Tab Chèn (`ribbon/insert.rs`) | `shape.insert`, `insert.textBox`, `insert.wordArt`, `insert.picture`, `insert.table` | `shape.rs / insert.rs / table.rs` | Có | Có (`05_insert_smartart_font.png`) | Có (`ribbon/insert.rs`) | Chưa nghiệm thu UI mới |
| 8 | Chèn & Sửa Sơ đồ (SmartArt) | Chèn → Sơ đồ; Tab ngữ cảnh Thiết kế sơ đồ; Pane SmartArt | `insert.smartArt`, `smartart.*` (xem Phụ lục A) | `smartart.rs` | Có | Có (`05_insert_smartart_font.png`) | Có (`ribbon/smartart.rs`, `panels/smartart.rs`) | Chưa nghiệm thu UI mới |
| 9 | Chèn Biểu đồ & Dán từ Excel/VietCell | Chèn → Biểu đồ; Tab ngữ cảnh Thiết kế biểu đồ (`ribbon/chart.rs`) | `insert.chart`, `chart.type`, `chart.data`, `chart.pasteTsv` | `insert.rs / assistant.rs` | Có | Đặc tả layout (chưa có screen riêng cho Chart) | Có (`ribbon/chart.rs`, `dialogs/chart_data.rs`) | Chưa nghiệm thu UI mới |
| 10 | Sắp xếp & Nhóm đối tượng | Trang đầu / Tab ngữ cảnh → Sắp xếp (`ribbon/arrange.rs`) | `arrange.group`, `arrange.ungroup`, `arrange.bringFront`, `arrange.sendBack`, `arrange.align`, `arrange.distribute` | `arrange.rs` | Có | Có (`01_editor_light.png`) | Có (`ribbon/arrange.rs`) | Chưa nghiệm thu UI mới |
| 11 | Siêu liên kết (Hyperlink) | Chèn → Liên kết; Menu chuột phải (`dialogs/hyperlink.rs`) | `insert.hyperlink` / `app.dialog` `{"id":"hyperlink"}` | `insert.rs / catalog.rs` | Có | Đặc tả trong `UI_COMMAND_MAP.md` | Có (`ribbon/insert.rs`, `canvas/context_menu.rs`) | Chưa nghiệm thu UI mới |
| 12 | Bình luận trên đối tượng vs Ghi chú diễn giả | Tab Xem lại → Bình luận (pane phải); Status bar → Ghi chú (ngăn đáy) | `comment.add/reply/resolve/delete`, `view.pane` `{"pane":"comments"}`, `view.notes` | `review.rs / commands.rs` | Có | Có (`03_review_comments_ai.png`, `02_editor_dark.png`) | Có (`panels/comments.rs`, `panels/notes.rs`) | Chưa nghiệm thu UI mới |
| 13 | Trợ lý AI (Ollama / Gemini + đồng ý API ngoài) | Trang đầu / Xem lại → Trợ lý AI (`assistant.rs`) | `ai.draft`, `ai.apply`, `ai.context` + `app.dialog` `{"id":"assistant"}` | `assistant.rs` | Có | Có (`03_review_comments_ai.png`) | Có (`crates/ui-egui/src/assistant.rs`) | Chưa nghiệm thu UI mới |
| 14 | Trình chiếu & Dạng xem diễn giả (2 cửa sổ / 1 màn hình) | Tab Trình chiếu (`ribbon/slide_show.rs`) | `show.start`, `show.fromCurrent`, `show.presenter`, `show.start` `{"presenter":true}`, `show.start` `{"rehearse":true}` | `commands.rs` | Có | Có (`06_presenter_view_dark.png`) | Có (`ribbon/slide_show.rs`, `show/presenter.rs`) | Chưa nghiệm thu UI mới |
| 15 | Chế độ Bản cái (Slide / Handout / Notes Master) | Tab Hiển thị → Bản cái; Tab ngữ cảnh Bản cái (`ribbon/masters.rs`) | `master.enter` / `master.exit` (xem Phụ lục A) | `slide.rs / ribbon/masters.rs` | Có | Có (`07_slide_master.png`) | Có (`ribbon/masters.rs`, `ribbon/view.rs`) | Chưa nghiệm thu UI mới |
| 16 | Không mở thường trực pane X/Y/Rộng/Cao | Chỉ mở qua menu chuột phải / Tab ngữ cảnh → Định dạng / Kích thước | `view.pane` `{"pane":"format"}` / `app.dialog` `{"id":"sizePosition"}` | `commands.rs / dialogs/size_position.rs` | Có | Có (`01_editor_light.png`, `02_editor_dark.png`) | Có (điều chỉnh mặc định đóng ở Giai đoạn B) | Chưa nghiệm thu UI mới |

---

## 2. Danh sách chức năng chưa triển khai trong sản phẩm (Disabled — không tạo nút giả)
1. **Xuất Video MP4 không FFmpeg** (`file.exportVideo` trả chưa hỗ trợ).
2. **Ghi thuyết minh âm thanh, Cameo camera, Quay màn hình** (nút Disabled).
3. **Lịch sử phiên bản đầy đủ (Version History)** — hiện chỉ có AutoRecover.
4. **Chính tả tiếng Việt offline** — tách riêng với luồng AI proofreading.
5. **Giao/khóa slide & cộng tác thời gian thực** — chưa triển khai.
6. **Tương thích ODP đầy đủ & tích hợp trực tiếp VietCell/VietWord** — chưa triển khai.

## 3. Danh sách phần chưa có mockup Stitch riêng / chưa đối chiếu nghiệm thu tay
- **Chưa có mockup Stitch riêng** (mới có đặc tả trong tài liệu, chưa vẽ ảnh màn hình riêng): Tab `Vẽ` (Draw/Ink), Tab `Thiết kế` (Themes/Variants), Tab `Chuyển tiếp` (Transitions), Tab `Hoạt ảnh` (Animation Pane & Timeline), Tab ngữ cảnh `Bảng` (Table Design/Layout), `Ảnh` (Picture Format), `Biểu đồ` (Chart Design + Dán từ Excel), `Phát lại Media`, và các chế độ xem `Outline` / `Sorter` / `Notes Page`.
- **Chưa đối chiếu thủ công từng nút của 339 engine commands trên UI mới**: chỉ mới đối chiếu tự động ID tồn tại trong `ribbon/*.rs` (129 ID tham chiếu trực tiếp) và `catalog.rs` (59 UI commands); các lệnh còn lại đi qua dialogs, panels, context menus hoặc CLI/scripting — cần rà từng nhóm khi triển khai từng đợt ở Giai đoạn B.

---

## Phụ lục A — Danh sách đầy đủ 339 Engine Commands thật (trích từ `crates/engine/src/cmd/*.rs`)

| STT | Command ID | Params (từ `cmd!`) | Source | Tham chiếu trong `ribbon/*.rs` |
|---|---|---|---|---|
| 1 | `ai.apply` | `{task, draft, shape?, language?} → undoable application of a reviewed draft` | `crates/engine/src/cmd/assistant.rs:41` | *(qua dialog / panel / context menu / CLI)* |
| 2 | `ai.context` | `{task: deck\|notes\|translate\|proofread\|layout\|altText, input?, language?, includeImage?: bool} → context to review before sending` | `crates/engine/src/cmd/assistant.rs:39` | *(qua dialog / panel / context menu / CLI)* |
| 3 | `ai.generate` | `{task, confirm: true, input?, language?, config?, allowExternal?: bool, includeImage?: bool} → draft (does not edit)` | `crates/engine/src/cmd/assistant.rs:40` | *(qua dialog / panel / context menu / CLI)* |
| 4 | `ai.reportText` | `{path: docx\|txt\|md} → {text, notice}; text extraction only, no external content` | `crates/engine/src/cmd/assistant.rs:42` | *(qua dialog / panel / context menu / CLI)* |
| 5 | `animation.add` | `{effect, class?, option?, path?: [[x,y],…] or OOXML string, closed?: bool, start?: onClick\|withPrevious\|afterPrevious, duration?: ms, delay?: ms, smoothStart?: number (0–1), smoothEnd?: number (0–1), bounceEnd?: number (0–1), ids?} → {count, path?}` | `crates/engine/src/cmd/animation.rs:24` | animations.rs |
| 6 | `animation.clear` | `{index?: slide}` | `crates/engine/src/cmd/animation.rs:53` | *(qua dialog / panel / context menu / CLI)* |
| 7 | `animation.get` | `{slide?} → [animation]` | `crates/engine/src/cmd/animation.rs:65` | *(qua dialog / panel / context menu / CLI)* |
| 8 | `animation.list` | `{} → [{id, label, class, options}]` | `crates/engine/src/cmd/animation.rs:64` | *(qua dialog / panel / context menu / CLI)* |
| 9 | `animation.move` | `{index, to}` | `crates/engine/src/cmd/animation.rs:34` | *(qua dialog / panel / context menu / CLI)* |
| 10 | `animation.options` | `{option?, textBuild?: asOne\|byParagraph\|byWord\|byLetter, path?: [[x,y],…] or OOXML string, closed?: bool, index?}` | `crates/engine/src/cmd/animation.rs:44` | animations.rs |
| 11 | `animation.painter` | `{sticky?: bool, on?: bool, id?}` | `crates/engine/src/cmd/animation.rs:54` | *(qua dialog / panel / context menu / CLI)* |
| 12 | `animation.painterApply` | `{ids?}` | `crates/engine/src/cmd/animation.rs:63` | *(qua dialog / panel / context menu / CLI)* |
| 13 | `animation.remove` | `{index} \| {ids? (all of the shapes' animations)}` | `crates/engine/src/cmd/animation.rs:33` | *(qua dialog / panel / context menu / CLI)* |
| 14 | `animation.set` | `{effect: fade\|fly\|zoom\|wipe\|appear\|spin\|pulse\|fadeOut\|lines\|… (animation.list), class?: entrance\|emphasis\|exit\|path, option?, path?: [[x,y],…] or OOXML string, closed?: bool, ids?} — replaces the shapes' animations. path (motion paths): points in slide points, as offsets from where the shape sits, or the OOXML path string (slide fractions) animation.get answers` | `crates/engine/src/cmd/animation.rs:15` | animations.rs |
| 15 | `animation.timing` | `{index? (else selected shapes), start?: onClick\|withPrevious\|afterPrevious, duration?: ms, delay?: ms, repeat?: n, rewind?: bool, trigger?: shape id \| null, smoothStart?: number (0–1), smoothEnd?: number (0–1), bounceEnd?: number (0–1)}` | `crates/engine/src/cmd/animation.rs:35` | animations.rs |
| 16 | `arrange.align` | `{edge: left\|center\|right\|top\|middle\|bottom, to?: slide\|selection (default: slide for one object), ids?}` | `crates/engine/src/cmd/arrange.rs:44` | arrange.rs |
| 17 | `arrange.bringForward` | `{ids?}` | `crates/engine/src/cmd/arrange.rs:29` | *(qua dialog / panel / context menu / CLI)* |
| 18 | `arrange.bringToFront` | `{ids?}` | `crates/engine/src/cmd/arrange.rs:28` | *(qua dialog / panel / context menu / CLI)* |
| 19 | `arrange.distribute` | `{dir: horizontal\|vertical, to?: slide\|selection, ids?}` | `crates/engine/src/cmd/arrange.rs:53` | arrange.rs |
| 20 | `arrange.flipHorizontal` | `{ids?}` | `crates/engine/src/cmd/arrange.rs:66` | *(qua dialog / panel / context menu / CLI)* |
| 21 | `arrange.flipVertical` | `{ids?}` | `crates/engine/src/cmd/arrange.rs:68` | *(qua dialog / panel / context menu / CLI)* |
| 22 | `arrange.group` | `{ids?}` | `crates/engine/src/cmd/arrange.rs:41` | *(qua dialog / panel / context menu / CLI)* |
| 23 | `arrange.nudge` | `{dx, dy, ids?} (arrow keys: 6 pt, with Alt 1 pt)` | `crates/engine/src/cmd/arrange.rs:70` | *(qua dialog / panel / context menu / CLI)* |
| 24 | `arrange.regroup` | `{}` | `crates/engine/src/cmd/arrange.rs:43` | *(qua dialog / panel / context menu / CLI)* |
| 25 | `arrange.reorder` | `{id, index: position among its siblings (0 = back; a group's child stays in its group)} → {index}` | `crates/engine/src/cmd/arrange.rs:32` | *(qua dialog / panel / context menu / CLI)* |
| 26 | `arrange.rotateLeft` | `{ids?}` | `crates/engine/src/cmd/arrange.rs:62` | *(qua dialog / panel / context menu / CLI)* |
| 27 | `arrange.rotateRight` | `{ids?}` | `crates/engine/src/cmd/arrange.rs:64` | *(qua dialog / panel / context menu / CLI)* |
| 28 | `arrange.sendBackward` | `{ids?}` | `crates/engine/src/cmd/arrange.rs:30` | *(qua dialog / panel / context menu / CLI)* |
| 29 | `arrange.sendToBack` | `{ids?}` | `crates/engine/src/cmd/arrange.rs:31` | *(qua dialog / panel / context menu / CLI)* |
| 30 | `arrange.ungroup` | `{ids?}` | `crates/engine/src/cmd/arrange.rs:42` | *(qua dialog / panel / context menu / CLI)* |
| 31 | `chart.data` | `{categories?: [..], levels?: [[..]] (outer category levels, innermost first), series?: [{name, values}], id?}` | `crates/engine/src/cmd/insert.rs:129` | *(qua dialog / panel / context menu / CLI)* |
| 32 | `chart.options` | `{title?: string\|null, legend?: b\|t\|l\|r\|null, dataLabels?: bool, gridlines?: bool, palette?, binCount?: n\|null, binSize?: n\|null, subtotals?: [point index], quartiles?: exclusive\|inclusive, upDownBars?: bool, textColor?: #RRGGBB\|accent1..6\|tx1…\|null (title, axes, legend and labels; null for PowerPoint's default: the theme's text colour at 65 % plus 35 %, 595959 on a light theme), id?}` | `crates/engine/src/cmd/insert.rs:138` | *(qua dialog / panel / context menu / CLI)* |
| 33 | `chart.pasteTsv` | `{tsv: string, type?: bar\|column\|line\|pie, title?: string} → insert/update editable chart from spreadsheet TSV` | `crates/engine/src/cmd/assistant.rs:43` | chart.rs |
| 34 | `chart.type` | `{type, id?}` | `crates/engine/src/cmd/insert.rs:128` | chart.rs |
| 35 | `commands.list` | `{filter?: substring} → [{id, label, params, enabled}]` | `crates/engine/src/cmd/inspect.rs:17` | *(qua dialog / panel / context menu / CLI)* |
| 36 | `comment.add` | `{text, x?, y?, id?: shape}` | `crates/engine/src/cmd/review.rs:15` | *(qua dialog / panel / context menu / CLI)* |
| 37 | `comment.delete` | `{index? \| all?: bool}` | `crates/engine/src/cmd/review.rs:17` | review.rs |
| 38 | `comment.list` | `{slide?} → comments` | `crates/engine/src/cmd/review.rs:19` | *(qua dialog / panel / context menu / CLI)* |
| 39 | `comment.next` | `{slide?, index?} → {slide, index, text}` | `crates/engine/src/cmd/review.rs:20` | review.rs |
| 40 | `comment.prev` | `{slide?, index?} → {slide, index, text}` | `crates/engine/src/cmd/review.rs:29` | review.rs |
| 41 | `comment.reply` | `{index, text}` | `crates/engine/src/cmd/review.rs:16` | *(qua dialog / panel / context menu / CLI)* |
| 42 | `comment.resolve` | `{index, resolved?: bool}` | `crates/engine/src/cmd/review.rs:18` | *(qua dialog / panel / context menu / CLI)* |
| 43 | `design.applyIdea` | `{id, slide?}` | `crates/engine/src/cmd/ideas.rs:17` | *(qua dialog / panel / context menu / CLI)* |
| 44 | `design.background` | `{color? \| gradient? \| picture?: base64 \| pattern? \| style?: 1..12 \| reset?, all?: bool, index?, transparency?: 0..1, pictureProps?: {tile?, offsetX?, offsetY?: pt, scaleX?, scaleY?: 0.01..10, align?, mirror?, stretch?: [l,t,r,b], rotateWithShape?}, copy?: bool}` | `crates/engine/src/cmd/design.rs:61` | design.rs |
| 45 | `design.browseTheme` | `{path} \| {name, data: base64} — apply a .pptx or .potx's slide master and layouts (slides move to the matching layouts), or a .thmx's theme` | `crates/engine/src/cmd/design.rs:38` | *(qua dialog / panel / context menu / CLI)* |
| 46 | `design.colors` | `{} opens Create New Theme Colors \| {name} \| {colors: {dk1\|lt1\|dk2\|lt2\|accent1..6\|hlink\|folHlink: #RRGGBB}}` | `crates/engine/src/cmd/design.rs:48` | design.rs |
| 47 | `design.effects` | `{name} (see design.themes)` | `crates/engine/src/cmd/design.rs:60` | design.rs |
| 48 | `design.fonts` | `{} opens Create New Theme Fonts \| {name} \| {major, minor}` | `crates/engine/src/cmd/design.rs:59` | design.rs |
| 49 | `design.headerFooter` | `{date?: bool, dateText?: fixed text, slideNumber?: bool, footer?: bool, footerText?, hideOnTitle?: bool, all?: bool (default true)}` | `crates/engine/src/cmd/design.rs:80` | *(qua dialog / panel / context menu / CLI)* |
| 50 | `design.hideBackgroundGraphics` | `{hide?: bool}` | `crates/engine/src/cmd/design.rs:70` | *(qua dialog / panel / context menu / CLI)* |
| 51 | `design.ideas` | `{slide?} → [{id, label}] ideas for the slide` | `crates/engine/src/cmd/ideas.rs:16` | *(qua dialog / panel / context menu / CLI)* |
| 52 | `design.slideSize` | `{preset: widescreen\|standard\|…, orientation?: portrait\|landscape, scale?: maximize\|ensureFit\|none} \| {w: pt, h: pt, orientation?: portrait\|landscape, scale?: maximize\|ensureFit\|none}` | `crates/engine/src/cmd/design.rs:71` | design.rs |
| 53 | `design.theme` | `{name} (see design.themes)` | `crates/engine/src/cmd/design.rs:37` | design.rs, masters.rs |
| 54 | `design.themes` | `{} → themes, colour schemes, font schemes and effect schemes` | `crates/engine/src/cmd/design.rs:47` | *(qua dialog / panel / context menu / CLI)* |
| 55 | `design.variant` | `{index: 0..3} (see design.variants)` | `crates/engine/src/cmd/design.rs:57` | design.rs |
| 56 | `design.variants` | `{} → the current theme's four colour variants and which is applied` | `crates/engine/src/cmd/design.rs:58` | *(qua dialog / panel / context menu / CLI)* |
| 57 | `document.inspect` | `{} → slides with titles, layouts, shape counts; selection; size; theme` | `crates/engine/src/cmd/inspect.rs:13` | *(qua dialog / panel / context menu / CLI)* |
| 58 | `draw.inkToShape` | `{} → {shapes: [ids], kept: n} turns recognisable ink strokes on the slide into lines, rectangles, ellipses and triangles` | `crates/engine/src/cmd/shape.rs:50` | draw.rs |
| 59 | `edit.copy` | `{scope?: slides} → {text, html?}` | `crates/engine/src/cmd/edit.rs:21` | home.rs |
| 60 | `edit.cut` | `{scope?: slides} → {text, html?}` | `crates/engine/src/cmd/edit.rs:20` | home.rs |
| 61 | `edit.delete` | `{ids?, scope?: slides}` | `crates/engine/src/cmd/edit.rs:42` | *(qua dialog / panel / context menu / CLI)* |
| 62 | `edit.deselect` | `{}` | `crates/engine/src/cmd/edit.rs:44` | *(qua dialog / panel / context menu / CLI)* |
| 63 | `edit.duplicate` | `{ids?}` | `crates/engine/src/cmd/edit.rs:41` | *(qua dialog / panel / context menu / CLI)* |
| 64 | `edit.paste` | `{text?: plain text to paste, html?: rich text from another app, scope?: slides}` | `crates/engine/src/cmd/edit.rs:22` | home.rs |
| 65 | `edit.pasteSpecial` | `{as: destinationTheme\|keepSource\|picture\|text} — Use Destination Theme, Keep Source Formatting, Picture (PNG), Keep Text Only` | `crates/engine/src/cmd/edit.rs:31` | *(qua dialog / panel / context menu / CLI)* |
| 66 | `edit.pasteText` | `{text?}` | `crates/engine/src/cmd/edit.rs:40` | *(qua dialog / panel / context menu / CLI)* |
| 67 | `edit.redo` | `{}` | `crates/engine/src/cmd/edit.rs:19` | *(qua dialog / panel / context menu / CLI)* |
| 68 | `edit.select` | `{ids: [id], add?: bool, toggle?: bool}` | `crates/engine/src/cmd/edit.rs:45` | *(qua dialog / panel / context menu / CLI)* |
| 69 | `edit.selectAll` | `{scope?: slides}` | `crates/engine/src/cmd/edit.rs:43` | *(qua dialog / panel / context menu / CLI)* |
| 70 | `edit.undo` | `{}` | `crates/engine/src/cmd/edit.rs:18` | *(qua dialog / panel / context menu / CLI)* |
| 71 | `file.adopt` | `{path, token?} (a presentation the host read in the background and staged with Session::stage_loaded; without one, reads path like file.open)` | `crates/engine/src/cmd/file.rs:26` | *(qua dialog / panel / context menu / CLI)* |
| 72 | `file.close` | `{}` | `crates/engine/src/cmd/file.rs:60` | *(qua dialog / panel / context menu / CLI)* |
| 73 | `file.export` | `{path, format?: png\|jpeg\|pptx\|deckcraft\|outline\|txt\|rtf\|pdf\|gif (else by path), slide?: index, all?: bool, scale?: px per pt, layout?: slides\|notes\|handouts (pdf), perPage?: 1\|2\|3\|4\|6\|9, paper?: letter\|a4\|legal\|a3 (pdf), orientation?: portrait\|landscape (pdf), dpi?, slides?: [index]\|range (\` | `crates/engine/src/cmd/file.rs:40` | *(qua dialog / panel / context menu / CLI)* |
| 74 | `file.exportVideo` | `{path: string, width?: px, secondsPerSlide?: s, audio?: path} → export slides as H.264 MP4 video using slide timings and optional narration audio` | `crates/engine/src/cmd/assistant.rs:61` | *(qua dialog / panel / context menu / CLI)* |
| 75 | `file.fptTemplate` | `{kind: thesis\|course\|weekly} → create a themed Vietnamese FPT template deck` | `crates/engine/src/cmd/assistant.rs:52` | insert.rs |
| 76 | `file.info` | `{} → {title, path, format, dirty, slides, hiddenSlides, sections, bytes?, properties}` | `crates/engine/src/cmd/file.rs:41` | *(qua dialog / panel / context menu / CLI)* |
| 77 | `file.new` | `{theme?: name, template?: starter name, size?: [w,h] pt, blank?: bool}` | `crates/engine/src/cmd/file.rs:15` | *(qua dialog / panel / context menu / CLI)* |
| 78 | `file.open` | `{path}` | `crates/engine/src/cmd/file.rs:25` | *(qua dialog / panel / context menu / CLI)* |
| 79 | `file.openBytes` | `{name, data: base64}` | `crates/engine/src/cmd/file.rs:35` | *(qua dialog / panel / context menu / CLI)* |
| 80 | `file.properties` | `{title?, subject?, author?, keywords?, comments?, category?, company?} → properties` | `crates/engine/src/cmd/file.rs:61` | *(qua dialog / panel / context menu / CLI)* |
| 81 | `file.recovery.discard` | `{uid?: one entry (else all)}` | `crates/engine/src/cmd/file.rs:73` | *(qua dialog / panel / context menu / CLI)* |
| 82 | `file.recovery.list` | `{} → [{uid, path, title, saved}]` | `crates/engine/src/cmd/file.rs:71` | *(qua dialog / panel / context menu / CLI)* |
| 83 | `file.recovery.open` | `{} → {opened: [document index]}` | `crates/engine/src/cmd/file.rs:72` | *(qua dialog / panel / context menu / CLI)* |
| 84 | `file.recovery.save` | `{} → {written}` | `crates/engine/src/cmd/file.rs:70` | *(qua dialog / panel / context menu / CLI)* |
| 85 | `file.render` | `{slide?: index, scale?, edit?: bool, transparentBackground?: bool} → {png: base64, width, height}` | `crates/engine/src/cmd/file.rs:50` | *(qua dialog / panel / context menu / CLI)* |
| 86 | `file.revert` | `{}` | `crates/engine/src/cmd/file.rs:74` | *(qua dialog / panel / context menu / CLI)* |
| 87 | `file.save` | `{path?, format?: deckcraft\|pptx\|odp (basic)}` | `crates/engine/src/cmd/file.rs:36` | *(qua dialog / panel / context menu / CLI)* |
| 88 | `file.saveAs` | `{path, format?}` | `crates/engine/src/cmd/file.rs:37` | *(qua dialog / panel / context menu / CLI)* |
| 89 | `file.saveBytes` | `{format?: deckcraft\|pptx\|odp (basic)} → {data: base64}` | `crates/engine/src/cmd/file.rs:39` | *(qua dialog / panel / context menu / CLI)* |
| 90 | `file.saveTemplate` | `{path}` | `crates/engine/src/cmd/file.rs:38` | *(qua dialog / panel / context menu / CLI)* |
| 91 | `file.templates` | `{} → [{name, summary, theme, slides}]` | `crates/engine/src/cmd/file.rs:24` | *(qua dialog / panel / context menu / CLI)* |
| 92 | `font.add` | `{data: base64 TTF/OTF/TTC} → {faces} added for this session` | `crates/engine/src/cmd/format.rs:44` | *(qua dialog / panel / context menu / CLI)* |
| 93 | `font.embed` | `{} → {embedded, skipped: [{family, style, reason}]} (full SFNT faces; only installable/editable embedding rights)` | `crates/engine/src/cmd/font_embedding.rs:18` | *(qua dialog / panel / context menu / CLI)* |
| 94 | `font.import` | `{path: TTF/OTF} → {family, addedFaces, path, persistent}; stores an application font` | `crates/engine/src/cmd/font_embedding.rs:9` | *(qua dialog / panel / context menu / CLI)* |
| 95 | `font.replace` | `{from, to} — every explicit use of family `from`, theme fonts included → {replaced}` | `crates/engine/src/cmd/text.rs:43` | *(qua dialog / panel / context menu / CLI)* |
| 96 | `font.rescan` | `{} → {faces, families} (fonts installed since start-up)` | `crates/engine/src/cmd/format.rs:45` | home.rs |
| 97 | `font.used` | `{} → [family] (theme fonts resolved)` | `crates/engine/src/cmd/text.rs:42` | *(qua dialog / panel / context menu / CLI)* |
| 98 | `format.align` | `{align: left\|center\|right\|justify\|justifyLow\|distributed}` | `crates/engine/src/cmd/format.rs:157` | *(qua dialog / panel / context menu / CLI)* |
| 99 | `format.alignCenter` | `{}` | `crates/engine/src/cmd/format.rs:176` | *(qua dialog / panel / context menu / CLI)* |
| 100 | `format.alignLeft` | `{}` | `crates/engine/src/cmd/format.rs:175` | *(qua dialog / panel / context menu / CLI)* |
| 101 | `format.alignRight` | `{}` | `crates/engine/src/cmd/format.rs:177` | *(qua dialog / panel / context menu / CLI)* |
| 102 | `format.anchor` | `{anchor: top\|middle\|bottom}` | `crates/engine/src/cmd/format.rs:236` | home.rs |
| 103 | `format.autofit` | `{mode: none\|shrink\|resize}` | `crates/engine/src/cmd/format.rs:255` | *(qua dialog / panel / context menu / CLI)* |
| 104 | `format.bold` | `{on?: bool}` | `crates/engine/src/cmd/format.rs:46` | *(qua dialog / panel / context menu / CLI)* |
| 105 | `format.bullets` | `{on?: bool, char?: •\|○\|■\|□\|◆\|➢\|✓\|–, color?, size?: % of text}` | `crates/engine/src/cmd/format.rs:179` | *(qua dialog / panel / context menu / CLI)* |
| 106 | `format.caps` | `{caps: none\|small\|all}` | `crates/engine/src/cmd/format.rs:118` | *(qua dialog / panel / context menu / CLI)* |
| 107 | `format.case` | `{mode?: cycle\|sentence\|lower\|upper\|title\|toggle} — cycle (Shift+F3, the default) goes lowercase → Capitalize Each Word → UPPERCASE; a caret in a word changes that word` | `crates/engine/src/cmd/format.rs:109` | home.rs |
| 108 | `format.clear` | `{}` | `crates/engine/src/cmd/format.rs:128` | *(qua dialog / panel / context menu / CLI)* |
| 109 | `format.color` | `{color: #RRGGBB\|accent1..6\|tx1…\|{scheme, lumMod…}}` | `crates/engine/src/cmd/format.rs:80` | *(qua dialog / panel / context menu / CLI)* |
| 110 | `format.columns` | `{count?: 1-16, spacing?: pt between columns}; a key left out keeps the shape's value, and with neither the Columns dialog opens` | `crates/engine/src/cmd/format.rs:246` | home.rs |
| 111 | `format.direction` | `{dir: horizontal\|rotate90\|rotate270\|stacked}` | `crates/engine/src/cmd/format.rs:237` | home.rs |
| 112 | `format.font` | `{family, eastAsia?: family, complexScript?: family} — `family` is the Latin typeface (`a:latin`); the other two set the East Asian (`a:ea`) and complex-script (`a:cs`) typefaces, which are left alone when not given` | `crates/engine/src/cmd/format.rs:68` | home.rs |
| 113 | `format.fontDialog` | `{family?, size?: pt, bold?: bool, italic?: bool, underline?: none\|sng\|dbl\|heavy\|dotted\|dash\|wavy, color?, strike?: none\|sng\|dbl, baseline?: none\|super\|sub\|<fraction>, caps?: none\|small\|all, spacing?: pt} — with none of these, opens the Font dialog` | `crates/engine/src/cmd/format.rs:129` | home.rs |
| 114 | `format.grow` | `{}` | `crates/engine/src/cmd/format.rs:78` | *(qua dialog / panel / context menu / CLI)* |
| 115 | `format.highlight` | `{color? (absent = none)}` | `crates/engine/src/cmd/format.rs:108` | *(qua dialog / panel / context menu / CLI)* |
| 116 | `format.indent` | `{}` | `crates/engine/src/cmd/format.rs:197` | *(qua dialog / panel / context menu / CLI)* |
| 117 | `format.italic` | `{on?: bool}` | `crates/engine/src/cmd/format.rs:47` | *(qua dialog / panel / context menu / CLI)* |
| 118 | `format.justify` | `{}` | `crates/engine/src/cmd/format.rs:178` | *(qua dialog / panel / context menu / CLI)* |
| 119 | `format.language` | `{lang?, noProof?: bool} (proofing language of the selected text, and Do Not Check Spelling)` | `crates/engine/src/cmd/format.rs:90` | *(qua dialog / panel / context menu / CLI)* |
| 120 | `format.languageAll` | `{lang?, noProof?: bool} (proofing language of every text in the presentation: slides, tables, notes, masters and layouts, and the default for new text; one undo step)` | `crates/engine/src/cmd/format.rs:99` | *(qua dialog / panel / context menu / CLI)* |
| 121 | `format.lineSpacing` | `{lines?: 1.0\|1.5\|2.0…, pt?: exactly}` | `crates/engine/src/cmd/format.rs:199` | home.rs |
| 122 | `format.margins` | `{left?: pt, top?: pt, right?: pt, bottom?: pt} (at least one key)` | `crates/engine/src/cmd/format.rs:257` | *(qua dialog / panel / context menu / CLI)* |
| 123 | `format.numbering` | `{on?: bool, scheme?: arabicPeriod\|arabicParenR\|romanUcPeriod\|romanLcPeriod\|alphaUcPeriod\|alphaLcParenR\|alphaLcPeriod, start?: n (a numbered paragraph whose start differs from that of the last numbered paragraph at its level begins a new run of numbers at n, as PowerPoint's Start at does), color?, size?: % of text}` | `crates/engine/src/cmd/format.rs:188` | *(qua dialog / panel / context menu / CLI)* |
| 124 | `format.outdent` | `{}` | `crates/engine/src/cmd/format.rs:198` | *(qua dialog / panel / context menu / CLI)* |
| 125 | `format.painter` | `{sticky?: bool, on?: bool}` | `crates/engine/src/cmd/format.rs:266` | *(qua dialog / panel / context menu / CLI)* |
| 126 | `format.painterApply` | `{ids?}` | `crates/engine/src/cmd/format.rs:267` | *(qua dialog / panel / context menu / CLI)* |
| 127 | `format.paragraph` | `{align?, indentLeft?: pt, indentFirst?: pt (negative = hanging), spaceBefore?: pt, spaceAfter?: pt, lineSpacing?: lines, lineSpacingPt?: pt} (at least one key)` | `crates/engine/src/cmd/format.rs:208` | *(qua dialog / panel / context menu / CLI)* |
| 128 | `format.paragraphDialog` | `{align?: left\|center\|right\|justify\|justLow\|distributed, indentLeft?: pt, indentRight?: pt, special?: none\|first\|hanging, specialBy?: pt, indentFirst?: pt, spaceBefore?: pt, spaceAfter?: pt, spaceBeforeKind?: pts\|pct, spaceAfterKind?: pts\|pct, lineSpacing?: lines, lineSpacingPt?: pt} — with none of these, opens the Paragraph dialog` | `crates/engine/src/cmd/format.rs:218` | home.rs |
| 129 | `format.rtl` | `{on?: bool} (off = left-to-right; switching mirrors left/right alignment)` | `crates/engine/src/cmd/format.rs:166` | *(qua dialog / panel / context menu / CLI)* |
| 130 | `format.ruler` | `{} → {x, y, width, rotated, marginLeft, indent, tabs: [{pos, align}], defaultTab} for the paragraph with the caret (x, y: the text area's top-left in slide pt)` | `crates/engine/src/cmd/format.rs:217` | *(qua dialog / panel / context menu / CLI)* |
| 131 | `format.shrink` | `{}` | `crates/engine/src/cmd/format.rs:79` | *(qua dialog / panel / context menu / CLI)* |
| 132 | `format.size` | `{size: pt}` | `crates/engine/src/cmd/format.rs:77` | home.rs |
| 133 | `format.spacing` | `{pt} (veryTight -3, tight -1.5, normal 0, loose 3, veryLoose 6)` | `crates/engine/src/cmd/format.rs:119` | home.rs |
| 134 | `format.state` | `{} → the effective formatting at the selection (font, size, bold, …)` | `crates/engine/src/cmd/format.rs:268` | *(qua dialog / panel / context menu / CLI)* |
| 135 | `format.strikethrough` | `{on?: bool, double?: bool}` | `crates/engine/src/cmd/format.rs:57` | *(qua dialog / panel / context menu / CLI)* |
| 136 | `format.subscript` | `{on?: bool}` | `crates/engine/src/cmd/format.rs:67` | *(qua dialog / panel / context menu / CLI)* |
| 137 | `format.superscript` | `{on?: bool}` | `crates/engine/src/cmd/format.rs:66` | *(qua dialog / panel / context menu / CLI)* |
| 138 | `format.tabs` | `{set?: [{pos, align?}] (replaces all), add?: {pos, align?: l\|ctr\|r\|dec}, move?: {from, to}, remove?: pos, clear?: bool, defaultTab?: pt} on the selected paragraphs; with none of them, opens the Tabs dialog (pos in pt from the text area's left)` | `crates/engine/src/cmd/format.rs:227` | *(qua dialog / panel / context menu / CLI)* |
| 139 | `format.textOutline` | `{color?, width?: pt} (no color = none)` | `crates/engine/src/cmd/format.rs:139` | *(qua dialog / panel / context menu / CLI)* |
| 140 | `format.textShadow` | `{on?: bool}` | `crates/engine/src/cmd/format.rs:138` | shape_format.rs |
| 141 | `format.textTransparency` | `{value: 0..1} — 0 opaque, 1 invisible; keeps the text's colour (inherited colours included)` | `crates/engine/src/cmd/format.rs:81` | *(qua dialog / panel / context menu / CLI)* |
| 142 | `format.textWarp` | `{preset: a prstTxWarp name or none, adj?: [finite raw guide values, at most 8]} — none clears the transform; omitted adj uses the preset's defaults` | `crates/engine/src/cmd/format.rs:148` | shape_format.rs |
| 143 | `format.underline` | `{on?: bool, style?: sng\|dbl\|heavy\|dotted\|dash\|wavy}` | `crates/engine/src/cmd/format.rs:48` | *(qua dialog / panel / context menu / CLI)* |
| 144 | `format.wrap` | `{on: bool}` | `crates/engine/src/cmd/format.rs:256` | *(qua dialog / panel / context menu / CLI)* |
| 145 | `guide.add` | `{vertical: bool, pos?: pt (default: the slide's centre)} → {index}. `defaults: true` adds the two centre guides when there are none` | `crates/engine/src/cmd/arrange.rs:15` | *(qua dialog / panel / context menu / CLI)* |
| 146 | `guide.delete` | `{index}` | `crates/engine/src/cmd/arrange.rs:25` | *(qua dialog / panel / context menu / CLI)* |
| 147 | `guide.list` | `{} → [{vertical, pos}]` | `crates/engine/src/cmd/arrange.rs:27` | *(qua dialog / panel / context menu / CLI)* |
| 148 | `guide.move` | `{index, pos: pt}` | `crates/engine/src/cmd/arrange.rs:24` | *(qua dialog / panel / context menu / CLI)* |
| 149 | `guide.set` | `{guides: [{vertical: bool, pos: pt}]} replaces all guides in one undo step` | `crates/engine/src/cmd/arrange.rs:26` | *(qua dialog / panel / context menu / CLI)* |
| 150 | `handout.placeholders` | `{header?: bool, date?: bool, footer?: bool, pageNumber?: bool} (show or hide each)` | `crates/engine/src/cmd/design.rs:99` | masters.rs |
| 151 | `insert.actionButton` | `{kind: back\|forward\|beginning\|end\|home\|information\|return\|movie\|document\|sound\|help\|custom, rect?}` | `crates/engine/src/cmd/insert.rs:156` | insert.rs |
| 152 | `insert.audio` | `{path? \| data: base64, name?, rect?}` | `crates/engine/src/cmd/insert.rs:96` | *(qua dialog / panel / context menu / CLI)* |
| 153 | `insert.chart` | `{type?: column\|bar\|line\|pie\|doughnut\|area\|scatter\|stackedColumn\|…, rect?, categories?: [..], series?: [{name, values}]}` | `crates/engine/src/cmd/insert.rs:87` | insert.rs |
| 154 | `insert.dateTime` | `{format?: datetime1..datetime13, update?: bool, language?: en-US\|en-GB\|fr-FR\|ja-JP\|sv-SE} — no keys opens the dialog; in the Handout or Notes Master view it fills the selected date placeholder (else the master's own) and answers where: \` | `crates/engine/src/cmd/insert.rs:100` | insert.rs |
| 155 | `insert.hyperlink` | `{url? \| slide?: index, tooltip?, text?: shown when nothing is selected, highlightClick?, ids?}` | `crates/engine/src/cmd/insert.rs:119` | *(qua dialog / panel / context menu / CLI)* |
| 156 | `insert.icon` | `{name: star\|arrow-right\|… (see insert.icons), rect?: [x,y,w,h]}` | `crates/engine/src/cmd/insert.rs:47` | insert.rs |
| 157 | `insert.icons` | `{} → [{name, label, category}]` | `crates/engine/src/cmd/insert.rs:56` | *(qua dialog / panel / context menu / CLI)* |
| 158 | `insert.photoAlbum` | `{pictures?: [{path?\|data: base64, name?, rot?: deg, brightness?: -1..1, contrast?: -1..1} \| {text}], layout?: fit\|1\|2\|4\|1title\|2title\|4title, frame?: none\|rect\|rounded\|simple, captions?: bool, grayscale?: bool, theme?: name} — omit pictures to open the dialog` | `crates/engine/src/cmd/insert.rs:68` | insert.rs |
| 159 | `insert.photoAlbumEdit` | `{album?: id, pictures?: same as insert.photoAlbum, layout?, frame?, captions?, grayscale?, theme?} — omit pictures to reopen the dialog on the current album` | `crates/engine/src/cmd/insert.rs:77` | *(qua dialog / panel / context menu / CLI)* |
| 160 | `insert.picture` | `{path? \| data: base64, name?, rect?: [x,y,w,h]}` | `crates/engine/src/cmd/insert.rs:59` | *(qua dialog / panel / context menu / CLI)* |
| 161 | `insert.slideNumber` | `{}` | `crates/engine/src/cmd/insert.rs:99` | insert.rs |
| 162 | `insert.smartArt` | `{kind: list\|process\|cycle\|hierarchy\|pyramid\|matrix, items?: [text] (leading tabs = sub-points), nodes?: [{text, level}]} → {id}` | `crates/engine/src/cmd/insert.rs:147` | *(qua dialog / panel / context menu / CLI)* |
| 163 | `insert.symbol` | `{text: character(s)}` | `crates/engine/src/cmd/insert.rs:109` | *(qua dialog / panel / context menu / CLI)* |
| 164 | `insert.table` | `{rows, cols, rect?}` | `crates/engine/src/cmd/insert.rs:86` | insert.rs |
| 165 | `insert.textBox` | `{rect?: [x,y,w,h], text?: string}` | `crates/engine/src/cmd/insert.rs:58` | home.rs, insert.rs, shape_format.rs |
| 166 | `insert.video` | `{path? \| data: base64, name?, rect?}` | `crates/engine/src/cmd/insert.rs:97` | *(qua dialog / panel / context menu / CLI)* |
| 167 | `insert.wordArt` | `{text?, style?: 0..}` | `crates/engine/src/cmd/insert.rs:98` | insert.rs |
| 168 | `insert.zoom` | `{kind?: slide\|section\|summary (default slide); slides?: [index] (slide and summary zooms); sections?: [index] (section zoom); returnToZoom?: bool (default: on for section and summary, off for slide)}` | `crates/engine/src/cmd/zoom.rs:20` | view.rs |
| 169 | `master.deleteLayout` | `{master?, layout?}` | `crates/engine/src/cmd/design.rs:129` | masters.rs |
| 170 | `master.insertLayout` | `{name?}` | `crates/engine/src/cmd/design.rs:127` | masters.rs |
| 171 | `master.insertPlaceholder` | `{kind: content\|text\|picture\|chart\|table\|media, rect?: [x,y,w,h]}` | `crates/engine/src/cmd/design.rs:130` | masters.rs |
| 172 | `master.placeholders` | `{title?: bool, footers?: bool}` | `crates/engine/src/cmd/design.rs:140` | *(qua dialog / panel / context menu / CLI)* |
| 173 | `master.preserve` | `{preserve?: bool}` | `crates/engine/src/cmd/design.rs:139` | *(qua dialog / panel / context menu / CLI)* |
| 174 | `master.renameLayout` | `{name, master?, layout?}` | `crates/engine/src/cmd/design.rs:128` | *(qua dialog / panel / context menu / CLI)* |
| 175 | `media.gifPlay` | `{id?, play?: bool (default: toggle)} → {id, playing}` | `crates/engine/src/cmd/media.rs:36` | *(qua dialog / panel / context menu / CLI)* |
| 176 | `media.info` | `{id?} → {id, name, contentType, bytes, durationMs, video, width, height, probe: {container, audio?, video?}, options, status?}` | `crates/engine/src/cmd/media.rs:18` | *(qua dialog / panel / context menu / CLI)* |
| 177 | `media.options` | `{autoplay?, loop?, rewind?, acrossSlides?, hide?, fullScreen?, volume?: 0..1, trimStart?: ms, trimEnd?: ms, fadeIn?: ms, fadeOut?: ms, ids?}` | `crates/engine/src/cmd/shape.rs:194` | playback.rs |
| 178 | `media.pause` | `{id?}` | `crates/engine/src/cmd/media.rs:14` | *(qua dialog / panel / context menu / CLI)* |
| 179 | `media.play` | `{id?, from?: ms}` | `crates/engine/src/cmd/media.rs:13` | *(qua dialog / panel / context menu / CLI)* |
| 180 | `media.posterFrame` | `{id?, ms?: frame time (default: current position)}` | `crates/engine/src/cmd/media.rs:27` | *(qua dialog / panel / context menu / CLI)* |
| 181 | `media.seek` | `{id?, ms}` | `crates/engine/src/cmd/media.rs:17` | *(qua dialog / panel / context menu / CLI)* |
| 182 | `media.stop` | `{id?}` | `crates/engine/src/cmd/media.rs:16` | *(qua dialog / panel / context menu / CLI)* |
| 183 | `media.toggle` | `{id?}` | `crates/engine/src/cmd/media.rs:15` | playback.rs |
| 184 | `notes.placeholders` | `{header?, date?, slideImage?, body?, footer?, pageNumber?: bool} (show or hide each)` | `crates/engine/src/cmd/design.rs:117` | masters.rs |
| 185 | `picture.adjust` | `{brightness?: -1..1, contrast?: -1..1, saturation?: 0..4, grayscale?: bool, transparency?: 0..1, reset?: bool, ids?} (at least one key)` | `crates/engine/src/cmd/shape.rs:167` | picture_format.rs |
| 186 | `picture.artisticEffect` | `{effect: none\|artisticBlur\|artisticPencilGrayscale\|artisticLineDrawing\|artisticFilmGrain\|artisticCutout\|artisticGlowEdges\|artisticPhotocopy, ids?}` | `crates/engine/src/cmd/artistic.rs:27` | picture_format.rs |
| 187 | `picture.change` | `{path? \| data: base64, name?, ids?}` | `crates/engine/src/cmd/shape.rs:185` | *(qua dialog / panel / context menu / CLI)* |
| 188 | `picture.compress` | `{ppi?: 330\|220\|150\|96 (default 220), deleteCropped?: bool (default true), all?: bool (every picture in the presentation; default the selected pictures), ids?} → {pictures, before, after}` | `crates/engine/src/cmd/compress.rs:15` | picture_format.rs |
| 189 | `picture.crop` | `{left?: fraction 0..1, top?: fraction 0..1, right?: fraction 0..1, bottom?: fraction 0..1, ids?}` | `crates/engine/src/cmd/shape.rs:158` | picture_format.rs |
| 190 | `picture.recolor` | `{preset: none\|grayscale\|sepia\|washout\|bw25\|bw50\|bw75\|accent1Dark…accent6Dark\|accent1Light…accent6Light\|tx2Dark\|tx2Light (see picture.recolors), ids?}` | `crates/engine/src/cmd/recolor.rs:14` | picture_format.rs |
| 191 | `picture.recolors` | `{} → [{id, label}]` | `crates/engine/src/cmd/recolor.rs:23` | *(qua dialog / panel / context menu / CLI)* |
| 192 | `picture.removeBackground` | `{tolerance?: 0..100 (how different a colour may be from the edge's, default 20), ids?}` | `crates/engine/src/cmd/background.rs:18` | picture_format.rs |
| 193 | `picture.reset` | `{ids?} (discards the picture's formatting: adjustments, artistic effect, crop, transparency, picture-style effects and outline; the frame shape from Change Shape or Crop to Shape, the size and the position stay)` | `crates/engine/src/cmd/shape.rs:176` | picture_format.rs |
| 194 | `picture.style` | `{style: simpleFrameWhite\|dropShadowRectangle\|softEdgeOval\|… \| none (see picture.styles), ids?}` | `crates/engine/src/cmd/picture_style.rs:14` | picture_format.rs |
| 195 | `picture.styles` | `{} → [{id, label}]` | `crates/engine/src/cmd/picture_style.rs:23` | *(qua dialog / panel / context menu / CLI)* |
| 196 | `picture.transparentColor` | `{color: #RRGGBB \| at: [x, y] \| none: true, ids?} (pixels of that colour become transparent; `at` takes the colour of the picture's own pixel under that slide point, as a click does in PowerPoint)` | `crates/engine/src/cmd/recolor.rs:26` | *(qua dialog / panel / context menu / CLI)* |
| 197 | `review.accept` | `{index} \| {all: true} — accept the compared file's side of a change (or all): what is only in the file is added, what is only in the open deck is deleted (all: true leaves the deck's last remaining slide in place), a changed slide becomes the file's` | `crates/engine/src/cmd/review.rs:63` | review.rs |
| 198 | `review.accessibility` | `{} → [{slide, shape, issue}]` | `crates/engine/src/cmd/review.rs:38` | *(qua dialog / panel / context menu / CLI)* |
| 199 | `review.addToDictionary` | `{word} → {word, file} (append to the user dictionary file; not an undo step)` | `crates/engine/src/cmd/review.rs:49` | *(qua dialog / panel / context menu / CLI)* |
| 200 | `review.compare` | `{path} \| {name, data: base64} — compare the open deck with another file → {name, changes: [{kind, slide, number, onlyIn?, revised, details}]}; each change is described from the open deck: `onlyIn: \` | `crates/engine/src/cmd/review.rs:61` | *(qua dialog / panel / context menu / CLI)* |
| 201 | `review.dictionary` | `{lang?} → {lang, available, found, folders} (whether review.spelling has a dictionary, and which file)` | `crates/engine/src/cmd/review.rs:50` | *(qua dialog / panel / context menu / CLI)* |
| 202 | `review.endCompare` | `{}` | `crates/engine/src/cmd/review.rs:81` | review.rs |
| 203 | `review.reject` | `{index} \| {all: true} → {rejected} (drop revisions without applying them: the open deck stays as it is; not an undo step)` | `crates/engine/src/cmd/review.rs:72` | *(qua dialog / panel / context menu / CLI)* |
| 204 | `review.replaceWord` | `{with}: replace the selected word (or the word at the caret) while editing text` | `crates/engine/src/cmd/review.rs:52` | *(qua dialog / panel / context menu / CLI)* |
| 205 | `review.revisions` | `{} → {name, changes: [{kind: inserted\|deleted\|changed, slide (0-based), number (editor's), onlyIn?: deck\|file, revised, details}]}; `onlyIn: deck` = only in the open deck, `file` = only in the compared file; accepting takes the file's side` | `crates/engine/src/cmd/review.rs:62` | *(qua dialog / panel / context menu / CLI)* |
| 206 | `review.spelling` | `{lang?, ignore?:[word]} → [{slide, shape?, row?, col?, notes?, para, start, end, word, lang, suggestions}] (shapes, table cells and notes; repeated words as {repeated, deleteFrom}; runs marked noProof skipped; each run in its own language, lang? for runs without one; Hunspell dictionaries installed on the system, else a built-in list of common misspellings)` | `crates/engine/src/cmd/review.rs:39` | *(qua dialog / panel / context menu / CLI)* |
| 207 | `review.spellingChange` | `{shape, word, to, all?, para?, start?, row?, col?} → {changed} (replace the whole word in that shape's text, the one at para/start, or in every shape with all)` | `crates/engine/src/cmd/review.rs:40` | *(qua dialog / panel / context menu / CLI)* |
| 208 | `review.thesaurus` | `{word? (default: the selected word, or the word at the caret)} → {word, senses: [{word, synonyms}]}` | `crates/engine/src/cmd/review.rs:51` | *(qua dialog / panel / context menu / CLI)* |
| 209 | `section.add` | `{name?, at?: slide index}` | `crates/engine/src/cmd/slide.rs:55` | home.rs |
| 210 | `section.move` | `{index, to}` | `crates/engine/src/cmd/slide.rs:67` | *(qua dialog / panel / context menu / CLI)* |
| 211 | `section.remove` | `{index, slides?: bool (also delete its slides)}` | `crates/engine/src/cmd/slide.rs:57` | *(qua dialog / panel / context menu / CLI)* |
| 212 | `section.removeAll` | `{}` | `crates/engine/src/cmd/slide.rs:66` | home.rs |
| 213 | `section.rename` | `{index, name}` | `crates/engine/src/cmd/slide.rs:56` | *(qua dialog / panel / context menu / CLI)* |
| 214 | `selection.hideAll` | `{} hides every top-level object on the slide` | `crates/engine/src/cmd/selection.rs:23` | *(qua dialog / panel / context menu / CLI)* |
| 215 | `selection.select` | `{ids \| id, toggle?: bool (Ctrl+click), add?: bool} → {selected}: objects in groups too; a hidden object picked from the list is shown` | `crates/engine/src/cmd/selection.rs:13` | *(qua dialog / panel / context menu / CLI)* |
| 216 | `selection.showAll` | `{} shows every object on the slide, inside groups too` | `crates/engine/src/cmd/selection.rs:22` | *(qua dialog / panel / context menu / CLI)* |
| 217 | `shape.action` | `{on?: click\|hover, action: none\|next\|previous\|first\|last\|lastViewed\|endShow\|playMedia\|slide\|url\|customShow\|program, slide?: index, url?, show?: custom show name, path?, highlight?: bool, tooltip?, ids?}` | `crates/engine/src/cmd/insert.rs:110` | *(qua dialog / panel / context menu / CLI)* |
| 218 | `shape.addPoint` | `{path?: 0, segment: index of the vertex ending it, t?: 0..1 (0.5), id?}` | `crates/engine/src/cmd/points.rs:29` | *(qua dialog / panel / context menu / CLI)* |
| 219 | `shape.adjust` | `{index, value (file units), ids?}` | `crates/engine/src/cmd/shape.rs:90` | *(qua dialog / panel / context menu / CLI)* |
| 220 | `shape.altText` | `{text?: string, decorative?: bool, ids?}` | `crates/engine/src/cmd/shape.rs:138` | *(qua dialog / panel / context menu / CLI)* |
| 221 | `shape.change` | `{preset, ids?}` | `crates/engine/src/cmd/shape.rs:91` | picture_format.rs, shape_format.rs |
| 222 | `shape.closePath` | `{path?: 0, index: any point of the open outline, id?} — join its ends with a straight segment (one point when they meet)` | `crates/engine/src/cmd/points.rs:84` | *(qua dialog / panel / context menu / CLI)* |
| 223 | `shape.connect` | `{from: shape id, to: shape id, fromSite?, toSite?: site index (default: with neither given, the sites facing each other along the dominant direction between the shapes, a tie to the lower index; with one given, the closest site of the other shape; a box has 0 top, 1 left, 2 bottom, 3 right; shape.sites lists them), id?: existing line to glue (else a new connector), preset?: straightConnector1\|bentConnector3\|curvedConnector3} → {id}` | `crates/engine/src/cmd/shape.rs:32` | *(qua dialog / panel / context menu / CLI)* |
| 224 | `shape.deletePoint` | `{path?: 0, index, id?}` | `crates/engine/src/cmd/points.rs:56` | *(qua dialog / panel / context menu / CLI)* |
| 225 | `shape.deleteSegment` | `{path?: 0, segment: index of the vertex ending it, id?}: removes a segment of a closed outline, which opens there; it starts at the segment's end and ends at its start` | `crates/engine/src/cmd/points.rs:57` | *(qua dialog / panel / context menu / CLI)* |
| 226 | `shape.editPoints` | `{on?: bool (default: toggle), id?} — enter or leave Edit Points for one selected shape; entering turns a preset into a freeform` | `crates/engine/src/cmd/points.rs:18` | shape_format.rs |
| 227 | `shape.effects` | `{shadow?: none\|outer\|inner\|perspective\|{color, blur, dist, dir}, glow?: none\|{color, radius}, softEdges?: pt, reflection?: none\|tight\|half\|full, bevel?: none\|circle\|…, threeD?: {camera?: preset, rotX?, rotY?, rotZ?: deg, z?: pt, bevelTop?, bevelBottom?: none\|circle\|…, bevelTopW?, bevelTopH?, bevelBottomW?, bevelBottomH?, depth?, contour?: pt, material?, lighting?, reset?: true}, shadowProps?: {color?, transparency?: 0..1, size?: 0.01..2 (1 = 100%), blur?: pt, dist?: pt, dir?: deg}, glowProps?: {color?, transparency?, radius?: pt}, reflectionProps?: {transparency?, size?: 0..1, dist?: pt, blur?: pt}, reset?, ids?} (at least one key) (the *Props keys adjust the current effect, adding a default one when there is none)` | `crates/engine/src/cmd/shape.rs:119` | galleries.rs |
| 228 | `shape.fill` | `{color? \| none?: true \| background?: true (the slide background shows through; shapes and text boxes only) \| gradient?: {stops: [[pos 0..1, color]], kind?: linear\|radial\|rectangular\|path, angle?: deg (linear), focus?: [l, t, r, b] fractions (radial, rectangular and path: where the first stop sits), rotateWithShape?: bool (false keeps linear and radial gradients upright on the slide; rectangular and path gradients turn with the shape when drawn)} \| picture?: base64 \| pattern?: {preset, fg, bg} \| transparency?: 0..1 \| reset?: true, ids?}; pictureProps?: {tile?: bool, offsetX?, offsetY?: pt, scaleX?, scaleY?: 0..10, align?: tl\|t\|tr\|l\|ctr\|r\|bl\|b\|br, mirror?: none\|x\|y\|xy, stretch?: [l, t, r, b] fractions, rotateWithShape?: bool} adjusts a picture fill; a group also formats its members` | `crates/engine/src/cmd/shape.rs:101` | galleries.rs, home.rs, shape_format.rs |
| 229 | `shape.flip` | `{axis: horizontal\|vertical, ids?}` | `crates/engine/src/cmd/shape.rs:89` | *(qua dialog / panel / context menu / CLI)* |
| 230 | `shape.freeform` | `{points: [[x, y], …] slide pt (≥ 2), closed?: bool (filled shape), smooth?: bool (curve through the points)} → {id}` | `crates/engine/src/cmd/shape.rs:41` | *(qua dialog / panel / context menu / CLI)* |
| 231 | `shape.insert` | `{preset: rect\|roundRect\|ellipse\|triangle\|rightArrow\|star5\|… (see shape.presets), rect: [x,y,w,h] pt, text?: string}` | `crates/engine/src/cmd/insert.rs:38` | *(qua dialog / panel / context menu / CLI)* |
| 232 | `shape.inspect` | `{id} → full shape JSON plus its effective box` | `crates/engine/src/cmd/inspect.rs:16` | *(qua dialog / panel / context menu / CLI)* |
| 233 | `shape.line` | `{color?, none?, width?: pt, dash?: solid\|dot\|dash\|lgDash\|dashDot\|sysDot\|sysDash, cap?: flat\|round\|square, join?: round\|bevel\|miter, compound?: single\|double\|thickThin\|thinThick\|triple, head?: none\|triangle\|stealth\|diamond\|oval\|arrow, tail?, headSize?: sm\|med\|lg, tailSize?, reset?, ids?} (at least one key); a group also formats its members` | `crates/engine/src/cmd/shape.rs:110` | galleries.rs, home.rs, picture_format.rs, shape_format.rs |
| 234 | `shape.lock` | `{locked?: bool (default: toggle), ids?} (a group locks or unlocks with everything in it)` | `crates/engine/src/cmd/shape.rs:148` | *(qua dialog / panel / context menu / CLI)* |
| 235 | `shape.merge` | `{op: union\|combine\|fragment\|intersect\|subtract, ids?: shapes in selection order (the first one's formatting is kept)} → {ids} (a shape inside a group is refused; ungroup it first)` | `crates/engine/src/cmd/merge.rs:22` | shape_format.rs |
| 236 | `shape.move` | `{dx?: pt (relative), dy?: pt (relative), ids?} \| {x?: pt (absolute), y?: pt (absolute), ids?}` | `crates/engine/src/cmd/shape.rs:60` | *(qua dialog / panel / context menu / CLI)* |
| 237 | `shape.moveHandle` | `{path?: 0, index, side: in\|out, x, y: slide pt, type?: smooth\|straight\|corner (default: read from the handles), id?}` | `crates/engine/src/cmd/points.rs:47` | *(qua dialog / panel / context menu / CLI)* |
| 238 | `shape.movePoint` | `{path?: 0, index, x, y: slide pt, id?}` | `crates/engine/src/cmd/points.rs:28` | *(qua dialog / panel / context menu / CLI)* |
| 239 | `shape.openPath` | `{path?: 0, index, id?} — break a closed outline at a point, which becomes its two ends` | `crates/engine/src/cmd/points.rs:75` | *(qua dialog / panel / context menu / CLI)* |
| 240 | `shape.pointType` | `{path?: 0, index, type: smooth\|straight\|corner, id?} — smooth: handles in line and equal; straight: in line; corner: independent` | `crates/engine/src/cmd/points.rs:38` | *(qua dialog / panel / context menu / CLI)* |
| 241 | `shape.points` | `{id?} → {id, paths: [[[x, y] slide pt]], types: [[smooth\|straight\|corner]], segments: [[straight\|curved\|null]]} vertices of a freeform and the segment ending at each` | `crates/engine/src/cmd/points.rs:27` | *(qua dialog / panel / context menu / CLI)* |
| 242 | `shape.presets` | `{} → [{name, label, category}]` | `crates/engine/src/cmd/insert.rs:57` | *(qua dialog / panel / context menu / CLI)* |
| 243 | `shape.quickStyle` | `{index: 0..41 (theme style row×accent), ids?}` | `crates/engine/src/cmd/shape.rs:128` | galleries.rs |
| 244 | `shape.rename` | `{name, id?}` | `crates/engine/src/cmd/shape.rs:137` | *(qua dialog / panel / context menu / CLI)* |
| 245 | `shape.resize` | `{w?: pt, h?: pt, lockAspect?: bool, ids?}` | `crates/engine/src/cmd/shape.rs:69` | arrange.rs |
| 246 | `shape.rotate` | `{deg?: absolute, by?: relative, ids?, gesture?: move\|end}` | `crates/engine/src/cmd/shape.rs:71` | *(qua dialog / panel / context menu / CLI)* |
| 247 | `shape.segmentType` | `{path?: 0, segment: index of the vertex ending it, type: straight\|curved, id?} — straight drops the segment's handles; curved gives it handles at its thirds` | `crates/engine/src/cmd/points.rs:66` | *(qua dialog / panel / context menu / CLI)* |
| 248 | `shape.setBounds` | `{x, y, w, h, ids?}` | `crates/engine/src/cmd/shape.rs:70` | *(qua dialog / panel / context menu / CLI)* |
| 249 | `shape.setDefault` | `{}` | `crates/engine/src/cmd/shape.rs:157` | *(qua dialog / panel / context menu / CLI)* |
| 250 | `shape.sites` | `{id} → [[x, y]] connection sites in slide points` | `crates/engine/src/cmd/shape.rs:59` | *(qua dialog / panel / context menu / CLI)* |
| 251 | `shape.sizePosition` | `{x?, y?: pt, w?, h?: pt, rot?: deg, scaleW?, scaleH?: percent of the current size (100 = unchanged), lockAspect?: bool, ids?} — with none of those keys, opens the dialog` | `crates/engine/src/cmd/shape.rs:80` | arrange.rs |
| 252 | `shape.smoothCorners` | `{smoothing: 0..100 (%), radius?: pt (default: the rounded rectangle's own), ids?} → rectangle outline with smoothed (squircle) corners` | `crates/engine/src/cmd/shape.rs:92` | shape_format.rs |
| 253 | `shape.visible` | `{visible?: bool, ids?}` | `crates/engine/src/cmd/shape.rs:147` | *(qua dialog / panel / context menu / CLI)* |
| 254 | `show.customShow` | `{name, slides: [index]} \| {name, delete: true}` | `crates/engine/src/cmd/review.rs:96` | *(qua dialog / panel / context menu / CLI)* |
| 255 | `show.fromCurrent` | `{}` | `crates/engine/src/cmd/review.rs:83` | slide_show.rs |
| 256 | `show.fromStart` | `{}` | `crates/engine/src/cmd/review.rs:82` | *(qua dialog / panel / context menu / CLI)* |
| 257 | `show.setup` | `{type?: speaker\|browsed\|kiosk, loop?: bool, noNarration?, noAnimation?, useTimings?, showMediaControls?, from?, to?, custom?: name}` | `crates/engine/src/cmd/review.rs:87` | slide_show.rs |
| 258 | `slide.actions` | `{index?} → {index, slideId, actions: [{owner, event, type, target, hyperlink}]}; lists shape click/hover actions and text-run links/hover actions (including table cells) without executing them` | `crates/engine/src/cmd/inspect.rs:15` | *(qua dialog / panel / context menu / CLI)* |
| 259 | `slide.colorAt` | `{slide?: index, x, y (slide units), scale?: px per unit (2)} → {color: \` | `crates/engine/src/cmd/file.rs:51` | *(qua dialog / panel / context menu / CLI)* |
| 260 | `slide.delete` | `{index?, ids?: [slide id]}` | `crates/engine/src/cmd/slide.rs:25` | *(qua dialog / panel / context menu / CLI)* |
| 261 | `slide.duplicate` | `{index?}` | `crates/engine/src/cmd/slide.rs:24` | home.rs |
| 262 | `slide.first` | `{}` | `crates/engine/src/cmd/slide.rs:38` | *(qua dialog / panel / context menu / CLI)* |
| 263 | `slide.fromOutline` | `{text, markdown?: bool (headings are slides, list items bullets)}` | `crates/engine/src/cmd/slide.rs:68` | *(qua dialog / panel / context menu / CLI)* |
| 264 | `slide.go` | `{index} \| {id}` | `crates/engine/src/cmd/slide.rs:35` | *(qua dialog / panel / context menu / CLI)* |
| 265 | `slide.hide` | `{index?, hidden?: bool}` | `crates/engine/src/cmd/slide.rs:42` | slide_show.rs |
| 266 | `slide.inspect` | `{index?} → the slide's shapes with ids, kinds, boxes, text, fills, animations, transition, notes (text, and notesBody with its formatting)` | `crates/engine/src/cmd/inspect.rs:14` | *(qua dialog / panel / context menu / CLI)* |
| 267 | `slide.last` | `{}` | `crates/engine/src/cmd/slide.rs:39` | *(qua dialog / panel / context menu / CLI)* |
| 268 | `slide.layout` | `{layout: name or kind, index?}` | `crates/engine/src/cmd/slide.rs:43` | *(qua dialog / panel / context menu / CLI)* |
| 269 | `slide.move` | `{from?: index, ids?: [slide id], to: index (counted without the moved slides)}` | `crates/engine/src/cmd/slide.rs:26` | *(qua dialog / panel / context menu / CLI)* |
| 270 | `slide.new` | `{layout?: layout name or kind (title, titleAndContent, sectionHeader, twoContent, comparison, titleOnly, blank, contentWithCaption, pictureWithCaption), at?: index, title?: text, body?: text}` | `crates/engine/src/cmd/slide.rs:15` | home.rs, insert.rs |
| 271 | `slide.next` | `{}` | `crates/engine/src/cmd/slide.rs:36` | *(qua dialog / panel / context menu / CLI)* |
| 272 | `slide.notes` | `{text \| body: formatted notes (as in slide.inspect's notesBody), index?, coalesce?: bool (default false)} (text keeps untouched formatting; coalesce joins consecutive editor changes on one slide)` | `crates/engine/src/cmd/slide.rs:45` | *(qua dialog / panel / context menu / CLI)* |
| 273 | `slide.previous` | `{}` | `crates/engine/src/cmd/slide.rs:37` | *(qua dialog / panel / context menu / CLI)* |
| 274 | `slide.rename` | `{name, index?}` | `crates/engine/src/cmd/slide.rs:54` | *(qua dialog / panel / context menu / CLI)* |
| 275 | `slide.reset` | `{index?}` | `crates/engine/src/cmd/slide.rs:44` | home.rs |
| 276 | `slide.reuse` | `{path? \| data: base64, name?, slides?: [index] (0-based, default all), keepFormatting?: bool (default false: use the destination theme), at?: index (default after the current slide)}` | `crates/engine/src/cmd/reuse.rs:169` | *(qua dialog / panel / context menu / CLI)* |
| 277 | `slide.reuseList` | `{path \| data: base64, name?} → {name, slides: [{index, title, hidden}]}: the slides of another presentation, for choosing which ones `slide.reuse` brings in` | `crates/engine/src/cmd/reuse.rs:160` | *(qua dialog / panel / context menu / CLI)* |
| 278 | `slide.selectRange` | `{to: index, from?: index (default the current slide), add?: bool (keep the slides already selected)}` | `crates/engine/src/cmd/slide.rs:40` | *(qua dialog / panel / context menu / CLI)* |
| 279 | `slide.selectSlides` | `{ids?: [slide id], indices?: [index], add?: bool, anchor?: slide id (the range anchor of a grid selection)}` | `crates/engine/src/cmd/slide.rs:41` | *(qua dialog / panel / context menu / CLI)* |
| 280 | `smartArt.addNode` | `{id?, index?, position?: after\|before\|below\|above\|assistant, text?} → {index} (default: after the last node)` | `crates/engine/src/cmd/smartart.rs:212` | smartart.rs |
| 281 | `smartArt.colors` | `{id?, colors: colorful\|range23\|range34\|range45\|range56\|accent1\|…\|accent6\|accent1Grad\|…\|accent6Grad} → {id, ids: the regenerated shapes}` | `crates/engine/src/cmd/smartart.rs:286` | smartart.rs |
| 282 | `smartArt.demote` | `{id?, index}` | `crates/engine/src/cmd/smartart.rs:231` | *(qua dialog / panel / context menu / CLI)* |
| 283 | `smartArt.fromText` | `{id?, kind?} → {id} (a text box or placeholder becomes a Diagram graphic in its place: one node per paragraph, indent levels kept)` | `crates/engine/src/cmd/smartart.rs:241` | *(qua dialog / panel / context menu / CLI)* |
| 284 | `smartArt.layout` | `{id?, kind: list\|blockList\|hBulletList\|process\|chevron\|verticalProcess\|stepUp\|cycle\|blockCycle\|radial\|hierarchy\|pyramid\|invertedPyramid\|matrix\|titledMatrix\|pictureList\|pictureCaption\|pictureProcess\|pictureHList\|timeline\|venn\|target\|textCycle\|continuousCycle\|horizontalHierarchy\|gridMatrix\|gear\|funnel\|segmentedCycle\|multidirectionalCycle\|orgChart\|halfCircleOrgChart\|cycleMatrix\|segmentedPyramid\|pie\|nameTitleOrgChart\|verticalBoxList\|trapezoidList\|tableList\|accentProcess\|continuousBlockProcess\|bendingProcess\|linearVenn\|stackedVenn\|nestedTarget} → {id, ids: the regenerated shapes}` | `crates/engine/src/cmd/smartart.rs:232` | *(qua dialog / panel / context menu / CLI)* |
| 285 | `smartArt.nodes` | `{id?} → {id, kind, nodes: [{text, level}]} (id: the Diagram group or one of its shapes; default the selection)` | `crates/engine/src/cmd/smartart.rs:194` | *(qua dialog / panel / context menu / CLI)* |
| 286 | `smartArt.picture` | `{id?, index, data?: base64 \| path?: string \| reset?: bool} (the node's picture placeholder in picture layouts)` | `crates/engine/src/cmd/smartart.rs:268` | *(qua dialog / panel / context menu / CLI)* |
| 287 | `smartArt.promote` | `{id?, index}` | `crates/engine/src/cmd/smartart.rs:230` | *(qua dialog / panel / context menu / CLI)* |
| 288 | `smartArt.removeNode` | `{id?, index} (its sub-points move up one level)` | `crates/engine/src/cmd/smartart.rs:221` | *(qua dialog / panel / context menu / CLI)* |
| 289 | `smartArt.setNodes` | `{id?, nodes?: [{text, level}], lines?: [string] (leading tabs set the level), index?, text?, title?} (index + text edits one node; title: its Name and Title box)` | `crates/engine/src/cmd/smartart.rs:203` | *(qua dialog / panel / context menu / CLI)* |
| 290 | `smartArt.style` | `{id?, style: flat\|subtle\|intense\|outline\|polished\|inset\|cartoon\|powder\|brick} → {id, ids: the regenerated shapes}` | `crates/engine/src/cmd/smartart.rs:277` | smartart.rs |
| 291 | `smartArt.toShapes` | `{id?} (the graphic becomes a plain group of its shapes; the outline is dropped)` | `crates/engine/src/cmd/smartart.rs:259` | *(qua dialog / panel / context menu / CLI)* |
| 292 | `smartArt.toText` | `{id?} → {id} (the graphic becomes a text box of its outline, bulleted by level)` | `crates/engine/src/cmd/smartart.rs:250` | *(qua dialog / panel / context menu / CLI)* |
| 293 | `table.borders` | `{which: all\|outside\|inside\|insideH\|insideV\|top\|bottom\|left\|right\|diagDown\|diagUp\|none, color?, width?: pt, dash?: solid\|dash\|dot…, cells?: [[r,c],…] (default: selected cells or all), id?}` | `crates/engine/src/cmd/table.rs:94` | table.rs |
| 294 | `table.cellAlign` | `{anchor?: top\|middle\|bottom (vertical; top when neither anchor nor align is given), align?: left\|center\|right\|justify (horizontal, applied to every paragraph of the cells), cells?, id?}` | `crates/engine/src/cmd/table.rs:112` | table.rs |
| 295 | `table.cellFill` | `{color? \| none?, cells?: [[r,c],…] (default: selected cells or all), id?}` | `crates/engine/src/cmd/table.rs:85` | table.rs |
| 296 | `table.cellMargins` | `{preset?: normal\|none\|narrow\|wide, left?, right?, top?, bottom?: pt, cells?, id?}` | `crates/engine/src/cmd/table.rs:103` | table.rs |
| 297 | `table.columnWidth` | `{col, width: pt, keepTotal?: bool (the next column absorbs the change), id?}` | `crates/engine/src/cmd/table.rs:125` | *(qua dialog / panel / context menu / CLI)* |
| 298 | `table.deleteColumn` | `{col?, id?}` | `crates/engine/src/cmd/table.rs:51` | *(qua dialog / panel / context menu / CLI)* |
| 299 | `table.deleteRow` | `{row?, id?}` | `crates/engine/src/cmd/table.rs:45` | *(qua dialog / panel / context menu / CLI)* |
| 300 | `table.distributeColumns` | `{id?}` | `crates/engine/src/cmd/table.rs:122` | table.rs |
| 301 | `table.distributeRows` | `{id?}` | `crates/engine/src/cmd/table.rs:121` | table.rs |
| 302 | `table.drawLine` | `{from: [x, y], to: [x, y] slide pt, id?: table (default: the one under `from`)} splits the cells the line crosses` | `crates/engine/src/cmd/table.rs:135` | *(qua dialog / panel / context menu / CLI)* |
| 303 | `table.eraseLine` | `{at: [x, y] slide pt, id?, tol?: pt (default 6)} merges the two cells on either side of the nearest border` | `crates/engine/src/cmd/table.rs:144` | *(qua dialog / panel / context menu / CLI)* |
| 304 | `table.insertColumnLeft` | `{col?, keepWidth?: bool (default false, as in PowerPoint: the table grows by the new column and the other widths stay; true: the other columns shrink in proportion so the table keeps its width), id?} the new column takes the width and cell formatting (fill, margins, anchor, text properties) of the column it is inserted beside` | `crates/engine/src/cmd/table.rs:27` | *(qua dialog / panel / context menu / CLI)* |
| 305 | `table.insertColumnRight` | `{col?, keepWidth?: bool (default false, as in PowerPoint: the table grows by the new column and the other widths stay; true: the other columns shrink in proportion so the table keeps its width), id?} the new column takes the width and cell formatting (fill, margins, anchor, text properties) of the column it is inserted beside` | `crates/engine/src/cmd/table.rs:36` | *(qua dialog / panel / context menu / CLI)* |
| 306 | `table.insertRowAbove` | `{row?, id?}` | `crates/engine/src/cmd/table.rs:15` | *(qua dialog / panel / context menu / CLI)* |
| 307 | `table.insertRowBelow` | `{row?, id?}` | `crates/engine/src/cmd/table.rs:21` | *(qua dialog / panel / context menu / CLI)* |
| 308 | `table.merge` | `{from: [r, c], to: [r, c], id?}` | `crates/engine/src/cmd/table.rs:57` | *(qua dialog / panel / context menu / CLI)* |
| 309 | `table.options` | `{headerRow?: bool, totalRow?: bool, bandedRows?: bool, firstColumn?: bool, lastColumn?: bool, bandedColumns?: bool, id?}` | `crates/engine/src/cmd/table.rs:76` | table.rs |
| 310 | `table.rowHeight` | `{row, height: pt, id?}` | `crates/engine/src/cmd/table.rs:134` | *(qua dialog / panel / context menu / CLI)* |
| 311 | `table.selectCells` | `{from: [r,c], to: [r,c], id?}` | `crates/engine/src/cmd/table.rs:153` | *(qua dialog / panel / context menu / CLI)* |
| 312 | `table.split` | `{cell?: [r, c] (else the edited cell), id?} \| {row?: index, col?: index, id?}` | `crates/engine/src/cmd/table.rs:58` | *(qua dialog / panel / context menu / CLI)* |
| 313 | `table.style` | `{style: medium2-accent1\|light1-accent2\|dark1-tx1\|grid\|none…, id?}` | `crates/engine/src/cmd/table.rs:67` | table.rs |
| 314 | `text.autocorrect` | `{on?, twoInitials?, sentenceCaps?, days?, capsLock?, fractions?, ordinals?, lists?: bool, add?: [from, to], remove?: from} → the options and the replacement list` | `crates/engine/src/cmd/text.rs:54` | *(qua dialog / panel / context menu / CLI)* |
| 315 | `text.commit` | `{text} — the input method's result replaces its composition, as one undo step` | `crates/engine/src/cmd/text.rs:76` | *(qua dialog / panel / context menu / CLI)* |
| 316 | `text.delete` | `{dir?: backward\|forward\|wordBackward\|wordForward} — the word directions are Ctrl+Backspace/Delete: they work from the start of a selection without deleting it` | `crates/engine/src/cmd/text.rs:85` | *(qua dialog / panel / context menu / CLI)* |
| 317 | `text.edit` | `{id?, at?: [paragraph, char], end?: bool, cell?: [row, col], notes?: bool}` | `crates/engine/src/cmd/text.rs:52` | *(qua dialog / panel / context menu / CLI)* |
| 318 | `text.exit` | `{}` | `crates/engine/src/cmd/text.rs:53` | *(qua dialog / panel / context menu / CLI)* |
| 319 | `text.find` | `{text, matchCase?: bool, wholeWords?: bool} → [{slide, shape (null = notes), cell?: [row, col], para, start, end}] (char offsets in the paragraph)` | `crates/engine/src/cmd/find.rs:14` | *(qua dialog / panel / context menu / CLI)* |
| 320 | `text.get` | `{id?} → {text, paragraphs}` | `crates/engine/src/cmd/text.rs:132` | *(qua dialog / panel / context menu / CLI)* |
| 321 | `text.insert` | `{text} (\\n = new paragraph, \\u000b = line break)` | `crates/engine/src/cmd/text.rs:63` | *(qua dialog / panel / context menu / CLI)* |
| 322 | `text.move` | `{to: left\|right\|up\|down\|wordLeft\|wordRight\|lineStart\|lineEnd\|paraStart\|paraEnd\|paraUp\|paraDown\|start\|end, extend?: bool} — left/right are on screen: in a right-to-left paragraph left goes forward` | `crates/engine/src/cmd/text.rs:118` | *(qua dialog / panel / context menu / CLI)* |
| 323 | `text.replace` | `{text, with, matchCase?, wholeWords?, at?: a text.find match (replace just that one; default: replace all)} → {replaced}` | `crates/engine/src/cmd/find.rs:23` | *(qua dialog / panel / context menu / CLI)* |
| 324 | `text.select` | `{anchor: [p, c], caret: [p, c]}` | `crates/engine/src/cmd/text.rs:119` | *(qua dialog / panel / context menu / CLI)* |
| 325 | `text.selectAll` | `{}` | `crates/engine/src/cmd/text.rs:120` | *(qua dialog / panel / context menu / CLI)* |
| 326 | `text.selectParagraph` | `{at?: [p, c]}` | `crates/engine/src/cmd/text.rs:122` | *(qua dialog / panel / context menu / CLI)* |
| 327 | `text.selectWord` | `{at?: [p, c]}` | `crates/engine/src/cmd/text.rs:121` | *(qua dialog / panel / context menu / CLI)* |
| 328 | `text.set` | `{id?, text, cell?: [r, c]} — replaces the whole text, keeping the first run's formatting` | `crates/engine/src/cmd/text.rs:123` | *(qua dialog / panel / context menu / CLI)* |
| 329 | `transition.applyAll` | `{}` | `crates/engine/src/cmd/transition.rs:42` | transitions.rs |
| 330 | `transition.list` | `{} → [{id, label, category, duration, options}]` | `crates/engine/src/cmd/transition.rs:43` | *(qua dialog / panel / context menu / CLI)* |
| 331 | `transition.options` | `{option, index?}` | `crates/engine/src/cmd/transition.rs:23` | transitions.rs |
| 332 | `transition.set` | `{kind: none\|morph\|fade\|push\|wipe\|split\|reveal\|cut\|randomBar\|shape\|uncover\|cover\|flash\|… (transition.list), option?, duration?: ms, index?}` | `crates/engine/src/cmd/transition.rs:14` | transitions.rs |
| 333 | `transition.sound` | `{builtin?: chime\|click\|camera\|whoosh\|drumRoll\|laser \| path? \| data: base64, name?, none?: true (No Sound), stopPrevious?: true, loop?: bool (Loop Until Next Sound), index?} — the sound plays as the slide comes in` | `crates/engine/src/cmd/transition.rs:33` | transitions.rs |
| 334 | `transition.timing` | `{duration?: ms, onClick?: bool, after?: ms \| null, index?}` | `crates/engine/src/cmd/transition.rs:24` | transitions.rs |
| 335 | `view.closeMaster` | `{}` | `crates/engine/src/cmd/design.rs:126` | masters.rs |
| 336 | `view.handoutMaster` | `{toggle?: bool} (creates the handout master with header, date, footer and page number if the deck has none)` | `crates/engine/src/cmd/design.rs:90` | *(qua dialog / panel / context menu / CLI)* |
| 337 | `view.notesMaster` | `{toggle?: bool} (creates the notes master with header, date, slide image, notes body, footer and page number if the deck has none)` | `crates/engine/src/cmd/design.rs:108` | *(qua dialog / panel / context menu / CLI)* |
| 338 | `view.slideMaster` | `{master?: index, layout?: index, toggle?: bool}` | `crates/engine/src/cmd/design.rs:89` | *(qua dialog / panel / context menu / CLI)* |
| 339 | `window.next` | `{index?}` | `crates/engine/src/cmd/file.rs:75` | *(qua dialog / panel / context menu / CLI)* |

## Phụ lục B — Danh sách đầy đủ 59 UI Catalog Commands thật (trích từ `crates/ui-egui/src/app/catalog.rs`)

| STT | UI Command ID | Source | Tham chiếu trong `ribbon/*.rs` |
|---|---|---|---|
| 1 | `animation.preview` | `crates/ui-egui/src/app/catalog.rs:59` | animations.rs |
| 2 | `app.about` | `crates/ui-egui/src/app/catalog.rs:68` | *(qua menu / phím tắt / dialog / backstage)* |
| 3 | `app.backstage` | `crates/ui-egui/src/app/catalog.rs:118` | *(qua menu / phím tắt / dialog / backstage)* |
| 4 | `app.browseThemeDialog` | `crates/ui-egui/src/app/catalog.rs:83` | design.rs, masters.rs |
| 5 | `app.changePictureDialog` | `crates/ui-egui/src/app/catalog.rs:77` | picture_format.rs |
| 6 | `app.checkUpdates` | `crates/ui-egui/src/app/catalog.rs:69` | *(qua menu / phím tắt / dialog / backstage)* |
| 7 | `app.closePresentation` | `crates/ui-egui/src/app/catalog.rs:119` | *(qua menu / phím tắt / dialog / backstage)* |
| 8 | `app.compareDialog` | `crates/ui-egui/src/app/catalog.rs:84` | review.rs |
| 9 | `app.dialog` | `crates/ui-egui/src/app/catalog.rs:130` | chart.rs, home.rs, insert.rs, masters.rs, picture_format.rs, playback.rs, review.rs, shape_format.rs, slide_show.rs |
| 10 | `app.exportDialog` | `crates/ui-egui/src/app/catalog.rs:82` | *(qua menu / phím tắt / dialog / backstage)* |
| 11 | `app.find` | `crates/ui-egui/src/app/catalog.rs:131` | home.rs |
| 12 | `app.forgetRecent` | `crates/ui-egui/src/app/catalog.rs:74` | *(qua menu / phím tắt / dialog / backstage)* |
| 13 | `app.home` | `crates/ui-egui/src/app/catalog.rs:60` | *(qua menu / phím tắt / dialog / backstage)* |
| 14 | `app.insertAudioDialog` | `crates/ui-egui/src/app/catalog.rs:78` | insert.rs |
| 15 | `app.insertPictureDialog` | `crates/ui-egui/src/app/catalog.rs:75` | home.rs, insert.rs |
| 16 | `app.insertVideoDialog` | `crates/ui-egui/src/app/catalog.rs:80` | insert.rs |
| 17 | `app.language` | `crates/ui-egui/src/app/catalog.rs:72` | *(qua menu / phím tắt / dialog / backstage)* |
| 18 | `app.links` | `crates/ui-egui/src/app/catalog.rs:94` | *(qua menu / phím tắt / dialog / backstage)* |
| 19 | `app.openDialog` | `crates/ui-egui/src/app/catalog.rs:120` | *(qua menu / phím tắt / dialog / backstage)* |
| 20 | `app.palette` | `crates/ui-egui/src/app/catalog.rs:122` | *(qua menu / phím tắt / dialog / backstage)* |
| 21 | `app.pasteSpecial` | `crates/ui-egui/src/app/catalog.rs:121` | *(qua menu / phím tắt / dialog / backstage)* |
| 22 | `app.phoneControl` | `crates/ui-egui/src/app/catalog.rs:21` | slide_show.rs |
| 23 | `app.preferences` | `crates/ui-egui/src/app/catalog.rs:123` | *(qua menu / phím tắt / dialog / backstage)* |
| 24 | `app.print` | `crates/ui-egui/src/app/catalog.rs:64` | *(qua menu / phím tắt / dialog / backstage)* |
| 25 | `app.qat` | `crates/ui-egui/src/app/catalog.rs:88` | *(qua menu / phím tắt / dialog / backstage)* |
| 26 | `app.replace` | `crates/ui-egui/src/app/catalog.rs:132` | home.rs |
| 27 | `app.reuseSlidesDialog` | `crates/ui-egui/src/app/catalog.rs:79` | home.rs |
| 28 | `app.saveAsDialog` | `crates/ui-egui/src/app/catalog.rs:116` | *(qua menu / phím tắt / dialog / backstage)* |
| 29 | `app.smartArtPictureDialog` | `crates/ui-egui/src/app/catalog.rs:76` | smartart.rs |
| 30 | `file.save` | `crates/ui-egui/src/app/catalog.rs:115` | *(qua menu / phím tắt / dialog / backstage)* |
| 31 | `review.thesaurusPane` | `crates/ui-egui/src/app/catalog.rs:133` | review.rs |
| 32 | `show.end` | `crates/ui-egui/src/app/catalog.rs:58` | *(qua menu / phím tắt / dialog / backstage)* |
| 33 | `show.fromCurrent` | `crates/ui-egui/src/app/catalog.rs:114` | slide_show.rs |
| 34 | `show.keepCursor` | `crates/ui-egui/src/app/catalog.rs:57` | *(qua menu / phím tắt / dialog / backstage)* |
| 35 | `show.presenter` | `crates/ui-egui/src/app/catalog.rs:53` | slide_show.rs |
| 36 | `show.start` | `crates/ui-egui/src/app/catalog.rs:113` | slide_show.rs |
| 37 | `tool.set` | `crates/ui-egui/src/app/catalog.rs:95` | home.rs, shape_format.rs, states.rs |
| 38 | `view.collapseRibbon` | `crates/ui-egui/src/app/catalog.rs:127` | *(qua menu / phím tắt / dialog / backstage)* |
| 39 | `view.dark` | `crates/ui-egui/src/app/catalog.rs:48` | title_bar.rs, view.rs |
| 40 | `view.fit` | `crates/ui-egui/src/app/catalog.rs:126` | view.rs |
| 41 | `view.grayscale` | `crates/ui-egui/src/app/catalog.rs:49` | view.rs |
| 42 | `view.gridOptions` | `crates/ui-egui/src/app/catalog.rs:35` | view.rs |
| 43 | `view.gridlines` | `crates/ui-egui/src/app/catalog.rs:128` | view.rs |
| 44 | `view.guides` | `crates/ui-egui/src/app/catalog.rs:129` | view.rs |
| 45 | `view.handoutPerPage` | `crates/ui-egui/src/app/catalog.rs:96` | masters.rs, states.rs |
| 46 | `view.newWindow` | `crates/ui-egui/src/app/catalog.rs:50` | view.rs |
| 47 | `view.normal` | `crates/ui-egui/src/app/catalog.rs:25` | *(qua menu / phím tắt / dialog / backstage)* |
| 48 | `view.notes` | `crates/ui-egui/src/app/catalog.rs:30` | view.rs |
| 49 | `view.notesPage` | `crates/ui-egui/src/app/catalog.rs:28` | *(qua menu / phím tắt / dialog / backstage)* |
| 50 | `view.outline` | `crates/ui-egui/src/app/catalog.rs:26` | *(qua menu / phím tắt / dialog / backstage)* |
| 51 | `view.pane` | `crates/ui-egui/src/app/catalog.rs:44` | animations.rs, arrange.rs, design.rs, galleries.rs, home.rs, masters.rs, review.rs, shape_format.rs, smartart.rs, states.rs, title_bar.rs |
| 52 | `view.reading` | `crates/ui-egui/src/app/catalog.rs:29` | view.rs |
| 53 | `view.ruler` | `crates/ui-egui/src/app/catalog.rs:31` | view.rs |
| 54 | `view.sorter` | `crates/ui-egui/src/app/catalog.rs:27` | *(qua menu / phím tắt / dialog / backstage)* |
| 55 | `view.tab` | `crates/ui-egui/src/app/catalog.rs:46` | *(qua menu / phím tắt / dialog / backstage)* |
| 56 | `view.zoom` | `crates/ui-egui/src/app/catalog.rs:41` | view.rs |
| 57 | `view.zoomDialog` | `crates/ui-egui/src/app/catalog.rs:42` | view.rs |
| 58 | `view.zoomIn` | `crates/ui-egui/src/app/catalog.rs:124` | *(qua menu / phím tắt / dialog / backstage)* |
| 59 | `view.zoomOut` | `crates/ui-egui/src/app/catalog.rs:125` | *(qua menu / phím tắt / dialog / backstage)* |
