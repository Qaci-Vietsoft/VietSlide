//! Custom VietSlide status bar (replaces DeckCraft craft-libs StatusBar).
//! Clean Vietnamese labels, zero truncation, crisp VietWord/Stitch aesthetic.

use egui::{Color32, CornerRadius, Margin, RichText, Stroke, Ui, Vec2};
use serde_json::json;

use crate::{SlideApp, ViewMode};

/// Shows slide count, language, status toast, notes/comments toggles, view modes and zoom.
pub fn status_bar(app: &mut SlideApp, ui: &mut Ui) {
    let Some(st) = app.session.active() else { return };
    let t = crate::theme::Tokens::get(ui);
    let count = st.doc.slides.len();
    let current_slide = st.selection.slide.saturating_add(1).min(count);
    let counter = match st.selection.target {
        deckcraft_engine::Target::Slides => {
            crate::i18n::fmt(tl!("Slide {n} of {total}"), &[("n", &current_slide.to_string()), ("total", &count.to_string())])
        }
        // BUG-0275: the handout and notes masters said "Slide Master".
        deckcraft_engine::Target::Handout => tl!("Handout Master").into(),
        deckcraft_engine::Target::NotesMaster => tl!("Notes Master").into(),
        deckcraft_engine::Target::Master { .. } | deckcraft_engine::Target::Layout { .. } => tl!("Slide Master").into(),
    };
    let message = app.fresh_status().map(str::to_owned);
    let zoom_pct = (app.ui.zoom.unwrap_or_else(|| app.canvas_scale()) * 100.0).round() as i32;
    let notes_open = app.ui.notes;
    let comments_open = app.ui.pane.as_deref() == Some("comments");
    let current_view = app.ui.view;
    let full_w = ui.available_width();

    egui::Frame::new().fill(t.chrome).stroke(Stroke::new(1.0, t.separator)).inner_margin(Margin::symmetric(14, 4)).show(ui, |ui| {
        ui.set_min_width((full_w - 28.0).max(0.0));
        ui.set_min_height(20.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 10.0;

            // Left: Slide counter + Vietnamese language indicator + live toast
            if app.narration_active() {
                ui.label(RichText::new(tl!("Microphone recording in progress")).strong().color(t.accent));
                if ui.button(tl!("Stop and insert audio")).clicked() {
                    let _ = app.run("app.narration.stop", json!({}));
                }
                if ui.button(tl!("Discard recording")).clicked() {
                    let _ = app.run("app.narration.cancel", json!({}));
                }
            }
            ui.label(RichText::new(&counter).size(11.5).color(t.text_dim));
            ui.label(RichText::new("•").size(11.0).color(t.text_faint));
            if ui
                .add(egui::Button::new(RichText::new(tl!("Vietnamese")).size(11.5).color(t.text_dim)).frame(false))
                .on_hover_text(tl!("Proofing language"))
                .clicked()
            {
                app.open_dialog("language", json!({}));
            }

            // Right: Notes, Comments, View Modes, Zoom
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 8.0;

                // Fit to window button
                if ui
                    .add(egui::Button::new(RichText::new(crate::i18n::tc("compact", "Fit")).size(11.5).color(t.text_dim)).frame(false))
                    .on_hover_text(tl!("Fit to Window"))
                    .clicked()
                {
                    let _ = app.run("view.fit", json!({}));
                }
                // Zoom +
                if ui
                    .add(
                        egui::Button::new(RichText::new("+").size(12.5).color(t.text_dim)).fill(Color32::TRANSPARENT).min_size(Vec2::new(18.0, 18.0)),
                    )
                    .on_hover_text(tl!("Zoom In"))
                    .clicked()
                {
                    let _ = app.run("view.zoomIn", json!({}));
                }
                // Zoom percentage (opens Zoom dialog on click)
                if ui
                    .add(
                        egui::Button::new(
                            RichText::new(crate::i18n::fmt(tl!("Zoom {zoom}%"), &[("zoom", &zoom_pct.to_string())])).size(11.5).color(t.text_dim),
                        )
                        .frame(false),
                    )
                    .on_hover_text(tl!("Choose zoom level"))
                    .clicked()
                {
                    let _ = app.run("view.zoomDialog", json!({}));
                }
                // Zoom -
                if ui
                    .add(
                        egui::Button::new(RichText::new("−").size(12.5).color(t.text_dim)).fill(Color32::TRANSPARENT).min_size(Vec2::new(18.0, 18.0)),
                    )
                    .on_hover_text(tl!("Zoom Out"))
                    .clicked()
                {
                    let _ = app.run("view.zoomOut", json!({}));
                }

                ui.separator();

                // View mode quick buttons
                let view_btn = |ui: &mut Ui, label: &str, active: bool| {
                    let color = if active { t.accent } else { t.text_dim };
                    let fill = if active { t.selected } else { Color32::TRANSPARENT };
                    ui.add(
                        egui::Button::new(RichText::new(label).size(11.5).color(color))
                            .fill(fill)
                            .stroke(Stroke::NONE)
                            .corner_radius(CornerRadius::same(4)),
                    )
                    .clicked()
                };
                if view_btn(ui, tl!("Slide Show"), false) {
                    let _ = app.run("show.fromCurrent", json!({}));
                }
                if view_btn(ui, tl!("Reading"), current_view == ViewMode::Reading) {
                    let _ = app.run("view.reading", json!({}));
                }
                if view_btn(ui, tl!("Sorter"), current_view == ViewMode::Sorter) {
                    let _ = app.run("view.sorter", json!({}));
                }
                if view_btn(ui, crate::i18n::tc("compact", "Normal"), current_view == ViewMode::Normal) {
                    let _ = app.run("view.normal", json!({}));
                }

                ui.separator();

                // Comments toggle (untruncated)
                if view_btn(ui, tl!("Comments"), comments_open) {
                    let _ = app.run("view.pane", json!({"pane": "comments", "toggle": true}));
                }
                // Notes toggle (untruncated)
                if view_btn(ui, crate::i18n::tc("compact", "Notes"), notes_open) {
                    let _ = app.run("view.notes", json!({}));
                }

                // The message gets the room the buttons leave; hovering a cut-off one shows all of it.
                if let Some(msg) = &message {
                    ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                        ui.label(RichText::new("•").size(11.0).color(t.text_faint));
                        ui.add(egui::Label::new(RichText::new(msg).size(11.5).strong().color(t.accent)).truncate());
                    });
                    ui.ctx().request_repaint_after(std::time::Duration::from_millis(500));
                }
            });
        });
    });
}

