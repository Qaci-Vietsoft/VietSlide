//! Document-bound chat UI and worker lifecycle. No provider edits the live document.
use super::credentials;

mod agents;
mod design;
mod gallery;
#[cfg(test)]
mod tests;
use crate::SlideApp;
#[cfg(not(target_arch = "wasm32"))]
use deckcraft_engine::cmd::ai_chat::transport;
use deckcraft_engine::cmd::{
    ai_chat::{
        Plan, Scope, Snapshot,
        transport::{Answer, Message},
    },
    assistant::Config,
};
use egui::{RichText, TextEdit};
use serde_json::{Value, json};
use std::{
    collections::HashMap,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
};

#[derive(Default)]
struct Conversation {
    messages: Vec<Message>,
    proposal: Option<(Snapshot, Plan, Value)>,
}
struct Pending {
    receiver: mpsc::Receiver<Result<Answer, String>>,
    cancel: Arc<AtomicBool>,
    uid: u64,
    generation: u64,
    snapshot: Snapshot,
    probe: bool,
    prompt: Option<String>,
}

#[derive(Default)]
pub(super) struct State {
    gallery: gallery::State,
    design: design::State,
    conversations: HashMap<u64, Conversation>,
    input: String,
    scope: Scope,
    notes: bool,
    allow: bool,
    consent: String,
    pending: Option<Pending>,
    generation: u64,
    error: Option<String>,
    settings: bool,
    key_input: String,
    reveal: bool,
    context_open: bool,
    diff_open: bool,
    drawer_initialized: bool,
    attached_report: Option<(String, String)>,
    active_uid: Option<u64>,
    drafts: HashMap<u64, String>,
    settings_focus: Option<egui::Id>,
    settings_original: Option<Config>,
    connection_ok: bool,
    connection_identity: String,
    message_id: Option<egui::Id>,
    guide_open: bool,
    guide_tab: u8,
    guide_notice: Option<&'static str>,
    agents: agents::State,
}

fn fingerprint(config: &Config, scope: Scope, notes: bool) -> String {
    format!("{}:{scope:?}:{notes}", credentials::identity(config))
}

pub(super) fn open_with_prompt(app: &mut SlideApp, prompt: &str) {
    app.ui.pane = Some("assistant".into());
    app.assistant.chat.input = prompt.to_owned();
}

pub(super) fn attach_report(app: &mut SlideApp, name: String, text: String) {
    app.ui.pane = Some("assistant".into());
    app.assistant.chat.error = None;
    app.assistant.chat.attached_report = Some((name, text));
}

pub(super) fn set_error(app: &mut SlideApp, error: String) {
    app.ui.pane = Some("assistant".into());
    app.assistant.chat.error = Some(error);
}

pub(super) fn is_busy(app: &SlideApp) -> bool {
    app.assistant.chat.pending.is_some() || design::busy(app)
}

pub(super) fn editing_message(app: &SlideApp, ctx: &egui::Context) -> bool {
    app.assistant.chat.message_id.is_some_and(|id| ctx.memory(|memory| memory.has_focus(id)))
}

fn consent_for(app: &SlideApp) -> String {
    let chat = &app.assistant.chat;
    let target = app.session.active().map(|st| {
        json!({"uid":st.uid,
        "slide":if chat.scope==Scope::Deck{Value::Null}else{json!(st.current_slide().map(|slide|slide.id))},
        "objects":if chat.scope==Scope::Selection{json!(st.selection.shapes)}else{Value::Null}})
    });
    format!("{}:{}:{}", fingerprint(&app.ui.ai, chat.scope, chat.notes), json!(target), design::consent_options(app))
}

pub(super) fn poll(app: &mut SlideApp, ctx: &egui::Context) {
    design::poll(app, ctx);
    agents::poll(app, ctx);
    let Some(pending) = &app.assistant.chat.pending else { return };
    let result = match pending.receiver.try_recv() {
        Ok(result) => result,
        Err(mpsc::TryRecvError::Empty) => {
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
            return;
        }
        Err(_) => Err("AI worker stopped without a result".into()),
    };
    let Some(pending) = app.assistant.chat.pending.take() else { return };
    if pending.cancel.load(Ordering::Relaxed) || pending.generation != app.assistant.chat.generation {
        return;
    }
    let answer = match result {
        Ok(answer) => answer,
        Err(error) => {
            if app.assistant.chat.input.is_empty()
                && app.session.active().is_some_and(|st| st.uid == pending.uid)
                && let Some(prompt) = pending.prompt
            {
                app.assistant.chat.input = prompt;
            }
            app.assistant.chat.error = Some(error);
            return;
        }
    };
    app.assistant.chat.connection_ok = true;
    agents::remember_model(app);
    if pending.probe {
        app.set_status(tl!("Connection successful"));
        return;
    }
    let preview = if let Some(plan) = &answer.plan {
        if app.session.active().is_none_or(|st| st.uid != pending.uid) {
            Err("Return to the original document and generate a fresh proposal".into())
        } else {
            app.run("ai.chatPreview", json!({"snapshot":pending.snapshot,"plan":plan}))
        }
    } else {
        Ok(Value::Null)
    };
    let conversation = app.assistant.chat.conversations.entry(pending.uid).or_default();
    conversation.messages.push(Message { role: "assistant".into(), content: answer.text });
    if answer.truncated {
        app.assistant.chat.error = Some(tl!("Older messages were omitted from the model context").into());
    }
    match preview {
        Ok(preview) => {
            if let Some(plan) = answer.plan {
                conversation.proposal = Some((pending.snapshot, plan, preview));
            }
        }
        Err(error) => app.assistant.chat.error = Some(error),
    }
    app.set_status(tl!("AI response ready"));
}

fn send(app: &mut SlideApp, ctx: &egui::Context, probe: bool, override_key: Option<String>) {
    if app.assistant.chat.pending.is_some() || app.assistant.pending.is_some() || design::busy(app) {
        app.assistant.chat.error = Some(tl!("Wait for the previous AI connection to close").into());
        return;
    }
    if !probe && let Some((name, text)) = app.assistant.chat.attached_report.take() {
        let user_text = app.assistant.chat.input.trim().to_owned();
        let trimmed = if text.len() > 28_000 { &text[..text.floor_char_boundary(28_000)] } else { text.as_str() };
        app.assistant.chat.input = if user_text.is_empty() {
            // Worded so the request goes to the designer, which lays the pages out instead of plain bullets.
            format!("{}\n\n[{}: {name}]\n{trimmed}", tl!("Create presentation slides from this attached document:"), tl!("File"))
        } else {
            format!("{user_text}\n\n[{}: {name}]\n{trimmed}", tl!("Attached document"))
        };
    }
    // Speaker notes join the scope when the request asks for them.
    if !probe && design::mentions_notes(&app.assistant.chat.input) {
        app.assistant.chat.notes = true;
    }
    // "The whole deck" in the request widens the scope without opening the scope menu.
    if !probe && design::mentions_deck(&app.assistant.chat.input) {
        app.assistant.chat.scope = Scope::Deck;
    }
    if !probe && (app.assistant.chat.design.enabled || design::wants_design(&app.assistant.chat.input)) {
        design::send(app, ctx);
        return;
    }
    #[cfg(target_arch = "wasm32")]
    {
        let _ = (probe, ctx, override_key);
        app.assistant.chat.error = Some(tl!("Agent connections are not supported in the browser yet").into());
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let chat = &app.assistant.chat;
        let config = app.ui.ai.clone();
        let allow = chat.allow && chat.consent == consent_for(app);
        if let Err(error) = deckcraft_engine::cmd::assistant::validate_config(&config, allow) {
            app.assistant.chat.error = Some(error);
            return;
        }
        let scope = chat.scope;
        let notes = chat.notes;
        if !probe && chat.input.trim().is_empty() {
            return;
        }
        app.assistant.chat.connection_identity = credentials::identity(&config);
        let snapshot = if probe {
            Snapshot { uid: 0, revision: 0, scope: Scope::Slide, slides: vec![], layouts: vec![] }
        } else {
            match app
                .run("ai.chatContext", json!({"scope":scope,"notes":notes}))
                .and_then(|value| serde_json::from_value(value).map_err(|_| "Invalid chat context".into()))
            {
                Ok(snapshot) => snapshot,
                Err(error) => {
                    app.assistant.chat.error = Some(error);
                    return;
                }
            }
        };
        let uid = snapshot.uid;
        let prompt = (!probe).then(|| app.assistant.chat.input.clone());
        let history = if probe {
            vec![Message { role: "user".into(), content: "Reply with a final envelope saying connection successful. Do not propose edits.".into() }]
        } else {
            let input = std::mem::take(&mut app.assistant.chat.input);
            let c = app.assistant.chat.conversations.entry(uid).or_default();
            c.proposal = None;
            c.messages.push(Message { role: "user".into(), content: input });
            if c.messages.len() > 40 {
                c.messages.drain(..c.messages.len() - 40);
            }
            c.messages.clone()
        };
        app.assistant.chat.error = None;
        app.assistant.chat.connection_ok = false;
        let cancel = Arc::new(AtomicBool::new(false));
        let flag = cancel.clone();
        let (sender, receiver) = mpsc::channel();
        let captured = snapshot.clone();
        let ctx = ctx.clone();
        let spawn = std::thread::Builder::new().name("vietslide-chat-agent".into()).spawn(move || {
            let credential = if override_key.is_some() { Ok(override_key) } else { credentials::load(&config) };
            let result = credential.and_then(|key| transport::run(&config, &captured, &history, allow, key.as_deref(), &flag));
            let _ = sender.send(result);
            ctx.request_repaint();
        });
        match spawn {
            Ok(_) => {
                app.assistant.chat.pending =
                    Some(Pending { receiver, cancel, uid, generation: app.assistant.chat.generation, snapshot, probe, prompt })
            }
            Err(_) => app.assistant.chat.error = Some(tl!("Could not start the AI worker").into()),
        }
    }
}

