//! Compact desktop ribbon grounded in the operator's supplied screenshots.
//! Uses the application's original icon registry and registered commands.
use super::{Icon, SlideApp, Ui, bar_sep, flat_tool};
use crate::theme::Tokens;
use craft::keymap::CommandRef;
use craft::ui::runtime::commands;
use egui::{Color32, CornerRadius, FontId, Rect, Sense, Stroke, pos2, vec2};
use serde_json::{Value, json};

fn tool(ui: &mut Ui, icon: Icon, label: &str, active: bool, t: &Tokens) -> egui::Response {
    flat_tool(ui, Some(icon), label, active, t)
}

fn action(ui: &mut Ui, icon: Icon, label: &str, id: &str, params: Value, t: &Tokens) -> bool {
    let state = commands::resolve(ui.ctx(), id);
    let response = ui.add_enabled_ui(state.enabled, |ui| tool(ui, icon, label, state.checked.unwrap_or(false), t)).inner;
    let response = response.on_hover_text(state.hint.as_deref().unwrap_or(label));
    if response.clicked() {
        let _ = commands::fire(ui.ctx(), CommandRef::with_params(id, params), commands::FireSource::Pointer);
    }
    response.clicked()
}

fn menu(ui: &mut Ui, icon: Icon, label: &str, t: &Tokens, body: impl FnOnce(&mut Ui)) {
    let response = tool(ui, icon, label, false, t);
    egui::Popup::menu(&response).show(body);
}

fn item(app: &mut SlideApp, ui: &mut Ui, label: &str, command: &str, params: Value) {
    let state = commands::resolve(ui.ctx(), command);
    if ui.add_enabled(state.enabled, egui::Button::new(label).frame(false)).clicked() {
        let _ = app.run(command, params);
        ui.close();
    }
}

/// Use document layout IDs: imported decks can contain custom and identically named layouts.
pub(super) fn layouts(app: &mut SlideApp, ui: &mut Ui) {
    let Some(document) = app.session.active() else { return };
    let current = document.current_slide().map(|slide| slide.layout);
    let masters: Vec<_> = document
        .doc
        .masters
        .iter()
        .map(|master| (master.name.clone(), master.layouts.iter().map(|layout| (layout.id, layout.name.clone())).collect::<Vec<_>>()))
        .collect();
    let enabled = commands::resolve(ui.ctx(), "slide.layout").enabled;
    egui::ScrollArea::vertical().max_height(320.0).show(ui, |ui| {
        for (master, entries) in &masters {
            if masters.len() > 1 {
                ui.label(master);
            }
            for (id, name) in entries {
                ui.push_id(id.0, |ui| {
                    if ui.add_enabled(enabled, egui::Button::selectable(current == Some(*id), tl!(name.as_str()))).clicked() {
                        let _ = app.run("slide.layout", json!({"layout":id.0}));
                        ui.close();
                    }
                });
            }
        }
    });
}

fn header_frame(t: &Tokens) -> egui::Frame {
    egui::Frame::new().fill(t.card).stroke(Stroke::new(0.7, t.border)).corner_radius(CornerRadius::same(3))
}

pub(super) fn header_actions(app: &mut SlideApp, ui: &mut Ui, t: &Tokens, wide: bool) {
    ui.spacing_mut().item_spacing.x = 4.0;
    let labels: &[&str] = if wide {
        &["Bình luận", "Trợ lý AI", "Chiếu ngay", "Xuất ▾"]
    } else {
        &["Chiếu ngay", "Xuất ▾"]
    };
    let content_width: f32 =
        labels.iter().map(|label| ui.painter().layout_no_wrap((*label).to_owned(), FontId::proportional(13.0), t.text).size().x + 39.0).sum();
    let room = (ui.available_width() - content_width - 4.0 * labels.len().saturating_sub(1) as f32 - 8.0).max(0.0);
    ui.add_space(room);
    if wide {
        header_frame(t).show(ui, |ui| {
            action(ui, Icon::CommentsBubble, "Bình luận", "view.pane", json!({"pane":"comments","toggle":true}), t);
        });
        header_frame(t).show(ui, |ui| {
            action(ui, Icon::Sparkle, "Trợ lý AI", "view.pane", json!({"pane":"assistant","toggle":true}), t);
        });
    }
    header_frame(t).show(ui, |ui| {
        action(ui, Icon::PlayFromStart, "Chiếu ngay", "show.fromCurrent", json!({}), t);
    });
    let mut export_style = *t;
    export_style.text = Color32::WHITE;
    export_style.hover = Color32::from_rgb(169, 54, 11);
    export_style.pressed = Color32::from_rgb(140, 48, 11);
    let response = egui::Frame::new()
        .fill(Color32::from_rgb(194, 65, 12))
        .corner_radius(CornerRadius::same(4))
        .show(ui, |ui| tool(ui, Icon::Export, "Xuất ▾", false, &export_style))
        .inner;
    egui::Popup::menu(&response).show(|ui| {
        item(app, ui, "Lưu bản sao (.pptx / .odp)…", "app.backstage", json!({"page":"saveAs"}));
        item(app, ui, "Xuất PDF hoặc ảnh…", "app.exportDialog", json!({}));
    });
}

