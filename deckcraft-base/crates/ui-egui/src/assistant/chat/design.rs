//! Design mode in the existing chat pane; only reviewed engine drafts can be applied.
use super::Scope;
#[cfg(not(target_arch = "wasm32"))]
use super::{Message, consent_for, credentials};
use crate::SlideApp;
use deckcraft_engine::slide_design::{RECIPES, THEMES};
use egui::TextureHandle;
use serde_json::{Value, json};
#[cfg(not(target_arch = "wasm32"))]
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
    mpsc,
};

pub(super) struct Review {
    uid: u64,
    revision: u64,
    preview: Value,
    evidence: Value,
    scope: Scope,
    page: usize,
    images: Vec<(String, TextureHandle)>,
    retained_reviewed: bool,
    viewer: Viewer,
}
#[derive(Default)]
struct Viewer {
    open: bool,
    stage: usize,
    first_focus: bool,
    return_to: Option<egui::Id>,
    restore_after: u64,
}
#[cfg(not(target_arch = "wasm32"))]
struct Pending {
    receiver: mpsc::Receiver<deckcraft_engine::cmd::ai_design::agent::Outcome>,
    cancel: Arc<AtomicBool>,
    uid: u64,
    revision: u64,
    generation: u64,
    context_id: String,
    consent: String,
    prompt: String,
    scope: Scope,
    reserved_calls: u8,
}
pub(super) struct State {
    pub enabled: bool,
    tokens: u32,
    repairs: u8,
    theme: usize,
    preferred_recipe: Option<usize>,
    #[cfg(not(target_arch = "wasm32"))]
    pending: Option<Pending>,
    pub review: Option<Review>,
    calls_used: u32,
}
impl Default for State {
    fn default() -> Self {
        Self {
            enabled: false,
            tokens: 2048,
            repairs: 0,
            theme: 0,
            preferred_recipe: None,
            #[cfg(not(target_arch = "wasm32"))]
            pending: None,
            review: None,
            calls_used: 0,
        }
    }
}
pub(super) fn consent_options(app: &SlideApp) -> Value {
    let state = &app.assistant.chat.design;
    if state.enabled {
        json!({"design":true,"tokens":state.tokens,"repairs":state.repairs,"theme":state.theme,"preferredRecipe":state.preferred_recipe})
    } else {
        Value::Null
    }
}
pub(super) fn busy(app: &SlideApp) -> bool {
    #[cfg(not(target_arch = "wasm32"))]
    {
        app.assistant.chat.design.pending.is_some()
    }
    #[cfg(target_arch = "wasm32")]
    {
        let _ = app;
        false
    }
}
pub(super) fn stop(app: &SlideApp) {
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(pending) = &app.assistant.chat.design.pending {
        pending.cancel.store(true, Ordering::Relaxed);
    }
    #[cfg(target_arch = "wasm32")]
    let _ = app;
}
pub(super) fn prefer(app: &mut SlideApp, recipe: &str, theme: &str) {
    let (Some(recipe), Some(theme)) = (RECIPES.iter().position(|r| r.id == recipe), THEMES.iter().position(|t| t.id == theme)) else {
        return;
    };
    let state = &mut app.assistant.chat.design;
    state.enabled = true;
    state.theme = theme;
    state.preferred_recipe = Some(recipe);
    if app.assistant.chat.input.trim().is_empty() {
        app.assistant.chat.input = tl!("Design this slide using the selected layout").into();
    }
    app.set_status(tl!("Layout selected for AI. Review the request and press Send."));
}
/// Requests about look, layout or new pages go to the design agent; the rest stay in chat.
pub(super) fn wants_design(prompt: &str) -> bool {
    let text = prompt.to_lowercase();
    [
        "thiết kế",
        "thiet ke",
        "design",
        "bố cục",
        "bo cuc",
        "layout",
        "đẹp",
        "trình bày lại",
        "giao diện",
        "phong cách",
        "màu sắc",
        "theme",
        "redesign",
        "tạo slide",
        "tạo trang",
        "tạo các trang",
        "thêm slide",
        "thêm trang",
        "làm slide",
        "slide mới",
        "trang mới",
        "chia thành",
        "tách thành",
        "sắp xếp lại",
        "trang bìa",
    ]
    .iter()
    .any(|word| text.contains(word))
}