pub(super) fn show(app: &mut SlideApp, ui: &mut egui::Ui) {
    let mut quick_send = false;
    if !app.assistant.chat.drawer_initialized {
        app.ui.pane_width = 320.0;
        app.assistant.chat.drawer_initialized = true;
    }
    let t = crate::studio::style(ui, app.ui.brightness == crate::state::Brightness::Dark);
    let uid = app.session.active().map(|st| st.uid);
    if app.assistant.chat.active_uid != uid {
        let previous = std::mem::take(&mut app.assistant.chat.input);
        if let Some(old) = app.assistant.chat.active_uid {
            app.assistant.chat.drafts.insert(old, previous);
        }
        app.assistant.chat.input = uid.and_then(|id| app.assistant.chat.drafts.remove(&id)).unwrap_or_default();
        app.assistant.chat.active_uid = uid;
        app.assistant.chat.error = None;
    }
    let header_resp = egui::Frame::new().fill(t.card).inner_margin(egui::Margin::symmetric(12, 8)).show(ui, |ui| {
        let width = ui.available_width();
        ui.set_min_width(width);
        ui.horizontal(|ui| {
            let (badge, _) = ui.allocate_exact_size(egui::vec2(28.0, 28.0), egui::Sense::hover());
            ui.painter().rect_filled(badge, 7, t.selected);
            crate::studio::icon(ui, crate::icons::Icon::Sparkle, badge.shrink(5.5), t.accent);
            ui.vertical(|ui| {
                ui.set_max_width((width - 124.0).max(80.0));
                ui.spacing_mut().item_spacing.y = 1.0;
                ui.label(RichText::new(tl!("VietSlide AI Assistant")).font(crate::studio::bold(11.5)));
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    if app.assistant.chat.connection_ok && app.assistant.chat.connection_identity == credentials::identity(&app.ui.ai) {
                        let (dot, _) = ui.allocate_exact_size(egui::vec2(5.0, 5.0), egui::Sense::hover());
                        ui.painter().circle_filled(dot.center(), 2.5, egui::Color32::from_rgb(35, 172, 94));
                    }
                    ui.add(egui::Label::new(RichText::new(agents::display_name(&app.ui.ai)).size(9.0).color(t.text_dim)).truncate());
                });
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                if crate::studio::tool(ui, crate::icons::Icon::Close, tl!("Close AI chat"), &t).clicked() {
                    let _ = app.run("view.pane", json!({"pane":null}));
                }
                let settings_button = crate::studio::tool(ui, crate::icons::Icon::Settings, tl!("AI Settings"), &t);
                if settings_button.clicked() {
                    app.assistant.chat.settings_original = Some(app.ui.ai.clone());
                    app.assistant.chat.settings = true;
                    app.assistant.chat.settings_focus = Some(settings_button.id);
                }
                if crate::studio::tool(ui, crate::icons::Icon::NewFile, tl!("New conversation"), &t).clicked() {
                    design::stop(app);
                    design::discard(app);
                    if let Some(p) = &app.assistant.chat.pending {
                        p.cancel.store(true, Ordering::Relaxed);
                    }
                    app.assistant.chat.generation = app.assistant.chat.generation.wrapping_add(1);
                    if let Some(uid) = uid {
                        app.assistant.chat.conversations.remove(&uid);
                    }
                    app.assistant.chat.input.clear();
                    app.assistant.chat.error = None;
                }
            });
        });
    });
    ui.painter().hline(header_resp.response.rect.x_range(), header_resp.response.rect.bottom(), egui::Stroke::new(1.0, t.card_border));
    let scope_resp = egui::Frame::new().fill(t.card).inner_margin(egui::Margin::symmetric(12, 6)).show(ui, |ui| {
        let width = ui.available_width();
        ui.set_min_width(width);
        let controls_enabled = !is_busy(app);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            egui::ComboBox::from_id_salt("ai-chat-scope")
                .width(152.0)
                .selected_text(match app.assistant.chat.scope {
                    Scope::Selection => tl!("Selected objects"),
                    Scope::Slide => tl!("Current slide"),
                    Scope::Deck => tl!("Entire presentation"),
                })
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut app.assistant.chat.scope, Scope::Selection, tl!("Selected objects"));
                    ui.selectable_value(&mut app.assistant.chat.scope, Scope::Slide, tl!("Current slide"));
                    ui.selectable_value(&mut app.assistant.chat.scope, Scope::Deck, tl!("Entire presentation"));
                });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                ui.menu_button(RichText::new(tl!("Options ▾")).size(10.0).color(t.text_dim), |ui| {
                    ui.set_min_width(210.0);
                    if ui.button(tl!("AI Connection Guide…")).clicked() {
                        app.assistant.chat.guide_open = true;
                        app.assistant.chat.guide_notice = None;
                        ui.close();
                    }
                    ui.separator();
                    ui.checkbox(&mut app.assistant.chat.notes, tl!("Include speaker notes"));
                });
                if crate::studio::tool(ui, crate::icons::Icon::Eye, tl!("View context"), &t).clicked() {
                    app.assistant.chat.context_open = !app.assistant.chat.context_open;
                }
                ui.add_enabled_ui(controls_enabled, |ui| {
                    let gallery = crate::studio::tool(ui, crate::icons::Icon::Layout, tl!("Layout gallery"), &t);
                    if gallery.clicked() {
                        gallery::open(app, gallery.id);
                    }
                });
            });
        });
        let fp = consent_for(app);
        if fp != app.assistant.chat.consent {
            app.assistant.chat.allow = false;
            app.assistant.chat.consent = fp;
        }
        let is_local = app.ui.ai.provider == "ollama"
            || app.ui.ai.endpoint.starts_with("http://127.0.0.1:")
            || app.ui.ai.endpoint.starts_with("http://localhost:")
            || app.ui.ai.endpoint.starts_with("http://[::1]:");
        // A signed-in command-line agent was chosen in setup; it needs no per-request permission switch.
        if !is_local && !agents::is_agent(&app.ui.ai) {
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                let (lock, _) = ui.allocate_exact_size(egui::vec2(11.0, 11.0), egui::Sense::hover());
                crate::studio::icon(ui, crate::icons::Icon::Lock, lock, t.accent);
                ui.label(RichText::new(tl!("Allow external API")).size(9.5));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    crate::studio::switch(ui, &mut app.assistant.chat.allow, tl!("Allow external API"), &t);
                });
            });
        }
    });
    ui.painter().hline(scope_resp.response.rect.x_range(), scope_resp.response.rect.bottom(), egui::Stroke::new(1.0, t.card_border));
    let mut apply = None;
    let mut discard = false;
    let mut undo_request = false;
    let mut diff_open = app.assistant.chat.diff_open;
    // The task pane itself can be scrollable, giving its body infinite available
    // height. Bound chat history by the visible viewport so the composer stays put.
    let visible_bottom = ui.clip_rect().bottom().min(ui.ctx().content_rect().bottom()).min(ui.max_rect().bottom());
    let has_attachment = app.assistant.chat.attached_report.is_some();
    let footer_h = if has_attachment { 112.0 } else { 82.0 };
    let footer_rect =
        egui::Rect::from_min_max(egui::pos2(ui.max_rect().left(), visible_bottom - footer_h), egui::pos2(ui.max_rect().right(), visible_bottom));
    let space = (footer_rect.top() - ui.next_widget_position().y - 6.0).max(40.0);
    egui::ScrollArea::vertical().id_salt("ai-chat-history").max_height(space).auto_shrink([false, false]).stick_to_bottom(true).show(ui, |ui| {
        if app.assistant.chat.context_open {
            match app.run("ai.chatContext", json!({"scope":app.assistant.chat.scope,"notes":app.assistant.chat.notes})) {
                Ok(value) => {
                    let pages = value["slides"].as_array();
                    ui.label(format!("{}: {}", tl!("Slides"), pages.map_or(0, Vec::len)));
                    for page in pages.into_iter().flatten() {
                        ui.separator();
                        for object in page["objects"].as_array().into_iter().flatten() {
                            if let Some(text) = object["text"].as_str() {
                                ui.add(egui::Label::new(text).wrap());
                            }
                        }
                        if let Some(notes) = page["notes"].as_str() {
                            ui.strong(tl!("Speaker notes"));
                            ui.add(egui::Label::new(notes).wrap());
                        }
                    }
                }
                Err(error) => {
                    ui.label(error);
                }
            }
        }
        let conversation = uid.and_then(|uid| app.assistant.chat.conversations.get(&uid));
        if let Some(conversation) = conversation {
            for (index, message) in conversation.messages.iter().enumerate() {
                if message.role == "assistant" && index + 1 == conversation.messages.len() && conversation.proposal.is_some() {
                    continue;
                }
                let user = message.role == "user";
                let width = ui.available_width();
                ui.horizontal(|ui| {
                    let gap = ui.spacing().item_spacing.x;
                    if user {
                        ui.add_space(width * 0.10);
                    }
                    let bubble_w = if user { (width * 0.90 - gap - 18.0).max(50.0) } else { (width - 18.0).max(50.0) };
                    egui::Frame::new().fill(if user { t.accent } else { t.card }).corner_radius(10).inner_margin(7).show(ui, |ui| {
                        ui.set_width(bubble_w);
                        if user {
                            ui.visuals_mut().override_text_color = Some(t.accent_text);
                        }
                        ui.add(
                            egui::Label::new(if user {
                                RichText::new(&message.content).font(crate::studio::bold(10.0))
                            } else {
                                RichText::new(&message.content)
                            })
                            .wrap(),
                        );
                    });
                });
                if user
                    && Some(index) == conversation.messages.iter().rposition(|m| m.role == "user")
                    && let Some((snapshot, _, _)) = &conversation.proposal
                    && snapshot.slides.len() == 1
                    && let Some(page) = snapshot.slides.first()
                    && let Some(ordinal) = app.session.active().and_then(|st| st.doc.slides.iter().position(|slide| slide.id == page.id))
                {
                    let mut label = crate::i18n::fmt(tl!("Slide {n}"), &[("n", &(ordinal + 1).to_string())]);
                    if page.notes.is_some() {
                        label.push_str(" · ");
                        label.push_str(tl!("With speaker notes"));
                    }
                    ui.allocate_ui_with_layout(egui::vec2(width, 14.0), egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(RichText::new(label).size(9.0).color(t.text_dim));
                    });
                }
                ui.add_space(5.0);
            }
            if let Some((snapshot, plan, preview)) = &conversation.proposal {
                egui::Frame::new().fill(t.card).stroke(egui::Stroke::new(1.0, t.card_border)).corner_radius(7).inner_margin(10).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        let (icon, _) = ui.allocate_exact_size(egui::vec2(13.0, 13.0), egui::Sense::hover());
                        crate::studio::icon(ui, crate::icons::Icon::Sparkle, icon, t.accent);
                        let ordinal = snapshot
                            .slides
                            .first()
                            .and_then(|page| app.session.active().and_then(|st| st.doc.slides.iter().position(|slide| slide.id == page.id)))
                            .map(|i| i + 1);
                        let title = ordinal.map_or_else(
                            || tl!("Review proposed changes").to_owned(),
                            |n| crate::i18n::fmt(tl!("Proposal for slide {n}"), &[("n", &n.to_string())]),
                        );
                        ui.label(RichText::new(title).font(crate::studio::bold(10.5)).color(t.accent)).on_hover_text(&plan.summary);
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.visuals_mut().widgets.inactive.bg_fill = t.selected;
                            ui.visuals_mut().widgets.inactive.weak_bg_fill = t.selected;
                            ui.visuals_mut().widgets.inactive.bg_stroke = egui::Stroke::NONE;
                            ui.visuals_mut().widgets.inactive.corner_radius = egui::CornerRadius::same(8);
                            ui.menu_button(RichText::new(tl!("Pending apply")).size(9.0).color(t.accent), |ui| {
                                ui.checkbox(&mut diff_open, tl!("Before / After"));
                                if ui.button(tl!("Discard")).clicked() {
                                    discard = true;
                                    ui.close();
                                }
                            });
                        });
                    });
                    egui::Frame::new()
                        .fill(if t.dark { t.text_field } else { egui::Color32::from_rgb(247, 248, 252) })
                        .stroke(egui::Stroke::new(1.0, t.card_border))
                        .corner_radius(5)
                        .inner_margin(8)
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            for change in preview["changes"].as_array().into_iter().flatten() {
                                let kind = change["kind"].as_str().unwrap_or("");
                                if diff_open {
                                    ui.label(RichText::new(tl!("Before")).size(9.0).color(t.text_dim));
                                    ui.add(egui::Label::new(preview_text(&change["before"], kind, snapshot)).wrap());
                                    ui.separator();
                                    ui.label(RichText::new(tl!("After")).size(9.0).color(t.accent));
                                }
                                let after = preview_text(&change["after"], kind, snapshot);
                                if kind == "set_notes" {
                                    ui.separator();
                                    ui.add(
                                        egui::Label::new(
                                            RichText::new(format!("{}: {}", tl!("Slide notes"), after)).size(9.0).italics().color(t.text_dim),
                                        )
                                        .wrap(),
                                    );
                                } else {
                                    proposal_text(ui, &after, &t);
                                }
                                if let Some(notice) = change["notice"].as_str() {
                                    ui.label(RichText::new(tl!(notice)).size(9.0).color(t.text_dim));
                                }
                            }
                        });
                    ui.horizontal(|ui| {
                        let width = ui.available_width();
                        if ui
                            .add_sized([width * 0.66, 25.0], egui::Button::new(RichText::new(tl!("Apply")).color(t.accent_text)).fill(t.accent))
                            .clicked()
                        {
                            apply = Some(json!({"snapshot":snapshot,"plan":plan}));
                        }
                        if ui.add_sized([width * 0.31, 25.0], egui::Button::new(tl!("Undo"))).clicked() {
                            undo_request = true;
                        }
                    });
                });
            }
        } else if app.assistant.chat.design.review.is_none() {
            egui::Frame::new().inner_margin(egui::Margin::symmetric(12, 8)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.add_space((space * 0.10).min(36.0));
                ui.vertical_centered(|ui| {
                    let (badge, _) = ui.allocate_exact_size(egui::vec2(34.0, 34.0), egui::Sense::hover());
                    crate::studio::icon(ui, crate::icons::Icon::CommentsBubble, badge, t.accent);
                    ui.add_space(4.0);
                    ui.strong(tl!("Ready to help with your slides"));
                    ui.add(
                        egui::Label::new(
                            RichText::new(tl!("Ask about your slides or describe changes. Nothing changes until you apply a proposal."))
                                .small()
                                .color(t.text_dim),
                        )
                        .wrap(),
                    );
                });
                ui.add_space(14.0);
                // The design flow is the headline feature; offer it directly instead of only behind Options.
                let design = ui.add_sized(
                    [ui.available_width(), 38.0],
                    egui::Button::new(RichText::new(tl!("Redesign this slide with AI")).strong().color(t.accent_text))
                        .fill(t.accent)
                        .corner_radius(8),
                );
                if design.clicked() {
                    app.assistant.chat.design.enabled = true;
                    app.assistant.chat.input = tl!("Redesign this slide with a cleaner, more attractive layout").into();
                    quick_send = true;
                }
                ui.add_space(6.0);
                let deck = ui.add_sized(
                    [ui.available_width(), 34.0],
                    egui::Button::new(RichText::new(tl!("Polish the whole presentation")).strong().color(t.accent)).corner_radius(8),
                );
                if deck.clicked() {
                    app.assistant.chat.design.enabled = true;
                    app.assistant.chat.scope = Scope::Deck;
                    app.assistant.chat.input = tl!("Redesign the whole presentation with one consistent theme and fitting layouts").into();
                    quick_send = true;
                }
                ui.add_space(6.0);
                for label in [tl!("Summarize this slide"), tl!("Write speaker notes"), tl!("Suggest a clearer layout")] {
                    if ui.add_sized([ui.available_width(), 34.0], egui::Button::new(label).corner_radius(8)).clicked() {
                        app.assistant.chat.input = label.into();
                        // Notes can only be written when they are in the approved scope.
                        if label == tl!("Write speaker notes") {
                            app.assistant.chat.notes = true;
                        }
                    }
                }
                ui.add_space(12.0);
                agents::setup_card(app, ui, &t);
            });
        }
        design::review(app, ui);
        if app.assistant.chat.pending.is_some() || design::busy(app) {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(tl!("Preparing a response…"));
            });
        }
        // The error answers the latest request, so it sits below it, with the fix one click away.
        if let Some(error) = app.assistant.chat.error.clone() {
            ui.add_space(4.0);
            crate::theme::studio_card(&t).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new(tl!("Request could not be completed")).strong().color(if t.dark {
                    egui::Color32::LIGHT_RED
                } else {
                    egui::Color32::from_rgb(170, 30, 45)
                }));
                ui.add(egui::Label::new(crate::i18n::t(&error)).wrap());
                ui.add_space(4.0);
                if ui.button(tl!("Set up connection")).clicked() {
                    app.assistant.chat.settings_original = Some(app.ui.ai.clone());
                    app.assistant.chat.settings = true;
                }
            });
        }
    });
    app.assistant.chat.diff_open = diff_open;
    let mut send_request = quick_send;
    let busy = app.assistant.chat.pending.is_some() || design::busy(app);
    let has_proposal = uid.and_then(|id| app.assistant.chat.conversations.get(&id)).is_some_and(|c| c.proposal.is_some())
        || app.assistant.chat.design.review.is_some();
    ui.painter().rect_filled(footer_rect, 0, t.card);
    ui.painter().hline(footer_rect.x_range(), footer_rect.top(), egui::Stroke::new(1.0, t.card_border));
    let mut clear_attachment = false;
    let mut pick_report_clicked = false;
    ui.scope_builder(
        egui::UiBuilder::new().max_rect(footer_rect.shrink2(egui::vec2(8.0, 6.0))).layout(egui::Layout::top_down(egui::Align::Min)),
        |ui| {
            let mut compose_top = footer_rect.top() + 7.0;
            if let Some((name, text)) = &app.assistant.chat.attached_report {
                let chip_rect = egui::Rect::from_min_max(
                    egui::pos2(footer_rect.left() + 8.0, footer_rect.top() + 6.0),
                    egui::pos2(footer_rect.right() - 8.0, footer_rect.top() + 30.0),
                );
                ui.painter().rect(chip_rect, 6, t.selected, egui::Stroke::new(1.0, t.accent.gamma_multiply(0.45)), egui::StrokeKind::Inside);
                let kb = (text.len() as f32 / 1024.0).max(0.1);
                let label_rect = egui::Rect::from_min_max(
                    egui::pos2(chip_rect.left() + 8.0, chip_rect.top() + 3.0),
                    egui::pos2(chip_rect.right() - 26.0, chip_rect.bottom() - 3.0),
                );
                ui.put(
                    label_rect,
                    egui::Label::new(
                        RichText::new(crate::i18n::fmt(tl!("File: {name} ({kb} KB)"), &[("name", name), ("kb", &format!("{kb:.1}"))]))
                            .size(9.5)
                            .color(t.accent),
                    )
                    .truncate(),
                );
                let close_rect = egui::Rect::from_min_size(egui::pos2(chip_rect.right() - 22.0, chip_rect.top() + 2.0), egui::vec2(20.0, 20.0));
                if crate::studio::tool_at(ui, crate::icons::Icon::Close, tl!("Remove Attachment"), close_rect, &t).clicked() {
                    clear_attachment = true;
                }
                compose_top = footer_rect.top() + 36.0;
            }
            let compose = egui::Rect::from_min_max(
                egui::pos2(footer_rect.left() + 8.0, compose_top),
                egui::pos2(footer_rect.right() - 8.0, footer_rect.bottom() - 6.0),
            );
            ui.painter().rect(compose, 8, t.card, egui::Stroke::new(1.0, t.card_border), egui::StrokeKind::Inside);
            let input_rect = egui::Rect::from_min_size(compose.min + egui::vec2(7.0, 6.0), egui::vec2(compose.width() - 14.0, 29.0));
            let input = ui.put(
                input_rect,
                TextEdit::multiline(&mut app.assistant.chat.input)
                    .desired_rows(2)
                    .desired_width(input_rect.width())
                    .char_limit(40_000)
                    .frame(egui::Frame::NONE)
                    .hint_text(tl!("Ask VietSlide AI…")),
            );
            ui.ctx().accesskit_node_builder(input.id, |node| node.set_label(tl!("Message")));
            app.assistant.chat.message_id = Some(input.id);
            let row_y = compose.bottom() - 27.0;
            if crate::studio::tool_at(
                ui,
                crate::icons::Icon::Link,
                tl!("Attach a .DOCX / .TXT / .MD file"),
                egui::Rect::from_min_size(egui::pos2(compose.left() + 4.0, row_y), egui::vec2(23.0, 23.0)),
                &t,
            )
            .clicked()
            {
                pick_report_clicked = true;
            }
            if !has_proposal
                && crate::studio::tool_at(
                    ui,
                    crate::icons::Icon::Undo,
                    tl!("Undo"),
                    egui::Rect::from_min_size(egui::pos2(compose.left() + 32.0, row_y), egui::vec2(23.0, 23.0)),
                    &t,
                )
                .clicked()
            {
                undo_request = true;
            }
            let send_rect = egui::Rect::from_min_size(egui::pos2(compose.right() - 59.0, row_y), egui::vec2(53.0, 23.0));
            if busy {
                if ui
                    .put(
                        send_rect,
                        egui::Button::new(RichText::new(tl!("Stop")).size(10.0).color(egui::Color32::WHITE))
                            .fill(egui::Color32::from_rgb(192, 40, 51)),
                    )
                    .clicked()
                {
                    design::stop(app);
                    if let Some(p) = &app.assistant.chat.pending {
                        p.cancel.store(true, Ordering::Relaxed);
                    }
                    app.assistant.chat.error = Some(tl!("Stopped. Waiting for the previous connection to close.").into());
                }
            } else {
                let can_send = uid.is_some() && (!app.assistant.chat.input.trim().is_empty() || app.assistant.chat.attached_report.is_some());
                ui.add_enabled_ui(can_send, |ui| {
                    if ui.put(send_rect, egui::Button::new(RichText::new(tl!("Send")).size(10.0).color(t.accent_text)).fill(t.accent)).clicked() {
                        send_request = true;
                    }
                });
            }
        },
    );
    if clear_attachment {
        app.assistant.chat.attached_report = None;
    }
    if pick_report_clicked {
        app.pick_report();
    }
    if undo_request && let Err(error) = app.run("edit.undo", json!({})) {
        app.assistant.chat.error = Some(error);
    }
    if let Some(params) = apply {
        match app.run("ai.chatApply", params) {
            Ok(_) => {
                discard = true;
                app.set_status(tl!("AI changes applied"));
            }
            Err(error) => app.assistant.chat.error = Some(error),
        }
    }
    if discard
        && let Some(uid) = uid
        && let Some(c) = app.assistant.chat.conversations.get_mut(&uid)
    {
        c.proposal = None;
    }
    if send_request {
        send(app, ui.ctx(), false, None);
    }
    if !ui.is_sizing_pass() {
        settings(app, ui.ctx());
        connection_guide(app, ui.ctx());
        gallery::show(app, ui.ctx());
    }
}

