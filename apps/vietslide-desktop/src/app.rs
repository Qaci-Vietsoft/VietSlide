use crate::canvas::{CanvasController, RESIZE_HANDLE_RADIUS};
use engine::{EditorSession, PresentationSession, TextEditBridge};

/// Main Phase 0 desktop application hosting the interactive canvas and
/// optional Native two-viewport Presentation harness.
pub struct VietSlideApp {
    pub(super) sections_open: bool,
    pub(super) section_draft: String,
    pub(super) section_selected: Option<model::SectionId>,
    pub(super) clipboard: Option<(engine::clipboard::ClipboardElement, String, u32)>,
    pub(super) format_brush: Option<model::ElementKind>,
    pub(super) selection_pane: bool,
    pub(super) find_open: bool,
    pub(super) find_query: String,
    pub(super) replace_query: String,
    pub(super) render_cache: std::cell::RefCell<crate::rendering::RenderCache>,
    pub(super) session: EditorSession,
    pub(super) canvas: CanvasController,
    pub(super) presentation: PresentationSession,
    pub(super) text_bridge: Option<TextEditBridge>,
    pub(super) clock_ms: u64,
    pub(super) home: bool,
    pub(super) has_document: bool,
    pub(super) tab: usize,
    pub(super) canvas_rect: Option<egui::Rect>,
    pub(super) zoom: f32,
    pub(super) fit: bool,
    pub(super) path: Option<std::path::PathBuf>,
    pub(super) original: Option<pptx::PptxDocument>,
    pub(super) recent: Vec<std::path::PathBuf>,
    pub(super) filter: String,
    pub(super) message: Option<String>,
    pub(super) pending: Option<super::shell_io::Pending>,
    pub(super) textures: std::collections::HashMap<model::AssetId, egui::TextureHandle>,
    pub(super) text_focus: bool,
    pub(super) text_composing: bool,
    pub(super) edit_text: Option<(model::ElementId, String)>,
}

impl Default for VietSlideApp {
    fn default() -> Self {
        let session = super::shell_io::blank_session();
        let presentation = PresentationSession::new(&session);
        Self {
            sections_open: false,
            section_draft: String::new(),
            section_selected: None,
            clipboard: None,
            format_brush: None,
            selection_pane: false,
            find_open: false,
            find_query: String::new(),
            replace_query: String::new(),
            render_cache: Default::default(),
            session,
            canvas: CanvasController::new(),
            presentation,
            text_bridge: None,
            clock_ms: 0,
            home: true,
            has_document: false,
            tab: 1,
            canvas_rect: None,
            zoom: 0.5,
            fit: true,
            path: None,
            original: None,
            recent: super::shell_io::load_recent(),
            filter: String::new(),
            message: None,
            pending: None,
            textures: std::collections::HashMap::new(),
            text_focus: false,
            text_composing: false,
            edit_text: None,
        }
    }
}

impl eframe::App for VietSlideApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();

        // Escape cancels active drag/resize without creating Undo or incrementing revision.
        if ctx.input(|i| i.key_pressed(egui::Key::Escape))
            && !self.canvas.key_escape(&mut self.session)
            && self.presentation.is_active()
        {
            self.presentation.stop();
        }

        self.clock_ms = (ctx.input(|i| i.time) * 1000.0) as u64;
        ui.add_enabled_ui(self.pending.is_none() && self.message.is_none(), |ui| {
            if self.home {
                self.start_screen(ui);
            } else {
                self.editor_chrome(ui);
            }
        });
        self.ribbon_windows(&ctx);
        self.dialogs(&ctx);

        // Task 6.1: Native secondary Audience viewport sharing the exact same session
        #[cfg(not(target_arch = "wasm32"))]
        if self.presentation.is_active() {
            let audience_id = egui::ViewportId::from_hash_of("vietslide_audience_viewport");
            let builder = egui::ViewportBuilder::default()
                .with_title("VietSlide — Trình chiếu")
                .with_fullscreen(true)
                .with_inner_size([960.0, 540.0]);
            let mut close_requested = false;

            ctx.show_viewport_immediate(audience_id, builder, |ui, _class| {
                if ui.ctx().input(|i| i.viewport().close_requested()) {
                    close_requested = true;
                }
                let input = ui.ctx().input(|i| {
                    (
                        i.key_pressed(egui::Key::Escape),
                        i.key_pressed(egui::Key::ArrowRight)
                            || i.key_pressed(egui::Key::PageDown)
                            || i.key_pressed(egui::Key::Space),
                        i.key_pressed(egui::Key::ArrowLeft) || i.key_pressed(egui::Key::PageUp),
                    )
                });
                if input.0 {
                    close_requested = true;
                }
                if input.1 {
                    self.presentation.next_slide(&self.session);
                }
                if input.2 {
                    self.presentation.prev_slide(&self.session);
                }
                let slide_id = self.presentation.slide_id();
                egui::CentralPanel::default()
                    .frame(egui::Frame::new().fill(egui::Color32::BLACK))
                    .show(ui, |ui| {
                        let avail = ui.available_size();
                        let scale = (avail.x / self.session.deck().slide_width as f32)
                            .min(avail.y / self.session.deck().slide_height as f32)
                            .max(0.1);
                        let canvas_size = egui::vec2(
                            self.session.deck().slide_width as f32 * scale,
                            self.session.deck().slide_height as f32 * scale,
                        );
                        let (rect, _) = ui.allocate_exact_size(canvas_size, egui::Sense::hover());
                        let painter = ui.painter_at(rect);
                        painter.rect_filled(rect, 0.0, egui::Color32::WHITE);
                        self.paint_slide(&painter, rect, scale, slide_id, false);
                    });
            });

            if close_requested {
                self.presentation.stop();
            }
        }
    }
}

