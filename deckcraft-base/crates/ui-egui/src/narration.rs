//! Microphone capture is supplied by the native entry point. Documents only receive finished WAV data.
use crate::{SlideApp, Value, json};

/// Platform microphone adapter. Finish/cancel must release the input device.
pub trait Recorder {
    fn start(&mut self) -> Result<(), String>;
    /// Native adapters can set pause before opening the stream, avoiding a captured prefix.
    fn start_paused(&mut self, paused: bool) -> Result<(), String> {
        self.start()?;
        if paused {
            self.pause(true)?;
        }
        Ok(())
    }
    fn finish(&mut self) -> Result<Vec<u8>, String>;
    fn cancel(&mut self);
    fn failed(&self) -> bool;
    fn configure(&mut self, _device: Option<usize>) -> Result<(), String> {
        Ok(())
    }
    fn refresh_devices(&mut self) {}
    fn devices(&self) -> Vec<String> {
        Vec::new()
    }
    fn pause(&mut self, _paused: bool) -> Result<(), String> {
        Err("Pause is unavailable".into())
    }
    fn info(&self) -> Value {
        json!({"paused":false,"level":0.0,"seconds":0.0})
    }
    fn drafts(&self) -> Vec<String> {
        Vec::new()
    }
    fn recover(&mut self, _id: &str) -> Result<Vec<u8>, String> {
        Err("Recovery is unavailable".into())
    }
    fn committed(&mut self) {}
    fn preserve(&mut self) {
        self.cancel();
    }
}

#[derive(Default)]
pub(crate) struct State {
    recorder: Option<Box<dyn Recorder>>,
    target: Option<(u64, deckcraft_engine::model::SlideId)>,
    device: Option<usize>,
    multi: bool,
}

fn place(app: &SlideApp) -> Option<(u64, deckcraft_engine::model::SlideId)> {
    let doc = app.session.active()?;
    (doc.selection.target == deckcraft_engine::Target::Slides).then_some((doc.uid, doc.current_slide()?.id))
}

impl SlideApp {
    /// Install the native recorder without opening a microphone until explicit Start.
    pub fn set_narration_recorder(&mut self, recorder: Box<dyn Recorder>) {
        if let Some(previous) = &mut self.narration.recorder {
            previous.cancel();
        }
        self.narration.target = None;
        self.narration.recorder = Some(recorder);
    }

    pub(crate) fn narration_active(&self) -> bool {
        self.narration.target.is_some()
    }

    pub(crate) fn narration_command(&mut self, id: &str, p: &Value) -> Result<Value, String> {
        match id {
            "app.narration.start" => {
                if self.control_roots.is_some() || p.get("consent").and_then(Value::as_bool) != Some(true) {
                    return Err(tl!("Microphone recording requires explicit local consent").into());
                }
                if self.narration.target.is_some() {
                    return Err(tl!("A microphone recording is already active").into());
                }
                let target = place(self).ok_or(tl!("Select a slide before recording"))?;
                let recorder = self.narration.recorder.as_mut().ok_or(tl!("Microphone recording is unavailable on this platform"))?;
                let device = p.get("device").and_then(Value::as_u64).map(|n| n as usize).or(self.narration.device);
                recorder.configure(device)?;
                recorder.start()?;
                self.narration.multi = p.get("multiSlide").and_then(Value::as_bool).unwrap_or(false);
                self.narration.target = Some(target);
                Ok(json!({"recording": true}))
            }
            "app.narration.cancel" => {
                if let Some(recorder) = &mut self.narration.recorder {
                    recorder.cancel();
                }
                self.narration.target = None;
                Ok(json!({"recording": false, "discarded": true}))
            }
            "app.narration.stop" => {
                if self.control_roots.is_some() {
                    return Err(tl!("A confined agent cannot commit microphone audio").into());
                }
                let target = self.narration.target.take().ok_or(tl!("No microphone recording is active"))?;
                if place(self) != Some(target) {
                    if let Some(recorder) = &mut self.narration.recorder {
                        recorder.cancel();
                    }
                    return Err(tl!("The target slide changed; recording was discarded").into());
                }
                let bytes = self.narration.recorder.as_mut().ok_or(tl!("Recorder unavailable"))?.finish()?;
                let result = self.session
                    .execute(
                        "insert.audio",
                        &json!({"name":"narration.wav", "data":deckcraft_engine::cmd::base64_encode(&bytes), "autoplay":true, "hide":true, "narration":true,"timing":self.narration.multi}),
                    )
                    .map_err(|e| e.to_string());
                if result.is_ok()
                    && let Some(r) = &mut self.narration.recorder
                {
                    r.committed();
                }
                result
            }
            "app.narration.refresh" => {
                if let Some(r) = &mut self.narration.recorder {
                    r.refresh_devices();
                }
                Ok(json!({"refreshed":true}))
            }
            "app.narration.devices" => Ok(json!({"devices":self.narration.recorder.as_ref().map(|r|r.devices()).unwrap_or_default()})),
            "app.narration.pause" => {
                if self.control_roots.is_some() {
                    return Err(tl!("Microphone requires local control").into());
                }
                self.narration
                    .recorder
                    .as_mut()
                    .ok_or(tl!("Recorder unavailable"))?
                    .pause(p.get("paused").and_then(Value::as_bool).unwrap_or(true))?;
                Ok(json!({"info":self.narration.recorder.as_ref().map(|r|r.info())}))
            }
            "app.narration.drafts" => Ok(json!({"drafts":self.narration.recorder.as_ref().map(|r|r.drafts()).unwrap_or_default()})),
            "app.narration.recover" => {
                if self.control_roots.is_some() || self.narration.target.is_some() {
                    return Err(tl!("Stop recording and select a local slide first").into());
                }
                place(self).ok_or(tl!("Select a slide before recovery"))?;
                let bytes = self
                    .narration
                    .recorder
                    .as_mut()
                    .ok_or(tl!("Recorder unavailable"))?
                    .recover(p.get("id").and_then(Value::as_str).ok_or(tl!("Missing draft id"))?)?;
                let result = self.session
                    .execute(
                        "insert.audio",
                        &json!({"name":"recovered-narration.wav","data":deckcraft_engine::cmd::base64_encode(&bytes),"autoplay":true,"hide":true,"narration":true,"timing":self.narration.multi}),
                    )
                    .map_err(|e| e.to_string());
                if result.is_ok()
                    && let Some(r) = &mut self.narration.recorder
                {
                    r.committed();
                }
                result
            }
            "app.narration.status" => Ok(
                json!({"recording":self.narration.target.is_some(),"available":self.narration.recorder.is_some(),"info":self.narration.recorder.as_ref().map(|r|r.info())}),
            ),
            _ => Err(tl!("Unknown narration command").into()),
        }
    }