/// Keep the proposed text intact while making list lead-ins scannable.
fn proposal_text(ui: &mut egui::Ui, text: &str, t: &crate::theme::Tokens) {
    for line in text.split('\n') {
        let mut job = egui::text::LayoutJob::default();
        let regular = egui::TextFormat { font_id: crate::studio::font(10.0), color: t.text, ..Default::default() };
        if let Some(content) = line.strip_prefix("• ") {
            job.append("• ", 0.0, egui::TextFormat { color: t.accent, ..regular.clone() });
            if let Some((lead, rest)) = content.split_once(':') {
                job.append(&format!("{lead}:"), 0.0, egui::TextFormat { font_id: crate::studio::bold(10.0), ..regular.clone() });
                job.append(rest, 0.0, regular);
            } else {
                job.append(content, 0.0, regular);
            }
        } else {
            job.append(line, 0.0, regular);
        }
        ui.add(egui::Label::new(job).wrap());
    }
}

fn preview_text(value: &Value, kind: &str, snapshot: &Snapshot) -> String {
    if value.is_null() {
        return String::new();
    }
    match kind {
        "add_slide" => ["title", "body", "notes"].into_iter().filter_map(|key| value[key].as_str()).collect::<Vec<_>>().join("\n\n"),
        "set_layout" => snapshot
            .layouts
            .iter()
            .find(|(id, _)| Some(u64::from(*id)) == value.as_u64())
            .map(|(_, name)| name.clone())
            .unwrap_or_else(|| tl!("Layout").into()),
        _ => value.as_str().map(str::to_owned).unwrap_or_else(|| value.to_string()),
    }
}

