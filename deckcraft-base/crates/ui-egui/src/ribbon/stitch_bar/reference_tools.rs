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

/// Every chart type; runs `command` with the one picked and says whether it worked.
fn chart_types(app: &mut SlideApp, ui: &mut Ui, command: &str) -> bool {
    let enabled = commands::resolve(ui.ctx(), command).enabled;
    let mut done = false;
    egui::ScrollArea::vertical().max_height(420.0).show(ui, |ui| {
        for kind in super::super::insert::chart_menu_types() {
            let Some(kind) = kind else {
                ui.separator();
                continue;
            };
            if ui.add_enabled(enabled, egui::Button::new(crate::i18n::t(kind.label())).frame(false)).clicked() {
                done = app.run(command, json!({"type": format!("{kind:?}")})).is_ok();
                ui.close();
            }
        }
    });
    done
}

/// Insert slides of another presentation, in this one's design or keeping their own.
fn reuse_slides(app: &mut SlideApp, ui: &mut Ui) {
    let desktop = app.host.files().can_pick();
    for (label, keep) in [(tl!("Reuse Slides…"), false), (tl!("Reuse Slides (Keep Source Formatting)…"), true)] {
        let button = ui
            .add_enabled(desktop, egui::Button::new(label).frame(false))
            .on_disabled_hover_text(tl!("Choosing a presentation to reuse needs the desktop app"));
        if button.clicked() {
            let _ = app.run("app.reuseSlidesDialog", json!({"keepFormatting": keep}));
            ui.close();
        }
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
        .map(|master| {
            let layouts = master.layouts.iter().map(|layout| (layout.id, crate::i18n::t(&layout.name).to_owned())).collect::<Vec<_>>();
            (crate::flavor::display_theme_name(&master.name).into_owned(), layouts)
        })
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

/// The width the tab strip's trailing actions take, measured from their labels in the current
/// language, so the tabs get the rest of the row.
/// An icon-only header action with its frame: 6 px padding each side, an 18 px icon, the frame.
const ICON_ACTION_WIDTH: f32 = 32.0;

pub(super) fn header_width(ui: &Ui, t: &Tokens, wide: bool) -> f32 {
    let labels: &[&str] =
        if wide { &[tl!("Comments"), tl!("AI Assistant"), tl!("Present"), tl!("Export ▾")] } else { &[tl!("Present"), tl!("Export ▾")] };
    let content: f32 =
        labels.iter().map(|label| ui.painter().layout_no_wrap((*label).to_owned(), FontId::proportional(13.0), t.text).size().x + 39.0).sum();
    // Narrow windows keep Comments and AI Assistant as icon buttons (BUG-0027).
    let icons = if wide { 0.0 } else { 2.0 * ICON_ACTION_WIDTH };
    let count = labels.len() + if wide { 0 } else { 2 };
    content + icons + 4.0 * count.saturating_sub(1) as f32 + 8.0
}

pub(super) fn header_actions(app: &mut SlideApp, ui: &mut Ui, t: &Tokens, wide: bool) {
    ui.spacing_mut().item_spacing.x = 4.0;
    let room = (ui.available_width() - header_width(ui, t, wide)).max(0.0);
    ui.add_space(room);
    // Narrow windows show these two as icons with their names for screen readers, so the
    // assistant and comments stay reachable at 1024 px (BUG-0027).
    let (comments, assistant) = if wide { (tl!("Comments"), tl!("AI Assistant")) } else { ("", "") };
    header_frame(t).show(ui, |ui| {
        action(ui, Icon::CommentsBubble, comments, "view.pane", json!({"pane":"comments","toggle":true}), t);
    });
    header_frame(t).show(ui, |ui| {
        action(ui, Icon::Sparkle, assistant, "view.pane", json!({"pane":"assistant","toggle":true}), t);
    });
    header_frame(t).show(ui, |ui| {
        action(ui, Icon::PlayFromStart, tl!("Present"), "show.fromCurrent", json!({}), t);
    });
    let mut export_style = *t;
    export_style.text = Color32::WHITE;
    export_style.hover = Color32::from_rgb(169, 54, 11);
    export_style.pressed = Color32::from_rgb(140, 48, 11);
    let response = egui::Frame::new()
        .fill(Color32::from_rgb(194, 65, 12))
        .corner_radius(CornerRadius::same(4))
        .show(ui, |ui| tool(ui, Icon::Export, tl!("Export ▾"), false, &export_style))
        .inner;
    egui::Popup::menu(&response).show(|ui| {
        item(app, ui, tl!("Save a Copy (.pptx / .odp)…"), "app.backstage", json!({"page":"saveAs"}));
        item(app, ui, tl!("Export PDF or Pictures…"), "app.exportDialog", json!({}));
    });
}

pub(super) fn clipboard(_app: &mut SlideApp, ui: &mut Ui, t: &Tokens) {
    menu(ui, Icon::Paste, "", t, |ui| {
        for (icon, label, id) in
            [(Icon::Paste, tl!("Paste"), "edit.paste"), (Icon::Cut, tl!("Cut"), "edit.cut"), (Icon::Copy, tl!("Copy"), "edit.copy")]
        {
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
        for (label, color) in
            [(tl!("Blue"), "#2E6FD8"), (tl!("Orange"), "#E85D1A"), (tl!("Red"), "#C82828"), (crate::i18n::tc("compact", "White"), "#FFFFFF")]
        {
            item(app, ui, label, "shape.fill", json!({"color":color}));
        }
        item(app, ui, crate::i18n::tc("compact", "No Fill"), "shape.fill", json!({"none":true}));
    });
    menu(ui, Icon::Arrange, "▾", t, |ui| {
        for (label, id) in [
            (tl!("Bring to Front"), "arrange.bringToFront"),
            (tl!("Send to Back"), "arrange.sendToBack"),
            (tl!("Group"), "arrange.group"),
            (tl!("Ungroup"), "arrange.ungroup"),
            (tl!("Rotate Left"), "arrange.rotateLeft"),
            (tl!("Rotate Right"), "arrange.rotateRight"),
        ] {
            item(app, ui, label, id, json!({}));
        }
        ui.separator();
        for (label, edge) in [(tl!("Align Left"), "left"), (tl!("Center"), "center"), (tl!("Align Right"), "right")] {
            item(app, ui, label, "arrange.align", json!({"edge":edge}));
        }
    });
    action(ui, Icon::Search, tl!("Find"), "app.dialog", json!({"id":"find"}), t);
}

pub(super) fn animations(app: &mut SlideApp, ui: &mut Ui, t: Tokens) {
    action(ui, Icon::Preview, tl!("Preview"), "animation.preview", json!({}), &t);
    bar_sep(ui, &t);
    for (name, effect) in [(tl!("Appear"), "appear"), (tl!("Fade"), "fade"), (tl!("Fly In"), "fly"), (tl!("Zoom In"), "zoom"), ("Xoay", "spin")] {
        action(ui, Icon::AnimEntrance, name, "animation.set", json!({"effect":effect}), &t);
    }
    menu(ui, Icon::AddAnimation, tl!("Add Animation ▾"), &t, |ui| {
        for (name, effect) in [(tl!("Appear"), "appear"), (tl!("Fade"), "fade"), (tl!("Pulse"), "pulse"), (tl!("Fade Out"), "fadeOut")] {
            item(app, ui, name, "animation.add", json!({"effect":effect}));
        }
    });
    bar_sep(ui, &t);
    action(ui, Icon::AnimationPane, tl!("Animation Pane"), "view.pane", json!({"pane":"animation","toggle":true}), &t);
}

pub(super) fn slide_show(app: &mut SlideApp, ui: &mut Ui, t: Tokens) {
    action(ui, Icon::PlayFromStart, tl!("From Beginning"), "show.start", json!({}), &t);
    action(ui, Icon::PlayFromCurrent, tl!("From Current Slide"), "show.fromCurrent", json!({}), &t);
    action(ui, Icon::PresenterView, tl!("Presenter View"), "show.start", json!({"presenter":true}), &t);
    bar_sep(ui, &t);
    action(ui, Icon::CustomShow, tl!("Custom Slide Show"), "app.dialog", json!({"id":"customShow"}), &t);
    action(ui, Icon::RehearseTimings, tl!("Rehearse Timings"), "show.start", json!({"rehearse":true}), &t);
    menu(ui, Icon::SetUpShow, tl!("Set Up ▾"), &t, |ui| {
        item(app, ui, tl!("Set Up Slide Show…"), "app.dialog", json!({"id":"setupShow"}));
        item(app, ui, tl!("Hide/Show Slide"), "slide.hide", json!({}));
        item(app, ui, tl!("Phone Remote…"), "app.phoneControl", json!({"on":true}));
    });
}

pub(super) fn insert(app: &mut SlideApp, ui: &mut Ui, t: Tokens) {
    action(ui, Icon::NewSlide, crate::i18n::tc("compact", "New Slide"), "slide.new", json!({}), &t);
    menu(ui, Icon::File, tl!("Slides from a File ▾"), &t, |ui| reuse_slides(app, ui));
    bar_sep(ui, &t);
    action(ui, Icon::TextBox, tl!("Text Box"), "insert.textBox", json!({}), &t);
    menu(ui, Icon::Table, tl!("Table ▾"), &t, |ui| {
        for n in [2, 3, 4, 5] {
            item(app, ui, &crate::i18n::fmt(tl!("Table {n} × {n}"), &[("n", &n.to_string())]), "insert.table", json!({"rows":n,"cols":n}));
        }
        item(app, ui, tl!("Insert Table…"), "app.dialog", json!({"id":"table"}));
    });
    menu(ui, Icon::Picture, tl!("Pictures ▾"), &t, |ui| {
        item(app, ui, tl!("Pictures from This Device…"), "app.insertPictureDialog", json!({}));
        item(app, ui, tl!("Photo Album…"), "app.dialog", json!({"id":"photoAlbum"}));
    });
    action(ui, Icon::Video, tl!("Video"), "app.insertVideoDialog", json!({}), &t);
    action(ui, Icon::Audio, tl!("Audio"), "app.insertAudioDialog", json!({}), &t);
    bar_sep(ui, &t);
    menu(ui, Icon::Shapes, tl!("Shapes ▾"), &t, |ui| {
        for (name, preset) in [
            (crate::i18n::tc("compact", "Rectangle"), "rect"),
            (tl!("Rounded"), "roundRect"),
            ("Elip", "ellipse"),
            (tl!("Triangle"), "triangle"),
            (tl!("Arrows"), "rightArrow"),
            (tl!("Star"), "star5"),
        ] {
            item(app, ui, name, "shape.insert", json!({"preset":preset}));
        }
    });
    menu(ui, Icon::Icons, tl!("Icons ▾"), &t, |ui| {
        egui::ScrollArea::vertical().max_height(300.0).show(ui, |ui| {
            for icon in deckcraft_engine::icons::icons() {
                item(app, ui, icon.label, "insert.icon", json!({"name":icon.name}));
            }
        });
    });
    action(ui, Icon::SmartArt, tl!("Diagram"), "app.dialog", json!({"id":"smartart"}), &t);
    menu(ui, Icon::Chart, tl!("Chart ▾"), &t, |ui| {
        if chart_types(app, ui, "insert.chart") {
            // A new chart holds sample numbers: go straight to the sheet that replaces them.
            app.open_dialog("chartData", json!({}));
        }
    });
    bar_sep(ui, &t);
    action(ui, Icon::Link, tl!("Link"), "app.dialog", json!({"id":"hyperlink"}), &t);
    menu(ui, Icon::HeaderFooter, tl!("More Text ▾"), &t, |ui| {
        item(app, ui, tl!("Word Art"), "insert.wordArt", json!({"text":"VietSlide"}));
        for (label, id) in [(tl!("Header & Footer"), "headerFooter"), (tl!("Equation"), "equation"), (tl!("Symbol"), "symbol")] {
            item(app, ui, label, "app.dialog", json!({"id":id}));
        }
    });
}

pub(super) fn draw(app: &mut SlideApp, ui: &mut Ui, t: Tokens) {
    action(ui, Icon::Undo, "", "edit.undo", json!({}), &t);
    bar_sep(ui, &t);
    if ink_button(ui, tl!("Select"), "select", Color32::TRANSPARENT, app.session.tool.kind == deckcraft_engine::ToolKind::Select, &t) {
        let _ = app.run("tool.set", json!({"kind":"select"}));
    }
    for (label, mode, color, width) in [
        (tl!("Eraser"), "eraser", [0, 0, 0], 2.0),
        (tl!("Black Pen"), "pen", [20, 20, 20], 1.5),
        (tl!("Red Pen"), "pen", [200, 30, 40], 1.5),
        (tl!("Highlighter"), "highlighter", [255, 230, 0], 10.0),
    ] {
        let color = deckcraft_color::Rgba::rgb(color[0], color[1], color[2]);
        let selected = matches!(&app.session.tool.kind,deckcraft_engine::ToolKind::Ink{mode:m,color:c,..} if m==mode && *c==color);
        if ink_button(ui, label, mode, Color32::from_rgb(color.r, color.g, color.b), selected, &t) {
            let _ = app.run("tool.set", json!({"kind":"ink","mode":mode,"color":color,"width":width}));
        }
    }
    bar_sep(ui, &t);
    action(ui, Icon::Ruler, tl!("Ruler"), "view.ruler", json!({}), &t);
    action(ui, Icon::InkToShape, crate::i18n::tc("compact", "Ink to Shape"), "draw.inkToShape", json!({}), &t);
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
        item(app, ui, tl!("Browse Themes…"), "app.browseThemeDialog", json!({}));
    });
    bar_sep(ui, &t);
    variant_swatches(app, ui, &t);
    menu(ui, Icon::Variants, "▾", &t, |ui| {
        for i in 0..4 {
            item(app, ui, &crate::i18n::fmt(tl!("Variant {n}"), &[("n", &(i + 1).to_string())]), "design.variant", json!({"index":i}));
        }
        item(app, ui, tl!("Theme Colors…"), "app.dialog", json!({"id":"themeColors"}));
        item(app, ui, tl!("Theme Fonts…"), "app.dialog", json!({"id":"themeFonts"}));
    });
    menu(ui, Icon::Layout, tl!("Layout ▾"), &t, |ui| layouts(app, ui));
    action(ui, Icon::SlideSize, crate::i18n::tc("compact", "Slide Size"), "app.dialog", json!({"id":"slideSize"}), &t);
    action(ui, Icon::FormatBackground, tl!("Background"), "view.pane", json!({"pane":"background","toggle":true}), &t);
    bar_sep(ui, &t);
    action(ui, Icon::DesignIdeas, tl!("Design Ideas"), "view.pane", json!({"pane":"designer","toggle":true}), &t);
}

fn variant_swatches(app: &mut SlideApp, ui: &mut Ui, t: &Tokens) {
    let data = app.session.execute("design.variants", &json!({})).unwrap_or_default();
    let Some(variants) = data["variants"].as_array() else { return };
    for (index, variant) in variants.iter().enumerate() {
        let selected = data["current"].as_u64() == Some(index as u64);
        let label = crate::i18n::fmt(tl!("Variant {n}"), &[("n", &(index + 1).to_string())]);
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
    if ui.add_enabled_ui(kind != "none", |ui| tool(ui, Icon::Preview, tl!("Preview"), false, &t)).inner.clicked() {
        super::super::transitions::preview(app, ui);
    }
    bar_sep(ui, &t);
    for (label, id, icon) in [
        (tl!("None"), "none", Icon::Slide),
        (tl!("Morph"), "morph", Icon::Shapes),
        (tl!("Cut"), "cut", Icon::ViewNormal),
        (tl!("Fade"), "fade", Icon::DuplicateSlide),
        (tl!("Push"), "push", Icon::Arrange),
        (tl!("Wipe"), "wipe", Icon::Slide),
    ] {
        if tool(ui, icon, label, kind == id, &t).clicked() {
            let _ = app.run("transition.set", json!({"kind":id}));
        }
    }
    menu(ui, Icon::EffectOptions, tl!("More ▾"), &t, |ui| {
        for (label, id) in [(tl!("Split"), "split"), (tl!("Reveal"), "reveal"), (tl!("Cover"), "cover"), (tl!("Flip"), "flip")] {
            item(app, ui, label, "transition.set", json!({"kind":id}));
        }
    });
    bar_sep(ui, &t);
    let mut ms = state["transition"]["durationMs"].as_f64().unwrap_or(500.0) / 1000.0;
    ui.label(tl!("Duration"));
    if ui.add_enabled(kind != "none", egui::DragValue::new(&mut ms).range(0.05..=60.0).speed(0.1).suffix(" s")).changed() {
        let _ = app.run("transition.timing", json!({"duration":(ms*1000.0).round() as u64}));
    }
    bar_sep(ui, &t);
    action(ui, Icon::ApplyToAll, crate::i18n::tc("compact", "Apply to All"), "transition.applyAll", json!({}), &t);
}

pub(super) fn review(app: &mut SlideApp, ui: &mut Ui, t: Tokens) {
    menu(ui, Icon::Spelling, tl!("Proofing ▾"), &t, |ui| {
        if ui.add(egui::Button::new(tl!("Check Vietnamese with AI")).frame(false)).clicked() {
            crate::assistant::open_chat_prompt(app, tl!("Check the spelling, wording and phrasing of the Vietnamese text on the current slide."));
            ui.close();
        }
        if ui.add(egui::Button::new(tl!("Translate Slide with AI")).frame(false)).clicked() {
            crate::assistant::open_chat_prompt(app, tl!("Translate all text on the current slide into natural English and keep the layout."));
            ui.close();
        }
        ui.separator();
        item(app, ui, tl!("Spelling…"), "app.dialog", json!({"id":"spelling"}));
    });
    action(ui, Icon::Accessibility, crate::i18n::tc("compact", "Check Accessibility"), "app.dialog", json!({"id":"accessibility"}), &t);
    bar_sep(ui, &t);
    action(ui, Icon::NewComment, tl!("New Comment"), "app.dialog", json!({"id":"comment"}), &t);
    let focus = app.ui.comment_focus.filter(|(slide, index)| {
        app.session.active().is_some_and(|d| d.selection.slide == *slide && d.current_slide().is_some_and(|s| *index < s.comments.len()))
    });
    let params = focus.map(|(slide, index)| json!({"slide":slide,"index":index})).unwrap_or(json!({}));
    ui.add_enabled_ui(focus.is_some(), |ui| {
        action(ui, Icon::DeleteComment, tl!("Delete"), "comment.delete", params.clone(), &t);
    });
    let comments = app.session.active().is_some_and(|d| d.doc.slides.iter().any(|s| !s.comments.is_empty()));
    ui.add_enabled_ui(comments, |ui| {
        action(ui, Icon::PrevComment, tl!("Previous"), "comment.prev", params.clone(), &t);
        action(ui, Icon::NextComment, crate::i18n::tc("compact", "Next"), "comment.next", params, &t);
    });
    action(ui, Icon::ShowComments, tl!("Show Comments"), "view.pane", json!({"pane":"comments","toggle":true}), &t);
}

pub(super) fn view(app: &mut SlideApp, ui: &mut Ui, t: Tokens) {
    action(ui, Icon::Notes, crate::i18n::tc("compact", "Notes"), "view.notes", json!({}), &t);
    action(ui, Icon::Ruler, tl!("Ruler"), "view.ruler", json!({}), &t);
    bar_sep(ui, &t);
    menu(ui, Icon::SlideMaster, tl!("Masters ▾"), &t, |ui| {
        for (name, id) in [
            (tl!("Slide Master"), "view.slideMaster"),
            (crate::i18n::tc("compact", "Handout Master"), "view.handoutMaster"),
            (crate::i18n::tc("compact", "Notes Master"), "view.notesMaster"),
        ] {
            item(app, ui, name, id, json!({}));
        }
    });
    action(ui, Icon::ViewSorter, crate::i18n::tc("compact", "Slide Sorter"), "view.sorter", json!({}), &t);
    action(ui, Icon::ViewNormal, crate::i18n::tc("compact", "Normal"), "view.normal", json!({}), &t);
    action(ui, Icon::ViewNotesPage, tl!("Notes Page"), "view.notesPage", json!({}), &t);
    action(ui, Icon::ViewReading, crate::i18n::tc("compact", "Reading View"), "view.reading", json!({}), &t);
    bar_sep(ui, &t);
    action(ui, Icon::Zoom, tl!("Zoom"), "view.zoomDialog", json!({}), &t);
    action(ui, Icon::FitToWindow, tl!("Fit to Window"), "view.fit", json!({}), &t);
    action(ui, Icon::Palette, tl!("Light/Dark"), "view.dark", json!({}), &t);
    menu(ui, Icon::Gridlines, tl!("Grid ▾"), &t, |ui| {
        item(app, ui, tl!("Gridlines"), "view.gridlines", json!({}));
        item(app, ui, tl!("Guides"), "view.guides", json!({}));
        item(app, ui, tl!("Grid Options…"), "view.gridOptions", json!({}));
    });
}

pub(super) fn help(_app: &mut SlideApp, ui: &mut Ui, t: Tokens) {
    action(ui, Icon::Search, tl!("Search Commands / Shortcuts"), "app.palette", json!({}), &t);
    action(ui, Icon::Info, tl!("About VietSlide"), "app.backstage", json!({"page":"about"}), &t);
    ui.label(tl!("VietSlide • Desktop editor"));
}

pub(super) fn contextual(app: &mut SlideApp, ui: &mut Ui, t: Tokens, tab: &str) {
    match tab {
        "Shape Format" => {
            home_drawing(app, ui, &t);
            menu(ui, Icon::ShapeOutline, tl!("Outline ▾"), &t, |ui| {
                item(app, ui, tl!("Black Outline"), "shape.line", json!({"color":"#333333","width":1}));
                item(app, ui, tl!("No Outline"), "shape.line", json!({"none":true}));
            });
            action(ui, Icon::ShapeEffects, tl!("Format…"), "view.pane", json!({"pane":"format","toggle":true}), &t);
        }
        "Picture Format" => {
            menu(ui, Icon::Picture, tl!("Picture Styles ▾"), &t, |ui| {
                for (name, style) in
                    [(tl!("No Effect"), "none"), (tl!("White Frame"), "simpleFrameWhite"), (tl!("Drop Shadow"), "dropShadowRectangle")]
                {
                    item(app, ui, name, "picture.style", json!({"style":style}));
                }
            });
            action(ui, Icon::FormatBackground, tl!("Format Picture…"), "view.pane", json!({"pane":"format","toggle":true}), &t);
            home_drawing(app, ui, &t);
        }
        "Table Design" => {
            menu(ui, Icon::Table, tl!("Table Styles ▾"), &t, |ui| {
                for (name, style) in
                    [(tl!("Grid"), "grid"), (tl!("Accent"), "medium2-accent1"), (tl!("Light"), "light1-accent2"), (tl!("No Style"), "none")]
                {
                    item(app, ui, name, "table.style", json!({"style":style}));
                }
            });
            action(ui, Icon::ShapeFill, tl!("Format Table…"), "view.pane", json!({"pane":"format","toggle":true}), &t);
        }
        "Layout" => {
            action(ui, Icon::Table, tl!("Insert Row Above"), "table.insertRowAbove", json!({}), &t);
            action(ui, Icon::Table, tl!("Insert Row Below"), "table.insertRowBelow", json!({}), &t);
            action(ui, Icon::Table, tl!("Insert Column Left"), "table.insertColumnLeft", json!({}), &t);
            action(ui, Icon::Table, tl!("Insert Column Right"), "table.insertColumnRight", json!({}), &t);
            menu(ui, Icon::DeleteSlide, tl!("Delete ▾"), &t, |ui| {
                item(app, ui, tl!("Delete Rows"), "table.deleteRow", json!({}));
                item(app, ui, tl!("Delete Columns"), "table.deleteColumn", json!({}));
            });
        }
        "Chart Design" => {
            action(ui, Icon::EditData, tl!("Edit Data…"), "app.dialog", json!({"id":"chartData"}), &t);
            menu(ui, Icon::ChangeChartType, tl!("Chart Type ▾"), &t, |ui| {
                chart_types(app, ui, "chart.type");
            });
            action(ui, Icon::ChartStyles, tl!("Chart Options…"), "app.dialog", json!({"id":"chartOptions"}), &t);
            action(ui, Icon::ShapeFill, tl!("Format…"), "view.pane", json!({"pane":"format","toggle":true}), &t);
        }
        "SmartArt Design" => {
            action(ui, Icon::SmartArt, tl!("Add Item"), "smartArt.addNode", json!({"text":tl!("New item")}), &t);
            menu(ui, Icon::Layout, tl!("Layout ▾"), &t, |ui| {
                for (name, kind) in [
                    (tl!("List"), "list"),
                    (tl!("Process"), "process"),
                    (tl!("Cycle"), "cycle"),
                    (crate::i18n::tc("compact", "Hierarchy"), "hierarchy"),
                ] {
                    item(app, ui, name, "smartArt.layout", json!({"kind":kind}));
                }
            });
            menu(ui, Icon::QuickStyles, tl!("Styles ▾"), &t, |ui| {
                for (name, style) in [
                    (tl!("Flat"), "flat"),
                    (tl!("Subtle"), "subtle"),
                    (tl!("Bold Style"), "intense"),
                    (crate::i18n::tc("compact", "Outline"), "outline"),
                ] {
                    item(app, ui, name, "smartArt.style", json!({"style":style}));
                }
            });
        }
        "Playback" => {
            action(ui, Icon::Play, tl!("Play"), "media.play", json!({}), &t);
            action(ui, Icon::Pause, tl!("Pause"), "media.pause", json!({}), &t);
            action(ui, Icon::Stop, tl!("Stop"), "media.stop", json!({}), &t);
            action(ui, Icon::TrimMedia, tl!("Trim Media…"), "app.dialog", json!({"id":"trim"}), &t);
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
        for (tab, menu) in [("Home", crate::tl!("Layout")), ("Design", crate::tl!("Layout ▾"))] {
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
        h.get_by_role_and_label(Role::Button, crate::tl!("More Tools")).click();
        h.run_steps(3);
        h.get_by_role_and_label(Role::Button, crate::tl!("Open All Advanced Tools (Two-Row Ribbon)")).click();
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
        h.get_by_role_and_label(Role::Button, &format!("▴ {}", crate::tl!("Collapse to one row"))).click();
        h.run_steps(3);
        assert_eq!(h.state().ui.tab, "Layout");
        h.get_by_role_and_label(Role::Button, crate::tl!("Insert Row Below")).click();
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
            h.get_by_role_and_label(Role::Group, "Ribbon").get_by_role_and_label(Role::Button, crate::tl!("Delete")).accesskit_node().is_disabled(),
            "a thread must be selected before deleting it"
        );
        h.state_mut().ui.comment_focus = Some((0, 1));
        h.run_steps(3);
        h.get_by_role_and_label(Role::Group, "Ribbon").get_by_role_and_label(Role::Button, crate::tl!("Delete")).click();
        h.run_steps(3);
        let comments = &h.state().session.active().unwrap().current_slide().unwrap().comments;
        assert_eq!(comments.len(), 1, "deleting the focused thread must not clear the slide");
        assert_eq!(comments[0].text, "Keep this thread");
    }
}
