//! Compact VietSlide Ribbon based on the operator's visual references.
//! Uses original registered icons, real command handlers and responsive overflow.

use egui::{Color32, CornerRadius, Margin, Rect, Sense, Stroke, Ui, pos2, vec2};
use serde_json::json;

use super::{TabKey, tab_entries};
use crate::SlideApp;
use crate::icons::Icon;

mod reference_tools;

/// Flat borderless icon + full untruncated label button (Stitch / VietWord style).
pub(crate) fn flat_tool(ui: &mut Ui, glyph: Option<Icon>, label: &str, active: bool, t: &crate::theme::Tokens) -> egui::Response {
    let text_col = if !ui.is_enabled() { t.text_faint.gamma_multiply(0.6) } else { t.text };
    let font = egui::FontId::proportional(13.0);
    let galley = ui.painter().layout_no_wrap(label.to_owned(), font, text_col);
    let icon_w = if glyph.is_some() { 18.0 } else { 0.0 };
    let gap = if glyph.is_some() && !label.is_empty() { 5.0 } else { 0.0 };
    let pad_x = if label.is_empty() { 6.0 } else { 8.0 };
    let total_w = pad_x * 2.0 + icon_w + gap + galley.size().x;
    let (rect, resp) = ui.allocate_exact_size(vec2(total_w, 28.0), Sense::click());
    let accessible_name = match (glyph, label) {
        (Some(Icon::Undo), "") => tl!("Undo"),
        (Some(Icon::Redo), "") => tl!("Redo"),
        (Some(Icon::Paste), "") => tl!("Paste"),
        (Some(Icon::Cut), "") => tl!("Cut"),
        (Some(Icon::Copy), "") => tl!("Copy"),
        (Some(Icon::DeleteSlide), "") => tl!("Delete"),
        (Some(Icon::FormatPainter), "") => tl!("Format Painter"),
        (Some(Icon::FontGrow), "") => tl!("Increase Font Size"),
        (Some(Icon::FontShrink), "") => tl!("Decrease Font Size"),
        (Some(Icon::NewSlide), "") => tl!("New Slide"),
        (Some(Icon::EyeOff), "") => tl!("Hide or Show Slide"),
        (Some(Icon::Layout), "▾") => tl!("Layout"),
        (Some(Icon::Shapes), "▾") => crate::i18n::tc("compact", "Shapes"),
        (Some(Icon::ShapeFill), "▾") => tl!("Shape Fill"),
        (Some(Icon::Arrange), "▾") => crate::i18n::tc("compact", "Arrange"),
        (Some(Icon::Themes), "▾") => tl!("More Themes"),
        (Some(Icon::Variants), "▾") => tl!("More Variants"),
        (Some(Icon::FontColor), "▾") => tl!("Font Color"),
        (Some(Icon::AlignLeft), "▾") => tl!("Paragraph Alignment"),
        (Some(Icon::Bullets), "▾") => tl!("Bullets and Numbering"),
        (Some(Icon::More), _) => tl!("More Tools"),
        (Some(Icon::CommentsBubble), "") => tl!("Comments"),
        (Some(Icon::Sparkle), "") => tl!("AI Assistant"),
        (_, "B") => crate::i18n::tc("compact", "Bold"),
        (_, "I") => crate::i18n::tc("compact", "Italic"),
        (_, "U") => tl!("Underline"),
        _ => label,
    };
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, ui.is_enabled(), active, accessible_name));

    if ui.is_rect_visible(rect) {
        let bg = if active {
            t.selected
        } else if resp.is_pointer_button_down_on() {
            t.pressed
        } else if resp.hovered() {
            t.hover
        } else {
            Color32::TRANSPARENT
        };
        if bg != Color32::TRANSPARENT {
            ui.painter().rect_filled(rect, CornerRadius::same(6), bg);
        }
        if active {
            ui.painter().rect_stroke(rect, CornerRadius::same(4), Stroke::new(0.8, t.border), egui::StrokeKind::Inside);
        }
        if resp.has_focus() {
            ui.painter().rect_stroke(rect.shrink(1.0), CornerRadius::same(4), Stroke::new(1.5, t.accent), egui::StrokeKind::Inside);
        }
        let mut x = rect.left() + pad_x;
        if let Some(g) = glyph {
            let icon_rect = Rect::from_center_size(pos2(x + icon_w * 0.5, rect.center().y), vec2(15.0, 15.0));
            let env = craft::ui::runtime::env::Env::of(ui);
            let mut spec = craft::ui::primitives::IconSpec::svg(g.id());
            spec.color = Some(craft::ui::style::StyleColor(text_col));
            craft::ui::primitives::paint_icon(ui.painter(), &env.tokens, env.view().direction(), icon_rect, &spec);
            if g == Icon::FontColor {
                let marker =
                    Rect::from_min_max(pos2(icon_rect.left() + 1.0, icon_rect.bottom() - 2.5), pos2(icon_rect.right() - 1.0, icon_rect.bottom()));
                ui.painter().rect_filled(marker, 0, if ui.is_enabled() { t.accent } else { text_col });
            }
            x += icon_w + gap;
        }
        if !label.is_empty() {
            let text_pos = pos2(x, rect.center().y - galley.size().y * 0.5);
            ui.painter().galley(text_pos, galley, text_col);
        }
    }
    resp.on_hover_text(accessible_name)
}