fn chat_tokens(brightness: crate::state::Brightness) -> crate::theme::Tokens {
    match brightness {
        crate::state::Brightness::Light => crate::theme::Tokens::light(),
        crate::state::Brightness::Dark => crate::theme::Tokens::dark(),
    }
}

fn settings(app: &mut SlideApp, ctx: &egui::Context) {
    // The guide opened from here stands alone: the settings come back when it closes.
    if !app.assistant.chat.settings || app.assistant.chat.guide_open {
        return;
    }
    let mut save = false;
    let mut probe = false;
    let mut close = false;
    let t = chat_tokens(app.ui.brightness);
    egui::Window::new(tl!("AI Settings"))
        .id(egui::Id::unique("ai-chat-settings"))
        .title_bar(false)
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
        .frame(
            egui::Frame::new()
                .fill(t.card)
                .stroke(egui::Stroke::new(1.0, t.card_border))
                .corner_radius(15)
                .inner_margin(20)
                .shadow(egui::epaint::Shadow { offset: [0, 8], blur: 24, spread: 0, color: egui::Color32::from_black_alpha(35) }),
        )
        .default_width(464.0)
        .show(ctx, |ui| {
            let t = crate::studio::window_style(ui, app.ui.brightness == crate::state::Brightness::Dark);
            ui.spacing_mut().item_spacing.y = 10.0;
            ui.horizontal(|ui| {
                let (badge, _) = ui.allocate_exact_size(egui::vec2(34.0, 34.0), egui::Sense::hover());
                ui.painter().rect_filled(badge, 10, t.selected);
                crate::studio::icon(ui, crate::icons::Icon::Settings, badge.shrink(8.0), t.accent);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    ui.label(RichText::new(tl!("Configure AI Assistant")).font(crate::studio::bold(13.0)));
                    ui.label(RichText::new(tl!("Choose a provider, model and API credentials")).size(10.0).color(t.text_dim));
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if crate::studio::tool(ui, crate::icons::Icon::Close, tl!("Close"), &t).clicked() {
                        close = true;
                    }
                });
            });
            ui.add_space(4.0);
            ui.separator();
            ui.add_space(6.0);
            agents::section(app, ui, &t);
            ui.add_space(4.0);
            egui::CollapsingHeader::new(tl!("Other options: API key, Ollama, Antigravity bridge")).default_open(!agents::is_agent(&app.ui.ai)).show(
                ui,
                |ui| {
                    if ui.link(tl!("Detailed guide (Gemini, Ollama, Antigravity bridge)")).clicked() {
                        app.assistant.chat.guide_open = true;
                        app.assistant.chat.guide_notice = None;
                    }
                    ui.label(RichText::new(tl!("AI service")).font(crate::studio::bold(11.0)));
                    let previous = app.ui.ai.provider.clone();
                    ui.columns(3, |columns| {
                        for (ui, (id, label)) in
                            columns.iter_mut().zip([("gemini", "Google Gemini"), ("openai", "OpenAI-compatible API"), ("ollama", "Ollama")])
                        {
                            let selected = app.ui.ai.provider == id;
                            let (rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 88.0), egui::Sense::hover());
                            let button = ui.put(
                                rect,
                                egui::Button::new("")
                                    .selected(selected)
                                    .fill(if selected { t.selected } else { t.card })
                                    .stroke(egui::Stroke::new(if selected { 1.5 } else { 1.0 }, if selected { t.accent } else { t.card_border }))
                                    .corner_radius(10),
                            );
                            button.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), label));
                            crate::studio::icon(
                                ui,
                                if id == "gemini" { crate::icons::Icon::Sparkle } else { crate::icons::Icon::Settings },
                                egui::Rect::from_min_size(rect.min + egui::vec2(11.0, 11.0), egui::vec2(15.0, 15.0)),
                                if selected { t.accent } else { t.text_dim },
                            );
                            if selected {
                                crate::studio::icon(
                                    ui,
                                    crate::icons::Icon::Check,
                                    egui::Rect::from_min_size(rect.right_top() + egui::vec2(-23.0, 11.0), egui::vec2(13.0, 13.0)),
                                    t.accent,
                                );
                            }
                            crate::studio::caption_bold(
                                ui,
                                egui::Rect::from_min_size(rect.min + egui::vec2(11.0, 33.0), egui::vec2(rect.width() - 22.0, 16.0)),
                                if id == "openai" { "OpenAI" } else { label },
                                11.0,
                                t.text,
                            );
                            let subtitle = match id {
                                "gemini" => tl!("Fast and multilingual"),
                                "openai" => tl!("Compatible API endpoint"),
                                _ => tl!("Offline or local network"),
                            };
                            crate::studio::caption(
                                ui,
                                egui::Rect::from_min_size(rect.min + egui::vec2(11.0, 52.0), egui::vec2(rect.width() - 22.0, 30.0)),
                                subtitle,
                                9.0,
                                t.text_dim,
                            );
                            if button.clicked() {
                                app.ui.ai.provider = id.into();
                            }
                        }
                    });
                    if previous != app.ui.ai.provider {
                        app.assistant.chat.key_input.clear();
                        app.assistant.chat.allow = false;
                        app.ui.ai = match app.ui.ai.provider.as_str() {
                            "gemini" => Config::gemini(),
                            "openai" => Config {
                                provider: "openai".into(),
                                endpoint: "https://api.openai.com/v1".into(),
                                model: String::new(),
                                key_env: "OPENAI_API_KEY".into(),
                            },
                            _ => Config::default(),
                        };
                    }
                    ui.add_space(8.0);
                    let model_label = ui.label(tl!("Model"));
                    ui.add(
                        TextEdit::singleline(&mut app.ui.ai.model).desired_width(f32::INFINITY).margin(egui::Margin::symmetric(9, 7)).char_limit(120),
                    )
                    .labelled_by(model_label.id);
                    if app.ui.ai.provider != "ollama" && !agents::is_agent(&app.ui.ai) {
                        let key_label = ui.label(tl!("API key"));
                        key_label.clone().on_hover_text(tl!("Keys are saved in the operating system credential store, never in your slides."));
                        ui.horizontal(|ui| {
                            ui.add(
                                TextEdit::singleline(&mut app.assistant.chat.key_input)
                                    .desired_width((ui.available_width() - 35.0).max(120.0))
                                    .margin(egui::Margin::symmetric(9, 7))
                                    .password(!app.assistant.chat.reveal)
                                    .char_limit(8192)
                                    .hint_text(tl!("Paste a new key; blank keeps the saved key")),
                            )
                            .labelled_by(key_label.id);
                            if crate::studio::tool(ui, crate::icons::Icon::Eye, tl!("Show new key"), &t).clicked() {
                                app.assistant.chat.reveal = !app.assistant.chat.reveal;
                            }
                        });
                    }
                    ui.collapsing(tl!("Advanced connection settings"), |ui| {
                        ui.checkbox(&mut app.assistant.chat.allow, tl!("Allow sending this content to the configured external API"));
                        let endpoint_label = ui.label(tl!("Provider URL"));
                        ui.add(TextEdit::singleline(&mut app.ui.ai.endpoint).desired_width(f32::INFINITY).char_limit(500))
                            .labelled_by(endpoint_label.id);
                        if app.ui.ai.provider != "ollama" {
                            let env_label = ui.label(tl!("API key environment variable"));
                            ui.text_edit_singleline(&mut app.ui.ai.key_env).labelled_by(env_label.id);
                        }
                    });
                },
            );

            let fp = consent_for(app);
            if fp != app.assistant.chat.consent {
                app.assistant.chat.allow = false;
                app.assistant.chat.consent = fp;
            }
            egui::Frame::new()
                .fill(t.chrome)
                .stroke(egui::Stroke::new(1.0, t.card_border))
                .corner_radius(10)
                .inner_margin(egui::Margin::symmetric(12, 10))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        if app.assistant.chat.pending.as_ref().is_some_and(|p| p.probe) {
                            ui.horizontal(|ui| {
                                ui.spinner();
                                ui.label(tl!("Testing connection…"));
                            });
                        } else if app.assistant.chat.connection_ok && app.assistant.chat.connection_identity == credentials::identity(&app.ui.ai) {
                            ui.label(RichText::new(tl!("Connection successful")).strong().color(t.accent));
                        } else {
                            ui.label(tl!("Connection not verified"));
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui
                                .add_enabled(app.assistant.chat.pending.is_none(), egui::Button::new(tl!("Test connection")).corner_radius(7))
                                .clicked()
                            {
                                probe = true;
                            }
                        });
                    });
                    if let Some(error) = &app.assistant.chat.error {
                        ui.add(egui::Label::new(crate::i18n::t(error)).wrap());
                    }
                });
            ui.separator();
            // One row tall: a bare right-to-left layout here would take the window's whole remaining
            // height and centre the buttons in it, leaving a tall gap above them.
            ui.allocate_ui_with_layout(egui::vec2(ui.available_width(), 32.0), egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui
                    .add_sized(
                        [124.0, 32.0],
                        egui::Button::new(RichText::new(tl!("Save AI configuration")).color(t.accent_text)).fill(t.accent).corner_radius(8),
                    )
                    .clicked()
                {
                    save = true;
                }
                if ui.add_sized([72.0, 32.0], egui::Button::new(tl!("Cancel")).corner_radius(8)).clicked() {
                    close = true;
                }
            });
        });
    close |= ctx.input(|input| input.key_pressed(egui::Key::Escape));
    if probe {
        let key = (!app.assistant.chat.key_input.is_empty()).then(|| app.assistant.chat.key_input.clone());
        send(app, ctx, true, key);
    }
    if save {
        if let Err(error) = deckcraft_engine::cmd::assistant::validate_config(&app.ui.ai, true) {
            app.assistant.chat.error = Some(error);
            return;
        }
        let result = if app.ui.ai.provider == "ollama" || app.assistant.chat.key_input.is_empty() {
            Ok(())
        } else {
            credentials::save(&app.ui.ai, &app.assistant.chat.key_input)
        };
        match result {
            Ok(()) => {
                app.assistant.chat.settings_original = None;
                app.assistant.chat.key_input.clear();
                close = true;
            }
            Err(error) => app.assistant.chat.error = Some(error),
        }
    }
    if close {
        if let Some(original) = app.assistant.chat.settings_original.take() {
            app.ui.ai = original;
        }
        app.assistant.chat.settings = false;
        app.assistant.chat.key_input.clear();
        app.assistant.chat.reveal = false;
        if let Some(id) = app.assistant.chat.settings_focus.take() {
            ctx.memory_mut(|m| m.request_focus(id));
        }
    }
}