pub(super) fn clipboard(_app: &mut SlideApp, ui: &mut Ui, t: &Tokens) {
    menu(ui, Icon::Paste, "", t, |ui| {
        for (icon, label, id) in [(Icon::Paste, "Dán", "edit.paste"), (Icon::Cut, "Cắt", "edit.cut"), (Icon::Copy, "Sao chép", "edit.copy")] {
            if action(ui, icon, label, id, json!({}), t) {
                ui.close();
            }
        }
    });
    action(ui, Icon::FormatPainter, "", "format.painter", json!({}), t);
    action(ui, Icon::DeleteSlide, "", "edit.delete", json!({}), t);
    bar_sep(ui, t);
}

pub(super) fn hide_slide(ui: &mut Ui, t: &Tokens) {
    action(ui, Icon::EyeOff, "", "slide.hide", json!({}), t);
}

pub(super) fn font_sizes(ui: &mut Ui, t: &Tokens) {
    action(ui, Icon::FontGrow, "", "format.grow", json!({}), t);
    action(ui, Icon::FontShrink, "", "format.shrink", json!({}), t);
}

pub(super) fn home_drawing(app: &mut SlideApp, ui: &mut Ui, t: &Tokens) {
    menu(ui, Icon::ShapeFill, "▾", t, |ui| {
        for (label, color) in [("Xanh", "#2E6FD8"), ("Cam", "#E85D1A"), ("Đỏ", "#C82828"), ("Trắng", "#FFFFFF")] {
            item(app, ui, label, "shape.fill", json!({"color":color}));
        }
        item(app, ui, "Không tô", "shape.fill", json!({"none":true}));
    });
    menu(ui, Icon::Arrange, "▾", t, |ui| {
        for (label, id) in [
            ("Đưa lên trên cùng", "arrange.bringToFront"),
            ("Đưa xuống dưới cùng", "arrange.sendToBack"),
            ("Nhóm", "arrange.group"),
            ("Bỏ nhóm", "arrange.ungroup"),
            ("Xoay trái", "arrange.rotateLeft"),
            ("Xoay phải", "arrange.rotateRight"),
        ] {
            item(app, ui, label, id, json!({}));
        }
        ui.separator();
        for (label, edge) in [("Căn trái", "left"), ("Căn giữa", "center"), ("Căn phải", "right")] {
            item(app, ui, label, "arrange.align", json!({"edge":edge}));
        }
    });
    action(ui, Icon::Search, "Tìm", "app.dialog", json!({"id":"find"}), t);
}

pub(super) fn animations(app: &mut SlideApp, ui: &mut Ui, t: Tokens) {
    action(ui, Icon::Preview, "Xem trước", "animation.preview", json!({}), &t);
    bar_sep(ui, &t);
    for (name, effect) in [("Xuất hiện", "appear"), ("Mờ dần", "fade"), ("Bay vào", "fly"), ("Phóng to", "zoom"), ("Xoay", "spin")] {
        action(ui, Icon::AnimEntrance, name, "animation.set", json!({"effect":effect}), &t);
    }
    menu(ui, Icon::AddAnimation, "Thêm hiệu ứng ▾", &t, |ui| {
        for (name, effect) in [("Xuất hiện", "appear"), ("Mờ dần", "fade"), ("Nhấp nháy", "pulse"), ("Thoát mờ", "fadeOut")] {
            item(app, ui, name, "animation.add", json!({"effect":effect}));
        }
    });
    bar_sep(ui, &t);
    action(ui, Icon::AnimationPane, "Ngăn hoạt ảnh", "view.pane", json!({"pane":"animation","toggle":true}), &t);
}

pub(super) fn slide_show(app: &mut SlideApp, ui: &mut Ui, t: Tokens) {
    action(ui, Icon::PlayFromStart, "Từ đầu", "show.start", json!({}), &t);
    action(ui, Icon::PlayFromCurrent, "Từ trang hiện tại", "show.fromCurrent", json!({}), &t);
    action(ui, Icon::PresenterView, "Dạng xem diễn giả", "show.start", json!({"presenter":true}), &t);
    bar_sep(ui, &t);
    action(ui, Icon::CustomShow, "Trình chiếu tùy chỉnh", "app.dialog", json!({"id":"customShow"}), &t);
    action(ui, Icon::RehearseTimings, "Tập thời gian", "show.start", json!({"rehearse":true}), &t);
    menu(ui, Icon::SetUpShow, "Thiết lập ▾", &t, |ui| {
        item(app, ui, "Thiết lập trình chiếu…", "app.dialog", json!({"id":"setupShow"}));
        item(app, ui, "Ẩn/hiện trang chiếu", "slide.hide", json!({}));
        item(app, ui, "Điều khiển bằng điện thoại…", "app.phoneControl", json!({"on":true}));
    });
}