/// Clean bordered dropdown button (matching Stitch Font Family / Font Size selectors).
fn bordered_select(ui: &mut Ui, label: &str, text: &str, min_w: f32, t: &crate::theme::Tokens) -> egui::Response {
    let font = egui::FontId::proportional(12.0);
    let empty = text.is_empty();
    let display = if empty { label } else { text };
    let text_col = if empty || !ui.is_enabled() { t.text_faint } else { t.text };
    let galley = ui.painter().layout_no_wrap(display.to_owned(), font, text_col);
    let arrow =
        ui.painter().layout_no_wrap("▾".to_owned(), egui::FontId::proportional(10.5), if ui.is_enabled() { t.text_dim } else { t.text_faint });
    let w = (galley.size().x + arrow.size().x + 22.0).max(min_w);
    let (rect, resp) = ui.allocate_exact_size(vec2(w, 26.0), Sense::click());
    resp.widget_info(|| {
        let mut info = egui::WidgetInfo::labeled(egui::Role::ComboBox, ui.is_enabled(), label);
        info.current_text_value = Some(text.to_owned());
        info
    });

    if ui.is_rect_visible(rect) {
        let bg = if resp.hovered() && ui.is_enabled() { t.hover } else { t.card };
        ui.painter().rect_filled(rect, CornerRadius::same(6), bg);
        ui.painter().rect_stroke(rect, CornerRadius::same(6), Stroke::new(1.0, t.border), egui::StrokeKind::Inside);
        ui.painter().galley(pos2(rect.left() + 8.0, rect.center().y - galley.size().y * 0.5), galley, text_col);
        ui.painter().galley(pos2(rect.right() - arrow.size().x - 7.0, rect.center().y - arrow.size().y * 0.5), arrow, t.text_dim);
    }
    resp
}

fn bar_sep(ui: &mut Ui, t: &crate::theme::Tokens) {
    let (rect, _) = ui.allocate_exact_size(vec2(7.0, 20.0), Sense::hover());
    ui.painter().line_segment([pos2(rect.center().x, rect.top() + 2.0), pos2(rect.center().x, rect.bottom() - 2.0)], Stroke::new(1.0, t.separator));
}

/// Renders the complete Stitch / VietWord Single-Line Ribbon (Tab Strip + 42px Flat Toolbar).
pub(super) fn show(app: &mut SlideApp, ui: &mut Ui, current: TabKey, classic: &mut bool) {
    if ui.is_sizing_pass() {
        // AppShell measures content before painting it. Probe widgets must not reuse the
        // live toolbar IDs (or another probe's IDs), especially with an empty document.
        let probe = ui.unique_id();
        ui.push_id(("compact-ribbon-measure", probe), |ui| show_contents(app, ui, current, classic));
    } else {
        show_contents(app, ui, current, classic);
    }
}