fn agent_connect_prompt() -> String {
    #[cfg(not(target_arch = "wasm32"))]
    let (exe_path, cli_path) = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| (p.display().to_string(), d.join("VietSlide-CLI.exe").display().to_string())))
        .unwrap_or_else(|| ("VietSlide.exe".into(), "VietSlide-CLI.exe".into()));
    #[cfg(target_arch = "wasm32")]
    let (exe_path, cli_path) = ("VietSlide.exe".to_owned(), "VietSlide-CLI.exe".to_owned());

    format!(
        "Hãy kết nối bạn (hoặc AI CLI/API trên máy tôi) với ứng dụng VietSlide để thiết kế slide trực tiếp:\n\
         \n\
         1. Đường dẫn trên máy hiện tại:\n\
         - App VietSlide: {exe_path}\n\
         - CLI & MCP Server: {cli_path}\n\
         - Cổng điều khiển trực tiếp: tạo sẵn file token 64 ký tự hex (chỉ chủ sở hữu đọc) tại \"%TEMP%\\vietslide-agent\\control.token\", rồi mở:\n\
           \"{exe_path}\" --control 7979 --control-token-file \"%TEMP%\\vietslide-agent\\control.token\"\n\
         \n\
         2. Chọn 1 trong 2 cách kết nối:\n\
         - Cách A (MCP Live - chat trên Antigravity / Claude / Codex / Cursor):\n\
           • Kết nối cửa sổ đang mở: \"{cli_path}\" mcp --connect 7979 --control-token-file \"%TEMP%\\vietslide-agent\\control.token\"\n\
           • Hoặc chạy độc lập không cần mở cửa sổ (AI chỉ đọc, ghi tệp trong thư mục chỉ định; tạo thư mục trước):\n\
             \"{cli_path}\" mcp --headless --automation-read-root \"%USERPROFILE%\\Documents\\VietSlide\" --automation-write-root \"%USERPROFILE%\\Documents\\VietSlide\"\n\
         - Cách B (Chat ngay trong ngăn Trợ lý AI của VietSlide):\n\
           Tạo local HTTP bridge cổng 18787 theo chuẩn Ollama (GET /api/tags, POST /api/chat) hoặc OpenAI (/v1/chat/completions), nối sang Agent/CLI của bạn kèm quyền gọi MCP/CLI VietSlide.\n\
         \n\
         3. Xác nhận kết nối xong bằng cách đọc thông tin bài trình chiếu hiện tại và báo \"Đã kết nối VietSlide thành công\"."
    )
}