#[cfg(test)]
mod tests {
    use deckcraft_engine::Session;
    use egui_kittest::Harness;
    use egui_kittest::kittest::Queryable;

    /// A long message (what an ODP or PDF file loses) was drawn under the Notes and Comments buttons.
    #[test]
    fn a_long_message_stays_clear_of_the_buttons() {
        for width in [1024.0, 1536.0] {
            let mut h = crate::test_harness::harness_with(
                Session::with_new(),
                crate::Services::default(),
                Harness::builder().with_size(egui::vec2(width, 800.0)).with_step_dt(1.0 / 60.0),
                |_| {},
            );
            let long = "Each page was opened as a picture. ".repeat(12);
            h.state_mut().set_status(long.trim());
            h.run_steps(3);
            let message = h.get_by_label(long.trim()).rect();
            // The status bar's Notes button is the lowest one with that name.
            let name = crate::i18n::tc("compact", "Notes");
            let notes = h.get_all_by_label(name).map(|n| n.rect()).max_by(|a, b| a.top().total_cmp(&b.top())).unwrap();
            assert!((message.center().y - notes.center().y).abs() < 12.0, "{message:?} {notes:?}");
            assert!(message.width() > 20.0 && message.right() <= notes.left(), "{width}: {message:?} {notes:?}");
        }
    }

    #[test]
    fn a_long_message_can_be_read_before_it_goes() {
        assert_eq!(crate::app::status_linger_ms("Saved"), 6000.0);
        assert!(crate::app::status_linger_ms(&"x".repeat(200)) > 12_000.0);
        assert!(crate::app::status_linger_ms(&"x".repeat(5000)) <= 15_000.0);
    }
}