fn show_contents(app: &mut SlideApp, ui: &mut Ui, current: TabKey, classic: &mut bool) {
    let mut t = crate::theme::Tokens::get(ui);
    if !t.dark {
        t.chrome = Color32::from_rgb(245, 245, 245);
        t.card = Color32::WHITE;
        t.selected = Color32::from_gray(235);
    }
    let entries = tab_entries(app);
    let format = super::states::fmt_state(app);
    let full_w = ui.available_width();

    // Row 1: Full-width 34px Tab Strip
    egui::Frame::new().fill(t.chrome).inner_margin(Margin::symmetric(14, 2)).show(ui, |ui| {
        ui.set_min_width((full_w - 28.0).max(0.0));
        ui.set_height(32.0);
        ui.spacing_mut().interact_size.y = 32.0;
        ui.horizontal_centered(|ui| {
            ui.spacing_mut().item_spacing.x = 12.0;
            let wide = full_w > 1350.0;
            // Measured, not fixed: a fixed 550 px left too little room at 1366 px, and contextual
            // tabs such as Chart Design were cut off or hidden.
            let actions_width = reference_tools::header_width(ui, &t, wide) + 8.0;
            let tabs_width = (full_w - actions_width - 40.0).max(150.0);
            ui.allocate_ui_with_layout(vec2(tabs_width, 32.0), egui::Layout::top_down(egui::Align::Min), |ui| {
                ui.set_min_width(tabs_width);
                ui.set_height(32.0);
                solid_strip_scroll(ui);
                egui::ScrollArea::horizontal()
                    .id_salt("reference-ribbon-tabs")
                    .max_width(tabs_width)
                    .max_height(32.0)
                    .auto_shrink([false, false])
                    // BUG-0025: a strip that does not fit shows its scroll bar.
                    .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::VisibleWhenNeeded)
                    .show(ui, |ui| {
                        // The bar, when shown, takes its height from the strip.
                        ui.set_height(ui.available_height());
                        ui.spacing_mut().interact_size.y = 32.0;
                        ui.horizontal_centered(|ui| {
                            for entry in &entries {
                                let active = entry.key == current;
                                let label_text = tl!(entry.label).to_owned();
                                let col = if active {
                                    if entry.contextual { t.contextual } else { t.text }
                                } else if entry.contextual {
                                    t.contextual
                                } else {
                                    t.text_dim
                                };
                                let font = egui::FontId::proportional(13.5);
                                let galley = ui.painter().layout_no_wrap(label_text.clone(), font, col);
                                let (rect, _) = ui.allocate_exact_size(vec2(galley.size().x + 6.0, 32.0), Sense::hover());
                                let resp = ui.interact(rect, ui.scope_id().with(("ribbon-tab", entry.label)), Sense::click());
                                resp.widget_info(|| match entry.key {
                                    TabKey::File => egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), &label_text),
                                    TabKey::Tab(_) => egui::WidgetInfo::selected(egui::Role::Tab, ui.is_enabled(), active, &label_text),
                                });
                                if matches!(entry.key, TabKey::Tab(_)) {
                                    ui.ctx().accesskit_node_builder(resp.id, |node| node.set_selected(active));
                                }
                                if resp.has_focus() && matches!(entry.key, TabKey::Tab(_)) {
                                    resp.scroll_to_me(Some(egui::Align::Center));
                                    let filter = egui::EventFilter { horizontal_arrows: true, ..Default::default() };
                                    // Keep egui's automatic spatial navigation from advancing a second
                                    // time after this tab strip moves the actual keyboard focus.
                                    ui.memory_mut(|memory| memory.request_focus_with_filter(resp.id, filter));
                                    let navigation = ui.input_mut(|input| {
                                        [egui::Key::ArrowLeft, egui::Key::ArrowRight, egui::Key::Home, egui::Key::End]
                                            .into_iter()
                                            .find(|key| input.consume_key(egui::Modifiers::NONE, *key))
                                    });
                                    if let Some(key) = navigation {
                                        let tabs: Vec<_> = entries.iter().filter(|entry| matches!(entry.key, TabKey::Tab(_))).collect();
                                        if let Some(index) = tabs.iter().position(|tab| tab.key == entry.key) {
                                            let next = match key {
                                                egui::Key::ArrowLeft => (index + tabs.len() - 1) % tabs.len(),
                                                egui::Key::ArrowRight => (index + 1) % tabs.len(),
                                                egui::Key::Home => 0,
                                                _ => tabs.len() - 1,
                                            };
                                            if let TabKey::Tab(id) = tabs[next].key {
                                                app.ui.tab = id.into();
                                            }
                                            let focus = ui.scope_id().with(("ribbon-tab", tabs[next].label));
                                            ui.memory_mut(|memory| memory.request_focus_with_filter(focus, filter));
                                        }
                                    }
                                }
                                let text_pos = pos2(rect.center().x - galley.size().x * 0.5, rect.center().y - galley.size().y * 0.5);
                                ui.painter().galley(text_pos, galley, col);
                                if active {
                                    let line_col = if entry.contextual {
                                        t.contextual
                                    } else if t.dark {
                                        Color32::from_rgb(255, 155, 118)
                                    } else {
                                        Color32::from_rgb(194, 65, 12)
                                    };
                                    ui.painter().rect_filled(
                                        Rect::from_min_max(pos2(rect.left(), rect.bottom() - 2.2), pos2(rect.right(), rect.bottom())),
                                        1.0,
                                        line_col,
                                    );
                                }
                                if resp.clicked() {
                                    match entry.key {
                                        TabKey::File => {
                                            let _ = app.run("app.backstage", json!({"open": true}));
                                        }
                                        TabKey::Tab(id) => {
                                            app.ui.tab = id.into();
                                        }
                                    }
                                }
                            }
                        });
                    });
            });
            ui.allocate_ui_with_layout(vec2(actions_width, 32.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                ui.set_min_width(actions_width);
                ui.set_height(32.0);
                ui.spacing_mut().interact_size.y = 32.0;
                reference_tools::header_actions(app, ui, &t, wide);
            });
        });
    });

    // Subtle 1px divider between Tab Strip and Toolbar
    let (div_r, _) = ui.allocate_exact_size(vec2(full_w, 1.0), Sense::hover());
    ui.painter().rect_filled(div_r, 0.0, t.separator);

    if app.ui.ribbon_collapsed {
        return;
    }

    // Row 2: Full-width 40px Flat Single-Line Toolbar (strict vertical centering)
    egui::Frame::new()
        .fill(t.card)
        .corner_radius(CornerRadius::same(8))
        .shadow(egui::epaint::Shadow { offset: [0, 1], blur: 3, spread: 0, color: Color32::from_black_alpha(18) })
        .stroke(Stroke::new(0.7, t.card_border))
        .outer_margin(Margin::symmetric(8, 4))
        .inner_margin(Margin::symmetric(8, 5))
        .show(ui, |ui| {
            ui.set_min_width((full_w - 32.0).max(0.0));
            ui.set_height(30.0);
            ui.spacing_mut().interact_size.y = 30.0;
            ui.horizontal_centered(|ui| {
                let tools_width = (ui.available_width() - 48.0).max(0.0);
                ui.allocate_ui_with_layout(vec2(tools_width, 30.0), egui::Layout::top_down(egui::Align::Min), |ui| {
                    ui.set_min_width(tools_width);
                    ui.set_height(30.0);
                    solid_strip_scroll(ui);
                    egui::ScrollArea::horizontal()
                        .max_width(tools_width)
                        .max_height(30.0)
                        .auto_shrink([false, false])
                        // BUG-0026: tools that do not fit show the scroll bar.
                        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::VisibleWhenNeeded)
                        .id_salt("vietslide_stitch_bar")
                        .show(ui, |ui| {
                            ui.set_height(ui.available_height());
                            ui.spacing_mut().interact_size.y = 30.0;
                            ui.horizontal_centered(|ui| {
                                ui.spacing_mut().item_spacing.x = 3.0;

                                match current {
                                    TabKey::Tab("Home") => home_tools(app, ui, t, &format),

                                    TabKey::Tab("Insert") => insert_tools(app, ui, t),

                                    TabKey::Tab("Draw") => draw_tools(app, ui, t),

                                    TabKey::Tab("Design") => design_tools(app, ui, t),

                                    TabKey::Tab("Transitions") => transitions_tools(app, ui, t),

                                    TabKey::Tab("Animations") => animations_tools(app, ui, t),

                                    TabKey::Tab("Slide Show") => slide_show_tools(app, ui, t),

                                    TabKey::Tab("Record") => record_tools(app, ui, t),

                                    TabKey::Tab("Review") => review_tools(app, ui, t),

                                    TabKey::Tab("View") => view_tools(app, ui, t),
                                    TabKey::Tab("Help") => reference_tools::help(app, ui, t),

                                    TabKey::Tab(id) => reference_tools::contextual(app, ui, t, id),
                                    TabKey::File => {}
                                }
                            });
                        });
                });
                more_menu(app, ui, classic, &t);
            });
        });

    // Subtle 1px bottom border separating Toolbar from Workspace
    let (bot_r, _) = ui.allocate_exact_size(vec2(full_w, 1.0), Sense::hover());
    ui.painter().rect_filled(bot_r, 0.0, t.card_border);
}