    pub(crate) fn poll_narration(&mut self, ctx: &egui::Context) {
        if let Some(target) = self.narration.target {
            let current = place(self);
            if self.narration.multi
                && current.is_some_and(|p| p.0 == target.0 && p != target)
                && !self.narration.recorder.as_ref().is_some_and(|r| r.failed())
            {
                let info = self.narration.recorder.as_ref().map(|r| r.info()).unwrap_or_default();
                let paused = info["paused"] == true;
                let empty_paused = paused && info["seconds"].as_f64() == Some(0.0);
                let result = if empty_paused {
                    self.narration.recorder.as_mut().ok_or_else(|| "Recorder unavailable".to_string()).and_then(|r| {
                        r.cancel();
                        r.start_paused(true)
                    })
                } else {
                    self.narration.recorder.as_mut().ok_or_else(||"Recorder unavailable".to_string()).and_then(|r|r.finish()).and_then(|bytes| {
                    let target = crate::FileTarget::Document { doc:target.0, place:crate::state::FilePlace::Slide(target.1) };
                    self.execute_on_target(&target,"Narration","insert.audio",&json!({"name":"narration.wav","data":deckcraft_engine::cmd::base64_encode(&bytes),"autoplay":true,"hide":true,"narration":true,"timing":self.narration.multi}))?;
                    let r = self.narration.recorder.as_mut().ok_or(tl!("Recorder unavailable"))?;
                    r.committed(); r.start_paused(paused)
                })
                };
                if let Err(e) = result {
                    if let Some(r) = &mut self.narration.recorder {
                        r.preserve();
                    }
                    self.narration.target = None;
                    self.set_status(e);
                } else {
                    self.narration.target = current;
                }
            } else if current != Some(target) || self.narration.recorder.as_ref().is_some_and(|r| r.failed()) {
                if let Some(r) = &mut self.narration.recorder {
                    r.preserve();
                }
                self.narration.target = None;
                self.set_status(tl!("Recording stopped without changing the slide: device error, size limit or target slide changed."));
            } else {
                ctx.request_repaint_after(std::time::Duration::from_millis(200));
            }
        }
    }
}

