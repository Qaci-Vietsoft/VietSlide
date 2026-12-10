use crate::app::VietSlideApp;
use crate::canvas::LogicalPoint;
use crate::shell_io::Pending;
use egui::{Color32, RichText, Vec2};
use engine::Command;

const BRAND: Color32 = Color32::from_rgb(177, 65, 37);
const WORKSPACE: Color32 = Color32::from_rgb(230, 230, 230);

fn group(ui: &mut egui::Ui, name: &str, contents: impl FnOnce(&mut egui::Ui)) {
    ui.vertical(|ui| {
        let top = ui.cursor().top();
        contents(ui);
        ui.add_space((68.0 - (ui.cursor().top() - top)).max(2.0));
        ui.label(RichText::new(name).size(10.0).color(Color32::GRAY));
    });
    ui.separator();
}
fn tile(ui: &mut egui::Ui, symbol: &str, title: &str) -> bool {
    let icon = match symbol {
        "+" => Some((
            "slide",
            include_bytes!("../assets/ribbon/slide.svg").as_slice(),
        )),
        "A" => Some((
            "text",
            include_bytes!("../assets/ribbon/text.svg").as_slice(),
        )),
        "▧" => Some((
            "picture",
            include_bytes!("../assets/ribbon/picture.svg").as_slice(),
        )),
        "□" => Some((
            "shape",
            include_bytes!("../assets/ribbon/shape.svg").as_slice(),
        )),
        _ => None,
    };
    if let Some((key, bytes)) = icon {
        let (rect, response) = ui.allocate_exact_size(Vec2::new(62.0, 61.0), egui::Sense::click());
        response
            .widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), title));
        if response.hovered() {
            ui.painter()
                .rect_filled(rect, 5.0, Color32::from_rgb(235, 239, 244));
        }
        let image_rect = egui::Rect::from_center_size(
            rect.center_top() + egui::vec2(0.0, 20.0),
            Vec2::splat(28.0),
        );
        egui::Image::from_bytes(format!("bytes://ribbon/{key}.svg"), bytes)
            .tint(match key {
                "picture" => Color32::from_rgb(59, 132, 99),
                "shape" => Color32::from_rgb(51, 117, 207),
                "slide" => Color32::from_rgb(78, 102, 128),
                _ => Color32::from_rgb(62, 83, 109),
            })
            .paint_at(ui, image_rect);
        ui.painter().text(
            rect.center_bottom() - egui::vec2(0.0, 9.0),
            egui::Align2::CENTER_CENTER,
            title,
            egui::FontId::proportional(12.0),
            ui.visuals().text_color(),
        );
        response.on_hover_text(title).clicked()
    } else {
        ui.add_sized(
            [64.0, 58.0],
            egui::Button::new(RichText::new(format!("{symbol}\n{title}")).size(13.0)).frame(false),
        )
        .clicked()
    }
}