pub(super) fn insert(app: &mut SlideApp, ui: &mut Ui, t: Tokens) {
    action(ui, Icon::NewSlide, "Trang mới", "slide.new", json!({}), &t);
    bar_sep(ui, &t);
    action(ui, Icon::TextBox, "Hộp văn bản", "insert.textBox", json!({}), &t);
    menu(ui, Icon::Table, "Bảng ▾", &t, |ui| {
        for n in [2, 3, 4, 5] {
            item(app, ui, &format!("Bảng {n} × {n}"), "insert.table", json!({"rows":n,"cols":n}));
        }
        item(app, ui, "Chèn bảng…", "app.dialog", json!({"id":"table"}));
    });
    menu(ui, Icon::Picture, "Ảnh ▾", &t, |ui| {
        item(app, ui, "Ảnh từ máy…", "app.insertPictureDialog", json!({}));
        item(app, ui, "Album ảnh…", "app.dialog", json!({"id":"photoAlbum"}));
    });
    action(ui, Icon::Video, "Video", "app.insertVideoDialog", json!({}), &t);
    action(ui, Icon::Audio, "Âm thanh", "app.insertAudioDialog", json!({}), &t);
    bar_sep(ui, &t);
    menu(ui, Icon::Shapes, "Hình dạng ▾", &t, |ui| {
        for (name, preset) in [
            ("Chữ nhật", "rect"),
            ("Bo góc", "roundRect"),
            ("Elip", "ellipse"),
            ("Tam giác", "triangle"),
            ("Mũi tên", "rightArrow"),
            ("Ngôi sao", "star5"),
        ] {
            item(app, ui, name, "shape.insert", json!({"preset":preset}));
        }
    });
    menu(ui, Icon::Icons, "Biểu tượng ▾", &t, |ui| {
        egui::ScrollArea::vertical().max_height(300.0).show(ui, |ui| {
            for icon in deckcraft_engine::icons::icons() {
                item(app, ui, icon.label, "insert.icon", json!({"name":icon.name}));
            }
        });
    });
    action(ui, Icon::SmartArt, "Sơ đồ", "app.dialog", json!({"id":"smartart"}), &t);
    menu(ui, Icon::Chart, "Biểu đồ ▾", &t, |ui| {
        for (label, kind) in [("Cột", "column"), ("Đường", "line"), ("Tròn", "pie"), ("Thanh ngang", "bar")] {
            item(app, ui, label, "insert.chart", json!({"type":kind}));
        }
    });
    bar_sep(ui, &t);
    action(ui, Icon::Link, "Liên kết", "app.dialog", json!({"id":"hyperlink"}), &t);
    menu(ui, Icon::HeaderFooter, "Văn bản khác ▾", &t, |ui| {
        item(app, ui, "Chữ nghệ thuật", "insert.wordArt", json!({"text":"VietSlide"}));
        for (label, id) in [("Đầu trang và chân trang", "headerFooter"), ("Công thức", "equation"), ("Ký hiệu", "symbol")] {
            item(app, ui, label, "app.dialog", json!({"id":id}));
        }
    });
}

pub(super) fn draw(app: &mut SlideApp, ui: &mut Ui, t: Tokens) {
    action(ui, Icon::Undo, "", "edit.undo", json!({}), &t);
    bar_sep(ui, &t);
    if ink_button(ui, "Chọn", "select", Color32::TRANSPARENT, app.session.tool.kind == deckcraft_engine::ToolKind::Select, &t) {
        let _ = app.run("tool.set", json!({"kind":"select"}));
    }
    for (label, mode, color, width) in [
        ("Tẩy", "eraser", [0, 0, 0], 2.0),
        ("Bút đen", "pen", [20, 20, 20], 1.5),
        ("Bút đỏ", "pen", [200, 30, 40], 1.5),
        ("Dạ quang", "highlighter", [255, 230, 0], 10.0),
    ] {
        let color = deckcraft_color::Rgba::rgb(color[0], color[1], color[2]);
        let selected = matches!(&app.session.tool.kind,deckcraft_engine::ToolKind::Ink{mode:m,color:c,..} if m==mode && *c==color);
        if ink_button(ui, label, mode, Color32::from_rgb(color.r, color.g, color.b), selected, &t) {
            let _ = app.run("tool.set", json!({"kind":"ink","mode":mode,"color":color,"width":width}));
        }
    }
    bar_sep(ui, &t);
    action(ui, Icon::Ruler, "Thước", "view.ruler", json!({}), &t);
    action(ui, Icon::InkToShape, "Mực thành hình", "draw.inkToShape", json!({}), &t);
}