/// Keep access to advanced tools visible even when the compact toolbar scrolls.
fn more_menu(app: &mut SlideApp, ui: &mut Ui, classic: &mut bool, t: &crate::theme::Tokens) {
    bar_sep(ui, t);
    let more_btn = flat_tool(ui, Some(Icon::More), "", false, t).on_hover_text(tl!("Advanced Tools and Full Ribbon"));
    egui::Popup::menu(&more_btn).show(|ui| {
        if ui.button(tl!("Find and Replace…")).clicked() {
            let _ = app.run("app.dialog", json!({"id": "find"}));
            ui.close();
        }
        if ui.button(tl!("Reset Slide")).clicked() {
            let _ = app.run("slide.reset", json!({}));
            ui.close();
        }
        if ui.button(crate::i18n::tc("compact", "Selection Pane")).clicked() {
            let _ = app.run("view.pane", json!({"pane": "selection", "toggle": true}));
            ui.close();
        }
        if ui.button(crate::i18n::tc("compact", "Format Shape…")).clicked() {
            let _ = app.run("view.pane", json!({"pane": "format", "toggle": true}));
            ui.close();
        }
        if ui.button(tl!("AI Assistant…")).clicked() {
            let _ = app.run("view.pane", json!({"pane":"assistant","toggle":true}));
            ui.close();
        }
        if ui.button(tl!("Record / Rehearse Timings…")).clicked() {
            app.ui.tab = "Record".into();
            ui.close();
        }
        ui.separator();
        if ui.button(tl!("Open All Advanced Tools (Two-Row Ribbon)")).clicked() {
            *classic = true;
            ui.close();
        }
    });
}

