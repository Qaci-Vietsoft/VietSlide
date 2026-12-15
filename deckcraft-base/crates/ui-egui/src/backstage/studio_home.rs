//! Unified modern File Backstage shell & redesigned Home landing page.
use super::{Backstage, Nav, Outcome, Page, SlideApp, Ui, json};
use crate::{icons::Icon, studio, theme::Tokens};
use craft::ui::{
    contract::{BodyCx, Gap, Props as _, Show as _, ShowContainer as _},
    display::Text,
    layout_components::Stack,
    style::TypeRole,
};
use egui::{Align, Align2, Color32, CornerRadius, Layout, Margin, Rect, Stroke, UiBuilder, pos2, vec2};

/// Deduplicates repeated ` (Recovered)` suffixes for clean display.
pub(super) fn clean_title(raw: &str) -> String {
    let mut s = raw.trim();
    let mut recovered = false;
    while let Some(stripped) = s.strip_suffix(" (Recovered)") {
        recovered = true;
        s = stripped.trim_end();
    }
    if recovered { format!("{s} (Recovered)") } else { s.to_owned() }
}

/// Renders the unified File Backstage shell for every File page (Home, New, Open, Info, Save As, Print, Export, About).
pub(super) fn show_unified(
    app: &mut SlideApp,
    ui: &mut Ui,
    cx: &mut BodyCx<'_>,
    bs: &mut Backstage,
    out: &mut Outcome,
    focus: bool,
) {
    let dark = app.ui.brightness == crate::state::Brightness::Dark;
    let t = studio::style(ui, dark);
    let current = bs.page;
    let has_doc = app.session.active().is_some();

    Stack::new().label("File view").fill().gap(Gap::None).show(ui, |ui, scx| {
        let bounds = scx.rect;
        ui.painter().rect_filled(bounds, 0, t.chrome);

        // Wide, breathable left sidebar rail (220..252px) shared across ALL Backstage pages.
        let rail_width = (bounds.width() * 0.165).clamp(220.0, 252.0);
        let rail = Rect::from_min_max(bounds.min, pos2(bounds.left() + rail_width, bounds.bottom()));
        ui.painter().rect_filled(rail, 0, t.card);
        ui.painter().vline(rail.right(), rail.y_range(), Stroke::new(1.0, t.card_border));

        Stack::new().label("File navigation").fill().show_at(ui, rail.shrink2(vec2(10.0, 10.0)), |ui, _| {
            navigation(app, ui, rail, bs, out, &t, focus);
        });

        let room = Rect::from_min_max(pos2(rail.right() + 1.0, bounds.top()), bounds.max);
        let pad_x = 40.0_f32.min((room.width() * 0.05).max(16.0));
        let max_w = if current == Page::Print { 1240.0 } else { 1040.0 };
        let content_w = (room.width() - pad_x * 2.0).clamp(480.0, max_w).min((room.width() - 24.0).max(240.0));
        let left_x = if current == Page::Home {
            room.center().x - content_w * 0.5
        } else {
            room.left() + pad_x
        };
        let content_rect = Rect::from_min_size(pos2(left_x.max(room.left() + 12.0), room.top()), vec2(content_w, room.height()));

        ui.scope_builder(UiBuilder::new().max_rect(content_rect).layout(Layout::top_down(Align::Min)), |ui| {
            egui::ScrollArea::vertical()
                .id_salt(("unified-backstage-scroll", current))
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.set_width(content_w);
                    ui.add_space(24.0);
                    if current == Page::Home {
                        home_body(app, ui, out, &t, content_w);
                    } else {
                        let page_notice = app
                            .fresh_status()
                            .or_else(|| (current == Page::Open).then(|| app.status.as_ref().map(|(m, _)| m.as_str())).flatten());
                        if let Some(message) = page_notice {
                            let _ = Text::new(message.to_owned()).tone(craft::theme::variant::Tone::Accent).show(ui);
                            ui.add_space(8.0);
                            ui.ctx().request_repaint_after(std::time::Duration::from_millis(500));
                        }
                        Text::new(tl!(current.label())).role(TypeRole::Display).show(ui);
                        ui.add_space(16.0);
                        match current {
                            Page::Home => {}
                            Page::New => super::files::new_page(app, ui, cx, bs),
                            Page::Open => super::files::open_page(app, ui, cx, bs),
                            Page::Info => super::info::info(app, ui, cx, bs),
                            Page::SaveAs => super::info::save_as(app, ui, cx, bs, out),
                            Page::Print => super::print::print(app, ui, cx, bs),
                            Page::Export => super::print::export(app, ui, cx, bs),
                            Page::About => super::info::about(app, ui, cx),
                        }
                    }
                    ui.add_space(36.0);
                });
        });

        if craft::ui::runtime::keys::with_window_intents(ui.ctx(), false, |intents| intents.take(craft::ui::runtime::keys::Intent::Cancel))
            && has_doc
        {
            out.close = true;
        }
    });
}