pub(crate) fn controls(app: &mut SlideApp, ui: &mut egui::Ui) {
    use craft::ui::buttons::Button;
    use craft::ui::contract::{Props as _, Show as _};
    if app.narration.target.is_some() {
        let info = app.narration.recorder.as_ref().map(|r| r.info()).unwrap_or_default();
        ui.label(format!("{} {:.0}s", tl!("Microphone recording in progress"), info["seconds"].as_f64().unwrap_or(0.0)));
        let paused = info["paused"].as_bool().unwrap_or(false);
        if Button::new(if paused { tl!("Resume recording") } else { tl!("Pause recording") }).show(ui).clicked() {
            let _ = app.run("app.narration.pause", json!({"paused":!paused}));
        }
        ui.add(egui::ProgressBar::new(info["level"].as_f64().unwrap_or(0.0) as f32).desired_width(55.0).text(tl!("Mic level")));
        if Button::new(tl!("Stop and insert audio")).show(ui).clicked() {
            let _ = app.run("app.narration.stop", json!({}));
        }
        if Button::new(tl!("Discard recording")).show(ui).clicked() {
            let _ = app.run("app.narration.cancel", json!({}));
        }
    } else {
        ui.menu_button(tl!("Microphone settings"), |ui| {
            if ui.button(tl!("Refresh microphones")).clicked() {
                let _ = app.run("app.narration.refresh", json!({}));
            }
            ui.checkbox(&mut app.narration.multi, tl!("Record across slides"));
            let devices = app.narration.recorder.as_ref().map(|r| r.devices()).unwrap_or_default();
            egui::ComboBox::from_id_salt("recording-device")
                .width(110.0)
                .selected_text(app.narration.device.and_then(|i| devices.get(i)).cloned().unwrap_or_else(|| tl!("Default microphone").to_string()))
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut app.narration.device, None, tl!("Default microphone"));
                    for (i, name) in devices.iter().enumerate() {
                        ui.selectable_value(&mut app.narration.device, Some(i), name);
                    }
                });
        });
        if Button::new(tl!("Record microphone")).enabled(app.narration.recorder.is_some()).show(ui).clicked() {
            let _ = app.run("app.narration.start", json!({"consent":true,"multiSlide":app.narration.multi}));
        }
        let drafts = app.narration.recorder.as_ref().map(|r| r.drafts()).unwrap_or_default();
        if !drafts.is_empty() {
            ui.menu_button(tl!("Recover recording"), |ui| {
                for id in drafts {
                    if ui.button(&id).clicked() {
                        let _ = app.run("app.narration.recover", json!({"id":id}));
                        ui.close();
                    }
                }
            });
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;
    use egui_kittest::kittest::Queryable;
    struct Fake {
        failed: bool,
        paused: bool,
        elapsed: f64,
    }
    impl Recorder for Fake {
        fn start(&mut self) -> Result<(), String> {
            self.paused = false;
            Ok(())
        }
        fn pause(&mut self, paused: bool) -> Result<(), String> {
            self.paused = paused;
            Ok(())
        }
        fn info(&self) -> Value {
            json!({"paused":self.paused,"seconds":self.elapsed,"level":0.0})
        }
        fn cancel(&mut self) {}
        fn failed(&self) -> bool {
            self.failed
        }
        fn finish(&mut self) -> Result<Vec<u8>, String> {
            let n = 3200u32;
            let mut bytes = b"RIFF".to_vec();
            bytes.extend_from_slice(&(36 + n).to_le_bytes());
            bytes.extend_from_slice(b"WAVEfmt ");
            bytes.extend_from_slice(&16u32.to_le_bytes());
            bytes.extend_from_slice(&1u16.to_le_bytes());
            bytes.extend_from_slice(&1u16.to_le_bytes());
            bytes.extend_from_slice(&16000u32.to_le_bytes());
            bytes.extend_from_slice(&32000u32.to_le_bytes());
            bytes.extend_from_slice(&2u16.to_le_bytes());
            bytes.extend_from_slice(&16u16.to_le_bytes());
            bytes.extend_from_slice(b"data");
            bytes.extend_from_slice(&n.to_le_bytes());
            bytes.resize(44 + n as usize, 0);
            Ok(bytes)
        }
    }

    #[test]
    fn narration_record_button_and_stop_insert_audio() {
        let mut h = crate::test_harness::harness(crate::Session::with_new(), crate::Services::default());
        h.state_mut().set_narration_recorder(Box::new(Fake { failed: false, paused: false, elapsed: 0.1 }));
        h.state_mut().run("view.tab", json!({"tab":"Record"})).unwrap();
        h.run_steps(3);
        h.get_by_role_and_label(egui::accesskit::Role::Button, "Record microphone").click();
        h.run_steps(3);
        assert!(h.state().narration_active());
        h.query_all_by_role_and_label(egui::accesskit::Role::Button, "Stop and insert audio").next().unwrap().click();
        h.run_steps(3);
        assert!(!h.state().narration_active());
        assert!(
            h.state()
                .session
                .active()
                .unwrap()
                .current_slide()
                .unwrap()
                .shapes
                .iter()
                .any(|s| matches!(s.kind, deckcraft_engine::model::ShapeKind::Media(_)))
        );
    }

    #[test]
    fn narration_consent_cancel_undo_and_pptx_roundtrip() {
        let mut h = crate::test_harness::harness(crate::Session::with_new(), crate::Services::default());
        let app = h.state_mut();
        app.set_narration_recorder(Box::new(Fake { failed: false, paused: false, elapsed: 0.1 }));
        let before = app.session.active().unwrap().doc.clone();
        assert!(app.run("app.narration.start", json!({})).is_err());
        app.run("app.narration.start", json!({"consent":true})).unwrap();
        app.control_roots = Some(deckcraft_engine::file_access::AutomationRoots::none());
        assert!(app.run("app.narration.stop", json!({})).is_err());
        assert!(app.narration_active());
        app.control_roots = None;
        app.run("app.narration.cancel", json!({})).unwrap();
        assert_eq!(app.session.active().unwrap().doc, before);
        app.run("app.narration.start", json!({"consent":true})).unwrap();
        app.run("app.narration.stop", json!({})).unwrap();
        let bytes = app.session.execute("file.saveBytes", &json!({"format":"pptx"})).unwrap();
        app.run("edit.undo", json!({})).unwrap();
        assert_eq!(app.session.active().unwrap().doc, before);
        app.session.execute("file.openBytes", &json!({"name":"narration.pptx","data":bytes["data"]})).unwrap();
        let shapes = &app.session.active().unwrap().current_slide().unwrap().shapes;
        assert!(
            shapes
                .iter()
                .any(|s| matches!(&s.kind, deckcraft_engine::model::ShapeKind::Media(m) if m.autoplay && m.hide_while_not_playing && m.narration))
        );
    }

    #[test]
    fn narration_target_change_and_device_error_never_insert_audio() {
        let mut h = crate::test_harness::harness(crate::Session::with_new(), crate::Services::default());
        let ctx = egui::Context::default();
        let app = h.state_mut();
        app.set_narration_recorder(Box::new(Fake { failed: false, paused: false, elapsed: 0.1 }));
        app.run("app.narration.start", json!({"consent":true})).unwrap();
        app.run("slide.new", json!({})).unwrap();
        let changed = app.session.active().unwrap().doc.clone();
        assert!(app.run("app.narration.stop", json!({})).is_err());
        assert_eq!(app.session.active().unwrap().doc, changed);
        app.set_narration_recorder(Box::new(Fake { failed: true, paused: false, elapsed: 0.1 }));
        app.run("app.narration.start", json!({"consent":true})).unwrap();
        app.poll_narration(&ctx);
        assert_eq!(app.run("app.narration.status", json!({})).unwrap()["recording"], false);
        assert_eq!(app.session.active().unwrap().doc, changed);
    }
    #[test]
    fn multi_slide_recording_keeps_segments_timings_and_one_undo_per_segment() {
        let mut h = crate::test_harness::harness(crate::Session::with_new(), crate::Services::default());
        let app = h.state_mut();
        app.set_narration_recorder(Box::new(Fake { failed: false, paused: false, elapsed: 0.1 }));
        app.run("app.narration.start", json!({"consent":true,"multiSlide":true})).unwrap();
        app.run("app.narration.pause", json!({"paused":true})).unwrap();
        app.run("slide.new", json!({})).unwrap();
        let before = app.session.active().unwrap().doc.clone();
        app.poll_narration(&egui::Context::default());
        assert!(app.narration_active());
        assert_eq!(app.session.active().unwrap().selection.slide, 1);
        assert_eq!(app.run("app.narration.status", json!({})).unwrap()["info"]["paused"], true);
        let doc = &app.session.active().unwrap().doc;
        assert!(doc.slides[0].transition.as_ref().unwrap().advance_after_ms.is_some());
        assert!(doc.slides[0].shapes.iter().any(|s| matches!(&s.kind,deckcraft_engine::model::ShapeKind::Media(c) if c.narration)));
        app.run("app.narration.stop", json!({})).unwrap();
        assert!(app.session.active().unwrap().doc.slides[1].transition.as_ref().unwrap().advance_after_ms.is_some());
        app.run("edit.undo", json!({})).unwrap();
        app.run("edit.undo", json!({})).unwrap();
        assert_eq!(app.session.active().unwrap().doc, before);
        app.set_narration_recorder(Box::new(Fake { failed: false, paused: false, elapsed: 0.0 }));
        app.run("app.narration.start", json!({"consent":true,"multiSlide":true})).unwrap();
        app.run("app.narration.pause", json!({"paused":true})).unwrap();
        app.run("slide.new", json!({})).unwrap();
        let empty_before = app.session.active().unwrap().doc.clone();
        app.poll_narration(&egui::Context::default());
        assert_eq!(app.session.active().unwrap().doc, empty_before);
        assert!(app.narration_active());
        assert_eq!(app.run("app.narration.status", json!({})).unwrap()["info"]["paused"], true);
        app.run("app.narration.cancel", json!({})).unwrap();
    }
}