fn home_tools(app: &mut SlideApp, ui: &mut Ui, t: crate::theme::Tokens, format: &serde_json::Value) {
    if flat_tool(ui, Some(Icon::Undo), "", false, &t).on_hover_text(tl!("Undo (Ctrl+Z)")).clicked() {
        let _ = app.run("edit.undo", json!({}));
    }
    if flat_tool(ui, Some(Icon::Redo), "", false, &t).on_hover_text(tl!("Redo (Ctrl+Y)")).clicked() {
        let _ = app.run("edit.redo", json!({}));
    }
    bar_sep(ui, &t);
    reference_tools::clipboard(app, ui, &t);

    if flat_tool(ui, Some(Icon::NewSlide), "", false, &t).clicked() {
        let _ = app.run("slide.new", json!({}));
    }
    let layout_btn = flat_tool(ui, Some(Icon::Layout), "▾", false, &t);
    egui::Popup::menu(&layout_btn).show(|ui| reference_tools::layouts(app, ui));
    reference_tools::hide_slide(ui, &t);
    bar_sep(ui, &t);

    let formatting_enabled = craft::ui::runtime::commands::resolve(ui.ctx(), "format.font").enabled;
    ui.add_enabled_ui(formatting_enabled, |ui| {
        // Font Family bordered selector
        let font_btn = bordered_select(ui, tl!("Font"), format["font"].as_str().unwrap_or(""), 126.0, &t);
        egui::Popup::menu(&font_btn).show(|ui| {
            egui::ScrollArea::vertical().max_height(240.0).show(ui, |ui| {
                for fam in deckcraft_fonts::FontDb::global().families() {
                    if ui.button(&fam).clicked() {
                        let _ = app.run("format.font", json!({"family": fam}));
                        ui.close();
                    }
                }
            });
            ui.separator();
            if ui.button(tl!("Add Font… (TTF/OTF)")).clicked() {
                let _ = app.run("app.dialog", json!({"id": "font"}));
                ui.close();
            }
        });

        // Font Size bordered selector
        let size_btn = bordered_select(ui, tl!("Font Size"), &format["size"].as_f64().map(|size| size.to_string()).unwrap_or_default(), 52.0, &t);
        egui::Popup::menu(&size_btn).show(|ui| {
            for sz in [12, 14, 16, 18, 20, 24, 28, 32, 36, 44, 54, 64] {
                if ui.button(format!("{sz}")).clicked() {
                    let _ = app.run("format.size", json!({"size": sz}));
                    ui.close();
                }
            }
        });
        bar_sep(ui, &t);

        reference_tools::font_sizes(ui, &t);
        // B / I / U / Text Color A
        if flat_tool(ui, None, "B", format["bold"].as_bool().unwrap_or(false), &t).on_hover_text(tl!("Bold (Ctrl+B)")).clicked() {
            let _ = app.run("format.bold", json!({}));
        }
        if flat_tool(ui, None, "I", format["italic"].as_bool().unwrap_or(false), &t).on_hover_text(tl!("Italic (Ctrl+I)")).clicked() {
            let _ = app.run("format.italic", json!({}));
        }
        if flat_tool(ui, None, "U", format["underline"].as_bool().unwrap_or(false), &t).on_hover_text(tl!("Underline (Ctrl+U)")).clicked() {
            let _ = app.run("format.underline", json!({}));
        }
        let mut color_tokens = t;
        if let Some(color) = format["color"].as_str().and_then(deckcraft_color::Rgba::from_hex) {
            color_tokens.accent = Color32::from_rgba_unmultiplied(color.r, color.g, color.b, color.a);
        }
        let col_btn = flat_tool(ui, Some(Icon::FontColor), "▾", false, &color_tokens).on_hover_text(tl!("Font Color"));
        egui::Popup::menu(&col_btn).show(|ui| {
            for (lbl, hex) in [
                (tl!("Black (#1E293B)"), "#1E293B"),
                ("Xanh VietSlide (#2563EB)", "#2563EB"),
                (tl!("Red (#DC2626)"), "#DC2626"),
                (tl!("Green (#15803D)"), "#15803D"),
                ("Cam (#EA580C)", "#EA580C"),
                (tl!("White (#FFFFFF)"), "#FFFFFF"),
            ] {
                if ui.button(lbl).clicked() {
                    let _ = app.run("format.color", json!({"color": hex}));
                    ui.close();
                }
            }
        });
        bar_sep(ui, &t);

        // Align + Bullets dropdowns
        let align_btn = flat_tool(ui, Some(Icon::AlignLeft), "▾", false, &t).on_hover_text(tl!("Paragraph Alignment"));
        egui::Popup::menu(&align_btn).show(|ui| {
            for (lbl, al) in [(tl!("Align Left"), "left"), (tl!("Center"), "center"), (tl!("Align Right"), "right"), (tl!("Justify"), "justify")] {
                if ui.button(lbl).clicked() {
                    let _ = app.run("format.align", json!({"align": al}));
                    ui.close();
                }
            }
        });
        let bul_btn = flat_tool(ui, Some(Icon::Bullets), "▾", false, &t).on_hover_text(tl!("Bullets & Numbering"));
        egui::Popup::menu(&bul_btn).show(|ui| {
            if ui.button(tl!("• Bullets")).clicked() {
                let _ = app.run("format.bullets", json!({"on": true}));
                ui.close();
            }
            if ui.button(tl!("1. Numbering")).clicked() {
                let _ = app.run("format.numbering", json!({"on": true}));
                ui.close();
            }
            if ui.button(tl!("No List")).clicked() {
                let _ = app.run("format.bullets", json!({"on": false}));
                ui.close();
            }
        });
        bar_sep(ui, &t);
    });
    // Shapes dropdown
    let shape_btn = flat_tool(ui, Some(Icon::Shapes), "▾", false, &t);
    egui::Popup::menu(&shape_btn).show(|ui| {
        for (lbl, kind) in [
            (tl!("Text Box"), "__textbox"),
            (tl!("Rectangle"), "rect"),
            (tl!("Rounded Rectangle"), "roundRect"),
            (tl!("Oval"), "ellipse"),
            (tl!("Right Arrow"), "rightArrow"),
            (tl!("Line"), "line"),
            (tl!("5-Point Star"), "star5"),
        ] {
            if ui.button(lbl).clicked() {
                if kind == "__textbox" {
                    let _ = app.run("insert.textBox", json!({}));
                } else {
                    let _ = app.run("shape.insert", json!({"preset": kind}));
                }
                ui.close();
            }
        }
    });
    bar_sep(ui, &t);

    reference_tools::home_drawing(app, ui, &t);
}