/// Original, scalable palette silhouettes; no external product artwork.
fn ink_button(ui: &mut Ui, label: &str, mode: &str, color: Color32, selected: bool, t: &Tokens) -> bool {
    let (r, response) = ui.allocate_exact_size(vec2(30.0, 30.0), Sense::click());
    response.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, ui.is_enabled(), selected, label));
    if selected || response.hovered() || response.has_focus() {
        ui.painter().rect_filled(r, CornerRadius::same(3), t.hover);
        ui.painter().rect_stroke(r, CornerRadius::same(3), Stroke::new(0.8, t.border), egui::StrokeKind::Inside);
    }
    let x = r.center().x;
    let top = r.top() + 2.0;
    let p = ui.painter();
    match mode {
        "select" => {
            p.add(egui::Shape::convex_polygon(
                vec![pos2(x - 5.0, top + 3.0), pos2(x + 6.0, top + 12.0), pos2(x - 5.0, top + 20.0)],
                t.card,
                Stroke::new(1.0, t.text),
            ));
            p.line_segment([pos2(x, top + 14.0), pos2(x + 4.0, top + 23.0)], Stroke::new(1.5, t.text));
        }
        "eraser" => {
            let body = Rect::from_min_size(pos2(x - 4.0, top), vec2(8.0, 24.0));
            p.rect_filled(body, CornerRadius::same(1), Color32::from_rgb(247, 219, 151));
            p.rect_filled(Rect::from_min_size(pos2(x - 4.0, top + 17.0), vec2(8.0, 7.0)), CornerRadius::same(1), Color32::from_rgb(153, 82, 181));
            p.rect_stroke(body, CornerRadius::same(1), Stroke::new(0.8, t.text), egui::StrokeKind::Inside);
        }
        _ => {
            let width = if mode == "highlighter" { 12.0 } else { 7.0 };
            p.rect_filled(Rect::from_min_size(pos2(x - width / 2.0, top), vec2(width, 16.0)), CornerRadius::same(1), color);
            p.line_segment([pos2(x - width / 2.0, top + 4.0), pos2(x + width / 2.0, top + 4.0)], Stroke::new(0.7, t.text));
            p.add(egui::Shape::convex_polygon(
                vec![pos2(x - width / 2.0, top + 16.0), pos2(x + width / 2.0, top + 16.0), pos2(x, top + 25.0)],
                Color32::from_gray(30),
                Stroke::NONE,
            ));
            if mode == "highlighter" {
                p.line_segment([pos2(x - 3.0, top + 24.0), pos2(x + 3.0, top + 24.0)], Stroke::new(2.5, color));
            }
        }
    }
    response.on_hover_text(label).clicked()
}