enum SideAction {
    Page(Page),
    Nav(Nav),
}

fn navigation(
    app: &mut SlideApp,
    ui: &mut Ui,
    rail: Rect,
    bs: &Backstage,
    out: &mut Outcome,
    t: &Tokens,
    focus: bool,
) {
    let current = bs.page;
    let has_doc = app.session.active().is_some();
    let mut y = rail.top() + 12.0;

    // Top Back button when a document is open
    if has_doc {
        let back = nav_row(ui, y, (Icon::ChevronLeft, tl!("Back"), None), (false, true), rail, t);
        if back.clicked() {
            super::info::commit_props(app, bs);
            out.close = true;
        }
        y += 40.0;
        ui.painter().hline((rail.left() + 14.0)..=(rail.right() - 14.0), y, Stroke::new(1.0, t.card_border));
        y += 10.0;
    }

    let home_label = if current == Page::Home { tl!("New presentation") } else { tl!("Home") };
    let primary = [
        (Icon::Plus, home_label, None, SideAction::Page(Page::Home), current == Page::Home, true),
        (Icon::NewFile, tl!("New"), None, SideAction::Page(Page::New), current == Page::New, true),
        (Icon::OpenFolder, tl!("Open"), None, SideAction::Page(Page::Open), current == Page::Open, true),
    ];

    for (idx, (icon, label, sub, action, selected, enabled)) in primary.into_iter().enumerate() {
        let resp = nav_row(ui, y, (icon, label, sub), (selected, enabled), rail, t);
        if selected && focus {
            resp.request_focus();
        }
        if idx == 0
            && current == Page::Home
            && resp.has_focus()
            && (ui.input(|input| input.key_pressed(egui::Key::ArrowDown))
                || craft::ui::runtime::keys::with_window_intents(ui.ctx(), false, |intents| {
                    intents.take_nudge().is_some_and(|(direction, _)| direction.y > 0.0)
                }))
        {
            out.page = Some(Page::Open);
            out.focus_page = true;
        }
        if resp.clicked() {
            trigger_side(app, bs, action, current, out);
        }
        y += 38.0;
    }

    if has_doc {
        y += 6.0;
        ui.painter().hline((rail.left() + 14.0)..=(rail.right() - 14.0), y, Stroke::new(1.0, t.card_border));
        y += 10.0;

        let doc_items = [
            (Icon::Info, tl!("Info"), None, SideAction::Page(Page::Info), current == Page::Info, true),
            (Icon::Save, tl!("Save"), None, SideAction::Nav(Nav::Save), false, true),
            (Icon::SaveAs, tl!("Save As"), None, SideAction::Page(Page::SaveAs), current == Page::SaveAs, true),
            (Icon::Export, tl!("Export"), Some(tl!("PDF / ODP / Images")), SideAction::Page(Page::Export), current == Page::Export, true),
            (Icon::Print, tl!("Print"), Some(tl!("Slides / Notes / Handouts")), SideAction::Page(Page::Print), current == Page::Print, true),
            (Icon::File, tl!("Close"), None, SideAction::Nav(Nav::Close), false, true),
        ];

        for (icon, label, sub, action, selected, enabled) in doc_items {
            let has_sub = sub.is_some();
            let resp = nav_row(ui, y, (icon, label, sub), (selected, enabled), rail, t);
            if selected && focus {
                resp.request_focus();
            }
            if resp.clicked() {
                trigger_side(app, bs, action, current, out);
            }
            y += if has_sub { 50.0 } else { 38.0 };
        }
    }

    // Bottom footer: About, Options, and brand mark
    let footer_top = (rail.bottom() - 120.0).max(y + 12.0);
    ui.painter().hline((rail.left() + 14.0)..=(rail.right() - 14.0), footer_top, Stroke::new(1.0, t.card_border));
    let mut fy = footer_top + 8.0;

    let about_resp = nav_row(ui, fy, (Icon::Help, tl!("About"), None), (current == Page::About, true), rail, t);
    if current == Page::About && focus {
        about_resp.request_focus();
    }
    if about_resp.clicked() {
        trigger_side(app, bs, SideAction::Page(Page::About), current, out);
    }
    fy += 36.0;

    let opt_resp = nav_row(ui, fy, (Icon::Settings, tl!("Options"), None), (false, true), rail, t);
    if opt_resp.clicked() {
        trigger_side(app, bs, SideAction::Nav(Nav::Options), current, out);
    }
    fy += 42.0;

    let brand_rect = Rect::from_min_max(pos2(rail.left() + 16.0, fy), pos2(rail.right() - 16.0, (fy + 22.0).min(rail.bottom() - 6.0)));
    studio::icon(ui, Icon::NewFile, Rect::from_min_size(brand_rect.min + vec2(0.0, 2.0), vec2(15.0, 15.0)), t.accent);
    ui.painter().text(brand_rect.min + vec2(22.0, 9.5), Align2::LEFT_CENTER, "VietSlide", studio::bold(12.0), t.text_dim);
}