pub(super) fn mentions_deck(prompt: &str) -> bool {
    let text = prompt.to_lowercase();
    ["cả bài", "toàn bộ", "tất cả slide", "tất cả các slide", "tất cả trang", "cả bộ", "whole deck", "whole presentation", "all slides"]
        .iter()
        .any(|word| text.contains(word))
}

pub(super) fn mentions_notes(prompt: &str) -> bool {
    let text = prompt.to_lowercase();
    ["ghi chú", "ghi chu", "diễn giả", "speaker notes", "lời thoại", "kịch bản nói"].iter().any(|word| text.contains(word))
}

pub(super) fn send(app: &mut SlideApp, ctx: &egui::Context) {
    #[cfg(target_arch = "wasm32")]
    {
        let _ = ctx;
        app.assistant.chat.error = Some(tl!("Agent connections are not supported in the browser yet").into());
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        if busy(app) || app.assistant.chat.pending.is_some() || app.assistant.pending.is_some() || app.assistant.chat.input.trim().is_empty() {
            return;
        }
        let config = app.ui.ai.clone();
        let allow = app.assistant.chat.allow && app.assistant.chat.consent == consent_for(app);
        if let Err(error) = deckcraft_engine::cmd::assistant::validate_config(&config, allow) {
            app.assistant.chat.error = Some(error);
            return;
        }
        let scope = app.assistant.chat.scope;
        let notes = app.assistant.chat.notes;
        let context = match app.run("ai.designContext", json!({"scope":scope,"notes":notes})) {
            Ok(v) => v,
            Err(e) => {
                app.assistant.chat.error = Some(e);
                return;
            }
        };
        let id = context["contextId"].as_str().unwrap_or("").to_owned();
        let job = match deckcraft_engine::cmd::ai_design::agent::Job::capture(&app.session, &id) {
            Ok(v) => v,
            Err(e) => {
                app.assistant.chat.error = Some(e.to_string());
                return;
            }
        };
        let Some(st) = app.session.active() else { return };
        let (uid, revision) = (st.uid, st.revision);
        discard(app);
        let prompt = std::mem::take(&mut app.assistant.chat.input);
        let state = &app.assistant.chat.design;
        let request = if let Some(recipe) = state.preferred_recipe.and_then(|i| RECIPES.get(i)) {
            format!(
                "{prompt}\nPreferred catalog theme: {}. Preferred recipe: {} (version {}). Use when suitable; explain if content needs another layout or more pages. Do not assume previous chat proposals were applied.",
                THEMES[state.theme].id, recipe.id, recipe.version
            )
        } else {
            format!(
                "{prompt}\nChoose the recipe and catalog theme that best fit the content and audience. Do not assume previous chat proposals were applied."
            )
        };
        // Signed-in agents are not billed per call: give them room for a multi-page plan and one repair.
        let agent = super::agents::is_agent(&config);
        let options = deckcraft_engine::cmd::ai_design::agent::Options {
            output_tokens: if agent { 4096 } else { state.tokens },
            max_repairs: if agent { state.repairs.max(1) } else { state.repairs },
            // An agent that can see images looks at renders of its own draft once more.
            visual_review: deckcraft_engine::cmd::ai_chat::cli::Agent::from_provider(&config.provider)
                .is_some_and(deckcraft_engine::cmd::ai_chat::cli::sees_images),
        };
        let reserved_calls = 1 + options.max_repairs + u8::from(options.visual_review);
        let flag = Arc::new(AtomicBool::new(false));
        let cancel = flag.clone();
        let (tx, receiver) = mpsc::channel();
        let repaint = ctx.clone();
        let spawn = std::thread::Builder::new().name("vietslide-design-agent".into()).spawn(move || {
            let outcome = match credentials::load(&config) {
                Ok(key) => job.run(&config, &request, options, allow, key.as_deref(), &cancel),
                Err(error) => deckcraft_engine::cmd::ai_design::agent::Outcome { calls_used: 0, result: Err(error) },
            };
            let _ = tx.send(outcome);
            repaint.request_repaint();
        });
        match spawn {
            Ok(_) => {
                app.assistant.chat.design.pending = Some(Pending {
                    receiver,
                    cancel: flag,
                    uid,
                    revision,
                    generation: app.assistant.chat.generation,
                    context_id: id,
                    consent: consent_for(app),
                    prompt: prompt.clone(),
                    scope,
                    reserved_calls,
                });
                let conversation = app.assistant.chat.conversations.entry(uid).or_default();
                conversation.proposal = None;
                conversation.messages.push(Message { role: "user".into(), content: prompt });
                if conversation.messages.len() > 40 {
                    conversation.messages.drain(..conversation.messages.len() - 40);
                }
                app.assistant.chat.error = None;
                app.set_status(tl!("Preparing a design draft"));
            }
            Err(_) => {
                app.assistant.chat.input = prompt;
                app.assistant.chat.error = Some(tl!("Could not start the AI worker").into());
            }
        }
    }
}
pub(super) fn poll(app: &mut SlideApp, ctx: &egui::Context) {
    #[cfg(target_arch = "wasm32")]
    let _ = (app, ctx);
    #[cfg(not(target_arch = "wasm32"))]
    {
        let Some(pending) = &app.assistant.chat.design.pending else { return };
        if app.session.active().is_none_or(|s| s.uid != pending.uid || s.revision != pending.revision)
            || pending.consent != consent_for(app)
            || pending.generation != app.assistant.chat.generation
        {
            pending.cancel.store(true, Ordering::Relaxed);
        }
        let outcome = match pending.receiver.try_recv() {
            Ok(v) => v,
            Err(mpsc::TryRecvError::Empty) => {
                ctx.request_repaint_after(std::time::Duration::from_millis(100));
                return;
            }
            Err(_) => deckcraft_engine::cmd::ai_design::agent::Outcome {
                calls_used: pending.reserved_calls,
                result: Err(tl!("AI worker stopped; the reserved call budget was counted conservatively.").into()),
            },
        };
        let Some(pending) = app.assistant.chat.design.pending.take() else { return };
        app.assistant.chat.design.calls_used += u32::from(outcome.calls_used);
        if pending.cancel.load(Ordering::Relaxed) {
            app.assistant.chat.error = Some(tl!("Design stopped or became stale. Generate a fresh proposal.").into());
            return;
        }
        let result = outcome.result.and_then(|answer| {
            app.assistant
                .chat
                .conversations
                .entry(pending.uid)
                .or_default()
                .messages
                .push(Message { role: "assistant".into(), content: answer.text });
            if let Some(plan) = answer.plan {
                let preview = app.run("ai.designPreview", json!({"contextId":pending.context_id,"plan":plan}))?;
                let evidence = app.run("ai.designCheck", json!({"draftId":preview["draftId"]}))?;
                app.assistant.chat.design.review = Some(Review {
                    uid: pending.uid,
                    revision: pending.revision,
                    preview,
                    evidence,
                    scope: pending.scope,
                    page: 0,
                    images: vec![],
                    retained_reviewed: false,
                    viewer: Viewer::default(),
                });
            }
            Ok(())
        });
        match result {
            Ok(()) => app.set_status(tl!("Design proposal ready for review")),
            Err(error) => {
                if app.assistant.chat.input.is_empty() {
                    app.assistant.chat.input = pending.prompt;
                }
                app.assistant.chat.error = Some(error.clone());
                app.set_status(&error);
            }
        }
    }
}
pub(super) fn discard(app: &mut SlideApp) {
    if let Some(review) = app.assistant.chat.design.review.take() {
        let _ = app.run("ai.designCancel", json!({"draftId":review.preview["draftId"]}));
    }
}
fn blocked(evidence: &Value) -> bool {
    evidence["reports"].as_array().into_iter().flatten().any(|p| {
        p["overflow"].as_array().is_some_and(|v| !v.is_empty())
            || p["glyphs"].as_array().is_some_and(|v| !v.is_empty())
            || p["evidence"]["outsideCanvas"].as_array().is_some_and(|v| !v.is_empty())
    })
}
pub(super) fn review(app: &mut SlideApp, ui: &mut egui::Ui) {
    let Some(mut review) = app.assistant.chat.design.review.take() else { return };
    if app.session.active().is_none_or(|s| s.uid != review.uid || s.revision != review.revision) {
        app.assistant.chat.error = Some(tl!("Design stopped or became stale. Generate a fresh proposal.").into());
        return;
    }
    let t = super::chat_tokens(app.ui.brightness);
    let mut apply = false;
    let mut discard = false;
    let mut render_ok = true;
    crate::theme::studio_card(&t).show(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.strong(tl!("Design draft — not applied"));
            if review.scope != Scope::Selection {
                let button = ui.button(tl!("Enlarge preview"));
                if button.clicked() {
                    review.viewer = Viewer { open: true, stage: 1, first_focus: true, return_to: Some(button.id), restore_after: 0 };
                }
            }
        });
        let summary = review.preview["summary"].as_str().unwrap_or("");
        ui.add(egui::Label::new(summary).truncate()).on_hover_text(summary);
        let pages: Vec<_> = review.preview["slideIds"].as_array().into_iter().flatten().cloned().collect();
        ui.horizontal(|ui| {
            if ui.add_enabled(review.page > 0, egui::Button::new(tl!("Previous slide preview"))).clicked() {
                review.page -= 1;
                review.images.clear();
            }
            ui.label(format!("{} / {}", review.page + 1, pages.len()));
            if ui.add_enabled(review.page + 1 < pages.len(), egui::Button::new(tl!("Next slide preview"))).clicked() {
                review.page += 1;
                review.images.clear();
            }
        });
        if review.scope == Scope::Selection {
            ui.label(tl!("Selected objects only: no full-slide image is shown or sent."));
        } else if let Some(page) = pages.get(review.page) {
            ui.columns(2, |columns| {
                for (index, (stage, label)) in [("before", tl!("Before")), ("after", tl!("After (proposal)"))].into_iter().enumerate() {
                    let ui = &mut columns[index];
                    ui.label(label);
                    match image(app, ui.ctx(), &mut review, page, stage, 640) {
                        Ok(Some(texture)) => {
                            let size = texture.size_vec2();
                            let width = ui.available_width().min(640.);
                            let response = ui.add(egui::Image::new((texture.id(), egui::vec2(width, width * size.y / size.x))));
                            ui.ctx().accesskit_node_builder(response.id, |node| node.set_label(label));
                        }
                        Ok(None) => {
                            ui.label(tl!("New slide: no previous image"));
                        }
                        Err(error) => {
                            ui.label(error);
                            render_ok = false;
                        }
                    }
                }
            });
        }
        ui.collapsing(tl!("Layout check and locations"), |ui| {
            ui.label(tl!("Overlaps are review candidates; backgrounds and labels may overlap intentionally."));
            for page in review.evidence["reports"].as_array().into_iter().flatten() {
                ui.label(format!("{} {}", tl!("Slide ID"), page["slideId"]));
                for (key, label) in [("overflow", tl!("Text overflow")), ("glyphs", tl!("Missing glyphs"))] {
                    for issue in page[key].as_array().into_iter().flatten() {
                        ui.label(format!("{} · {} {} · {}: {}", label, tl!("Object"), issue["shapeId"], tl!("Bounds"), issue["bounds"]));
                    }
                }
                if page["evidence"]["outsideCanvas"].as_array().is_some_and(|a| !a.is_empty()) {
                    ui.label(format!("{}: {}", tl!("Outside slide"), page["evidence"]["outsideCanvas"]));
                }
                ui.label(format!("{}: {}", tl!("Overlap candidates"), page["evidence"]["overlapCandidates"]));
            }
            ui.label(tl!("Try a wider layout or split the content into more slides. Original text and numbers are not automatically shortened."));
        });
        let issues = blocked(&review.evidence);
        let retained = review.preview["changes"].as_array().into_iter().flatten().any(|c| c["reviewRequired"] == true);
        if issues {
            ui.label(tl!("Fix overflow, missing glyphs or objects outside the slide before applying."));
        }
        if retained {
            ui.label(tl!("Unmapped content was retained. Review its placement before applying."));
            ui.checkbox(&mut review.retained_reviewed, tl!("I checked the retained content placement"));
        }
        ui.horizontal_wrapped(|ui| {
            apply = ui
                .add_enabled(!issues && render_ok && (!retained || review.retained_reviewed), egui::Button::new(tl!("Apply design proposal")))
                .clicked();
            discard = ui.button(tl!("Discard design draft")).clicked();
        });
    });
    viewer(app, ui.ctx(), &mut review, &t);
    if apply {
        match app.run("ai.designApply", json!({"draftId":review.preview["draftId"]})) {
            Ok(_) => {
                app.set_status(tl!("AI changes applied"));
                return;
            }
            Err(error) => app.assistant.chat.error = Some(error),
        }
    }
    if discard {
        let _ = app.run("ai.designCancel", json!({"draftId":review.preview["draftId"]}));
    } else {
        app.assistant.chat.design.review = Some(review);
    }
}
fn image(
    app: &mut SlideApp,
    ctx: &egui::Context,
    review: &mut Review,
    page: &Value,
    stage: &str,
    width: u32,
) -> Result<Option<TextureHandle>, String> {
    let key = format!("{page}:{stage}:{width}");
    if let Some((_, texture)) = review.images.iter().find(|(k, _)| k == &key) {
        return Ok(Some(texture.clone()));
    }
    let result = app.run("ai.designRender", json!({"draftId":review.preview["draftId"],"slideId":page,"stage":stage,"width":width}))?;
    if result["exists"] == false {
        return Ok(None);
    }
    let bytes = result["png"].as_str().and_then(deckcraft_engine::cmd::base64_decode).ok_or_else(|| tl!("Invalid preview image").to_owned())?;
    let decoded = deckcraft_render::decode_image(&bytes).ok_or_else(|| tl!("Invalid preview image").to_owned())?;
    let texture = ctx.load_texture(
        format!("design-review:{key}"),
        egui::ColorImage::from_rgba_unmultiplied([decoded.width() as usize, decoded.height() as usize], decoded.as_raw()),
        egui::TextureOptions::LINEAR,
    );
    if review.images.len() >= 4 {
        drop(review.images.remove(0));
    }
    review.images.push((key, texture.clone()));
    Ok(Some(texture))
}

