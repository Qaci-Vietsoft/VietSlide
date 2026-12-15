//! One-click AI setup: find the AI command-line tools the user already signed in to (Codex, Claude
//! Code, Gemini CLI) and answer through the first one, with no API key or bridge to configure.
use super::{RichText, SlideApp};
use deckcraft_engine::cmd::ai_chat::cli::{self, Agent, Status};
use deckcraft_engine::cmd::assistant::Config;
use std::sync::mpsc;

#[derive(Default)]
pub(super) struct State {
    /// The last scan; `None` until one finishes.
    found: Option<Vec<Status>>,
    /// A scan in flight, and whether to connect to the first signed-in agent when it ends.
    scanning: Option<(mpsc::Receiver<Vec<Status>>, bool)>,
}

pub(super) fn is_agent(config: &Config) -> bool {
    Agent::from_provider(&config.provider).is_some()
}

/// The provider as people know it: "Codex" rather than "codex-cli".
pub(super) fn display_name(config: &Config) -> String {
    match Agent::from_provider(&config.provider) {
        Some(agent) if config.model.is_empty() => agent.name().to_owned(),
        Some(agent) => format!("{} · {}", agent.name(), config.model),
        None => format!("{} · {}", config.provider, config.model),
    }
}

/// Saves the model a command-line agent answered with, so the next run asks it first instead of
/// retrying models the account refuses.
pub(super) fn remember_model(app: &mut SlideApp) {
    let Some(agent) = Agent::from_provider(&app.ui.ai.provider) else { return };
    if let Some(model) = cli::working_model(agent)
        && model != app.ui.ai.model
    {
        app.ui.ai.model = model;
        app.assistant.chat.connection_identity = super::credentials::identity(&app.ui.ai);
    }
}

/// Scans for agents off the UI thread; with `connect`, uses the first signed-in one when done.
pub(super) fn scan(app: &mut SlideApp, ctx: &egui::Context, connect: bool) {
    if app.assistant.chat.agents.scanning.is_some() {
        return;
    }
    let (sender, receiver) = mpsc::channel();
    let ctx = ctx.clone();
    let started = std::thread::Builder::new().name("vietslide-ai-agents".into()).spawn(move || {
        let _ = sender.send(cli::detect());
        ctx.request_repaint();
    });
    match started {
        Ok(_) => {
            app.assistant.chat.agents.scanning = Some((receiver, connect));
            app.assistant.chat.error = None;
            app.set_status(tl!("Looking for signed-in AI tools…"));
        }
        Err(_) => app.assistant.chat.error = Some(tl!("Could not start the AI worker").into()),
    }
}

pub(super) fn scanning(app: &SlideApp) -> bool {
    app.assistant.chat.agents.scanning.is_some()
}

pub(super) fn poll(app: &mut SlideApp, ctx: &egui::Context) {
    let Some((receiver, connect)) = &app.assistant.chat.agents.scanning else { return };
    let connect = *connect;
    let found = match receiver.try_recv() {
        Ok(found) => found,
        Err(mpsc::TryRecvError::Empty) => {
            ctx.request_repaint_after(std::time::Duration::from_millis(150));
            return;
        }
        Err(mpsc::TryRecvError::Disconnected) => Vec::new(),
    };
    app.assistant.chat.agents.scanning = None;
    app.assistant.chat.agents.found = Some(found.clone());
    if !connect {
        app.set_status(tl!("AI tools checked"));
        return;
    }
    // A tool known to be signed in first; otherwise one whose sign-in can only be learned by asking.
    let pick = found
        .iter()
        .find(|status| status.installed && status.signed_in == Some(true))
        .or_else(|| found.iter().find(|status| status.installed && status.signed_in.is_none()));
    match pick {
        Some(status) => use_agent(app, ctx, status),
        None => {
            // Nothing to use yet: the settings list says what to install or sign in to.
            app.assistant.chat.settings_original = Some(app.ui.ai.clone());
            app.assistant.chat.settings = true;
            app.set_status(tl!("No signed-in AI tool found. Sign in to Codex, Claude Code or Gemini CLI."));
        }
    }
}

/// Answers through `status`'s agent from now on, and checks the connection with a short request.
fn use_agent(app: &mut SlideApp, ctx: &egui::Context, status: &Status) {
    app.ui.ai = Config { provider: status.provider.into(), endpoint: String::new(), model: String::new(), key_env: String::new() };
    app.assistant.chat.settings_original = None;
    app.assistant.chat.error = None;
    app.set_status(crate::i18n::fmt(tl!("Connected to {name}. Checking the connection…"), &[("name", status.name)]));
    super::send(app, ctx, true, None);
}