fn trigger_side(app: &mut SlideApp, bs: &Backstage, action: SideAction, current: Page, out: &mut Outcome) {
    super::info::commit_props(app, bs);
    match action {
        SideAction::Page(page) => out.page = Some(page),
        SideAction::Nav(nav) => match super::act(app, nav, current) {
            Some(page) => out.page = Some(page),
            None => out.close = true,
        },
    }
}

fn nav_row(ui: &mut Ui, y: f32, item: (Icon, &str, Option<&str>), state: (bool, bool), rail: Rect, t: &Tokens) -> egui::Response {
    let (icon, label, subtitle) = item;
    let (selected, enabled) = state;
    let h = if subtitle.is_some() { 46.0 } else { 34.0 };
    let rect = Rect::from_min_size(pos2(rail.left() + 10.0, y), vec2(rail.width() - 20.0, h));
    let response = ui.add_enabled_ui(enabled, |ui| ui.interact(rect, ui.make_persistent_id(("file-nav", label)), egui::Sense::click())).inner;
    response.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, enabled, selected, label));

    if selected || response.hovered() || response.has_focus() {
        ui.painter().rect_filled(rect, CornerRadius::same(8), if selected { t.selected } else { t.hover });
    }
    if selected {
        let bar = Rect::from_min_size(pos2(rect.left() + 1.0, rect.top() + 7.0), vec2(3.0, rect.height() - 14.0));
        ui.painter().rect_filled(bar, CornerRadius::same(2), t.accent);
    }

    let color = if !enabled {
        t.text_dim
    } else if selected {
        t.accent
    } else {
        t.text
    };
    let icon_y = if subtitle.is_some() { rect.top() + 16.0 } else { rect.center().y };
    studio::icon(ui, icon, Rect::from_center_size(pos2(rect.left() + 19.0, icon_y), vec2(15.0, 15.0)), color);
    ui.painter().text(
        pos2(rect.left() + 36.0, icon_y),
        Align2::LEFT_CENTER,
        label,
        if selected { studio::bold(13.0) } else { studio::font(13.0) },
        color,
    );
    if let Some(sub) = subtitle {
        ui.painter().text(pos2(rect.left() + 36.0, rect.top() + 33.0), Align2::LEFT_CENTER, sub, studio::font(10.5), t.text_dim);
    }
    response.on_hover_text(label)
}

