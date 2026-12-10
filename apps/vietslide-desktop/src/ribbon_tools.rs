//! Home actions adapted to VietSlide from DeckCraft's command-driven ribbon.
//! Source/revision/licence: THIRD_PARTY_NOTICES.md. No craft UI runtime is required.
use crate::app::VietSlideApp;
use engine::Command;
use model::{ElementKind, TextStyle};

impl VietSlideApp {
    pub(super) fn copy_object(&mut self, ctx: &egui::Context, cut: bool) {
        if self.edit_text.is_some() {
            self.text_focus = true;
            ctx.send_viewport_cmd(if cut {
                egui::ViewportCommand::RequestCut
            } else {
                egui::ViewportCommand::RequestCopy
            });
            return;
        }
        let Some(id) = self.session.selection() else {
            return;
        };
        match engine::clipboard::ClipboardElement::copy(
            self.session.deck(),
            self.session.active_slide(),
            id,
        ) {
            Ok(payload) => {
                let plain = if let ElementKind::Text(t) = &payload.element.kind {
                    engine::text_bridge::flatten_text_element(t)
                } else {
                    format!("VietSlide object {}:{}", self.clock_ms, id.0)
                };
                ctx.copy_text(plain.clone());
                self.clipboard = Some((payload, plain, 0));
                if cut {
                    self.delete_selected();
                }
            }
            Err(e) => self.message = Some(e.to_string()),
        }
    }
    pub(super) fn paste_object(&mut self, plain: Option<&str>) {
        self.finish_text();
        if let Some((payload, marker, pastes)) = &mut self.clipboard
            && plain.is_none_or(|text| text == marker)
        {
            let offset = 24.0 * f64::from(*pastes + 1);
            let payload = payload.clone();
            *pastes = pastes.saturating_add(1);
            self.run_command(Command::PasteElement {
                slide_id: self.session.active_slide(),
                payload,
                offset,
            });
            return;
        }
        if let Some(text) = plain.filter(|s| !s.is_empty()) {
            self.run_command(Command::InsertElement {
                slide_id: self.session.active_slide(),
                local_transform: model::AffineTransform::translate(250.0, 180.0),
                width: 1000.0,
                height: 200.0,
                kind: ElementKind::Text(model::TextElement::from_plain_text(text)),
            });
        }
    }
    pub(super) fn clipboard_tools(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            if ui
                .add_sized(
                    [60.0, 55.0],
                    egui::Button::image_and_text(
                        egui::Image::from_bytes(
                            "bytes://paste.svg",
                            include_bytes!("../assets/ribbon/paste.svg"),
                        )
                        .fit_to_exact_size(egui::vec2(27.0, 27.0)),
                        "Dán",
                    )
                    .frame(false),
                )
                .clicked()
            {
                if self.edit_text.is_some() {
                    self.text_focus = true;
                }
                ui.ctx()
                    .send_viewport_cmd(egui::ViewportCommand::RequestPaste);
            }
            ui.vertical(|ui| {
                ui.add_enabled_ui(self.session.selection().is_some(), |ui| {
                    if ui
                        .add(
                            egui::Button::image_and_text(
                                egui::Image::from_bytes(
                                    "bytes://cut.svg",
                                    include_bytes!("../assets/ribbon/cut.svg"),
                                )
                                .fit_to_exact_size(egui::vec2(15.0, 15.0)),
                                "Cut",
                            )
                            .frame(false),
                        )
                        .clicked()
                    {
                        self.copy_object(ui.ctx(), true);
                    }
                    if ui
                        .add(
                            egui::Button::image_and_text(
                                egui::Image::from_bytes(
                                    "bytes://copy.svg",
                                    include_bytes!("../assets/ribbon/copy.svg"),
                                )
                                .fit_to_exact_size(egui::vec2(15.0, 15.0)),
                                "Copy",
                            )
                            .frame(false),
                        )
                        .clicked()
                    {
                        self.copy_object(ui.ctx(), false);
                    }
                });
                let enabled = self
                    .selected_element()
                    .is_some_and(|e| !matches!(e.kind, ElementKind::Image(_)));
                if ui
                    .add_enabled(
                        enabled,
                        egui::Button::new(if self.format_brush.is_some() {
                            "Hủy chép kiểu"
                        } else {
                            "Chép định dạng"
                        }),
                    )
                    .clicked()
                    && self.format_brush.take().is_none()
                    && let Some(id) = self.session.selection()
                    && let Ok(payload) = engine::clipboard::ClipboardElement::copy(
                        self.session.deck(),
                        self.session.active_slide(),
                        id,
                    )
                {
                    self.format_brush = Some(payload.element.kind);
                    self.finish_text();
                }
            });
        });
    }
    pub(super) fn apply_format_brush(&mut self) {
        let Some(source) = self.format_brush.take() else {
            return;
        };
        let Some(target) = self.selected_element() else {
            return;
        };
        let command = match (source, target.kind) {
            (ElementKind::Text(source), ElementKind::Text(mut target_text)) => {
                let style = source
                    .paragraphs
                    .first()
                    .and_then(|p| p.runs.first())
                    .map(|r| r.style.clone())
                    .unwrap_or_default();
                for p in &mut target_text.paragraphs {
                    for r in &mut p.runs {
                        r.style = style.clone();
                    }
                }
                Some(Command::UpdateTextElement {
                    slide_id: self.session.active_slide(),
                    element_id: target.id,
                    text: target_text,
                })
            }
            (ElementKind::Rectangle(source), ElementKind::Rectangle(_)) => {
                Some(Command::UpdateRectangleStyle {
                    slide_id: self.session.active_slide(),
                    element_id: target.id,
                    fill: source.fill,
                    stroke: source.stroke,
                })
            }
            _ => {
                self.message =
                    Some("Chọn đối tượng cùng loại để chép định dạng chữ hoặc hình.".into());
                None
            }
        };
        if let Some(command) = command {
            self.run_command(command);
        }
    }
    pub(super) fn align_object(&mut self, axis: usize, fraction: f64) {
        let Some(el) = self.selected_element() else {
            return;
        };
        let bounds = render::layout::Rect::from_size(el.width, el.height)
            .transformed_aabb(el.local_transform);
        let (position, size, slide_size) = if axis == 0 {
            (bounds.x, bounds.width, self.session.deck().slide_width)
        } else {
            (bounds.y, bounds.height, self.session.deck().slide_height)
        };
        let delta = (slide_size - size) * fraction - position;
        self.run_command(Command::UpdateElementGeometry {
            slide_id: self.session.active_slide(),
            element_id: el.id,
            local_transform: el.local_transform.translated_by(
                if axis == 0 { delta } else { 0.0 },
                if axis == 1 { delta } else { 0.0 },
            ),
            width: el.width,
            height: el.height,
        });
    }
    pub(super) fn arrange_tools(&mut self, ui: &mut egui::Ui) {
        ui.add_enabled_ui(self.session.selection().is_some(), |ui| {
            ui.menu_button("Căn theo slide", |ui| {
                for (name, axis, fraction) in [
                    ("Trái", 0, 0.0),
                    ("Giữa ngang", 0, 0.5),
                    ("Phải", 0, 1.0),
                    ("Trên", 1, 0.0),
                    ("Giữa dọc", 1, 0.5),
                    ("Dưới", 1, 1.0),
                ] {
                    if ui.button(name).clicked() {
                        self.align_object(axis, fraction);
                        ui.close();
                    }
                }
            });
            self.object_tools(ui);
        });
        if ui.button("Ngăn chọn đối tượng").clicked() {
            self.selection_pane = !self.selection_pane;
        }
    }
    pub(super) fn font_extra_tools(&mut self, ui: &mut egui::Ui) {
        let selected = self.selected_element();
        ui.add_enabled_ui(
            selected
                .as_ref()
                .is_some_and(|e| matches!(e.kind, ElementKind::Text(_))),
            |ui| {
                ui.horizontal(|ui| {
                    let delta = if ui.small_button("A+").clicked() {
                        2.0
                    } else if ui.small_button("A−").clicked() {
                        -2.0
                    } else {
                        0.0
                    };
                    let clear = ui.small_button("Xóa kiểu").clicked();
                    if (delta != 0.0 || clear)
                        && let Some(el) = selected.clone()
                        && let ElementKind::Text(mut text) = el.kind
                    {
                        self.finish_text();
                        let deck = self.session.deck();
                        let master = deck.text_defaults(self.session.active_slide(), el.id);
                        for p in &mut text.paragraphs {
                            for r in &mut p.runs {
                                if clear {
                                    r.style = TextStyle::default();
                                } else {
                                    let size =
                                        render::layout::resolve_text_style(deck, &master, &r.style)
                                            .font_size_pt;
                                    r.style.font_size_pt = model::StyleValue::Explicit(
                                        (size + delta).clamp(1.0, 400.0),
                                    );
                                }
                            }
                        }
                        self.run_command(Command::UpdateTextElement {
                            slide_id: self.session.active_slide(),
                            element_id: el.id,
                            text,
                        });
                    }
                });
            },
        );
    }
    pub(super) fn layout_tools(&mut self, ui: &mut egui::Ui) {
        ui.menu_button("Layout", |ui| {
            for (label, kind) in [
                ("Trống", model::LayoutKind::Blank),
                ("Tiêu đề", model::LayoutKind::Title),
                ("Tiêu đề và nội dung", model::LayoutKind::TitleContent),
                ("Hai cột nội dung", model::LayoutKind::TwoContent),
            ] {
                if ui.button(label).clicked() {
                    self.finish_text();
                    self.run_command(Command::ApplyLayout {
                        slide_id: self.session.active_slide(),
                        kind,
                    });
                    ui.close();
                }
            }
        });
        if ui.button("Reset").clicked() {
            self.finish_text();
            self.run_command(Command::ResetLayout {
                slide_id: self.session.active_slide(),
            });
        }
        if ui.button("Section").clicked() {
            self.sections_open = true;
        }
    }
    pub(super) fn paragraph_tools(&mut self, ui: &mut egui::Ui) {
        let selected = self.selected_element();
        ui.add_enabled_ui(
            selected
                .as_ref()
                .is_some_and(|e| matches!(e.kind, ElementKind::Text(_))),
            |ui| {
                ui.horizontal(|ui| {
                    for (name, align, bytes) in [
                        (
                            "Trái",
                            model::TextAlignment::Left,
                            include_bytes!("../assets/ribbon/align-left.svg").as_slice(),
                        ),
                        (
                            "Giữa",
                            model::TextAlignment::Center,
                            include_bytes!("../assets/ribbon/align-center.svg").as_slice(),
                        ),
                        (
                            "Phải",
                            model::TextAlignment::Right,
                            include_bytes!("../assets/ribbon/align-right.svg").as_slice(),
                        ),
                        (
                            "Đều",
                            model::TextAlignment::Justify,
                            include_bytes!("../assets/ribbon/align-justify.svg").as_slice(),
                        ),
                    ] {
                        if ui
                            .add(
                                egui::Button::image(
                                    egui::Image::from_bytes(
                                        format!("bytes://paragraph/{align:?}.svg"),
                                        bytes,
                                    )
                                    .fit_to_exact_size(egui::vec2(19.0, 19.0)),
                                )
                                .frame(false),
                            )
                            .on_hover_text(name)
                            .clicked()
                            && let Some(el) = selected.clone()
                            && let ElementKind::Text(mut text) = el.kind
                        {
                            self.finish_text();
                            for p in &mut text.paragraphs {
                                p.alignment = align;
                            }
                            self.run_command(Command::UpdateTextElement {
                                slide_id: self.session.active_slide(),
                                element_id: el.id,
                                text,
                            });
                        }
                    }
                });
                ui.label("Căn đoạn trong hộp chữ");
            },
        );
    }
    pub(super) fn ribbon_windows(&mut self, ctx: &egui::Context) {
        if self.sections_open {
            let mut open = true;
            egui::Window::new("Section")
                .open(&mut open)
                .show(ctx, |ui| {
                    let sections = self.session.deck().sections.clone();
                    for section in sections {
                        if ui
                            .selectable_label(
                                self.section_selected == Some(section.id),
                                format!("{} ({} slide)", section.name, section.slides.len()),
                            )
                            .clicked()
                        {
                            self.section_selected = Some(section.id);
                            self.section_draft = section.name;
                        }
                    }
                    ui.separator();
                    ui.text_edit_singleline(&mut self.section_draft);
                    if ui.button("Thêm Section tại slide hiện tại").clicked() {
                        self.finish_text();
                        self.run_command(Command::AddSection {
                            slide_id: self.session.active_slide(),
                            name: self.section_draft.clone(),
                        });
                    }
                    if let Some(id) = self
                        .section_selected
                        .filter(|id| self.session.deck().sections.iter().any(|s| s.id == *id))
                    {
                        if ui.button("Đổi tên Section đang chọn").clicked() {
                            self.finish_text();
                            self.run_command(Command::RenameSection {
                                section_id: id,
                                name: self.section_draft.clone(),
                            });
                        }
                        if ui.button("Xóa Section (giữ nguyên slide)").clicked() {
                            self.finish_text();
                            self.run_command(Command::RemoveSection { section_id: id });
                            self.section_selected = None;
                        }
                    }
                });
            self.sections_open = open;
        }
        if self.pending.is_some() || self.message.is_some() {
            return;
        }
        if self.selection_pane && !self.home {
            let mut open = true;
            egui::Window::new("Ngăn chọn đối tượng")
                .open(&mut open)
                .show(ctx, |ui| {
                    let slide = self
                        .session
                        .deck()
                        .slide(self.session.active_slide())
                        .unwrap()
                        .clone();
                    for (i, el) in slide.elements.iter().enumerate().rev() {
                        let label = match &el.kind {
                            ElementKind::Text(t) => engine::text_bridge::flatten_text_element(t)
                                .chars()
                                .take(35)
                                .collect(),
                            ElementKind::Image(_) => "Ảnh".to_owned(),
                            ElementKind::Rectangle(_) => "Hình chữ nhật".to_owned(),
                        };
                        if ui
                            .selectable_label(
                                self.session.selection() == Some(el.id),
                                format!("{}  {}", i + 1, label),
                            )
                            .clicked()
                        {
                            self.finish_text();
                            self.canvas.key_escape(&mut self.session);
                            if let Err(e) = self.session.select_element(slide.id, Some(el.id)) {
                                self.message = Some(e.to_string());
                            }
                        }
                    }
                });
            self.selection_pane = open;
        }
        if self.find_open && !self.home {
            let mut open = true;
            egui::Window::new("Tìm và thay thế")
                .open(&mut open)
                .show(ctx, |ui| {
                    ui.label("Tìm chính xác (phân biệt hoa/thường)");
                    ui.text_edit_singleline(&mut self.find_query);
                    ui.label("Thay bằng");
                    ui.text_edit_singleline(&mut self.replace_query);
                    let matches = self.find_matches();
                    ui.label(format!(
                        "{} kết quả",
                        matches.iter().map(|(_, _, count)| count).sum::<usize>()
                    ));
                    if ui
                        .add_enabled(!matches.is_empty(), egui::Button::new("Thay thế toàn bài"))
                        .clicked()
                    {
                        self.finish_text();
                        self.run_command(Command::ReplaceAllText {
                            find: self.find_query.clone(),
                            replace: self.replace_query.clone(),
                        });
                    }
                    for (slide, id, count) in matches {
                        let index = self.session.deck().slide_index(slide).unwrap_or(0) + 1;
                        if ui
                            .button(format!("Slide {index}: {count} kết quả"))
                            .clicked()
                        {
                            self.finish_text();
                            self.canvas.key_escape(&mut self.session);
                            if let Err(e) = self.session.select_element(slide, Some(id)) {
                                self.message = Some(e.to_string());
                            }
                        }
                    }
                });
            self.find_open = open;
        }
    }
    fn find_matches(&self) -> Vec<(model::SlideId, model::ElementId, usize)> {
        if self.find_query.is_empty() {
            return Vec::new();
        }
        self.session
            .deck()
            .slides
            .iter()
            .flat_map(|slide| {
                slide.elements.iter().filter_map(|el| {
                    let ElementKind::Text(t) = &el.kind else {
                        return None;
                    };
                    let count = engine::text_bridge::flatten_text_element(t)
                        .matches(&self.find_query)
                        .count();
                    (count > 0).then_some((slide.id, el.id, count))
                })
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn align_and_format_painter_and_paragraph_survive_pptx_and_undo() {
        let mut app = VietSlideApp {
            has_document: true,
            home: false,
            ..Default::default()
        };
        app.insert_shape();
        let source = app.session.selection().unwrap();
        app.run_command(Command::UpdateRectangleStyle {
            slide_id: app.session.active_slide(),
            element_id: source,
            fill: Some(model::ColorToken::Rgba(model::Rgba8::rgb(200, 50, 80))),
            stroke: None,
        });
        app.format_brush = Some(app.selected_element().unwrap().kind);
        app.insert_shape();
        let target = app.session.selection().unwrap();
        app.apply_format_brush();
        app.align_object(0, 0.5);
        let element = app.selected_element().unwrap();
        assert_eq!(element.id, target);
        assert!(
            (element.local_transform.tx() - (app.session.deck().slide_width - element.width) * 0.5)
                .abs()
                < 1e-6
        );
        let ElementKind::Rectangle(rect) = element.kind else {
            panic!()
        };
        assert_eq!(
            rect.fill,
            Some(model::ColorToken::Rgba(model::Rgba8::rgb(200, 50, 80)))
        );
        app.insert_text();
        app.finish_text();
        let id = app.session.selection().unwrap();
        let mut text = model::TextElement::from_plain_text("Căn giữa tiếng Việt");
        text.paragraphs[0].alignment = model::TextAlignment::Center;
        app.run_command(Command::UpdateTextElement {
            slide_id: app.session.active_slide(),
            element_id: id,
            text: text.clone(),
        });
        let bytes = pptx::PptxDocument::from_new_deck(app.session.deck().clone())
            .unwrap()
            .save_to_bytes(pptx::SaveMode::PreserveInPlace)
            .unwrap()
            .bytes;
        let reopened = pptx::open_pptx_bytes(&bytes, pptx::PackageLimits::default()).unwrap();
        let ElementKind::Text(reopened_text) = &reopened.deck.slides[0].elements[2].kind else {
            panic!()
        };
        assert_eq!(reopened_text, &text);
        let mut fonts = crate::rendering::document_fonts();
        let list = render::layout::build_slide_display_list(
            &reopened.deck,
            reopened.deck.slides[0].id,
            &mut fonts,
        )
        .unwrap();
        let render::layout::DisplayItem::Text { runs, .. } = &list.items[2] else {
            panic!()
        };
        assert!(runs[0].start_x > 0.0);
        app.session.undo();
        let ElementKind::Text(old) = app.selected_element().unwrap().kind else {
            panic!()
        };
        assert_eq!(old.paragraphs[0].alignment, model::TextAlignment::Left);
    }
}
