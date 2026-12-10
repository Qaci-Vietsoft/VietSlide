use crate::app::VietSlideApp;
use engine::{Command, TextCommitKind};
use model::{Element, ElementKind};

/// Shared UI actions: toolbar, context menus and shortcuts use the same commands.
impl VietSlideApp {
    pub(super) fn selected_element(&self) -> Option<Element> {
        let id = self.session.selection()?;
        self.session
            .deck()
            .slide(self.session.active_slide())?
            .elements
            .iter()
            .find(|e| e.id == id)
            .cloned()
    }
    pub(super) fn finish_text(&mut self) {
        self.edit_text = None;
        self.text_bridge = None;
        self.text_focus = false;
        self.text_composing = false;
        self.session.break_text_coalesce();
    }
    pub(super) fn begin_text(&mut self) {
        self.canvas.key_escape(&mut self.session);
        if let Some(el) = self.selected_element()
            && let ElementKind::Text(text) = el.kind
        {
            self.edit_text = Some((el.id, engine::text_bridge::flatten_text_element(&text)));
            self.text_focus = true;
            self.text_composing = false;
        }
    }
    pub(super) fn delete_selected(&mut self) {
        if let Some(element_id) = self.session.selection() {
            self.finish_text();
            self.run_command(Command::DeleteElement {
                slide_id: self.session.active_slide(),
                element_id,
            });
        }
    }
    pub(super) fn duplicate_selected(&mut self) {
        if let Some(element_id) = self.session.selection() {
            self.finish_text();
            self.run_command(Command::DuplicateElement {
                slide_id: self.session.active_slide(),
                element_id,
            });
        }
    }
    pub(super) fn move_layer(&mut self, front: bool) {
        let Some(element_id) = self.session.selection() else {
            return;
        };
        let slide = self
            .session
            .deck()
            .slide(self.session.active_slide())
            .unwrap();
        let to_index = if front {
            slide.elements.len().saturating_sub(1)
        } else {
            0
        };
        if slide
            .elements
            .get(to_index)
            .is_some_and(|e| e.id == element_id)
        {
            return;
        }
        self.run_command(Command::MoveElement {
            slide_id: self.session.active_slide(),
            element_id,
            to_index,
        });
    }
    pub(super) fn move_slide(&mut self, slide_id: model::SlideId, delta: isize) {
        let Some(from) = self.session.deck().slide_index(slide_id) else {
            return;
        };
        let to_index = from
            .saturating_add_signed(delta)
            .min(self.session.deck().slides.len() - 1);
        if from != to_index {
            self.finish_text();
            self.run_command(Command::MoveSlide { slide_id, to_index });
        }
    }
    pub(super) fn add_slide(&mut self) {
        let insert_at = self
            .session
            .deck()
            .slide_index(self.session.active_slide())
            .map(|i| i + 1);
        self.finish_text();
        self.run_command(Command::AddSlide {
            layout_id: self
                .session
                .deck()
                .slide(self.session.active_slide())
                .map(|s| s.layout_id),
            insert_at,
        });
    }
    pub(super) fn start_presentation(&mut self, from_first: bool) {
        self.finish_text();
        self.canvas.key_escape(&mut self.session);
        let first_visible = self.session.deck().slides.iter().position(|s| !s.hidden);
        if from_first && first_visible.is_none() {
            self.message = Some(
                "Tất cả slide đang bị ẩn. Hãy hiện ít nhất một slide để trình chiếu từ đầu.".into(),
            );
            return;
        }
        self.presentation.start(&self.session, true);
        if from_first {
            self.presentation
                .goto_slide(&self.session, first_visible.unwrap());
        }
    }
    pub(super) fn object_tools(&mut self, ui: &mut egui::Ui) {
        let selected = self.selected_element();
        ui.add_enabled_ui(selected.is_some(), |ui| {
            ui.horizontal(|ui| {
                if ui.button("Nhân bản").clicked() {
                    self.duplicate_selected();
                }
                if ui.button("Xóa").clicked() {
                    self.delete_selected();
                }
            });
            ui.horizontal(|ui| {
                if ui.button("Lên trên cùng").clicked() {
                    self.move_layer(true);
                }
                if ui.button("Xuống dưới cùng").clicked() {
                    self.move_layer(false);
                }
            });
        });
    }
    pub(super) fn inline_text(&mut self, ui: &mut egui::Ui, slide_rect: egui::Rect, scale: f32) {
        let Some((id, mut value)) = self.edit_text.clone() else {
            return;
        };
        let Some(el) = self.selected_element().filter(|e| e.id == id) else {
            self.finish_text();
            return;
        };
        let ElementKind::Text(original) = el.kind else {
            self.finish_text();
            return;
        };
        let rect = egui::Rect::from_min_size(
            slide_rect.min
                + egui::vec2(
                    el.local_transform.tx() as f32 * scale,
                    el.local_transform.ty() as f32 * scale,
                ),
            egui::vec2(el.width as f32 * scale, el.height as f32 * scale),
        );
        let deck = self.session.deck();
        let master = deck.text_defaults(self.session.active_slide(), id);
        let theme = deck.theme.clone();
        let mut layouter = |ui: &egui::Ui, buffer: &dyn egui::TextBuffer, width: f32| {
            let text = engine::text_bridge::reconcile_plain_text(&original, buffer.as_str());
            let mut job = egui::text::LayoutJob::default();
            job.wrap.max_width = width;
            let align = text
                .paragraphs
                .first()
                .map(|p| p.alignment)
                .unwrap_or_default();
            job.halign = match align {
                model::TextAlignment::Center => egui::Align::Center,
                model::TextAlignment::Right => egui::Align::RIGHT,
                _ => egui::Align::LEFT,
            };
            job.justify = align == model::TextAlignment::Justify;
            for (index, paragraph) in text.paragraphs.iter().enumerate() {
                if index > 0 {
                    job.append("\n", 0.0, egui::TextFormat::default());
                }
                for run in &paragraph.runs {
                    let style =
                        render::layout::resolve_text_style_from_theme(&theme, &master, &run.style);
                    let family = egui::FontFamily::Name(
                        format!("{}:{}", style.font_family, style.bold).into(),
                    );
                    let family = if ui.ctx().fonts(|f| f.families().contains(&family)) {
                        family
                    } else {
                        egui::FontFamily::Proportional
                    };
                    job.append(
                        &run.text,
                        0.0,
                        egui::TextFormat {
                            font_id: egui::FontId::new(
                                (style.font_size_pt as f32 * scale).max(3.0),
                                family,
                            ),
                            color: egui::Color32::from_rgba_unmultiplied(
                                style.color.r,
                                style.color.g,
                                style.color.b,
                                style.color.a,
                            ),
                            ..Default::default()
                        },
                    );
                }
            }
            ui.fonts_mut(|f| f.layout_job(job))
        };
        let widget_id = ui.scope_id().with(("inline-text", id.0));
        if self.text_focus {
            ui.memory_mut(|m| m.request_focus(widget_id));
            self.text_focus = false;
        }
        let events = ui.ctx().input(|i| i.events.clone());
        let focused = ui.memory(|m| m.has_focus(widget_id));
        let mut kind = TextCommitKind::Typing;
        if focused {
            for event in &events {
                match event {
                    egui::Event::Ime(egui::ImeEvent::Preedit { text, .. }) => {
                        self.text_composing = !text.is_empty()
                    }
                    egui::Event::Ime(egui::ImeEvent::Commit(_)) => {
                        self.text_composing = false;
                        kind = TextCommitKind::ImeCommit;
                    }
                    egui::Event::Paste(_) | egui::Event::Cut => kind = TextCommitKind::Paste,
                    _ => {}
                }
            }
        }
        let output = ui.put(
            rect,
            egui::TextEdit::multiline(&mut value)
                .id(widget_id)
                .frame(egui::Frame::NONE)
                .layouter(&mut layouter)
                .margin(0.0)
                .desired_width(rect.width()),
        );
        if output.changed() && !self.text_composing {
            let next = engine::text_bridge::reconcile_plain_text(&original, &value);
            if next != original
                && let Err(e) = self.session.commit_text_edit(
                    self.session.active_slide(),
                    id,
                    next,
                    kind,
                    self.clock_ms,
                )
            {
                self.message = Some(e.to_string());
            }
        }
        self.edit_text = Some((id, value));
        if output.lost_focus() || ui.ctx().input(|i| i.key_pressed(egui::Key::Escape)) {
            self.finish_text();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn frame(app: &mut VietSlideApp, ctx: &egui::Context, events: Vec<egui::Event>) {
        ctx.begin_pass(egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1200.0, 800.0),
            )),
            events,
            ..Default::default()
        });
        let mut ui = egui::Ui::new(
            ctx.clone(),
            egui::Id::unique("test-root"),
            egui::UiBuilder::new(),
        );
        app.inline_text(
            &mut ui,
            egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(960.0, 540.0)),
            0.5,
        );
        let mut output = ctx.end_pass();
        output.textures_delta.clear();
    }
    #[test]
    fn inline_widget_commits_text_but_never_ime_preedit() {
        let mut app = VietSlideApp {
            has_document: true,
            home: false,
            ..Default::default()
        };
        app.insert_text();
        app.begin_text();
        let ctx = egui::Context::default();
        frame(&mut app, &ctx, vec![]);
        let before = app.session.deck().clone();
        let revision = app.session.revision();
        frame(
            &mut app,
            &ctx,
            vec![egui::Event::Ime(egui::ImeEvent::Preedit {
                text: "thử".into(),
                active_range_chars: None,
            })],
        );
        assert_eq!(app.session.deck(), &before);
        assert_eq!(app.session.revision(), revision);
        frame(
            &mut app,
            &ctx,
            vec![egui::Event::Ime(egui::ImeEvent::Commit(
                "tiếng Việt".into(),
            ))],
        );
        let el = app.selected_element().unwrap();
        let ElementKind::Text(t) = el.kind else {
            panic!()
        };
        let value = engine::text_bridge::flatten_text_element(&t);
        assert!(value.contains("tiếng Việt"), "{value}");
        assert!(!value.contains("thử"));
        assert!(app.session.is_dirty());
        app.finish_text();
        app.session.undo();
        assert_eq!(app.session.deck().slides, before.slides);
    }
    fn chrome_frame(app: &mut VietSlideApp, ctx: &egui::Context, events: Vec<egui::Event>) {
        ctx.begin_pass(egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1440.0, 900.0),
            )),
            events,
            ..Default::default()
        });
        let mut ui = egui::Ui::new(
            ctx.clone(),
            egui::Id::unique("chrome-root"),
            egui::UiBuilder::new(),
        );
        app.editor_chrome(&mut ui);
        let mut output = ctx.end_pass();
        output.textures_delta.clear();
    }
    #[test]
    fn canvas_click_release_does_not_leave_pending_drag_and_shortcuts_work() {
        let mut app = VietSlideApp {
            has_document: true,
            home: false,
            ..Default::default()
        };
        app.insert_shape();
        let ctx = egui::Context::default();
        chrome_frame(&mut app, &ctx, vec![]);
        let rect = app.canvas_rect.unwrap();
        let point = rect.min + egui::vec2(400.0 * app.zoom, 400.0 * app.zoom);
        let pointer = |pressed| egui::Event::PointerButton {
            pos: point,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        chrome_frame(
            &mut app,
            &ctx,
            vec![egui::Event::PointerMoved(point), pointer(true)],
        );
        chrome_frame(&mut app, &ctx, vec![pointer(false)]);
        assert!(!app.canvas.is_dragging());
        assert!(app.session.pending_edit().is_none());
        assert!(app.session.selection().is_some());
        let key = |key, modifiers| egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers,
        };
        chrome_frame(
            &mut app,
            &ctx,
            vec![key(egui::Key::D, egui::Modifiers::COMMAND)],
        );
        assert_eq!(app.session.deck().slides[0].elements.len(), 2);
        chrome_frame(
            &mut app,
            &ctx,
            vec![key(egui::Key::Z, egui::Modifiers::COMMAND)],
        );
        assert_eq!(app.session.deck().slides[0].elements.len(), 1);
        chrome_frame(
            &mut app,
            &ctx,
            vec![key(egui::Key::M, egui::Modifiers::COMMAND)],
        );
        assert_eq!(app.session.deck().slides.len(), 2);
    }

    #[test]
    fn f5_ignores_hidden_first_and_refuses_all_hidden_but_shift_f5_is_explicit() {
        let mut app = VietSlideApp {
            has_document: true,
            home: false,
            ..Default::default()
        };
        app.add_slide();
        let first = app.session.deck().slides[0].id;
        let second = app.session.deck().slides[1].id;
        app.run_command(Command::SetSlideHidden {
            slide_id: first,
            hidden: true,
        });
        app.start_presentation(true);
        assert_eq!(app.presentation.slide_id(), second);
        app.presentation.stop();
        app.run_command(Command::SetSlideHidden {
            slide_id: second,
            hidden: true,
        });
        app.start_presentation(true);
        assert!(!app.presentation.is_active());
        assert!(app.message.is_some());
        app.message = None;
        app.start_presentation(false);
        assert!(app.presentation.is_active());
        assert_eq!(app.presentation.slide_id(), second);
        assert_eq!(app.presentation.next_slide(&app.session).slide_id, second);
        assert_eq!(app.presentation.prev_slide(&app.session).slide_id, second);
    }

    #[test]
    fn shift_f5_starts_current_slide_and_f5_starts_first() {
        let mut app = VietSlideApp {
            has_document: true,
            home: false,
            ..Default::default()
        };
        app.add_slide();
        let current = app.session.active_slide();
        let ctx = egui::Context::default();
        let key = |modifiers| egui::Event::Key {
            key: egui::Key::F5,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers,
        };
        chrome_frame(&mut app, &ctx, vec![key(egui::Modifiers::SHIFT)]);
        assert!(app.presentation.is_active());
        assert_eq!(app.presentation.slide_id(), current);
        app.presentation.stop();
        chrome_frame(&mut app, &ctx, vec![key(egui::Modifiers::NONE)]);
        assert_eq!(app.presentation.slide_id(), app.session.deck().slides[0].id);
    }
    #[test]
    fn clipboard_events_cut_paste_and_undo_use_object_commands() {
        let mut app = VietSlideApp {
            has_document: true,
            home: false,
            ..Default::default()
        };
        app.insert_shape();
        let original = app.session.selection().unwrap();
        let ctx = egui::Context::default();
        chrome_frame(&mut app, &ctx, vec![]);
        let revision = app.session.revision();
        chrome_frame(&mut app, &ctx, vec![egui::Event::Copy]);
        let marker = app.clipboard.as_ref().unwrap().1.clone();
        assert_eq!(app.session.revision(), revision);
        chrome_frame(&mut app, &ctx, vec![egui::Event::Paste(marker.clone())]);
        assert_eq!(app.session.deck().slides[0].elements.len(), 2);
        assert_ne!(app.session.selection(), Some(original));
        chrome_frame(&mut app, &ctx, vec![egui::Event::Cut]);
        assert_eq!(app.session.deck().slides[0].elements.len(), 1);
        let marker = app.clipboard.as_ref().unwrap().1.clone();
        chrome_frame(&mut app, &ctx, vec![egui::Event::Paste(marker)]);
        assert_eq!(app.session.deck().slides[0].elements.len(), 2);
        assert!(app.session.undo());
        assert_eq!(app.session.deck().slides[0].elements.len(), 1);
        assert!(app.session.undo());
        assert_eq!(app.session.deck().slides[0].elements.len(), 2);
    }
}