pub(super) fn design(app: &mut SlideApp, ui: &mut Ui, t: Tokens) {
    let themes = deckcraft_model::theme::builtin_themes();
    let current = app.session.active().and_then(|d| d.doc.masters.first()).map(|m| m.theme.name.clone()).unwrap_or_default();
    for theme in themes.iter().take(6) {
        let colors = [
            theme.colors.get(deckcraft_color::SchemeSlot::Accent1),
            theme.colors.get(deckcraft_color::SchemeSlot::Accent2),
            theme.colors.get(deckcraft_color::SchemeSlot::Accent3),
        ];
        let (rect, response) = ui.allocate_exact_size(vec2(54.0, 30.0), Sense::click());
        response.widget_info(|| {
            egui::WidgetInfo::selected(
                egui::Role::RadioButton,
                ui.is_enabled(),
                current == theme.name,
                crate::flavor::display_theme_name(&theme.name).as_ref(),
            )
        });
        let background = theme.colors.get(deckcraft_color::SchemeSlot::Lt1);
        let foreground = theme.colors.get(deckcraft_color::SchemeSlot::Dk1);
        let bg = Color32::from_rgb(background.r, background.g, background.b);
        ui.painter().rect_filled(rect, CornerRadius::same(2), bg);
        ui.painter().rect_stroke(
            rect,
            CornerRadius::same(2),
            Stroke::new(if current == theme.name { 1.3 } else { 0.6 }, if current == theme.name { t.text_dim } else { t.border }),
            egui::StrokeKind::Inside,
        );
        ui.painter().text(
            pos2(rect.left() + 6.0, rect.top() + 3.0),
            egui::Align2::LEFT_TOP,
            "Aa",
            FontId::proportional(13.0),
            Color32::from_rgb(foreground.r, foreground.g, foreground.b),
        );
        for (i, c) in colors.iter().enumerate() {
            ui.painter().rect_filled(
                Rect::from_min_size(pos2(rect.left() + 6.0 + i as f32 * 8.0, rect.bottom() - 6.0), vec2(6.0, 2.5)),
                0,
                Color32::from_rgb(c.r, c.g, c.b),
            );
        }
        if response.on_hover_text(crate::flavor::display_theme_name(&theme.name).as_ref()).clicked() {
            let _ = app.run("design.theme", json!({"name":theme.name}));
        }
    }
    menu(ui, Icon::Themes, "▾", &t, |ui| {
        for theme in &themes {
            item(app, ui, crate::flavor::display_theme_name(&theme.name).as_ref(), "design.theme", json!({"name":theme.name}));
        }
        item(app, ui, "Duyệt chủ đề…", "app.browseThemeDialog", json!({}));
    });
    bar_sep(ui, &t);
    variant_swatches(app, ui, &t);
    menu(ui, Icon::Variants, "▾", &t, |ui| {
        for i in 0..4 {
            item(app, ui, &format!("Biến thể {}", i + 1), "design.variant", json!({"index":i}));
        }
        item(app, ui, "Màu chủ đề…", "app.dialog", json!({"id":"themeColors"}));
        item(app, ui, "Phông chủ đề…", "app.dialog", json!({"id":"themeFonts"}));
    });
    menu(ui, Icon::Layout, "Bố cục ▾", &t, |ui| layouts(app, ui));
    action(ui, Icon::SlideSize, "Kích thước trang", "app.dialog", json!({"id":"slideSize"}), &t);
    action(ui, Icon::FormatBackground, "Nền", "view.pane", json!({"pane":"background","toggle":true}), &t);
    bar_sep(ui, &t);
    action(ui, Icon::DesignIdeas, "Gợi ý thiết kế", "view.pane", json!({"pane":"designer","toggle":true}), &t);
}

fn variant_swatches(app: &mut SlideApp, ui: &mut Ui, t: &Tokens) {
    let data = app.session.execute("design.variants", &json!({})).unwrap_or_default();
    let Some(variants) = data["variants"].as_array() else { return };
    for (index, variant) in variants.iter().enumerate() {
        let selected = data["current"].as_u64() == Some(index as u64);
        let label = format!("Biến thể {}", index + 1);
        let (rect, response) = ui.allocate_exact_size(vec2(44.0, 30.0), Sense::click());
        response.widget_info(|| egui::WidgetInfo::selected(egui::Role::RadioButton, ui.is_enabled(), selected, &label));
        let color = |i: usize| {
            variant["colors"][i].as_str().and_then(deckcraft_color::Rgba::from_hex).map(|c| Color32::from_rgb(c.r, c.g, c.b)).unwrap_or(t.card)
        };
        ui.painter().rect_filled(rect, CornerRadius::same(2), color(1));
        ui.painter().rect_stroke(rect, CornerRadius::same(2), Stroke::new(if selected { 1.3 } else { 0.6 }, t.border), egui::StrokeKind::Inside);
        for i in 0..5 {
            ui.painter().rect_filled(
                Rect::from_min_size(pos2(rect.left() + 5.0 + i as f32 * 6.5, rect.bottom() - 7.0), vec2(5.0, 3.0)),
                0,
                color(i + 4),
            );
        }
        if response.on_hover_text(label).clicked() {
            let _ = app.run("design.variant", json!({"index":index}));
        }
    }
}

pub(super) fn transitions(app: &mut SlideApp, ui: &mut Ui, t: Tokens) {
    let state = app.session.execute("slide.inspect", &json!({})).unwrap_or_default();
    let kind = state["transition"]["kind"].as_str().or_else(|| state["transition"].as_str()).unwrap_or("none");
    if ui.add_enabled_ui(kind != "none", |ui| tool(ui, Icon::Preview, "Xem trước", false, &t)).inner.clicked() {
        super::super::transitions::preview(app, ui);
    }
    bar_sep(ui, &t);
    for (label, id, icon) in [
        ("Không", "none", Icon::Slide),
        ("Biến hình", "morph", Icon::Shapes),
        ("Cắt", "cut", Icon::ViewNormal),
        ("Mờ dần", "fade", Icon::DuplicateSlide),
        ("Đẩy", "push", Icon::Arrange),
        ("Quét", "wipe", Icon::Slide),
    ] {
        if tool(ui, icon, label, kind == id, &t).clicked() {
            let _ = app.run("transition.set", json!({"kind":id}));
        }
    }
    menu(ui, Icon::EffectOptions, "Thêm ▾", &t, |ui| {
        for (label, id) in [("Tách", "split"), ("Mở", "reveal"), ("Phủ", "cover"), ("Lật", "flip")] {
            item(app, ui, label, "transition.set", json!({"kind":id}));
        }
    });
    bar_sep(ui, &t);
    let mut ms = state["transition"]["durationMs"].as_f64().unwrap_or(500.0) / 1000.0;
    ui.label("Thời lượng");
    if ui.add_enabled(kind != "none", egui::DragValue::new(&mut ms).range(0.05..=60.0).speed(0.1).suffix(" s")).changed() {
        let _ = app.run("transition.timing", json!({"duration":(ms*1000.0).round() as u64}));
    }
    bar_sep(ui, &t);
    action(ui, Icon::ApplyToAll, "Áp dụng tất cả", "transition.applyAll", json!({}), &t);
}