fn insert_tools(app: &mut SlideApp, ui: &mut Ui, t: crate::theme::Tokens) {
    reference_tools::insert(app, ui, t);
}

fn draw_tools(app: &mut SlideApp, ui: &mut Ui, t: crate::theme::Tokens) {
    reference_tools::draw(app, ui, t);
}

fn design_tools(app: &mut SlideApp, ui: &mut Ui, t: crate::theme::Tokens) {
    reference_tools::design(app, ui, t);
}

fn transitions_tools(app: &mut SlideApp, ui: &mut Ui, t: crate::theme::Tokens) {
    reference_tools::transitions(app, ui, t);
}

fn animations_tools(app: &mut SlideApp, ui: &mut Ui, t: crate::theme::Tokens) {
    reference_tools::animations(app, ui, t);
}

fn slide_show_tools(app: &mut SlideApp, ui: &mut Ui, t: crate::theme::Tokens) {
    reference_tools::slide_show(app, ui, t);
}

fn record_tools(app: &mut SlideApp, ui: &mut Ui, t: crate::theme::Tokens) {
    crate::narration::controls(app, ui, &t);
    bar_sep(ui, &t);
    crate::video_job::controls(app, ui, &t);
    bar_sep(ui, &t);
    if flat_tool(ui, Some(Icon::Duration), tl!("Rehearse from Beginning"), false, &t).clicked() {
        let _ = app.run("show.start", json!({"rehearse": true}));
    }
    let from = app.session.active().map_or(0, |d| d.selection.slide);
    if flat_tool(ui, Some(Icon::Duration), tl!("From Current Slide"), false, &t).clicked() {
        let _ = app.run("show.start", json!({"from": from, "rehearse": true}));
    }
}

