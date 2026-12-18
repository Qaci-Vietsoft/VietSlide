// VietSlide custom header bar (replaces DeckCraft craft-libs TitleBar).
//! Clean VietWord/PowerPoint Web-inspired top header bar.

use craft::ui::contract::BodyCx;
use egui::{Color32, CornerRadius, Margin, RichText, Stroke, Vec2};
use serde_json::json;

use crate::SlideApp;

/// Draws the custom VietSlide top header bar (38px, pure white chrome, zero QAT clutter).
pub fn title_bar(app: &mut SlideApp, ui: &mut egui::Ui, _cx: &mut BodyCx<'_>) {
    if app.backstage.is_some() {
        return;
    }
    let t = crate::theme::Tokens::get(ui);
    let doc_title = app
        .session
        .active()
        .map(|doc| {
            let mut s = doc.title().trim().to_string();
            let mut rec = false;
            while let Some(stripped) = s.strip_suffix(" (Recovered)") {
                rec = true;
                s = stripped.trim_end().to_string();
            }
            if rec { format!("{s} (Recovered)") } else { s }
        })
        .unwrap_or_else(|| crate::i18n::tc("compact", "New presentation").into());
    // A new presentation that was never written to a file is not "saved", even before its first edit.
    let saved = app.session.active().map(|doc| doc.path.is_some() && !doc.is_dirty());
    let full_w = ui.available_width();

    egui::Frame::new().fill(t.chrome).stroke(Stroke::new(0.0, Color32::TRANSPARENT)).inner_margin(Margin::symmetric(14, 3)).show(ui, |ui| {
        ui.set_min_width((full_w - 28.0).max(0.0));
        ui.set_height(26.0);
        ui.spacing_mut().interact_size.y = 26.0;
        ui.horizontal_centered(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;

            // Left: VietSlide blue brand badge + app name + document title
            let (icon_rect, icon_resp) = ui.allocate_exact_size(Vec2::splat(20.0), egui::Sense::click());
            let p = ui.painter();
            p.rect_filled(icon_rect, CornerRadius::same(5), t.accent);
            // Minimalist slide lines inside logo
            let c = icon_rect.center();
            p.rect_filled(egui::Rect::from_center_size(egui::pos2(c.x, c.y - 3.0), Vec2::new(10.0, 2.5)), CornerRadius::same(1), Color32::WHITE);
            p.rect_filled(
                egui::Rect::from_center_size(egui::pos2(c.x - 1.5, c.y + 1.5), Vec2::new(7.0, 2.0)),
                CornerRadius::same(1),
                Color32::from_white_alpha(210),
            );
            p.rect_filled(
                egui::Rect::from_center_size(egui::pos2(c.x, c.y + 5.0), Vec2::new(10.0, 1.5)),
                CornerRadius::same(1),
                Color32::from_white_alpha(160),
            );
            if icon_resp.clicked() {
                let _ = app.run("app.backstage", json!({"open": true}));
            }

            ui.label(RichText::new("VietSlide").size(13.5).strong().color(t.text));
            ui.label(RichText::new("•").size(12.0).color(t.text_faint));
            let qat_width = (full_w - 630.0).clamp(60.0, 210.0);
            ui.allocate_ui_with_layout(Vec2::new(qat_width, 26.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                super::qat::bar(app, ui);
            });
            let title_width = (full_w - 560.0).clamp(40.0, 640.0);
            ui.add_sized([title_width, 24.0], egui::Label::new(RichText::new(&doc_title).size(12.5).color(t.text_dim)).truncate())
                .on_hover_text(&doc_title);

            // The document strip stays quiet; Save lives in QAT on the left, presentation/AI actions live beside tabs.
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if let Some(saved) = saved {
                    ui.label(RichText::new(if saved { tl!("Saved") } else { tl!("Not saved yet") }).size(11.5).color(t.text_dim));
                }
                ui.add_space(6.0);
                if ui.add(egui::Button::new(RichText::new(tl!("Search commands")).size(12.0).color(t.text)).frame(false)).clicked() {
                    let _ = app.run("app.palette", json!({}));
                }
            });
        });
    });
}