pub(super) fn review(app: &mut SlideApp, ui: &mut Ui, t: Tokens) {
    menu(ui, Icon::Spelling, "Kiểm lỗi ▾", &t, |ui| {
        if ui.add(egui::Button::new("Kiểm lỗi tiếng Việt bằng AI").frame(false)).clicked() {
            crate::assistant::open_chat_prompt(app, "Kiểm tra lỗi chính tả, câu chữ và diễn đạt tiếng Việt trên trang chiếu hiện tại.");
            ui.close();
        }
        if ui.add(egui::Button::new("Dịch trang chiếu bằng AI").frame(false)).clicked() {
            crate::assistant::open_chat_prompt(app, "Dịch toàn bộ nội dung trên trang chiếu hiện tại sang tiếng Anh tự nhiên, giữ nguyên bố cục.");
            ui.close();
        }
        ui.separator();
        item(app, ui, "Chính tả…", "app.dialog", json!({"id":"spelling"}));
    });
    action(ui, Icon::Accessibility, "Kiểm tra trợ năng", "app.dialog", json!({"id":"accessibility"}), &t);
    bar_sep(ui, &t);
    action(ui, Icon::NewComment, "Bình luận mới", "app.dialog", json!({"id":"comment"}), &t);
    let focus = app.ui.comment_focus.filter(|(slide, index)| {
        app.session.active().is_some_and(|d| d.selection.slide == *slide && d.current_slide().is_some_and(|s| *index < s.comments.len()))
    });
    let params = focus.map(|(slide, index)| json!({"slide":slide,"index":index})).unwrap_or(json!({}));
    ui.add_enabled_ui(focus.is_some(), |ui| {
        action(ui, Icon::DeleteComment, "Xóa", "comment.delete", params.clone(), &t);
    });
    let comments = app.session.active().is_some_and(|d| d.doc.slides.iter().any(|s| !s.comments.is_empty()));
    ui.add_enabled_ui(comments, |ui| {
        action(ui, Icon::PrevComment, "Trước", "comment.prev", params.clone(), &t);
        action(ui, Icon::NextComment, "Tiếp", "comment.next", params, &t);
    });
    action(ui, Icon::ShowComments, "Hiện bình luận", "view.pane", json!({"pane":"comments","toggle":true}), &t);
}

pub(super) fn view(app: &mut SlideApp, ui: &mut Ui, t: Tokens) {
    action(ui, Icon::Notes, "Ghi chú", "view.notes", json!({}), &t);
    action(ui, Icon::Ruler, "Thước", "view.ruler", json!({}), &t);
    bar_sep(ui, &t);
    menu(ui, Icon::SlideMaster, "Bản cái ▾", &t, |ui| {
        for (name, id) in [("Trang chiếu cái", "view.slideMaster"), ("Bản phát cái", "view.handoutMaster"), ("Ghi chú cái", "view.notesMaster")]
        {
            item(app, ui, name, id, json!({}));
        }
    });
    action(ui, Icon::ViewSorter, "Sắp xếp trang", "view.sorter", json!({}), &t);
    action(ui, Icon::ViewNormal, "Bình thường", "view.normal", json!({}), &t);
    action(ui, Icon::ViewNotesPage, "Trang ghi chú", "view.notesPage", json!({}), &t);
    action(ui, Icon::ViewReading, "Chế độ đọc", "view.reading", json!({}), &t);
    bar_sep(ui, &t);
    action(ui, Icon::Zoom, "Thu phóng", "view.zoomDialog", json!({}), &t);
    action(ui, Icon::FitToWindow, "Vừa cửa sổ", "view.fit", json!({}), &t);
    action(ui, Icon::Palette, "Sáng/Tối", "view.dark", json!({}), &t);
    menu(ui, Icon::Gridlines, "Lưới ▾", &t, |ui| {
        item(app, ui, "Đường lưới", "view.gridlines", json!({}));
        item(app, ui, "Đường căn", "view.guides", json!({}));
        item(app, ui, "Tùy chọn lưới…", "view.gridOptions", json!({}));
    });
}

