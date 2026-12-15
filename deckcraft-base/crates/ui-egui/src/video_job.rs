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
            self.set_status(message);
        }
    }
}
pub(crate) fn controls(app: &mut SlideApp, ui: &mut egui::Ui) {
    let status = app.video_job.backend.as_ref().map(|b| b.status()).unwrap_or_default();
    if status["running"] == true {
        if status["screen"] == true {
            ui.add(egui::Label::new(status["message"].as_str().unwrap_or(tl!("Screen recording"))).truncate());
        } else {
            ui.add(egui::ProgressBar::new(status["progress"].as_f64().unwrap_or(0.0) as f32).desired_width(100.0).show_percentage());
        }
        if status["screen"] == true && ui.button(tl!("Finish screen recording")).clicked() {
            let _ = app.run("app.video.stop", json!({}));
        }
        if ui.button(tl!("Cancel export")).clicked() {
            let _ = app.run("app.video.cancel", json!({}));
        }
    } else {
        if ui.add_enabled(app.video_job.backend.is_some(), egui::Button::new(tl!("Export MP4"))).clicked() {
            let _ = app.run("file.exportVideo", json!({}));
        }
        if ui.add_enabled(app.video_job.backend.is_some(), egui::Button::new(tl!("Record screen"))).clicked() {
            let _ = app.run("app.screen.start", json!({"consent":true}));
        }
        if let Some(message) = status["message"].as_str() {
            ui.add(egui::Label::new(message).truncate()).on_hover_text(message);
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