impl VietSlideApp {
    pub(super) fn start_screen(&mut self, ui: &mut egui::Ui) {
        egui::Panel::left("start-sidebar")
            .exact_size(340.0)
            .resizable(false)
            .frame(egui::Frame::new().fill(BRAND).inner_margin(26.0))
            .show(ui, |ui| {
                ui.visuals_mut().override_text_color = Some(Color32::WHITE);
                ui.add_space(18.0);
                ui.label(RichText::new("VietSlide").size(46.0));
                ui.add_space(27.0);
                ui.label(RichText::new("Gần đây").size(27.0));
                ui.add_space(18.0);
                if self.recent.is_empty() {
                    ui.label("Các bài bạn mở sẽ xuất hiện tại đây.");
                }
                let recent = self.recent.clone();
                egui::ScrollArea::vertical()
                    .max_height((ui.available_height() - 130.0).max(100.0))
                    .show(ui, |ui| {
                        for path in recent {
                            let name = path.file_name().unwrap_or_default().to_string_lossy();
                            if ui
                                .add_sized(
                                    [278.0, 52.0],
                                    egui::Button::new(
                                        RichText::new(format!("▤  {name}")).color(Color32::WHITE),
                                    )
                                    .frame(false),
                                )
                                .on_hover_text(path.display().to_string())
                                .clicked()
                            {
                                self.request(Pending::Open(Some(path.clone())));
                            }
                        }
                    });
                ui.add_space(20.0);
                ui.separator();
                ui.add_space(10.0);
                if ui
                    .button(
                        RichText::new("▱  Mở bài thuyết trình")
                            .size(17.0)
                            .color(Color32::WHITE),
                    )
                    .clicked()
                {
                    self.request(Pending::Open(None));
                }
                if self.has_document {
                    ui.add_space(12.0);
                    if ui.button("← Tiếp tục chỉnh sửa").clicked() {
                        self.home = false;
                    }
                }
            });
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(Color32::from_rgb(244, 244, 244))
                    .inner_margin(38.0),
            )
            .show(ui, |ui| {
                ui.add_space(24.0);
                ui.heading(RichText::new("Bắt đầu bài thuyết trình mới").size(27.0));
                ui.add_space(16.0);
                ui.add_sized(
                    [ui.available_width().min(650.0), 36.0],
                    egui::TextEdit::singleline(&mut self.filter)
                        .hint_text("Tìm trong các mẫu cục bộ"),
                );
                ui.add_space(30.0);
                egui::ScrollArea::vertical().show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        for (i, name) in [
                            "Bài thuyết trình trống",
                            "Doanh nghiệp",
                            "Tối giản",
                            "Giáo dục",
                        ]
                        .iter()
                        .enumerate()
                        {
                            if !self.filter.is_empty()
                                && !name.to_lowercase().contains(&self.filter.to_lowercase())
                            {
                                continue;
                            }
                            ui.vertical(|ui| {
                                let (rect, response) = ui.allocate_exact_size(
                                    Vec2::new(220.0, 145.0),
                                    egui::Sense::click(),
                                );
                                let p = ui.painter();
                                let slide = rect.shrink2(Vec2::new(9.0, 12.0));
                                p.rect_filled(
                                    slide,
                                    0.0,
                                    if i == 0 {
                                        Color32::WHITE
                                    } else {
                                        Color32::from_rgb(235, 237, 239)
                                    },
                                );
                                p.rect_stroke(
                                    slide,
                                    0.0,
                                    egui::Stroke::new(
                                        if response.hovered() { 2.0 } else { 1.0 },
                                        if response.hovered() {
                                            BRAND
                                        } else {
                                            Color32::LIGHT_GRAY
                                        },
                                    ),
                                    egui::StrokeKind::Outside,
                                );
                                if i > 0 {
                                    p.text(
                                        slide.center(),
                                        egui::Align2::CENTER_CENTER,
                                        "Mẫu đang phát triển",
                                        egui::FontId::proportional(14.0),
                                        Color32::GRAY,
                                    );
                                }
                                ui.label(RichText::new(*name).size(14.0));
                                ui.add_space(25.0);
                                if response.clicked() && i == 0 {
                                    self.request(Pending::New);
                                }
                                if i > 0 {
                                    response.on_hover_text(
                                        "Chưa có template hoàn chỉnh trong bản hiện tại",
                                    );
                                }
                            });
                            ui.add_space(12.0);
                        }
                    });
                    ui.add_space(20.0);
                    ui.label(
                        RichText::new(
                            "Làm việc trên máy của bạn. Tạo bài mới hoặc mở file .pptx để bắt đầu.",
                        )
                        .color(Color32::GRAY),
                    );
                });
            });
    }

    pub(super) fn editor_chrome(&mut self, ui: &mut egui::Ui) {
        egui_extras::install_image_loaders(ui.ctx());
        let ctx = ui.ctx().clone();
        self.load_textures(&ctx);
        let modal = self.pending.is_some() || self.message.is_some();
        if !modal && !self.presentation.is_active() {
            if ctx.input_mut(|i| {
                i.consume_key(
                    egui::Modifiers::COMMAND | egui::Modifiers::SHIFT,
                    egui::Key::S,
                )
            }) {
                self.save_document(true);
            } else if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::S)) {
                self.save_document(false);
            }
            if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::O)) {
                self.request(Pending::Open(None));
            }
            if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::N)) {
                self.request(Pending::New);
            }
            if ctx.input_mut(|i| i.consume_key(egui::Modifiers::SHIFT, egui::Key::F5)) {
                self.start_presentation(false);
            } else if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::F5)) {
                self.start_presentation(true);
            }
            if self.edit_text.is_some() || !ctx.egui_wants_keyboard_input() {
                if ctx.input_mut(|i| {
                    i.consume_key(
                        egui::Modifiers::COMMAND | egui::Modifiers::SHIFT,
                        egui::Key::Z,
                    )
                }) {
                    self.redo_ui();
                } else if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::Z)) {
                    self.undo_ui();
                }
                if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::Y)) {
                    self.redo_ui();
                }
            }
            if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::F))
                || ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::H))
            {
                self.find_open = true;
            }
            if !ctx.egui_wants_keyboard_input() {
                let clipboard_events = ctx.input(|i| i.events.clone());
                for event in clipboard_events {
                    match event {
                        egui::Event::Copy => self.copy_object(&ctx, false),
                        egui::Event::Cut => self.copy_object(&ctx, true),
                        egui::Event::Paste(text) => self.paste_object(Some(&text)),
                        _ => {}
                    }
                }
                if ctx.input(|i| i.key_pressed(egui::Key::Delete)) {
                    self.delete_selected();
                }
                if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::D)) {
                    self.duplicate_selected();
                }
                if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::M)) {
                    self.add_slide();
                }
                if ctx.input(|i| i.key_pressed(egui::Key::F2)) {
                    self.begin_text();
                }
                let step = if ctx.input(|i| i.modifiers.shift) {
                    10.0
                } else {
                    1.0
                };
                let dx = ctx.input(|i| {
                    f64::from(i.key_pressed(egui::Key::ArrowRight))
                        - f64::from(i.key_pressed(egui::Key::ArrowLeft))
                }) * step;
                let dy = ctx.input(|i| {
                    f64::from(i.key_pressed(egui::Key::ArrowDown))
                        - f64::from(i.key_pressed(egui::Key::ArrowUp))
                }) * step;
                if (dx != 0.0 || dy != 0.0)
                    && let Some(el) = self.selected_element()
                {
                    self.run_command(Command::UpdateElementGeometry {
                        slide_id: self.session.active_slide(),
                        element_id: el.id,
                        local_transform: el.local_transform.translated_by(dx, dy),
                        width: el.width,
                        height: el.height,
                    });
                }
            }
        }
        egui::Panel::top("title")
            .exact_size(40.0)
            .frame(
                egui::Frame::new()
                    .fill(Color32::from_rgb(247, 247, 248))
                    .inner_margin(8.0),
            )
            .show(ui, |ui| {
                let name = self
                    .path
                    .as_ref()
                    .and_then(|p| p.file_stem())
                    .map(|s| s.to_string_lossy().into_owned())
                    .unwrap_or("VietSlide".into());
                let rect = ui.max_rect();
                let title_clip = egui::Rect::from_center_size(
                    rect.center(),
                    Vec2::new((rect.width() - 380.0).max(50.0), rect.height()),
                );
                ui.painter().with_clip_rect(title_clip).text(
                    rect.center(),
                    egui::Align2::CENTER_CENTER,
                    format!("{name}{}", if self.session.is_dirty() { " *" } else { "" }),
                    egui::FontId::proportional(14.0),
                    Color32::from_gray(60),
                );
                ui.horizontal(|ui| {
                    if ui
                        .add(
                            egui::Button::image(
                                egui::Image::from_bytes(
                                    "bytes://home.svg",
                                    include_bytes!("../assets/ribbon/home.svg"),
                                )
                                .fit_to_exact_size(Vec2::splat(17.0)),
                            )
                            .frame(false),
                        )
                        .on_hover_text("Trang đầu")
                        .clicked()
                    {
                        self.home = true;
                    }
                    if ui
                        .add(
                            egui::Button::image(
                                egui::Image::from_bytes(
                                    "bytes://save.svg",
                                    include_bytes!("../assets/ribbon/save.svg"),
                                )
                                .fit_to_exact_size(Vec2::splat(17.0)),
                            )
                            .frame(false),
                        )
                        .on_hover_text("Lưu")
                        .clicked()
                    {
                        self.save_document(false);
                    }
                    if ui
                        .add_enabled(
                            self.session.can_undo(),
                            egui::Button::image(
                                egui::Image::from_bytes(
                                    "bytes://undo.svg",
                                    include_bytes!("../assets/ribbon/undo.svg"),
                                )
                                .fit_to_exact_size(Vec2::splat(17.0)),
                            )
                            .frame(false),
                        )
                        .clicked()
                    {
                        self.undo_ui();
                    }
                    if ui
                        .add_enabled(
                            self.session.can_redo(),
                            egui::Button::image(
                                egui::Image::from_bytes(
                                    "bytes://redo.svg",
                                    include_bytes!("../assets/ribbon/redo.svg"),
                                )
                                .fit_to_exact_size(Vec2::splat(17.0)),
                            )
                            .frame(false),
                        )
                        .clicked()
                    {
                        self.redo_ui();
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui
                            .add(
                                egui::Button::new(RichText::new("Present").color(Color32::WHITE))
                                    .fill(Color32::from_rgb(220, 86, 22))
                                    .corner_radius(15)
                                    .min_size(Vec2::new(86.0, 25.0)),
                            )
                            .clicked()
                        {
                            self.start_presentation(true);
                        }
                    });
                });
            });
        egui::Panel::top("tabs")
            .exact_size(33.0)
            .frame(
                egui::Frame::new()
                    .fill(Color32::from_rgb(247, 247, 248))
                    .inner_margin(egui::Margin::symmetric(12, 0)),
            )
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    for (i, tab) in [
                        (0, "File"),
                        (1, "Home"),
                        (2, "Insert"),
                        (9, "Draw"),
                        (3, "Design"),
                        (4, "Transitions"),
                        (5, "Animations"),
                        (6, "Slide Show"),
                        (10, "Record"),
                        (7, "Review"),
                        (8, "View"),
                    ] {
                        let enabled = matches!(i, 0 | 1 | 2 | 6 | 7 | 8);
                        let button =
                            egui::Button::new(RichText::new(tab).color(Color32::from_gray(55)))
                                .fill(if self.tab == i {
                                    Color32::from_rgb(248, 248, 248)
                                } else {
                                    Color32::from_rgb(247, 247, 248)
                                })
                                .frame(false)
                                .min_size(Vec2::new(54.0, 28.0));
                        let response = ui
                            .add_enabled(enabled, button)
                            .on_hover_text(tab)
                            .on_disabled_hover_text("Chức năng đang phát triển");
                        if self.tab == i {
                            let r = response.rect;
                            ui.painter().line_segment(
                                [r.left_bottom(), r.right_bottom()],
                                egui::Stroke::new(2.5, BRAND),
                            );
                        }
                        if response.clicked() {
                            self.tab = i;
                        }
                    }
                });
            });
        egui::Panel::top("ribbon")
            .exact_size(105.0)
            .frame(
                egui::Frame::new()
                    .fill(Color32::WHITE)
                    .corner_radius(12)
                    .inner_margin(8.0),
            )
            .show(ui, |ui| {
                egui::ScrollArea::horizontal().show(ui, |ui| {
                    ui.horizontal_top(|ui| match self.tab {
                        0 => {
                            group(ui, "Tài liệu", |ui| {
                                ui.horizontal(|ui| {
                                    if tile(ui, "+", "Tạo mới") {
                                        self.request(Pending::New);
                                    }
                                    if tile(ui, "▱", "Mở bài") {
                                        self.request(Pending::Open(None));
                                    }
                                    if tile(ui, "⌂", "Trang đầu") {
                                        self.home = true;
                                    }
                                });
                            });
                            group(ui, "Lưu và xuất", |ui| {
                                ui.horizontal(|ui| {
                                    if tile(ui, "▣", "Lưu") {
                                        self.save_document(false);
                                    }
                                    if tile(ui, "▤", "Lưu thành") {
                                        self.save_document(true);
                                    }
                                    if tile(ui, "PDF", "Xuất PDF") {
                                        self.export_pdf();
                                    }
                                });
                            });
                        }
                        1 => {
                            group(ui, "Clipboard", |ui| self.clipboard_tools(ui));
                            group(ui, "Slides", |ui| {
                                ui.horizontal(|ui| {
                                    if tile(ui, "+", "New Slide") {
                                        self.add_slide();
                                    }
                                    ui.vertical(|ui| self.layout_tools(ui));
                                });
                            });
                            group(ui, "Font", |ui| {
                                self.font_tools(ui);
                            });
                            group(ui, "Paragraph", |ui| self.paragraph_tools(ui));
                            group(ui, "Drawing", |ui| {
                                ui.horizontal(|ui| {
                                    if tile(ui, "▧", "Picture") {
                                        self.insert_image();
                                    }
                                    if tile(ui, "□", "Shapes") {
                                        self.insert_shape();
                                    }
                                    if tile(ui, "A", "Text Box") {
                                        self.insert_text();
                                    }
                                    ui.vertical(|ui| {
                                        ui.add(
                                            egui::Image::from_bytes(
                                                "bytes://arrange.svg",
                                                include_bytes!("../assets/ribbon/arrange.svg"),
                                            )
                                            .fit_to_exact_size(Vec2::splat(28.0)),
                                        );
                                        ui.menu_button("Arrange", |ui| self.arrange_tools(ui));
                                    });
                                });
                            });
                            group(ui, "Design", |ui| {
                                ui.add_enabled_ui(false, |ui| {
                                    ui.add(
                                        egui::Image::from_bytes(
                                            "bytes://ideas.svg",
                                            include_bytes!("../assets/ribbon/ideas.svg"),
                                        )
                                        .fit_to_exact_size(Vec2::splat(28.0)),
                                    );
                                    let _ = ui
                                        .button("Design Ideas")
                                        .on_disabled_hover_text("Chưa triển khai");
                                });
                            });
                            group(ui, "Chỉnh sửa", |ui| {
                                if ui.button("Tìm / Thay thế").clicked() {
                                    self.find_open = true;
                                }
                            });
                        }
                        2 => {
                            group(ui, "Đối tượng", |ui| {
                                ui.horizontal(|ui| {
                                    if tile(ui, "A", "Hộp chữ") {
                                        self.insert_text();
                                    }
                                    if tile(ui, "▧", "Ảnh từ máy") {
                                        self.insert_image();
                                    }
                                    if tile(ui, "□", "Chữ nhật") {
                                        self.insert_shape();
                                    }
                                });
                            });
                            group(ui, "Nội dung nâng cao", |ui| {
                                ui.add_enabled(false, egui::Button::new("Bảng"));
                                ui.add_enabled(false, egui::Button::new("Biểu đồ"))
                                    .on_disabled_hover_text("Chưa triển khai");
                            });
                        }
                        6 => {
                            group(ui, "Trình chiếu", |ui| {
                                if self.presentation.is_active() {
                                    if tile(ui, "■", "Kết thúc") {
                                        self.presentation.stop();
                                    }
                                    ui.horizontal(|ui| {
                                        if ui.button("Trước").clicked() {
                                            self.presentation.prev_slide(&self.session);
                                        }
                                        if ui.button("Tiếp").clicked() {
                                            self.presentation.next_slide(&self.session);
                                        }
                                    });
                                } else {
                                    ui.horizontal(|ui| {
                                        if tile(ui, "▷", "Từ đầu") {
                                            self.start_presentation(true);
                                        }
                                        if tile(ui, "▷", "Từ đây") {
                                            self.start_presentation(false);
                                        }
                                    });
                                }
                            });
                        }
                        7 => {
                            group(ui, "Rà soát nội dung", |ui| {
                                if tile(ui, "Tìm", "Thay thế") {
                                    self.find_open = true;
                                }
                                ui.label("Tìm chính xác trong toàn bộ slide");
                            });
                        }
                        _ => {
                            group(ui, "Ngăn làm việc", |ui| {
                                if ui.button("Ngăn chọn đối tượng").clicked() {
                                    self.selection_pane = !self.selection_pane;
                                }
                            });
                            group(ui, "Thu phóng", |ui| {
                                if tile(ui, "⊡", "Vừa cửa sổ") {
                                    self.fit = true;
                                }
                                ui.label("Ctrl + lăn chuột trên canvas để zoom");
                            });
                        }
                    });
                });
            });
        egui::Panel::bottom("status")
            .exact_size(29.0)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let index = self
                        .session
                        .deck()
                        .slides
                        .iter()
                        .position(|s| s.id == self.session.active_slide())
                        .unwrap_or(0);
                    ui.label(format!(
                        "Trang {} / {}",
                        index + 1,
                        self.session.deck().slides.len()
                    ));
                    ui.separator();
                    ui.label("Tiếng Việt");
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.small_button("Vừa cửa sổ").clicked() {
                            self.fit = true;
                        }
                        ui.label(format!("{}%", (self.zoom * 100.0).round()));
                        if ui
                            .add(egui::Slider::new(&mut self.zoom, 0.1..=1.5).show_value(false))
                            .changed()
                        {
                            self.fit = false;
                        }
                    });
                });
            });
        egui::Panel::left("filmstrip")
            .default_size(245.0)
            .show(ui, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    let ids: Vec<_> = self.session.deck().slides.iter().map(|s| s.id).collect();
                    for (i, id) in ids.into_iter().enumerate() {
                        if let Some(section) = self
                            .session
                            .deck()
                            .sections
                            .iter()
                            .find(|s| s.slides.first() == Some(&id))
                        {
                            ui.separator();
                            ui.label(RichText::new(&section.name).strong());
                        }
                        ui.add_space(10.0);
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(
                                    if self.session.deck().slide(id).is_some_and(|s| s.hidden) {
                                        format!("{} (Ẩn)", i + 1)
                                    } else {
                                        format!("{}", i + 1)
                                    },
                                )
                                .color(
                                    if id == self.session.active_slide() {
                                        BRAND
                                    } else {
                                        Color32::GRAY
                                    },
                                ),
                            );
                            let width = (ui.available_width() - 14.0).max(80.0);
                            let (rect, res) = ui.allocate_exact_size(
                                Vec2::new(
                                    width,
                                    width * self.session.deck().slide_height as f32
                                        / self.session.deck().slide_width as f32,
                                ),
                                egui::Sense::click(),
                            );
                            let painter = ui.painter_at(rect);
                            painter.rect_filled(rect, 0.0, Color32::WHITE);
                            self.paint_slide(
                                &painter,
                                rect,
                                width / self.session.deck().slide_width as f32,
                                id,
                                false,
                            );
                            painter.rect_stroke(
                                rect,
                                0.0,
                                egui::Stroke::new(
                                    if id == self.session.active_slide() {
                                        2.5
                                    } else {
                                        1.0
                                    },
                                    if id == self.session.active_slide() {
                                        BRAND
                                    } else {
                                        Color32::LIGHT_GRAY
                                    },
                                ),
                                egui::StrokeKind::Outside,
                            );
                            res.context_menu(|ui| {
                                let hidden =
                                    self.session.deck().slide(id).is_some_and(|s| s.hidden);
                                if ui
                                    .button(if hidden { "Hiện slide" } else { "Ẩn slide" })
                                    .clicked()
                                {
                                    self.finish_text();
                                    self.run_command(Command::SetSlideHidden {
                                        slide_id: id,
                                        hidden: !hidden,
                                    });
                                    ui.close();
                                }
                                if ui.button("Thêm slide sau trang này").clicked() {
                                    let _ = self.session.set_active_slide(id);
                                    self.add_slide();
                                    ui.close();
                                }
                                if ui.button("Nhân bản slide").clicked() {
                                    self.run_command(Command::DuplicateSlide { slide_id: id });
                                    ui.close();
                                }
                                if ui
                                    .add_enabled(i > 0, egui::Button::new("Di chuyển lên"))
                                    .clicked()
                                {
                                    self.move_slide(id, -1);
                                    ui.close();
                                }
                                if ui
                                    .add_enabled(
                                        i + 1 < self.session.deck().slides.len(),
                                        egui::Button::new("Di chuyển xuống"),
                                    )
                                    .clicked()
                                {
                                    self.move_slide(id, 1);
                                    ui.close();
                                }
                                if ui
                                    .add_enabled(
                                        self.session.deck().slides.len() > 1,
                                        egui::Button::new("Xóa slide"),
                                    )
                                    .clicked()
                                {
                                    self.finish_text();
                                    self.run_command(Command::DeleteSlide { slide_id: id });
                                    ui.close();
                                }
                            });
                            if res.clicked() {
                                self.finish_text();
                                self.canvas.key_escape(&mut self.session);
                                if let Err(e) = self.session.set_active_slide(id) {
                                    self.message = Some(e.to_string());
                                }
                                self.edit_text = None;
                                self.text_bridge = None;
                            }
                        });
                        ui.add_space(8.0);
                    }
                });
            });
        self.workspace(ui);
    }
    fn undo_ui(&mut self) {
        self.finish_text();
        self.canvas.key_escape(&mut self.session);
        self.session.undo();
        self.edit_text = None;
        self.text_bridge = None;
    }
    fn redo_ui(&mut self) {
        self.finish_text();
        self.canvas.key_escape(&mut self.session);
        self.session.redo();
        self.edit_text = None;
        self.text_bridge = None;
    }
    fn font_tools(&mut self, ui: &mut egui::Ui) {
        let selected = self
            .session
            .selection()
            .and_then(|id| {
                self.session
                    .deck()
                    .slide(self.session.active_slide())?
                    .elements
                    .iter()
                    .find(|e| e.id == id)
            })
            .and_then(|e| {
                if let model::ElementKind::Text(t) = &e.kind {
                    Some((e.id, t.clone()))
                } else {
                    None
                }
            });
        ui.add_enabled_ui(selected.is_some(), |ui| {
            if let Some((id, mut text)) = selected {
                let deck = self.session.deck();
                let master_style = deck.text_defaults(self.session.active_slide(), id);
                let run_style = text
                    .paragraphs
                    .first()
                    .and_then(|p| p.runs.first())
                    .map(|r| r.style.clone())
                    .unwrap_or_default();
                let resolved = render::layout::resolve_text_style(deck, &master_style, &run_style);
                let mut size = resolved.font_size_pt;
                let mut bold = resolved.bold;
                let mut family = resolved.font_family;
                let mut color = [resolved.color.r, resolved.color.g, resolved.color.b];
                let (mut family_change, mut size_change, mut bold_change, mut color_change) =
                    (false, false, false, false);
                ui.horizontal(|ui| {
                    egui::ComboBox::from_id_salt("text-font")
                        .selected_text(&family)
                        .width(132.0)
                        .show_ui(ui, |ui| {
                            for name in ["Segoe UI", "Arial", "Calibri", "Times New Roman"] {
                                family_change |= ui
                                    .selectable_value(&mut family, name.to_owned(), name)
                                    .changed();
                            }
                        });
                    size_change = ui
                        .add(
                            egui::DragValue::new(&mut size)
                                .range(8.0..=144.0)
                                .speed(1.0),
                        )
                        .changed();
                });
                ui.horizontal(|ui| {
                    bold_change = ui
                        .toggle_value(&mut bold, RichText::new("B").strong())
                        .changed();
                    ui.add_enabled(false, egui::Button::new(RichText::new("I").italics()))
                        .on_disabled_hover_text("Chưa hỗ trợ chữ nghiêng");
                    ui.add_enabled(false, egui::Button::new(RichText::new("U").underline()))
                        .on_disabled_hover_text("Chưa hỗ trợ gạch chân");
                    color_change = ui.color_edit_button_srgb(&mut color).changed();
                    ui.menu_button("Font", |ui| self.font_extra_tools(ui));
                });
                if size_change || bold_change || color_change || family_change {
                    self.finish_text();
                    for p in &mut text.paragraphs {
                        for r in &mut p.runs {
                            if size_change {
                                r.style.font_size_pt = model::StyleValue::Explicit(size);
                            }
                            if bold_change {
                                r.style.bold = model::StyleValue::Explicit(bold);
                            }
                            if family_change {
                                r.style.font_family = model::StyleValue::Explicit(
                                    model::FontToken::Custom(family.clone()),
                                );
                            }
                            if color_change {
                                r.style.color =
                                    model::StyleValue::Explicit(model::ColorToken::Rgba(
                                        model::Rgba8::rgb(color[0], color[1], color[2]),
                                    ));
                            }
                        }
                    }
                    self.run_command(Command::UpdateTextElement {
                        slide_id: self.session.active_slide(),
                        element_id: id,
                        text,
                    });
                }
            } else {
                ui.add_enabled(
                    false,
                    egui::TextEdit::singleline(&mut String::from(
                        "Segoe UI                         32",
                    ))
                    .desired_width(190.0),
                );
                ui.horizontal(|ui| {
                    ui.add_enabled(false, egui::Button::new(RichText::new("B").strong()));
                    ui.add_enabled(false, egui::Button::new(RichText::new("I").italics()));
                    ui.add_enabled(false, egui::Button::new(RichText::new("U").underline()));
                });
            }
        });
    }
    fn workspace(&mut self, ui: &mut egui::Ui) {
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(WORKSPACE).inner_margin(22.0))
            .show(ui, |ui| {
                let avail = ui.available_size() - Vec2::splat(12.0);
                if self.fit {
                    self.zoom = (avail.x / self.session.deck().slide_width as f32)
                        .min(avail.y / self.session.deck().slide_height as f32)
                        .max(0.05);
                }
                if ui.ui_contains_pointer() {
                    let z = ui.ctx().input(|i| i.zoom_delta());
                    if (z - 1.0).abs() > 0.001 {
                        self.zoom = (self.zoom * z).clamp(0.1, 1.5);
                        self.fit = false;
                    }
                }
                let scale = self.zoom;
                egui::ScrollArea::both()
                    .id_salt("canvas-scroll")
                    .show(ui, |ui| {
                        let size = Vec2::new(
                            self.session.deck().slide_width as f32 * scale,
                            self.session.deck().slide_height as f32 * scale,
                        );
                        let outer = Vec2::new(size.x.max(avail.x), size.y.max(avail.y));
                        let (space, _) = ui.allocate_exact_size(outer, egui::Sense::hover());
                        let rect = egui::Rect::from_center_size(space.center(), size);
                        self.canvas_rect = Some(rect);
                        let response = ui.interact(
                            rect,
                            ui.scope_id().with("slide-canvas"),
                            egui::Sense::click_and_drag(),
                        );
                        let logical = |p: egui::Pos2| {
                            LogicalPoint::new(
                                f64::from((p.x - rect.min.x) / scale),
                                f64::from((p.y - rect.min.y) / scale),
                            )
                        };
                        if response.is_pointer_button_down_on()
                            && ui.ctx().input(|i| i.pointer.primary_pressed())
                            && self.edit_text.is_some()
                            && let Some(p) = response.interact_pointer_pos()
                            && let Some(el) = self.selected_element()
                        {
                            let r = crate::canvas::CanvasController::effective_rect(
                                &self.session,
                                self.session.active_slide(),
                                &el,
                            );
                            if !r.contains(logical(p)) {
                                self.finish_text();
                            }
                        }
                        if response.is_pointer_button_down_on()
                            && ui.ctx().input(|i| i.pointer.primary_pressed())
                            && self.edit_text.is_none()
                            && !self.canvas.is_dragging()
                            && let Some(p) = response.interact_pointer_pos()
                            && let Err(e) = self.canvas.pointer_down(&mut self.session, logical(p))
                        {
                            self.message = Some(e.to_string());
                        }
                        if response.dragged()
                            && let Some(p) = response.interact_pointer_pos()
                            && let Err(e) = self.canvas.pointer_move(&mut self.session, logical(p))
                        {
                            self.message = Some(e.to_string());
                        }
                        if self.canvas.is_dragging()
                            && ui.ctx().input(|i| i.pointer.primary_released())
                            && let Err(e) = self.canvas.pointer_up(&mut self.session)
                        {
                            self.message = Some(e.to_string());
                        }
                        if response.clicked() && self.format_brush.is_some() {
                            self.apply_format_brush();
                        }
                        if response.double_clicked() {
                            self.begin_text();
                        }
                        response.context_menu(|ui| {
                            if ui.button("Văn bản mới").clicked() {
                                self.insert_text();
                                ui.close();
                            }
                            ui.separator();
                            self.object_tools(ui);
                        });
                        let painter = ui.painter_at(rect);
                        painter.rect_filled(rect, 0.0, Color32::WHITE);
                        painter.rect_stroke(
                            rect,
                            0.0,
                            egui::Stroke::new(1.0, Color32::from_gray(195)),
                            egui::StrokeKind::Outside,
                        );
                        self.paint_slide(&painter, rect, scale, self.session.active_slide(), true);
                        self.inline_text(ui, rect, scale);
                    });
            });
    }
}