pub(super) fn help_tools(app: &mut SlideApp, ui: &mut Ui) {
    reference_tools::help(app, ui, crate::theme::Tokens::get(ui));
}

fn review_tools(app: &mut SlideApp, ui: &mut Ui, t: crate::theme::Tokens) {
    reference_tools::review(app, ui, t);
}

fn view_tools(app: &mut SlideApp, ui: &mut Ui, t: crate::theme::Tokens) {
    reference_tools::view(app, ui, t);
}

/// BUG-0025/0026: egui's default scroll bar stays hidden until hovered, so a cut-off strip gave no
/// sign that it scrolls. A thin solid bar shows at rest whenever the strip overflows.
fn solid_strip_scroll(ui: &mut egui::Ui) {
    ui.spacing_mut().scroll = egui::style::ScrollStyle {
        bar_width: 4.0,
        bar_inner_margin: 2.0,
        dormant_handle_opacity: 1.0,
        dormant_background_opacity: 1.0,
        ..egui::style::ScrollStyle::solid()
    };
}

#[cfg(test)]
mod tests {
    use egui::accesskit::Role;
    use egui_kittest::kittest::{NodeT, Queryable};

    #[test]
    fn compact_tabs_keep_keyboard_focus_on_selected_tab() {
        let mut h = crate::test_harness::harness(deckcraft_engine::Session::with_new(), crate::Services::default());
        h.get_by_role_and_label(Role::Tab, crate::tl!("Home")).focus();
        h.run_steps(3);
        for (key, id, label) in [
            (egui::Key::ArrowRight, "Insert", crate::i18n::t_flat("Insert")),
            (egui::Key::ArrowRight, "Draw", crate::i18n::t_flat("Draw")),
            (egui::Key::ArrowLeft, "Insert", crate::i18n::t_flat("Insert")),
            (egui::Key::Home, "Home", crate::tl!("Home").into()),
        ] {
            h.key_press(key);
            h.run_steps(3);
            assert_eq!(h.state().ui.tab, id);
            assert!(h.get_by_role_and_label(Role::Tab, &label).is_focused());
        }
    }