impl VietSlideApp {
    pub(super) fn paint_slide(
        &self,
        painter: &egui::Painter,
        slide_rect: egui::Rect,
        scale: f32,
        slide_id: model::SlideId,
        show_selection: bool,
    ) {
        let Some(slide) = self.session.deck().slide(slide_id) else {
            return;
        };

        let mut cache = self.render_cache.borrow_mut();
        let pending = self.session.pending_edit().cloned();
        if cache.revision != Some(self.session.revision()) || cache.pending != pending {
            cache.slides.clear();
            cache.revision = Some(self.session.revision());
            cache.pending = pending.clone();
        }
        if !cache.slides.contains_key(&slide_id) {
            let mut deck = self.session.deck().clone();
            if let Some(p) = pending
                && let Some(slide) = deck.slide_mut(p.slide_id)
                && let Some(el) = slide.elements.iter_mut().find(|e| e.id == p.element_id)
            {
                el.local_transform = p.preview_transform;
                el.width = p.preview_width;
                el.height = p.preview_height;
            }
            let result =
                render::layout::build_slide_display_list(&deck, slide_id, &mut cache.fonts)
                    .map_err(|e| e.to_string());
            cache.slides.insert(slide_id, result);
        }
        match &cache.slides[&slide_id] {
            Ok(list) => {
                let mut list = list.clone();
                if show_selection && let Some((id, _)) = &self.edit_text {
                    list.items.retain(|item| !matches!(item, render::layout::DisplayItem::Text { element_id, .. } if element_id == id));
                }
                let textures = self
                    .textures
                    .iter()
                    .map(|(id, texture)| (*id, texture.id()))
                    .collect();
                render::screen::paint_display_list(
                    painter,
                    &list,
                    render::screen::ViewportTransform::new(
                        slide_rect.min.x,
                        slide_rect.min.y,
                        scale,
                    ),
                    &textures,
                );
            }
            Err(error) => {
                painter.text(
                    slide_rect.min + egui::vec2(8.0, 8.0),
                    egui::Align2::LEFT_TOP,
                    format!("Không dựng được slide: {error}"),
                    egui::FontId::proportional(13.0),
                    egui::Color32::DARK_RED,
                );
            }
        }
        for el in &slide.elements {
            let lrect = CanvasController::effective_rect(&self.session, slide_id, el);
            let er = egui::Rect::from_min_size(
                slide_rect.min + egui::vec2(lrect.x as f32 * scale, lrect.y as f32 * scale),
                egui::vec2(lrect.width as f32 * scale, lrect.height as f32 * scale),
            );
            if show_selection
                && let Some(key) = el.placeholder
                && let model::ElementKind::Text(text) = &el.kind
                && engine::text_bridge::flatten_text_element(text).is_empty()
                && self.edit_text.as_ref().is_none_or(|(id, _)| *id != el.id)
            {
                let label = match key.role {
                    model::layouts::PlaceholderRole::Title => "Nhấp đúp để thêm tiêu đề",
                    model::layouts::PlaceholderRole::Subtitle => "Nhấp đúp để thêm phụ đề",
                    model::layouts::PlaceholderRole::Content => "Nhấp đúp để thêm nội dung",
                };
                painter.rect_stroke(
                    er,
                    0.0,
                    egui::Stroke::new(1.0, egui::Color32::LIGHT_GRAY),
                    egui::StrokeKind::Inside,
                );
                painter.text(
                    er.min + egui::vec2(4.0, 4.0),
                    egui::Align2::LEFT_TOP,
                    label,
                    egui::FontId::proportional((28.0 * scale).max(8.0)),
                    egui::Color32::GRAY,
                );
            }
            if show_selection && self.session.selection() == Some(el.id) {
                painter.rect_stroke(
                    er,
                    0.0,
                    egui::Stroke::new(2.0, egui::Color32::from_rgb(37, 99, 235)),
                    egui::StrokeKind::Outside,
                );
                let handle_half = (RESIZE_HANDLE_RADIUS as f32 * 0.5 * scale).max(4.0);
                let handle = egui::Rect::from_center_size(
                    er.max,
                    egui::vec2(handle_half * 2.0, handle_half * 2.0),
                );
                painter.rect_filled(handle, 1.0, egui::Color32::from_rgb(37, 99, 235));
            }
        }
    }
}
