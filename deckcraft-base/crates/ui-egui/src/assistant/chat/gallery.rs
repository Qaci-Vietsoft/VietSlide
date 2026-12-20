//! Offline sample gallery. No user document is sent to a provider or a thumbnail worker.
use crate::{SlideApp, studio};
use deckcraft_engine::slide_design::{RECIPES, THEMES, demo};
use egui::{ColorImage, Context, TextureHandle};
use std::{collections::VecDeque, sync::mpsc};

const CAPACITY: usize = 32;
const WIDTH: u32 = 320;
const HEIGHT: u32 = 180;

struct Pending {
    key: String,
    receiver: mpsc::Receiver<Result<ColorImage, String>>,
}
#[derive(Default)]
pub(super) struct State {
    pub open: bool,
    pub uid: Option<u64>,
    pub focus: Option<egui::Id>,
    selected: usize,
    theme: usize,
    first_focus: bool,
    cache: VecDeque<(String, TextureHandle)>,
    pending: Option<Pending>,
    error: Option<String>,
    render_frame: Option<u64>,
    navigation_frame: Option<u64>,
    card_focused: bool,
}

fn thumbnail(recipe: &str, theme: &str) -> Result<ColorImage, String> {
    let mut session = deckcraft_engine::Session::with_new();
    let input = demo::composition(recipe, theme).map_err(|e| e.to_string())?;
    session.execute("design.applyRecipe", &serde_json::to_value(input).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    let doc = &session.doc().map_err(|e| e.to_string())?.doc;
    let image = deckcraft_render::render_slide(
        doc,
        0,
        &deckcraft_render::RenderOpts {
            scale: f64::from(WIDTH) / doc.slide_size.width,
            size: Some((WIDTH, HEIGHT)),
            threads: 0,
            ..Default::default()
        },
    );
    Ok(crate::textures::to_color_image(&image, false))
}

impl State {
    fn poll(&mut self, ctx: &Context) {
        let Some(pending) = &self.pending else { return };
        let result = match pending.receiver.try_recv() {
            Ok(result) => result,
            Err(mpsc::TryRecvError::Empty) => {
                ctx.request_repaint_after(std::time::Duration::from_millis(50));
                return;
            }
            Err(_) => Err(tl!("Preview worker stopped").into()),
        };
        let Some(pending) = self.pending.take() else { return };
        match result {
            Ok(image) => self.store(ctx, pending.key, image),
            Err(error) => self.error = Some(error),
        }
    }
    fn store(&mut self, ctx: &Context, key: String, image: ColorImage) {
        if self.cache.len() >= CAPACITY {
            self.cache.pop_front();
        }
        let texture = ctx.load_texture(format!("layout-gallery:{key}"), image, egui::TextureOptions::LINEAR);
        self.cache.push_back((key, texture));
    }
    fn request(&mut self, ctx: &Context, recipe: &str, theme: &str) -> Option<TextureHandle> {
        let key = format!("{recipe}@1:{theme}@1:{WIDTH}x{HEIGHT}");
        if let Some((_, texture)) = self.cache.iter().find(|(k, _)| k == &key) {
            return Some(texture.clone());
        }
        if self.pending.is_some() || self.error.is_some() || self.render_frame == Some(ctx.cumulative_frame_nr()) {
            return None;
        }
        self.render_frame = Some(ctx.cumulative_frame_nr());
        #[cfg(not(target_arch = "wasm32"))]
        {
            let (sender, receiver) = mpsc::channel();
            self.pending = Some(Pending { key, receiver });
            let (recipe, theme, ctx) = (recipe.to_owned(), theme.to_owned(), ctx.clone());
            std::thread::spawn(move || {
                let _ = sender.send(thumbnail(&recipe, &theme));
                ctx.request_repaint();
            });
        }
        #[cfg(target_arch = "wasm32")]
        match thumbnail(recipe, theme) {
            Ok(image) => {
                self.store(ctx, key, image);
                ctx.request_repaint();
            }
            Err(error) => self.error = Some(error),
        }
        None
    }
}

fn navigate(state: &mut State, ctx: &Context, cols: usize) -> bool {
    if state.navigation_frame == Some(ctx.cumulative_frame_nr()) {
        state.first_focus = true;
        return true;
    }
    let active = std::mem::take(&mut state.card_focused);
    if !active {
        return false;
    }
    let direct = ctx.input(|input| {
        if input.key_pressed(egui::Key::ArrowRight) {
            1
        } else if input.key_pressed(egui::Key::ArrowLeft) {
            -1
        } else if input.key_pressed(egui::Key::ArrowDown) {
            cols as isize
        } else if input.key_pressed(egui::Key::ArrowUp) {
            -(cols as isize)
        } else {
            0
        }
    });
    let mut delta = direct;
    let _ = craft::ui::runtime::keys::with_window_intents(ctx, false, |intents| {
        let nudge = intents.take_nudge();
        if let Some((direction, _)) = nudge
            && delta == 0
        {
            delta = if direction.x > 0. {
                1
            } else if direction.x < 0. {
                -1
            } else if direction.y > 0. {
                cols as isize
            } else if direction.y < 0. {
                -(cols as isize)
            } else {
                0
            };
        }
        delta != 0
    });
    if delta == 0 {
        return false;
    }
    // This gallery owns the direction. Do not also let egui move from our requested target.
    ctx.memory_mut(|memory| memory.move_focus(egui::FocusDirection::None));
    state.navigation_frame = Some(ctx.cumulative_frame_nr());
    state.selected = state.selected.saturating_add_signed(delta).min(RECIPES.len() - 1);
    state.first_focus = true;
    true
}

pub(super) fn show(app: &mut SlideApp, ctx: &Context) {
    let mut state = std::mem::take(&mut app.assistant.chat.gallery);
    if !state.open {
        app.assistant.chat.gallery = state;
        return;
    }
    state.poll(ctx);
    let current_uid = app.session.active().map(|s| s.uid);
    let same_document = state.uid == current_uid && current_uid.is_some();
    let wide = app.session.active().is_some_and(|s| (s.doc.slide_size.width / s.doc.slide_size.height - 16. / 9.).abs() < 0.005);
    let mut close = false;
    let mut insert = false;
    let mut use_for_ai = false;
    let window_tokens = super::chat_tokens(app.ui.brightness);
    egui::Window::new(tl!("Layout gallery"))
        .title_bar(false)
        .frame(
            egui::Frame::new()
                .fill(window_tokens.card)
                .stroke(egui::Stroke::new(1., window_tokens.card_border))
                .corner_radius(12)
                .inner_margin(14)
                .shadow(egui::epaint::Shadow { offset: [0, 8], blur: 24, spread: 0, color: egui::Color32::from_black_alpha(35) }),
        )
        .id(egui::Id::unique("ai-layout-gallery"))
        .default_width(860.)
        .max_width((ctx.content_rect().width() - 40.).max(400.))
        .resizable(true)
        .collapsible(false)
        .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
        .show(ctx, |ui| {
            let t = studio::window_style(ui, app.ui.brightness == crate::state::Brightness::Dark);
            let error_color = if t.dark { egui::Color32::LIGHT_RED } else { egui::Color32::from_rgb(170, 30, 45) };
            ui.horizontal(|ui| {
                ui.heading(tl!("Layout gallery"));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if studio::tool(ui, crate::icons::Icon::Close, tl!("Close layout gallery"), &t).clicked() {
                        close = true;
                    }
                });
            });
            ui.label(tl!("Editable sample slides. Your existing slides remain intact."));
            ui.horizontal(|ui| {
                ui.label(tl!("Style"));
                egui::ComboBox::from_id_salt("layout-gallery-theme").selected_text(THEMES[state.theme].name).show_ui(ui, |ui| {
                    for (i, theme) in THEMES.iter().enumerate() {
                        ui.selectable_value(&mut state.theme, i, crate::i18n::t(theme.name));
                    }
                });
                ui.label(tl!("Offline"));
            });
            if !same_document {
                ui.colored_label(error_color, tl!("The presentation changed. Close and reopen the gallery."));
            }
            if !wide {
                ui.label(tl!("These layouts require 16:9. The presentation will not be stretched."));
            }
            let cols = if ui.available_width() >= 750. { 3 } else { 2 };
            let card_w = (ui.available_width() - 12. * (cols - 1) as f32) / cols as f32;
            let card_h = card_w * 9. / 16. + 30.;
            let navigated = navigate(&mut state, ctx, cols);
            egui::ScrollArea::vertical().id_salt("layout-gallery-scroll").max_height((ctx.content_rect().height() - 260.).clamp(160., 440.)).show(
                ui,
                |ui| {
                    for row in (0..RECIPES.len()).step_by(cols) {
                        ui.horizontal(|ui| {
                            for (i, recipe) in RECIPES.iter().enumerate().skip(row).take(cols) {
                                let response = ui
                                    .push_id(("gallery-recipe", recipe.id), |ui| {
                                        ui.add_sized([card_w, card_h], egui::Button::new("").fill(t.card).selected(state.selected == i))
                                    })
                                    .inner;
                                response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), crate::i18n::t(recipe.name)));
                                let rect = response.rect;
                                let focus_this = state.first_focus && state.selected == i;
                                if focus_this {
                                    response.request_focus();
                                    state.first_focus = false;
                                    ui.scroll_to_rect(rect, Some(egui::Align::Center));
                                }
                                if response.has_focus() {
                                    state.card_focused = true;
                                    if !navigated {
                                        state.selected = i;
                                    }
                                }
                                if response.clicked() {
                                    state.selected = i;
                                    state.first_focus = true;
                                }
                                if state.selected == i {
                                    ui.painter().rect_stroke(rect, 6, egui::Stroke::new(2., t.accent), egui::StrokeKind::Inside);
                                }
                                if ui.is_rect_visible(rect) && !ui.is_sizing_pass() {
                                    let image_rect =
                                        egui::Rect::from_min_size(rect.min + egui::vec2(3., 3.), egui::vec2(card_w - 6., (card_w - 6.) * 9. / 16.));
                                    if let Some(texture) = state.request(ctx, recipe.id, THEMES[state.theme].id) {
                                        ui.painter().image(
                                            texture.id(),
                                            image_rect,
                                            egui::Rect::from_min_max(egui::pos2(0., 0.), egui::pos2(1., 1.)),
                                            egui::Color32::WHITE,
                                        );
                                    } else {
                                        studio::caption(ui, image_rect.shrink(10.), tl!("Preparing preview…"), 10., t.text_dim);
                                    }
                                }
                                studio::caption(
                                    ui,
                                    egui::Rect::from_min_size(egui::pos2(rect.left() + 8., rect.bottom() - 23.), egui::vec2(card_w - 16., 20.)),
                                    crate::i18n::t(recipe.name),
                                    11.,
                                    t.text,
                                );
                            }
                        });
                        ui.add_space(8.);
                    }
                },
            );
            if let Some(error) = &state.error {
                ui.colored_label(error_color, error);
            }
            ui.horizontal(|ui| {
                if ui.add_enabled(same_document && wide, egui::Button::new(tl!("Insert sample slide"))).clicked() {
                    insert = true;
                }
                if ui
                    .add_enabled(
                        same_document && wide && !super::is_busy(app) && app.assistant.pending.is_none(),
                        egui::Button::new(tl!("Use layout for AI")),
                    )
                    .clicked()
                {
                    use_for_ai = true;
                }
                if ui.button(tl!("Close")).clicked() {
                    close = true;
                }
                ui.small(format!("{} · {}", RECIPES[state.selected].name, THEMES[state.theme].name));
            });
        });
    close |= ctx.input(|input| input.key_pressed(egui::Key::Escape));
    if use_for_ai && same_document && wide {
        super::design::prefer(app, RECIPES[state.selected].id, THEMES[state.theme].id);
        close = true;
    }
    if insert && same_document && wide {
        let result = demo::composition(RECIPES[state.selected].id, THEMES[state.theme].id).map_err(|e| e.to_string()).and_then(|mut input| {
            input.append = true;
            app.run("design.applyRecipe", serde_json::to_value(input).map_err(|e| e.to_string())?)
        });
        match result {
            Ok(_) => {
                app.set_status(tl!("Editable sample slide inserted"));
                close = true;
            }
            Err(error) => state.error = Some(error),
        }
    }
    if close {
        state.open = false;
        if let Some(id) = state.focus.take() {
            ctx.memory_mut(|memory| memory.request_focus(id));
        }
    }
    app.assistant.chat.gallery = state;
}

pub(super) fn open(app: &mut SlideApp, focus: egui::Id) {
    let state = &mut app.assistant.chat.gallery;
    state.open = true;
    state.uid = app.session.active().map(|s| s.uid);
    state.focus = Some(focus);
    state.first_focus = true;
    state.error = None;
}