fn home_body(app: &mut SlideApp, ui: &mut Ui, out: &mut Outcome, t: &Tokens, width: f32) {
    let raw_title = app
        .session
        .active()
        .map(|st| {
            st.path
                .as_ref()
                .and_then(|path| std::path::Path::new(path).file_name())
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_else(|| st.title().to_string())
        })
        .unwrap_or_else(|| "VietSlide".into());
    let title = clean_title(&raw_title);
    let saved = app.session.active().is_some_and(|st| st.path.is_some() && !st.is_dirty());
    let has_doc = app.session.active().is_some();

    // Top document status strip
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new(format!("{}  ·  {title}", tl!("File"))).font(studio::font(12.5)).color(t.text_dim));
        if has_doc {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let (badge_text, badge_color) = if saved {
                    (tl!("Saved"), Color32::from_rgb(22, 136, 74))
                } else {
                    (tl!("Not saved yet"), t.text_dim)
                };
                egui::Frame::new()
                    .fill(badge_color.gamma_multiply(0.10))
                    .corner_radius(CornerRadius::same(10))
                    .inner_margin(Margin::symmetric(10, 3))
                    .show(ui, |ui| {
                        ui.label(egui::RichText::new(badge_text).font(studio::bold(11.0)).color(badge_color));
                    });
            });
        }
    });
    ui.add_space(18.0);

    // Section 1: Create a new presentation (4 crisp 16:9 cards)
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new(tl!("Create a new presentation")).font(studio::bold(18.0)).color(t.text));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let more = ui.add(
                egui::Button::new(egui::RichText::new(tl!("See all templates")).font(studio::bold(12.5)).color(t.accent)).frame(false),
            );
            if more.clicked() {
                out.page = Some(Page::New);
            }
        });
    });
    ui.add_space(12.0);

    let gap = 16.0;
    let card_w = ((width - gap * 3.0) / 4.0).max(120.0);
    let card_h = (card_w * 9.0 / 16.0).clamp(96.0, 150.0);
    let themes = deckcraft_model::theme::builtin_themes();
    let mut choices: Vec<(Option<(&'static str, &'static str)>, String)> = vec![(None, tl!("Blank Presentation").to_owned())];
    choices.extend(
        deckcraft_engine::templates::starters()
            .iter()
            .take(3)
            .map(|starter| (Some((starter.name, starter.theme)), starter.name.to_owned())),
    );

    let (row_rect, _) = ui.allocate_exact_size(vec2(width, card_h + 34.0), egui::Sense::hover());
    for (index, (starter_info, label)) in choices.into_iter().enumerate() {
        let x = row_rect.left() + index as f32 * (card_w + gap);
        let rect = Rect::from_min_size(pos2(x, row_rect.top()), vec2(card_w, card_h));
        let response = studio::card(ui, rect, ("starter", index), &label, t);
        if let Some((name, theme_name)) = starter_info {
            if let Some(theme) = themes.iter().find(|th| th.name == theme_name) {
                let shapes = super::files::template_preview_shapes(rect.shrink(3.0), name, theme);
                ui.painter().extend(shapes);
            }
        } else {
            ui.painter().circle_filled(rect.center(), 20.0, t.accent.gamma_multiply(0.12));
            studio::icon(ui, Icon::Plus, Rect::from_center_size(rect.center(), vec2(18.0, 18.0)), t.accent);
        }
        if response.hovered() {
            ui.painter().rect_stroke(rect, CornerRadius::same(8), Stroke::new(1.5, t.accent), egui::StrokeKind::Inside);
        }
        ui.painter().text(pos2(x + 2.0, rect.bottom() + 10.0), Align2::LEFT_TOP, &label, studio::bold(13.0), t.text);
        if response.clicked() {
            let _ = app.run("file.new", starter_info.map_or_else(|| json!({}), |(name, _)| json!({"template": name})));
        }
    }

    ui.add_space(24.0);

    // Section 2: Export & Fonts, only once there is a presentation to export; on the start screen
    // with nothing open its cards could only be disabled.
    if has_doc {
        // Export & Fonts (4 clean export cards + 1 balanced font-embedding card; no disabled GIF clutter)
        ui.label(egui::RichText::new(tl!("Export & Fonts")).font(studio::bold(18.0)).color(t.text));
        ui.add_space(12.0);

        let tiles = [
            ("PPTX", "pptx", tl!("Editable format"), Icon::File, t.accent),
            ("PDF", "pdf", tl!("Fixed document"), Icon::File, Color32::from_rgb(205, 58, 70)),
            ("ODP", "odp", "OpenDocument", Icon::File, Color32::from_rgb(59, 130, 246)),
            ("PNG / JPEG", "images", tl!("Static image"), Icon::Image, Color32::from_rgb(22, 163, 74)),
        ];
        let tile_gap = 14.0;
        let font_card_w = (width * 0.30).clamp(220.0, 310.0);
        let tile_w = ((width - font_card_w - tile_gap * 4.0) / 4.0).max(96.0);
        let tile_h = 118.0;

        let (exp_rect, _) = ui.allocate_exact_size(vec2(width, tile_h), egui::Sense::hover());
        for (index, (title, format, subtitle, icon, tint)) in tiles.into_iter().enumerate() {
            let x = exp_rect.left() + index as f32 * (tile_w + tile_gap);
            let rect = Rect::from_min_size(pos2(x, exp_rect.top()), vec2(tile_w, tile_h));
            let response = ui.add_enabled_ui(has_doc, |ui| studio::card(ui, rect, ("export", format), title, t)).inner;
            if response.hovered() && has_doc {
                ui.painter().rect_stroke(rect, CornerRadius::same(8), Stroke::new(1.5, tint), egui::StrokeKind::Inside);
            }
            let badge = Rect::from_min_size(pos2(rect.left() + 14.0, rect.top() + 14.0), vec2(34.0, 34.0));
            ui.painter().rect_filled(badge, CornerRadius::same(8), tint.gamma_multiply(0.12));
            studio::icon(ui, icon, badge.shrink(8.0), tint);
            ui.painter().text(pos2(rect.left() + 14.0, rect.top() + 64.0), Align2::LEFT_TOP, title, studio::bold(13.5), t.text);
            ui.painter().text(pos2(rect.left() + 14.0, rect.top() + 85.0), Align2::LEFT_TOP, subtitle, studio::font(11.5), t.text_dim);
            if response.clicked() {
                match format {
                    "pptx" => out.page = Some(Page::SaveAs),
                    "images" => out.page = Some(Page::Export),
                    _ => {
                        app.export_as(format, json!({}));
                    }
                }
            }
        }

        let font_x = exp_rect.right() - font_card_w;
        let font_rect = Rect::from_min_size(pos2(font_x, exp_rect.top()), vec2(font_card_w, tile_h));
        let font_resp = ui.add_enabled_ui(has_doc, |ui| studio::card(ui, font_rect, "fonts", tl!("Embed Editable Fonts"), t)).inner;
        if font_resp.hovered() && has_doc {
            ui.painter().rect_stroke(font_rect, CornerRadius::same(8), Stroke::new(1.5, t.accent), egui::StrokeKind::Inside);
        }
        ui.painter().text(
            pos2(font_rect.left() + 16.0, font_rect.top() + 16.0),
            Align2::LEFT_TOP,
            tl!("Licensed font embedding"),
            studio::bold(13.5),
            t.text,
        );
        studio::caption(
            ui,
            Rect::from_min_size(pos2(font_rect.left() + 16.0, font_rect.top() + 40.0), vec2(font_card_w - 32.0, 38.0)),
            tl!("Fonts are embedded only when permitted"),
            11.5,
            t.text_dim,
        );
        ui.painter().text(
            pos2(font_rect.left() + 16.0, font_rect.bottom() - 26.0),
            Align2::LEFT_TOP,
            format!("{} →", tl!("Manage fonts")),
            studio::bold(12.0),
            t.accent,
        );
        if font_resp.clicked() {
            app.open_dialog("embedFonts", json!({}));
        }

        ui.add_space(28.0);
    }

    // Section 3: Recent Presentations (fills the lower viewport naturally with immediate utility)
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new(tl!("Recent Presentations")).font(studio::bold(18.0)).color(t.text));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let open_all = ui.add(
                egui::Button::new(egui::RichText::new(tl!("See all")).font(studio::bold(12.5)).color(t.accent)).frame(false),
            );
            if open_all.clicked() {
                out.page = Some(Page::Open);
            }
        });
    });
    ui.add_space(10.0);

    let recent: Vec<String> = app.ui.recent.iter().take(6).cloned().collect();
    if recent.is_empty() {
        let (empty_rect, _) = ui.allocate_exact_size(vec2(width, 76.0), egui::Sense::hover());
        let resp = studio::card(ui, empty_rect, "recent-empty", tl!("Browse"), t);
        studio::icon(ui, Icon::OpenFolder, Rect::from_center_size(pos2(empty_rect.left() + 30.0, empty_rect.center().y), vec2(20.0, 20.0)), t.accent);
        ui.painter().text(
            pos2(empty_rect.left() + 52.0, empty_rect.center().y),
            Align2::LEFT_CENTER,
            tl!("Presentations you open show up here. Use Open to browse for one."),
            studio::font(12.5),
            t.text_dim,
        );
        if resp.clicked() {
            let _ = app.run("app.openDialog", json!({}));
        }
    } else {
        let mut open_path: Option<String> = None;
        let mut forget_path: Option<String> = None;
        egui::Frame::new()
            .fill(t.card)
            .stroke(Stroke::new(1.0, t.card_border))
            .corner_radius(CornerRadius::same(10))
            .inner_margin(Margin::symmetric(8, 6))
            .show(ui, |ui| {
                ui.set_width((width - 18.0).max(200.0));
                for (idx, path) in recent.iter().enumerate() {
                    let (name, folder) = super::split_path(path);
                    let row_w = ui.available_width();
                    let (rect, _) = ui.allocate_exact_size(vec2(row_w, 46.0), egui::Sense::hover());
                    let open_rect = Rect::from_min_max(rect.min, pos2(rect.right() - 34.0, rect.bottom()));
                    let resp = ui.interact(open_rect, ui.make_persistent_id(("home-recent", idx, path)), egui::Sense::click());
                    if resp.hovered() {
                        ui.painter().rect_filled(rect, CornerRadius::same(7), t.hover);
                    }
                    let icon_box = Rect::from_center_size(pos2(rect.left() + 22.0, rect.center().y), vec2(28.0, 28.0));
                    ui.painter().rect_filled(icon_box, CornerRadius::same(6), t.accent.gamma_multiply(0.10));
                    studio::icon(ui, Icon::File, icon_box.shrink(6.0), t.accent);
                    ui.painter().text(pos2(rect.left() + 46.0, rect.top() + 8.0), Align2::LEFT_TOP, &name, studio::bold(13.0), t.text);
                    ui.painter().text(pos2(rect.left() + 46.0, rect.top() + 26.0), Align2::LEFT_TOP, &folder, studio::font(11.0), t.text_dim);
                    if resp.clicked() {
                        open_path = Some(path.clone());
                    }
                    let rm_rect = Rect::from_center_size(pos2(rect.right() - 18.0, rect.center().y), vec2(24.0, 24.0));
                    let rm = ui.interact(rm_rect, ui.make_persistent_id(("home-recent-rm", idx, path)), egui::Sense::click());
                    if rm.hovered() {
                        ui.painter().rect_filled(rm_rect, CornerRadius::same(6), t.hover);
                    }
                    ui.painter().text(rm_rect.center(), Align2::CENTER_CENTER, "×", studio::font(15.0), t.text_dim);
                    if rm.clicked() {
                        forget_path = Some(path.clone());
                    }
                    if idx + 1 < recent.len() {
                        ui.painter().hline((rect.left() + 12.0)..=(rect.right() - 12.0), rect.bottom(), Stroke::new(0.5, t.card_border));
                    }
                }
            });
        if let Some(path) = open_path {
            app.open_path_in_background(&path);
        }
        if let Some(path) = forget_path {
            let _ = app.run("app.forgetRecent", json!({"path": path}));
        }
    }
}
