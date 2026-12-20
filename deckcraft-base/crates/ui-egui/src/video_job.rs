//! Native video jobs are supplied by the desktop host; unsupported hosts return an error.
use crate::{SlideApp, Value, json};
use deckcraft_engine::model::Presentation;
use std::sync::Arc;
pub trait Backend {
    fn start(&mut self, doc: Arc<Presentation>, params: &Value) -> Result<Value, String>;
    fn status(&self) -> Value;
    fn cancel(&mut self);
    fn stop(&mut self);
}
#[derive(Default)]
pub(crate) struct State {
    backend: Option<Box<dyn Backend>>,
    last_message: Option<String>,
}
impl SlideApp {
    pub(crate) fn video_available(&self) -> bool {
        self.video_job.backend.is_some()
    }
    pub fn set_video_backend(&mut self, backend: Box<dyn Backend>) {
        self.video_job.backend = Some(backend);
    }
    pub(crate) fn video_command(&mut self, id: &str, p: &Value) -> Result<Value, String> {
        if !p.is_object() {
            return Err("Video parameters must be an object".into());
        }
        if self.control_roots.is_some() {
            return Err("Native video jobs require local control".into());
        }
        match id {
            "file.exportVideo" | "app.screen.start" => {
                let doc = self.session.active().ok_or("No presentation is open")?.doc.clone();
                let backend = self.video_job.backend.as_mut().ok_or("Native video is unavailable on this platform")?;
                let mut p = p.clone();
                p["screen"] = json!(id == "app.screen.start");
                if id == "app.screen.start" {
                    p["screen"] = json!(true);
                    if p["consent"] != true {
                        return Err("Screen capture requires explicit local consent".into());
                    }
                }
                backend.start(doc, &p)
            }
            "app.video.cancel" => {
                self.video_job.backend.as_mut().ok_or("Video unavailable")?.cancel();
                Ok(json!({"cancelling":true}))
            }
            "app.video.stop" => {
                self.video_job.backend.as_mut().ok_or("Video unavailable")?.stop();
                Ok(json!({"stopping":true}))
            }
            "app.video.status" => Ok(self.video_job.backend.as_ref().map(|b| b.status()).unwrap_or_else(|| json!({"available":false}))),
            _ => Err("Unknown video command".into()),
        }
    }
    pub(crate) fn poll_video(&mut self, ctx: &egui::Context) {
        let status = self.video_job.backend.as_ref().map(|b| b.status()).unwrap_or_default();
        if status["running"] == true {
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
            self.video_job.last_message = None;
        } else if let Some(message) = status["message"].as_str()
            && self.video_job.last_message.as_deref() != Some(message)
        {
            self.video_job.last_message = Some(message.to_owned());
            // The host writes English on its worker thread; translate here, on the UI thread.
            self.set_status(crate::i18n::t_message(message));
        }
    }
}
/// The Record tab's MP4 export and screen capture controls, drawn as flat toolbar buttons.
pub(crate) fn controls(app: &mut SlideApp, ui: &mut egui::Ui, t: &crate::theme::Tokens) {
    use crate::icons::Icon;
    use crate::ribbon::flat_tool;
    let status = app.video_job.backend.as_ref().map(|b| b.status()).unwrap_or_default();
    let screen = status["screen"] == true;
    if status["running"] == true {
        if screen {
            ui.add(
                egui::Label::new(
                    egui::RichText::new(format!(
                        "● {}",
                        status["message"].as_str().map_or_else(|| tl!("Screen recording").to_owned(), crate::i18n::t_message)
                    ))
                    .color(egui::Color32::from_rgb(220, 38, 38))
                    .strong(),
                )
                .truncate(),
            );
            if flat_tool(ui, Some(Icon::Stop), tl!("Finish screen recording"), false, t).clicked() {
                let _ = app.run("app.video.stop", json!({}));
            }
        } else {
            ui.add(egui::ProgressBar::new(status["progress"].as_f64().unwrap_or(0.0) as f32).desired_width(110.0).show_percentage());
        }
        // A screen capture is stopped with the button above; cancelling discards it.
        let cancel = if screen { tl!("Discard recording") } else { tl!("Cancel export") };
        if flat_tool(ui, Some(Icon::Close), cancel, false, t).clicked() {
            let _ = app.run("app.video.cancel", json!({}));
        }
    } else {
        let available = app.video_job.backend.is_some();
        ui.add_enabled_ui(available, |ui| {
            if flat_tool(ui, Some(Icon::Video), tl!("Export MP4"), false, t).clicked() {
                let _ = app.run("file.exportVideo", json!({}));
            }
            if flat_tool(ui, Some(Icon::ScreenRecording), tl!("Record screen"), false, t)
                .on_hover_text(tl!("Choose a window to record. Screen capture has no audio."))
                .clicked()
            {
                let _ = app.run("app.screen.start", json!({"consent":true}));
            }
        });
        if let Some(message) = status["message"].as_str() {
            let message = crate::i18n::t_message(message);
            ui.add(egui::Label::new(egui::RichText::new(message.as_str()).color(t.text_dim)).truncate()).on_hover_text(message);
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;
    struct Fake {
        state: Value,
    }
    impl Backend for Fake {
        fn start(&mut self, _: Arc<Presentation>, _: &Value) -> Result<Value, String> {
            self.state = json!({"running":true,"progress":0.25});
            Ok(self.state.clone())
        }
        fn status(&self) -> Value {
            self.state.clone()
        }
        fn cancel(&mut self) {
            self.state = json!({"running":false,"cancelled":true});
        }
        fn stop(&mut self) {
            self.state = json!({"running":false,"stopped":true});
        }
    }
    #[test]
    fn video_job_control_reports_real_backend_state_and_blocks_confined_capture() {
        let mut h = crate::test_harness::harness(crate::Session::with_new(), crate::Services::default());
        let app = h.state_mut();
        assert!(app.run("file.exportVideo", json!({"path":"never-created.mp4"})).is_err());
        app.set_video_backend(Box::new(Fake { state: json!({"running":false}) }));
        assert!(app.run("app.screen.start", json!({})).is_err());
        app.control_roots = Some(deckcraft_engine::file_access::AutomationRoots::none());
        assert!(app.run("app.screen.start", json!({"consent":true})).is_err());
        app.control_roots = None;
        app.run("file.exportVideo", json!({"path":"synthetic.mp4"})).unwrap();
        assert_eq!(app.run("app.video.status", json!({})).unwrap()["progress"], 0.25);
        app.run("app.video.cancel", json!({})).unwrap();
        assert_eq!(app.run("app.video.status", json!({})).unwrap()["cancelled"], true);
    }
}
