//! AI drafts run outside the UI thread and are reviewed before changing the captured document.
use crate::SlideApp;
use craft::ui::contract::Bind;
use craft::ui::dialog::DialogHost;
use craft::ui::patterns::form_dialogs::{DialogFields, FieldValue, HostedParamDialog, Param, ParamDialog, ParamKind, ParamLayout, ParamResult};
use deckcraft_engine::cmd::assistant::{self, Config};
use egui::Context;
use serde_json::{Value, json};

mod chat;
mod credentials;

pub(crate) fn open_chat_prompt(app: &mut SlideApp, prompt: &str) {
    chat::open_with_prompt(app, prompt);
}

pub(crate) fn editing_chat_message(app: &SlideApp, ctx: &egui::Context) -> bool {
    chat::editing_message(app, ctx)
}

pub(crate) fn attach_report(app: &mut SlideApp, name: String, text: String) {
    chat::attach_report(app, name, text);
}

pub(crate) fn set_chat_error(app: &mut SlideApp, error: String) {
    chat::set_error(app, error);
}

#[derive(Default)]
pub(crate) struct State {
    chat: chat::State,
    pending: Option<Pending>,
}
struct Pending {
    receiver: std::sync::mpsc::Receiver<Result<String, String>>,
    anchor: Value,
    task: String,
}

fn anchor(app: &SlideApp) -> Value {
    app.session
        .active()
        .map(|st| {
            json!({"uid":st.uid, "revision":st.revision,
        "slide":st.current_slide().map(|slide|slide.id), "shape":st.selection.shapes.first()})
        })
        .unwrap_or(Value::Null)
}

pub(crate) fn open(app: &SlideApp, ctx: &Context, params: &Value) -> HostedParamDialog {
    let preset = Config::gemini();
    let config = if params["provider"] == "gemini" { &preset } else { &app.ui.ai };
    let mut fields = DialogFields::from_pairs([
        ("provider", config.provider.clone()),
        ("endpoint", config.endpoint.clone()),
        ("model", config.model.clone()),
        ("keyEnv", config.key_env.clone()),
        ("task", params["task"].as_str().unwrap_or("notes").into()),
        ("language", params["language"].as_str().unwrap_or("vi").into()),
    ]);
    fields.set("anchor", FieldValue::Json(anchor(app)));
    if let Some(input) = params["input"].as_str() {
        fields.set("input", input);
    }
    HostedParamDialog::new(ctx, "assistant", fields, move |fields| {
        let help = Param::custom("help", "", |ui, _, _| {
            ui.set_max_width(460.0);
            ui.add(
                egui::Label::new(tl!(
                    "AI creates a draft for review. Ollama runs locally; external APIs require permission. Object descriptions use metadata unless you include a slide image; that needs a vision model."
                ))
                .wrap(),
            )
        })
        .full_width();
        ParamDialog::new("assistant",tl!("AI Assistant"),vec![
            help,
            Param::new("task",tl!("Task"),ParamKind::radio(vec![("deck".into(),tl!("Create slides").into()),("notes".into(),tl!("Speaker notes").into()),("translate".into(),tl!("Translate selected text").into()),("proofread".into(),tl!("Vietnamese proofreading").into()),("layout".into(),tl!("Suggest layout").into()),("altText".into(),tl!("Suggest object description").into())],Some("notes".into()))),
            Param::new("provider",tl!("Provider"),ParamKind::radio(vec![("ollama".into(),"Ollama".into()),("gemini".into(),"Gemini".into()),("openai".into(),tl!("OpenAI-compatible API").into())],Some("ollama".into()))),
            Param::new("endpoint",tl!("Provider URL"),ParamKind::text("")),
            Param::new("model",tl!("Model"),ParamKind::text("")),
            Param::new("keyEnv",tl!("API key environment variable"),ParamKind::text("")),
            Param::new("language",tl!("Target language"),ParamKind::text("vi")),
            Param::new("input",tl!("Outline, report or instructions"),ParamKind::text("")).multiline(5).full_width(),
            Param::new("reportPath",tl!("Report file (DOCX, TXT or MD; optional)"),ParamKind::text("")),
            Param::new("includeImage",tl!("Include the entire slide image for object description (vision model required)"),ParamKind::bool(false)),
            Param::new("allowExternal",tl!("Allow sending this content to the configured external API"),ParamKind::bool(false)),
        ]).values(Bind::bound(fields)).layout(ParamLayout::Document).ok_label(tl!("Generate draft").into())
    })
}