/// The one-click card shown before the first conversation.
pub(super) fn setup_card(app: &mut SlideApp, ui: &mut egui::Ui, t: &crate::theme::Tokens) {
    let ctx = ui.ctx().clone();
    egui::Frame::new().fill(t.card).stroke(egui::Stroke::new(1.0, t.card_border)).corner_radius(8).inner_margin(egui::Margin::symmetric(10, 9)).show(
        ui,
        |ui| {
            ui.set_width(ui.available_width());
            // A saved model is written only after the agent has answered, so it counts as connected on the next run too.
            let connected = is_agent(&app.ui.ai) && (app.assistant.chat.connection_ok || !app.ui.ai.model.is_empty());
            let title = if connected { tl!("AI is connected") } else { tl!("Connect AI in one click") };
            ui.label(RichText::new(title).font(crate::studio::bold(10.5)).color(t.text));
            ui.add_space(2.0);
            let detail = if connected {
                crate::i18n::fmt(tl!("Answers come from your {name} account."), &[("name", &display_name(&app.ui.ai))])
            } else {
                tl!("Uses the Codex, Claude Code or Gemini CLI account already signed in on this computer. No API key needed.").to_owned()
            };
            ui.add(egui::Label::new(RichText::new(detail).size(9.0).color(t.text_dim)).wrap());
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                let busy = scanning(app) || app.assistant.chat.pending.is_some();
                let label = if busy {
                    tl!("Connecting…")
                } else if connected {
                    tl!("Connect again")
                } else {
                    tl!("Set up automatically")
                };
                let primary = egui::Button::new(RichText::new(label).size(9.5).color(t.accent_text)).fill(t.accent).corner_radius(6);
                if ui.add_enabled(!busy, primary).clicked() {
                    scan(app, &ctx, true);
                }
                if busy {
                    ui.spinner();
                }
                let other = egui::Button::new(RichText::new(tl!("Other options")).size(9.5).color(t.text))
                    .fill(t.card)
                    .stroke(egui::Stroke::new(1.0, t.card_border))
                    .corner_radius(6);
                if ui.add(other).clicked() {
                    app.assistant.chat.settings_original = Some(app.ui.ai.clone());
                    app.assistant.chat.settings = true;
                    scan(app, &ctx, false);
                }
            });
        },
    );
}

/// The settings dialog's list of agents: what is installed and signed in, and the step each needs.
pub(super) fn section(app: &mut SlideApp, ui: &mut egui::Ui, t: &crate::theme::Tokens) {
    let ctx = ui.ctx().clone();
    ui.horizontal(|ui| {
        ui.label(RichText::new(tl!("Your AI accounts")).font(crate::studio::bold(11.0)));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if scanning(app) {
                ui.spinner();
            } else if ui.small_button(tl!("Check again")).clicked() {
                scan(app, &ctx, false);
            }
        });
    });
    ui.label(
        RichText::new(tl!("Your slides are sent to the account you choose. Nothing is changed until you apply a proposal."))
            .size(9.0)
            .color(t.text_dim),
    );
    let Some(found) = app.assistant.chat.agents.found.clone() else {
        if !scanning(app) {
            scan(app, &ctx, false);
        }
        return;
    };
    for status in &found {
        egui::Frame::new()
            .fill(t.chrome)
            .stroke(egui::Stroke::new(1.0, t.card_border))
            .corner_radius(8)
            .inner_margin(egui::Margin::symmetric(10, 7))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    let current = app.ui.ai.provider == status.provider;
                    ui.label(RichText::new(status.name).font(crate::studio::bold(10.5)));
                    let (state, color) = match (status.installed, status.signed_in) {
                        (false, _) => (tl!("Not installed"), t.text_dim),
                        (true, Some(true)) => (tl!("Signed in"), egui::Color32::from_rgb(22, 136, 74)),
                        (true, Some(false)) => (tl!("Not signed in"), egui::Color32::from_rgb(190, 110, 20)),
                        (true, None) => (tl!("Installed"), t.text_dim),
                    };
                    ui.label(RichText::new(if current { format!("{state} · {}", tl!("In use")) } else { state.to_owned() }).size(9.5).color(color));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if !status.installed {
                            if ui.small_button(tl!("How to install")).on_hover_text(cli::install_hint(status.agent)).clicked() {
                                ui.ctx().copy_text(cli::install_hint(status.agent).to_owned());
                                app.set_status(crate::i18n::fmt(
                                    tl!("Copied the install command: {command}"),
                                    &[("command", cli::install_hint(status.agent))],
                                ));
                            }
                        } else if status.signed_in == Some(true) || status.signed_in.is_none() {
                            if !current && ui.small_button(tl!("Use")).clicked() {
                                use_agent(app, &ctx, status);
                            }
                        } else if ui.small_button(tl!("Sign in")).clicked() {
                            match cli::open_login(status.agent) {
                                Ok(()) => app.set_status(tl!("Finish signing in in the window that opened, then press Check again.")),
                                Err(error) => app.set_status(error),
                            }
                        }
                    });
                });
            });
    }
}