fn viewer(app: &mut SlideApp, ctx: &egui::Context, review: &mut Review, t: &crate::theme::Tokens) {
    if !review.viewer.open {
        // Let the modal layer disappear before restoring focus to the pane behind it.
        if ctx.cumulative_frame_nr() >= review.viewer.restore_after
            && let Some(id) = review.viewer.return_to.take()
        {
            ctx.memory_mut(|memory| memory.request_focus(id));
        }
        return;
    }
    let page = review.preview["slideIds"][review.page].clone();
    let mut close = false;
    let width = (ctx.content_rect().width() - 80.).clamp(200., 1024.);
    let height = (ctx.content_rect().height() - 160.).max(80.);
    let id = egui::Id::unique(("design-large-preview", review.uid));
    let modal = egui::Modal::new(id)
        .area(egui::Modal::default_area(id).accessible_name(tl!("Design preview")))
        .frame(egui::Frame::new().fill(t.card).stroke(egui::Stroke::new(1., t.card_border)).corner_radius(10).inner_margin(14))
        .show(ctx, |ui| {
            crate::studio::window_style(ui, t.dark);
            ui.set_width(width);
            ui.horizontal(|ui| {
                ui.strong(tl!("Design preview"));
                let button = ui.button(tl!("Close design preview"));
                if review.viewer.first_focus {
                    button.request_focus();
                    review.viewer.first_focus = false;
                }
                close = button.clicked();
            });
            ui.horizontal(|ui| {
                ui.selectable_value(&mut review.viewer.stage, 0, tl!("Before"));
                ui.selectable_value(&mut review.viewer.stage, 1, tl!("After (proposal)"));
            });
            let (stage, label) = if review.viewer.stage == 0 { ("before", tl!("Before")) } else { ("after", tl!("After (proposal)")) };
            match image(app, ctx, review, &page, stage, 1280) {
                Ok(Some(texture)) => {
                    let source = texture.size_vec2();
                    let scale = (width / source.x).min(height / source.y);
                    let response = ui.add(egui::Image::new((texture.id(), source * scale)));
                    ctx.accesskit_node_builder(response.id, |node| node.set_label(label));
                }
                Ok(None) => {
                    ui.label(tl!("New slide: no previous image"));
                }
                Err(error) => {
                    ui.label(error);
                }
            }
        });
    if close || modal.should_close() {
        review.viewer.open = false;
        review.viewer.restore_after = ctx.cumulative_frame_nr().saturating_add(2);
    }
}

#[cfg(test)]
mod tests;
