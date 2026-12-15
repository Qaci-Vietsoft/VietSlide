//! Compact controls used by the reference-matched File page and AI drawer.
use crate::{icons::Icon, theme::Tokens};
use egui::{Color32, FontId, Rect, Response, Sense, Stroke, Ui};

pub(crate) fn style(ui: &mut Ui, dark: bool) -> Tokens {
    styled(ui, dark, true)
}

/// [`style`] for a window, whose own frame paints its background.
pub(crate) fn window_style(ui: &mut Ui, dark: bool) -> Tokens {
    styled(ui, dark, false)
}

fn styled(ui: &mut Ui, dark: bool, fill: bool) -> Tokens {
    let mut t = if dark { Tokens::dark() } else { Tokens::light() };
    if !dark {
        t.chrome = Color32::from_rgb(247, 248, 250);
        t.card_border = Color32::from_rgb(216, 220, 235);
        t.text = Color32::from_rgb(18, 25, 40);
        t.text_dim = Color32::from_rgb(81, 91, 113);
        t.accent = Color32::from_rgb(38, 93, 245);
        t.selected = Color32::from_rgb(235, 239, 255);
    }
    if fill {
        crate::theme::studio(ui, &t);
    } else {
        crate::theme::studio_visuals(ui, &t);
    }
    ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);
    ui.spacing_mut().button_padding = egui::vec2(7.0, 3.0);
    ui.spacing_mut().interact_size.y = 21.0;
    let style = ui.style_mut();
    style.text_styles.insert(egui::TextStyle::Body, font(10.0));
    style.text_styles.insert(egui::TextStyle::Button, font(10.0));
    style.text_styles.insert(egui::TextStyle::Small, font(9.0));
    style.text_styles.insert(egui::TextStyle::Heading, bold(12.0));
    t
}

pub(crate) fn font(size: f32) -> FontId {
    FontId::new(size, egui::FontFamily::Name("studio".into()))
}
pub(crate) fn bold(size: f32) -> FontId {
    FontId::new(size, egui::FontFamily::Name("studio-bold".into()))
}

pub(crate) fn icon(ui: &Ui, icon: Icon, rect: Rect, color: Color32) {
    let env = craft::ui::runtime::env::Env::of(ui);
    let mut spec = craft::ui::primitives::IconSpec::svg(icon.id());
    spec.color = Some(craft::ui::style::StyleColor(color));
    craft::ui::primitives::paint_icon(ui.painter(), &env.tokens, env.view().direction(), rect, &spec);
}

pub(crate) fn tool(ui: &mut Ui, icon_id: Icon, label: &str, t: &Tokens) -> Response {
    let response = ui.add(egui::Button::new("").frame(false).min_size(egui::vec2(23.0, 23.0))).on_hover_text(label);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), label));
    icon(ui, icon_id, response.rect.shrink(5.0), t.text_dim);
    response
}

pub(crate) fn tool_at(ui: &mut Ui, icon_id: Icon, label: &str, rect: Rect, t: &Tokens) -> Response {
    let response = ui.interact(rect, ui.make_persistent_id(("tool", label)), Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), label));
    if response.hovered() || response.has_focus() {
        ui.painter().rect_filled(rect, 4, t.hover);
    }
    icon(ui, icon_id, rect.shrink(5.0), t.text_dim);
    response.on_hover_text(label)
}

#[allow(dead_code)]
pub(crate) fn action(ui: &mut Ui, icon_id: Icon, label: &str, t: &Tokens) -> Response {
    let galley = ui.painter().layout_no_wrap(label.to_owned(), font(9.5), t.accent);
    let (rect, response) = ui.allocate_exact_size(egui::vec2(galley.size().x + 20.0, 20.0), Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), label));
    icon(ui, icon_id, Rect::from_center_size(egui::pos2(rect.left() + 6.0, rect.center().y), egui::vec2(12.0, 12.0)), t.accent);
    ui.painter().galley(egui::pos2(rect.left() + 17.0, rect.center().y - galley.size().y * 0.5), galley, t.accent);
    response
}

pub(crate) fn card(ui: &mut Ui, rect: Rect, id: impl std::hash::Hash + std::fmt::Debug, label: &str, t: &Tokens) -> Response {
    let response = ui.interact(rect, ui.make_persistent_id(id), Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), label));
    let stroke = if response.hovered() || response.has_focus() { t.accent } else { t.card_border };
    ui.painter().rect(rect, 6, t.card, Stroke::new(1.0, stroke), egui::StrokeKind::Inside);
    response
}

pub(crate) fn caption(ui: &mut Ui, rect: Rect, text: &str, size: f32, color: Color32) {
    let response = ui.interact(rect, ui.make_persistent_id(("caption", text)), Sense::hover());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, ui.is_enabled(), text));
    let galley = ui.painter().layout(text.to_owned(), font(size), color, rect.width());
    ui.painter().galley(rect.min, galley, color);
}

pub(crate) fn caption_bold(ui: &mut Ui, rect: Rect, text: &str, size: f32, color: Color32) {
    let response = ui.interact(rect, ui.make_persistent_id(("caption", text)), Sense::hover());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, ui.is_enabled(), text));
    let galley = ui.painter().layout(text.to_owned(), bold(size), color, rect.width());
    ui.painter().galley(rect.min, galley, color);
}

pub(crate) fn switch(ui: &mut Ui, value: &mut bool, label: &str, t: &Tokens) {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(27.0, 15.0), Sense::click());
    if response.clicked() {
        *value = !*value;
    }
    response.widget_info(|| egui::WidgetInfo::selected(egui::Role::CheckBox, ui.is_enabled(), *value, label));
    ui.painter().rect_filled(rect, 8, if *value { t.accent } else { t.control });
    let center = egui::pos2(if *value { rect.right() - 7.5 } else { rect.left() + 7.5 }, rect.center().y);
    ui.painter().circle_filled(center, 5.5, Color32::WHITE);
    if response.has_focus() {
        ui.painter().rect_stroke(rect.expand(2.0), 9, Stroke::new(1.0, t.accent), egui::StrokeKind::Outside);
    }
}