pub(crate) fn finish(app: &mut SlideApp, result: &ParamResult, _: &mut DialogHost) -> Result<(), String> {
    if app.assistant.pending.is_some() || chat::is_busy(app) {
        return Err("An AI request is still running".into());
    }
    let fields = &result.fields;
    if !matches!(fields.get("anchor"),Some(FieldValue::Json(value)) if value == &anchor(app)) {
        return Err("The document changed. Reopen the AI dialog".into());
    }
    let task = fields.text("task").unwrap_or("notes").to_owned();
    let mut config = Config {
        provider: fields.text("provider").unwrap_or("ollama").into(),
        endpoint: fields.text("endpoint").unwrap_or("").into(),
        model: fields.text("model").unwrap_or("").into(),
        key_env: fields.text("keyEnv").unwrap_or("VIETSLIDE_AI_KEY").into(),
    };
    if config.provider == "gemini" {
        let preset = Config::gemini();
        if config.endpoint == Config::default().endpoint {
            config.endpoint = preset.endpoint;
        }
        if config.model.starts_with("qwen") {
            config.model = preset.model;
        }
        if config.key_env == "VIETSLIDE_AI_KEY" {
            config.key_env = preset.key_env;
        }
    }
    app.ui.ai = config.clone();
    let mut input = fields.text("input").unwrap_or("").to_owned();
    if let Some(path) = fields.text("reportPath").filter(|path| !path.trim().is_empty()) {
        if task != "deck" {
            return Err("Report import is available for slide generation only".into());
        }
        let report = app.run("ai.reportText", json!({"path":path}))?;
        input.push('\n');
        input.push_str(report["text"].as_str().unwrap_or(""));
        // Review imported text before sending it to any provider.
        app.open_dialog("assistant", json!({"task":"deck","input":input}));
        return Ok(());
    }
    let context = app.run("ai.context", json!({"task":task,"input":input,"language":fields.text("language").unwrap_or("vi"),"includeImage":fields.bool("includeImage").unwrap_or(false)}))?;
    let allow = fields.bool("allowExternal").unwrap_or(false);
    let (sender, receiver) = std::sync::mpsc::channel();
    let target = anchor(app);
    std::thread::Builder::new()
        .name("vietslide-ai".into())
        .spawn(move || {
            let _ = sender.send(assistant::generate(&config, &context, allow));
        })
        .map_err(|_| "Could not start the AI worker")?;
    app.assistant.pending = Some(Pending { receiver, anchor: target, task });
    app.set_status(tl!("Generating AI draft…"));
    Ok(())
}

pub(crate) fn poll(app: &mut SlideApp, ctx: &Context) {
    chat::poll(app, ctx);
    let Some(pending) = &app.assistant.pending else { return };
    match pending.receiver.try_recv() {
        Ok(result) => {
            let Some(pending) = app.assistant.pending.take() else { return };
            match result {
                Ok(draft) => {
                    app.set_status(tl!("AI draft ready for review"));
                    app.open_dialog("aiReview", json!({"draft":draft,"anchor":pending.anchor,"task":pending.task}));
                }
                Err(error) => app.set_status(error),
            }
        }
        Err(std::sync::mpsc::TryRecvError::Empty) => ctx.request_repaint_after(std::time::Duration::from_millis(100)),
        Err(_) => {
            app.assistant.pending = None;
            app.set_status(tl!("AI worker stopped without a result"));
        }
    }
}

pub(crate) fn review(_: &SlideApp, ctx: &Context, params: &Value) -> HostedParamDialog {
    let mut fields = DialogFields::from_pairs([
        ("draft", params["draft"].as_str().unwrap_or("").to_owned()),
        ("task", params["task"].as_str().unwrap_or("").to_owned()),
    ]);
    fields.set("anchor", FieldValue::Json(params["anchor"].clone()));
    HostedParamDialog::new(ctx, "aiReview", fields, move |fields| {
        ParamDialog::new(
            "aiReview",
            tl!("Review AI draft"),
            vec![
                Param::read_only_text(
                    "notice",
                    "",
                    tl!("Check accuracy before applying. Changes are undoable; translation replaces text and may simplify formatting."),
                )
                .full_width(),
                Param::new("draft", tl!("Draft"), ParamKind::text("")).multiline(14).full_width(),
            ],
        )
        .values(Bind::bound(fields))
        .layout(ParamLayout::Document)
        .ok_label(tl!("Apply").into())
    })
}

pub(crate) fn apply(app: &mut SlideApp, result: &ParamResult, _: &mut DialogHost) -> Result<(), String> {
    let Some(FieldValue::Json(captured)) = result.fields.get("anchor") else { return Err("Missing draft target".into()) };
    // Selection changes are safe; a different document, revision or slide is not.
    let current = anchor(app);
    if ["uid", "revision", "slide"].iter().any(|key| captured[*key] != current[*key]) {
        return Err("The document changed while AI was working. Generate a fresh draft".into());
    }
    app.run(
        "ai.apply",
        json!({"task":result.fields.text("task").unwrap_or(""),"draft":result.fields.text("draft").unwrap_or(""),"shape":captured["shape"]}),
    )
    .map(|_| ())
}

/// Right-hand Copilot-style AI Assistant drawer (`view.pane {"pane": "assistant"}`).
pub(crate) fn show_pane(app: &mut SlideApp, ui: &mut egui::Ui) {
    chat::show(app, ui);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_reviewed_draft_cannot_overwrite_notes_edited_while_waiting() {
        let mut h = crate::test_harness::harness(deckcraft_engine::Session::with_new(), crate::Services::default());
        h.run_steps(2);
        let target = anchor(h.state());
        h.state_mut().open_dialog("aiReview", json!({"task":"notes","draft":"Old AI draft","anchor":target}));
        h.run_steps(2);
        h.state_mut().run("slide.notes", json!({"text":"New human notes"})).unwrap();
        let ctx = h.ctx.clone();
        crate::dialogs::control(h.state_mut(), &ctx, "ui.dialog.confirm", &json!({"dialog":"top"})).unwrap().unwrap();
        h.run_steps(3);
        assert_eq!(h.state().session.doc().unwrap().current_slide().unwrap().notes_text(), "New human notes");
        assert!(crate::dialogs::modal_open(&ctx));
    }
}