    /// Whether `text` has a letter only Vietnamese spells with.
    fn vietnamese(text: &str) -> bool {
        text.chars().any(|c| "ăâđêôơưĂÂĐÊÔƠƯ".contains(c) || ('\u{1EA0}'..='\u{1EF9}').contains(&c) || "àáảãạèéẻẽẹìíỉĩịòóỏõọùúủũụỳýỷỹỵ".contains(c))
    }

    #[test]
    fn the_english_interface_names_no_ribbon_or_status_control_in_vietnamese() {
        let mut h = crate::test_harness::harness(deckcraft_engine::Session::with_new(), crate::Services::default());
        h.state_mut().run("app.language", serde_json::json!({"language": "en"})).expect("English is offered");
        h.run_steps(3);
        let mixed: Vec<String> = [Role::Button, Role::Tab, Role::RadioButton]
            .into_iter()
            .flat_map(|role| h.query_all_by_role(role).filter_map(|node| node.accesskit_node().label()).collect::<Vec<_>>())
            .filter(|label| vietnamese(label))
            .collect();
        assert!(mixed.is_empty(), "controls still named in Vietnamese: {mixed:?}");
    }

    #[test]
    fn contextual_tabs_fit_beside_the_actions_on_a_1366_px_laptop() {
        let mut session = deckcraft_engine::Session::with_new();
        session.execute("insert.chart", &serde_json::json!({})).unwrap();
        let builder = egui_kittest::Harness::builder().with_size(egui::vec2(1366.0, 768.0)).with_step_dt(1.0 / 60.0);
        let mut h = crate::test_harness::harness_with(session, crate::Services::default(), builder, |_| {});
        h.state_mut().run("app.language", serde_json::json!({"language": "vi"})).expect("Vietnamese is offered");
        h.run_steps(3);
        // A tab can report its whole size while the tab strip's scroll area hides part of its
        // label, so look at the painted text: each tab label must lie inside its clip.
        let tabs: Vec<String> = h.query_all_by_role(Role::Tab).filter_map(|tab| tab.accesskit_node().label()).collect();
        assert!(tabs.iter().any(|label| label == crate::tl!("Chart Design")), "a chart shows its contextual tab: {tabs:?}");
        let cut: Vec<String> = h
            .output()
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Text(text) if tabs.contains(&text.galley.job.text) => {
                    let painted = egui::Rect::from_min_size(text.pos, text.galley.size());
                    (!clipped.clip_rect.contains_rect(painted)).then(|| text.galley.job.text.clone())
                }
                _ => None,
            })
            .collect();
        assert!(cut.is_empty(), "tab labels cut off by the tab strip: {cut:?}");
    }
}