pub(super) fn help(_app: &mut SlideApp, ui: &mut Ui, t: Tokens) {
    action(ui, Icon::Search, "Tìm lệnh / phím tắt", "app.palette", json!({}), &t);
    action(ui, Icon::Info, "Giới thiệu VietSlide", "app.backstage", json!({"page":"about"}), &t);
    ui.label("VietSlide • Trình soạn thảo trên máy");
}

pub(super) fn contextual(app: &mut SlideApp, ui: &mut Ui, t: Tokens, tab: &str) {
    match tab {
        "Shape Format" => {
            home_drawing(app, ui, &t);
            menu(ui, Icon::ShapeOutline, "Viền ▾", &t, |ui| {
                item(app, ui, "Viền đen", "shape.line", json!({"color":"#333333","width":1}));
                item(app, ui, "Không viền", "shape.line", json!({"none":true}));
            });
            action(ui, Icon::ShapeEffects, "Định dạng…", "view.pane", json!({"pane":"format","toggle":true}), &t);
        }
        "Picture Format" => {
            menu(ui, Icon::Picture, "Kiểu ảnh ▾", &t, |ui| {
                for (name, style) in [("Không hiệu ứng", "none"), ("Khung trắng", "simpleFrameWhite"), ("Bóng đổ", "dropShadowRectangle")]
                {
                    item(app, ui, name, "picture.style", json!({"style":style}));
                }
            });
            action(ui, Icon::FormatBackground, "Định dạng ảnh…", "view.pane", json!({"pane":"format","toggle":true}), &t);
            home_drawing(app, ui, &t);
        }
        "Table Design" => {
            menu(ui, Icon::Table, "Kiểu bảng ▾", &t, |ui| {
                for (name, style) in [("Lưới", "grid"), ("Nhấn màu", "medium2-accent1"), ("Sáng", "light1-accent2"), ("Không kiểu", "none")]
                {
                    item(app, ui, name, "table.style", json!({"style":style}));
                }
            });
            action(ui, Icon::ShapeFill, "Định dạng bảng…", "view.pane", json!({"pane":"format","toggle":true}), &t);
        }
        "Layout" => {
            action(ui, Icon::Table, "Thêm hàng trên", "table.insertRowAbove", json!({}), &t);
            action(ui, Icon::Table, "Thêm hàng dưới", "table.insertRowBelow", json!({}), &t);
            action(ui, Icon::Table, "Thêm cột trái", "table.insertColumnLeft", json!({}), &t);
            action(ui, Icon::Table, "Thêm cột phải", "table.insertColumnRight", json!({}), &t);
            menu(ui, Icon::DeleteSlide, "Xóa ▾", &t, |ui| {
                item(app, ui, "Xóa hàng", "table.deleteRow", json!({}));
                item(app, ui, "Xóa cột", "table.deleteColumn", json!({}));
            });
        }
        "Chart Design" => {
            action(ui, Icon::EditData, "Sửa dữ liệu…", "app.dialog", json!({"id":"chartData"}), &t);
            menu(ui, Icon::ChangeChartType, "Loại biểu đồ ▾", &t, |ui| {
                for (name, kind) in [("Cột", "column"), ("Đường", "line"), ("Tròn", "pie"), ("Thanh ngang", "bar")] {
                    item(app, ui, name, "chart.type", json!({"type":kind}));
                }
            });
            action(ui, Icon::ChartStyles, "Định dạng…", "view.pane", json!({"pane":"format","toggle":true}), &t);
        }
        "SmartArt Design" => {
            action(ui, Icon::SmartArt, "Thêm mục", "smartArt.addNode", json!({"text":"Mục mới"}), &t);
            menu(ui, Icon::Layout, "Bố cục ▾", &t, |ui| {
                for (name, kind) in [("Danh sách", "list"), ("Quy trình", "process"), ("Chu kỳ", "cycle"), ("Phân cấp", "hierarchy")] {
                    item(app, ui, name, "smartArt.layout", json!({"kind":kind}));
                }
            });
            menu(ui, Icon::QuickStyles, "Kiểu ▾", &t, |ui| {
                for (name, style) in [("Phẳng", "flat"), ("Nhẹ", "subtle"), ("Nổi bật", "intense"), ("Viền", "outline")] {
                    item(app, ui, name, "smartArt.style", json!({"style":style}));
                }
            });
        }
        "Playback" => {
            action(ui, Icon::Play, "Phát", "media.play", json!({}), &t);
            action(ui, Icon::Pause, "Tạm dừng", "media.pause", json!({}), &t);
            action(ui, Icon::Stop, "Dừng", "media.stop", json!({}), &t);
            action(ui, Icon::TrimMedia, "Cắt media…", "app.dialog", json!({"id":"trim"}), &t);
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use egui::accesskit::Role;
    use egui_kittest::kittest::{NodeT, Queryable};
    use serde_json::json;

    #[test]
    fn compact_coverage_imported_layouts_keep_their_identity() {
        let mut session = deckcraft_engine::Session::with_new();
        let document = session.active_mut().unwrap();
        let presentation = std::sync::Arc::make_mut(&mut document.doc);
        let master = std::sync::Arc::make_mut(&mut presentation.masters[0]);
        let mut custom = master.layouts[0].clone();
        custom.name = "Imported custom layout".into();
        custom.id = deckcraft_model::LayoutId(9001);
        master.layouts.push(custom.clone());
        custom.id = deckcraft_model::LayoutId(9002);
        master.layouts.push(custom);
        let mut h = crate::test_harness::harness(session, crate::Services::default());
        for (tab, menu) in [("Home", "Bố cục"), ("Design", "Bố cục ▾")] {
            h.state_mut().ui.tab = tab.into();
            h.run_steps(3);
            h.get_by_role_and_label(Role::Group, "Ribbon").get_by_role_and_label(Role::Button, menu).click();
            h.run_steps(3);
            h.query_all_by_role_and_label(Role::Button, "Imported custom layout").nth(1).expect("both imported layouts are reachable").click();
            h.run_steps(3);
            assert_eq!(h.state().session.active().unwrap().current_slide().unwrap().layout, deckcraft_model::LayoutId(9002));
        }
    }

    #[test]
    fn compact_coverage_advanced_roundtrip_preserves_contextual_tab() {
        let mut session = deckcraft_engine::Session::with_new();
        session.execute("insert.table", &json!({"rows":2,"cols":2})).unwrap();
        let mut h = crate::test_harness::harness(session, crate::Services::default());
        h.ctx.options_mut(|options| options.warn_on_id_clash = true);
        h.state_mut().ui.tab = "Layout".into();
        h.run_steps(3);
        h.get_by_role_and_label(Role::Button, "Công cụ khác").click();
        h.run_steps(3);
        h.get_by_role_and_label(Role::Button, "Mở toàn bộ công cụ nâng cao (Ribbon 2 tầng)").click();
        h.run_steps(3);
        assert_eq!(h.state().ui.tab, "Layout");
        let clashes: Vec<_> = h
            .output()
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Text(text) if text.galley.job.text.contains(" use of ") => Some(text.galley.job.text.clone()),
                _ => None,
            })
            .collect();
        assert!(clashes.is_empty(), "expanded ribbon must not reuse widget IDs: {clashes:?}");
        h.get_by_role_and_label(Role::Button, "▴ Thu gọn 1 dòng").click();
        h.run_steps(3);
        assert_eq!(h.state().ui.tab, "Layout");
        h.get_by_role_and_label(Role::Button, "Thêm hàng dưới").click();
        h.run_steps(3);
        let document = h.state().session.active().unwrap();
        let table = document
            .selected_shapes()
            .into_iter()
            .find_map(|shape| match &shape.kind {
                deckcraft_model::ShapeKind::Table(table) => Some(table),
                _ => None,
            })
            .unwrap();
        assert_eq!(table.rows.len(), 3, "returning to compact mode must keep the selected table editable");
    }

    #[test]
    fn reference_comment_delete_keeps_other_threads() {
        let mut h = crate::test_harness::harness(deckcraft_engine::Session::with_new(), crate::Services::default());
        h.state_mut().run("comment.add", json!({"text":"Keep this thread"})).unwrap();
        h.state_mut().run("comment.add", json!({"text":"Delete this thread"})).unwrap();
        h.state_mut().ui.tab = "Review".into();
        h.state_mut().ui.comment_focus = None;
        h.run_steps(3);
        assert!(
            h.get_by_role_and_label(Role::Group, "Ribbon").get_by_role_and_label(Role::Button, "Xóa").accesskit_node().is_disabled(),
            "a thread must be selected before deleting it"
        );
        h.state_mut().ui.comment_focus = Some((0, 1));
        h.run_steps(3);
        h.get_by_role_and_label(Role::Group, "Ribbon").get_by_role_and_label(Role::Button, "Xóa").click();
        h.run_steps(3);
        let comments = &h.state().session.active().unwrap().current_slide().unwrap().comments;
        assert_eq!(comments.len(), 1, "deleting the focused thread must not clear the slide");
        assert_eq!(comments[0].text, "Keep this thread");
    }
}