fn connection_guide(app: &mut SlideApp, ctx: &egui::Context) {
    if !app.assistant.chat.guide_open {
        return;
    }
    let mut close = false;
    let mut open_settings = false;
    let mut fill_prompt: Option<&'static str> = None;
    let t = chat_tokens(app.ui.brightness);
    egui::Window::new(tl!("AI connection guide"))
        .id(egui::Id::unique("ai-chat-connection-guide"))
        .title_bar(false)
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
        .frame(
            egui::Frame::new()
                .fill(t.card)
                .stroke(egui::Stroke::new(1.0, t.card_border))
                .corner_radius(15)
                .inner_margin(20)
                .shadow(egui::epaint::Shadow { offset: [0, 8], blur: 24, spread: 0, color: egui::Color32::from_black_alpha(35) }),
        )
        .default_width(570.0)
        .show(ctx, |ui| {
            let t = crate::studio::window_style(ui, app.ui.brightness == crate::state::Brightness::Dark);
            ui.spacing_mut().item_spacing.y = 9.0;

            ui.horizontal(|ui| {
                let (badge, _) = ui.allocate_exact_size(egui::vec2(34.0, 34.0), egui::Sense::hover());
                ui.painter().rect_filled(badge, 10, t.selected);
                crate::studio::icon(ui, crate::icons::Icon::Sparkle, badge.shrink(8.0), t.accent);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    ui.label(RichText::new(tl!("VietSlide AI Assistant Guide")).font(crate::studio::bold(13.0)));
                    ui.label(
                        RichText::new(tl!("Step by step: free Gemini, offline Ollama, connecting an AI agent, and fixing problems"))
                            .size(9.5)
                            .color(t.text_dim),
                    );
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if crate::studio::tool(ui, crate::icons::Icon::Close, tl!("Close"), &t).clicked() {
                        close = true;
                    }
                });
            });
            ui.separator();

            // 4 clean mode tabs on a single row
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                for (idx, label) in [
                    (0_u8, "1. Gemini / OpenAI"),
                    (1_u8, "2. Ollama Offline"),
                    (2_u8, tl!("3. Connect an AI Agent")),
                    (3_u8, tl!("4. Tips & Troubleshooting")),
                ] {
                    let active = app.assistant.chat.guide_tab == idx;
                    if ui
                        .add(
                            egui::Button::new(RichText::new(label).size(9.8).color(if active { t.accent } else { t.text }))
                                .selected(active)
                                .fill(if active { t.selected } else { t.card })
                                .stroke(egui::Stroke::new(if active { 1.3 } else { 1.0 }, if active { t.accent } else { t.card_border }))
                                .corner_radius(7),
                        )
                        .clicked()
                    {
                        app.assistant.chat.guide_tab = idx;
                        app.assistant.chat.guide_notice = None;
                    }
                }
            });

            egui::ScrollArea::vertical().id_salt("ai-guide-body-scroll").max_height(265.0).show(ui, |ui| {
                ui.set_width(ui.available_width());
                match app.assistant.chat.guide_tab {
                    0 => {
                        egui::Frame::new().fill(t.chrome).stroke(egui::Stroke::new(1.0, t.card_border)).corner_radius(10).inner_margin(12).show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.label(RichText::new(tl!("Quickest start — Google Gemini (free)")).font(crate::studio::bold(10.5)));
                            ui.add_space(4.0);
                            ui.add(
                                egui::Label::new(
                                    "Bước 1 — Lấy khóa API miễn phí (30 giây, không cần thẻ):\n\
                                     • Mở trình duyệt vào https://aistudio.google.com/apikey → đăng nhập Gmail → bấm \"Create API key\" → sao chép chuỗi bắt đầu bằng AIza…\n\n\
                                     Bước 2 — Điền vào VietSlide:\n\
                                     • Bấm \"Mở cấu hình AI\" bên dưới → chọn Google Gemini.\n\
                                     • Ô Mô hình: nhập gemini-2.5-flash (hỗ trợ tiếng Việt tốt, có gói miễn phí).\n\
                                     • Ô Khóa API: dán chuỗi AIza… vừa sao chép → bấm \"Kiểm tra kết nối\" → \"Lưu cấu hình\".\n\n\
                                     Bước 3 — Bật công tắc gửi API ngoài (RẤT QUAN TRỌNG, hay quên):\n\
                                     • Quay lại khung Trợ lý AI → gạt bật công tắc hình ổ khóa \"Cho phép API ngoài\" ngay phía trên khung chat (VietSlide mặc định tắt để bảo vệ quyền riêng tư).\n\n\
                                     • (Nếu dùng OpenAI: chọn OpenAI, điền mô hình gpt-4o-mini, dán khóa sk-… và gạt bật \"Cho phép API ngoài\".)",
                                )
                                .wrap(),
                            );
                            ui.add_space(6.0);
                            ui.horizontal(|ui| {
                                if ui
                                    .add(
                                        egui::Button::new(RichText::new(tl!("Copy the Gemini key link")).size(9.5).color(t.accent_text))
                                            .fill(t.accent)
                                            .corner_radius(6),
                                    )
                                    .clicked()
                                {
                                    ctx.copy_text("https://aistudio.google.com/apikey".to_owned());
                                    app.assistant.chat.guide_notice = Some("Đã sao chép link aistudio.google.com/apikey!");
                                }
                                if ui
                                    .add(
                                        egui::Button::new(RichText::new(tl!("Copy the model name")).size(9.5).color(t.text))
                                            .fill(t.card)
                                            .stroke(egui::Stroke::new(1.0, t.card_border))
                                            .corner_radius(6),
                                    )
                                    .clicked()
                                {
                                    ctx.copy_text("gemini-2.5-flash".to_owned());
                                    app.assistant.chat.guide_notice = Some("Đã sao chép: gemini-2.5-flash");
                                }
                            });
                        });
                    }
                    1 => {
                        egui::Frame::new().fill(t.chrome).stroke(egui::Stroke::new(1.0, t.card_border)).corner_radius(10).inner_margin(12).show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.label(RichText::new(tl!("Run AI entirely on this computer (no internet, no request limit)")).font(crate::studio::bold(10.5)));
                            ui.add_space(4.0);
                            ui.add(
                                egui::Label::new(
                                    "Yêu cầu máy tính: RAM từ 8 GB trở lên (máy 8 GB chọn qwen2.5:3b; máy 16 GB+ chọn qwen2.5:7b cho tiếng Việt mượt hơn).\n\n\
                                     Bước 1 — Cài Ollama:\n\
                                     • Tải bản Windows tại https://ollama.com và cài đặt như phần mềm thường.\n\
                                     • Sau khi cài, đảm bảo biểu tượng Ollama đang chạy ở khay hệ thống (góc dưới phải màn hình).\n\n\
                                     Bước 2 — Tải mô hình tiếng Việt (chỉ làm 1 lần):\n\
                                     • Mở PowerShell / Command Prompt và chạy lệnh: ollama pull qwen2.5:7b\n\n\
                                     Bước 3 — Kết nối trong VietSlide:\n\
                                     • Bấm \"Mở cấu hình AI\" → chọn Ollama.\n\
                                     • Mô hình: qwen2.5:7b (nhập đúng tên mô hình vừa tải).\n\
                                     • Địa chỉ mặc định: http://127.0.0.1:11434 (hoặc http://127.0.0.1:18787 nếu dùng cầu nối Bridge).\n\
                                     • Bấm \"Kiểm tra kết nối\" → \"Lưu cấu hình\" → chat không cần mạng!",
                                )
                                .wrap(),
                            );
                            ui.add_space(6.0);
                            ui.horizontal(|ui| {
                                if ui
                                    .add(
                                        egui::Button::new(RichText::new(tl!("Copy command: ollama pull qwen2.5:7b")).size(9.5).color(t.accent_text))
                                            .fill(t.accent)
                                            .corner_radius(6),
                                    )
                                    .clicked()
                                {
                                    ctx.copy_text("ollama pull qwen2.5:7b".to_owned());
                                    app.assistant.chat.guide_notice = Some(tl!("Copied ollama pull qwen2.5:7b"));
                                }
                                if ui
                                    .add(
                                        egui::Button::new(RichText::new("Sao chép link ollama.com").size(9.5).color(t.text))
                                            .fill(t.card)
                                            .stroke(egui::Stroke::new(1.0, t.card_border))
                                            .corner_radius(6),
                                    )
                                    .clicked()
                                {
                                    ctx.copy_text("https://ollama.com".to_owned());
                                    app.assistant.chat.guide_notice = Some("Đã sao chép link https://ollama.com!");
                                }
                            });
                        });
                    }
                    2 => {
                        let prompt = agent_connect_prompt();
                        ui.add(
                            egui::Label::new(
                                RichText::new(
                                    "Dành cho máy đã cài Antigravity, Claude Code, Codex hoặc Cursor — tận dụng trực tiếp Agent sẵn có để vẽ slide thẳng lên cửa sổ VietSlide (bạn vẫn sửa chữ, kéo thả và trình chiếu trực tiếp):\n\
                                     1. Bấm \"Sao chép Prompt kết nối Agent\" (đường dẫn máy bạn đã được tự động điền).\n\
                                     2. Dán vào khung chat của AI Agent → chờ Agent xác nhận \"Đã kết nối VietSlide thành công\".",
                                )
                                .size(9.3)
                                .color(t.text_dim),
                            )
                            .wrap(),
                        );
                        egui::Frame::new().fill(t.chrome).stroke(egui::Stroke::new(1.0, t.card_border)).corner_radius(8).inner_margin(10).show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            egui::ScrollArea::vertical().id_salt("ai-guide-prompt-scroll").max_height(130.0).show(ui, |ui| {
                                ui.add(egui::Label::new(RichText::new(&prompt).size(9.0).color(t.text)).wrap());
                            });
                        });
                        ui.horizontal(|ui| {
                            if ui
                                .add(
                                    egui::Button::new(RichText::new(tl!("Copy the agent connection prompt")).size(9.8).color(t.accent_text))
                                        .fill(t.accent)
                                        .corner_radius(7),
                                )
                                .clicked()
                            {
                                ctx.copy_text(prompt);
                                app.assistant.chat.guide_notice = Some(tl!("Copied the connection prompt"));
                            }
                        });
                    }
                    _ => {
                        egui::Frame::new().fill(t.chrome).stroke(egui::Stroke::new(1.0, t.card_border)).corner_radius(10).inner_margin(12).show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.label(RichText::new(tl!("Sample requests (Try fills the chat box)")).font(crate::studio::bold(10.5)));
                            ui.add_space(4.0);
                            for (short_lbl, full_cmd) in [
                                (
                                    tl!("Shorten this slide"),
                                    "Rút gọn nội dung trang chiếu hiện tại thành tối đa 4 gạch đầu dòng súc tích, giữ nguyên các số liệu quan trọng.",
                                ),
                                (
                                    tl!("Write a presentation script"),
                                    "Viết ghi chú diễn giả tiếng Việt tự nhiên (khoảng 1 phút trình bày) cho trang chiếu hiện tại.",
                                ),
                                (
                                    tl!("Clearer layout"),
                                    "Đề xuất cách cấu trúc lại tiêu đề và ý chính trên trang chiếu hiện tại để người xem dễ đọc khi trình chiếu.",
                                ),
                            ] {
                                ui.horizontal(|ui| {
                                    if ui
                                        .add(
                                            egui::Button::new(RichText::new(tl!("Try")).size(9.0).color(t.accent))
                                                .fill(t.selected)
                                                .stroke(egui::Stroke::new(1.0, t.accent.gamma_multiply(0.5)))
                                                .corner_radius(5),
                                        )
                                        .clicked()
                                    {
                                        fill_prompt = Some(full_cmd);
                                        close = true;
                                    }
                                    ui.add(egui::Label::new(RichText::new(format!("{short_lbl}: {full_cmd}")).size(9.2)).wrap());
                                });
                            }
                            ui.add_space(6.0);
                            ui.separator();
                            ui.add_space(4.0);
                            ui.label(RichText::new(tl!("Quick fixes for 3 common problems")).font(crate::studio::bold(10.2)));
                            ui.add(
                                egui::Label::new(
                                    "• Báo bị chặn / từ chối gửi tới API ngoài: Gạt bật công tắc hình ổ khóa \"Cho phép API ngoài\" ngay phía trên khung chat Trợ lý AI.\n\
                                     • Báo lỗi 429 / Quá giới hạn (Quota): Gói Gemini miễn phí giới hạn lượt gọi theo phút → đợi khoảng 60 giây rồi bấm Gửi lại.\n\
                                     • Ollama không kết nối được: Kiểm tra app Ollama đã mở trên Windows và đúng địa chỉ http://127.0.0.1:11434.",
                                )
                                .wrap(),
                            );
                        });
                    }
                }
            });

            if let Some(notice) = app.assistant.chat.guide_notice {
                ui.label(RichText::new(notice).size(9.5).color(egui::Color32::from_rgb(22, 136, 74)));
            }

            // Important notes callout
            egui::Frame::new()
                .fill(t.selected)
                .stroke(egui::Stroke::new(1.0, t.accent.gamma_multiply(0.35)))
                .corner_radius(8)
                .inner_margin(egui::Margin::symmetric(10, 8))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(RichText::new(tl!("Notes & safety")).font(crate::studio::bold(10.0)).color(t.accent));
                    ui.add(
                        egui::Label::new(
                            RichText::new(
                                "• Bảo mật: Khóa API lưu trong Windows Credential Store, không bao giờ lưu vào tệp .pptx.\n\
                                 • An toàn nội dung: Trợ lý chỉ đề xuất bản xem trước; slide chỉ thay đổi khi bạn bấm Áp dụng và luôn Hoàn tác (Ctrl+Z) được.\n\
                                 • Minh bạch dữ liệu: Bấm biểu tượng Con mắt ở thanh trên khung chat để xem đúng nội dung sắp gửi cho AI.",
                            )
                            .size(9.0)
                            .color(t.text_dim),
                        )
                        .wrap(),
                    );
                });

            ui.separator();
            ui.allocate_ui_with_layout(egui::vec2(ui.available_width(), 30.0), egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.add_sized([80.0, 30.0], egui::Button::new(tl!("Close")).corner_radius(8)).clicked() {
                    close = true;
                }
                // Opened from the settings, the guide leads back to them rather than opening them anew.
                let label = if app.assistant.chat.settings { tl!("Back to AI settings") } else { tl!("Open AI settings") };
                if ui
                    .add_sized([130.0, 30.0], egui::Button::new(RichText::new(label).color(t.accent_text)).fill(t.accent).corner_radius(8))
                    .clicked()
                {
                    open_settings = true;
                    close = true;
                }
            });
        });

    if let Some(text) = fill_prompt {
        app.assistant.chat.input = text.to_owned();
    }
    close |= ctx.input(|input| input.key_pressed(egui::Key::Escape));
    if close {
        app.assistant.chat.guide_open = false;
    }
    // Already open behind the guide: keep the draft and its original rather than restarting them.
    if open_settings && !app.assistant.chat.settings {
        app.assistant.chat.settings_original = Some(app.ui.ai.clone());
        app.assistant.chat.settings = true;
    }
}
