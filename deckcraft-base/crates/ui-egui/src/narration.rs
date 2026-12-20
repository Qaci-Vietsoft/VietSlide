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
                // Discarding deletes the person's draft: like Stop, it is theirs to do, not a
                // confined agent's (BUG-1203).
                if self.agent_request() {
                    return Err(tl!("A confined agent cannot discard microphone audio").into());
                }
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
                    // Across slides, the segment belongs to the slide it was recorded on: a slide
                    // change the poll has not handled yet must not lose it (BUG-1204).
                    if self.narration.multi {
                        return self.commit_segment(target);
                    }
                    // One slide: nothing is inserted on another slide, and the audio stays a
                    // draft the person can recover.
                    if let Some(recorder) = &mut self.narration.recorder {
                        recorder.preserve();
                    }
                    return Err(tl!("The target slide changed; the recording was kept as a draft and not inserted").into());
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

    /// Whether the running request is an agent's: the agents link is on, or a request's folders
    /// are in force.
    fn agent_request(&self) -> bool {
        self.control_roots.is_some() || deckcraft_engine::file_access::current().is_some()
    }

    /// Stop across slides: the open segment goes to the slide it was recorded on, as one Undo
    /// step, wherever the selection is now. On failure the audio stays a draft.
    fn commit_segment(&mut self, target: (u64, deckcraft_engine::model::SlideId)) -> Result<Value, String> {
        let result = self.narration.recorder.as_mut().ok_or_else(|| tl!("Recorder unavailable").to_string()).and_then(|r| r.finish()).and_then(|bytes| {
            let place = crate::FileTarget::Document { doc: target.0, place: crate::state::FilePlace::Slide(target.1) };
            self.execute_on_target(
                &place,
                "Narration",
                "insert.audio",
                &json!({"name":"narration.wav","data":deckcraft_engine::cmd::base64_encode(&bytes),"autoplay":true,"hide":true,"narration":true,"timing":true}),
            )
        });
        let Some(recorder) = &mut self.narration.recorder else { return Err(tl!("Recorder unavailable").into()) };
        match result {
            Ok(()) => {
                recorder.committed();
                Ok(json!({"recording": false, "inserted": true}))
            }
            Err(error) => {
                recorder.preserve();
                Err(error)
            }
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

/// The Record tab's microphone controls, drawn as flat toolbar buttons so they match the other tabs.
pub(crate) fn controls(app: &mut SlideApp, ui: &mut egui::Ui, t: &crate::theme::Tokens) {
    use crate::icons::Icon;
    use crate::ribbon::flat_tool;
    if app.narration.target.is_some() {
        let info = app.narration.recorder.as_ref().map(|r| r.info()).unwrap_or_default();
        let paused = info["paused"].as_bool().unwrap_or(false);
        let dot = if paused { t.text_dim } else { egui::Color32::from_rgb(220, 38, 38) };
        ui.label(
            egui::RichText::new(format!("● {} {:.0}s", tl!("Microphone recording in progress"), info["seconds"].as_f64().unwrap_or(0.0)))
                .color(dot)
                .strong(),
        );
        let (icon, label) = if paused { (Icon::Play, tl!("Resume recording")) } else { (Icon::Pause, tl!("Pause recording")) };
        if flat_tool(ui, Some(icon), label, paused, t).clicked() {
            let _ = app.run("app.narration.pause", json!({"paused":!paused}));
        }
        ui.add(egui::ProgressBar::new(info["level"].as_f64().unwrap_or(0.0) as f32).desired_width(70.0).text(tl!("Mic level")));
        if flat_tool(ui, Some(Icon::Stop), tl!("Stop and insert audio"), false, t).clicked() {
            let _ = app.run("app.narration.stop", json!({}));
        }
        if flat_tool(ui, Some(Icon::Close), tl!("Discard recording"), false, t).clicked() {
            let _ = app.run("app.narration.cancel", json!({}));
        }
    } else {
        let settings = flat_tool(ui, Some(Icon::Audio), &format!("{} ▾", tl!("Microphone settings")), false, t);
        egui::Popup::menu(&settings).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
            ui.set_min_width(220.0);
            ui.label(egui::RichText::new(tl!("Microphone")).strong());
            let devices = app.narration.recorder.as_ref().map(|r| r.devices()).unwrap_or_default();
            ui.radio_value(&mut app.narration.device, None, tl!("Default microphone"));
            for (i, name) in devices.iter().enumerate() {
                ui.radio_value(&mut app.narration.device, Some(i), name);
            }
            if ui.button(tl!("Refresh microphones")).clicked() {
                let _ = app.run("app.narration.refresh", json!({}));
            }
            ui.separator();
            ui.checkbox(&mut app.narration.multi, tl!("Record across slides"));
        });
        ui.add_enabled_ui(app.narration.recorder.is_some(), |ui| {
            if flat_tool(ui, Some(Icon::Record), tl!("Record microphone"), false, t).clicked() {
                let _ = app.run("app.narration.start", json!({"consent":true,"multiSlide":app.narration.multi}));
            }
        });
        let drafts = app.narration.recorder.as_ref().map(|r| r.drafts()).unwrap_or_default();
        if !drafts.is_empty() {
            let recover = flat_tool(ui, Some(Icon::Undo), &format!("{} ▾", tl!("Recover recording")), false, t);
            egui::Popup::menu(&recover).show(|ui| {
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
    #[derive(Default)]
    struct Fake {
        failed: bool,
        paused: bool,
        elapsed: f64,
        /// The lifecycle calls the app made, for the tests to read after the recorder is boxed.
        log: std::sync::Arc<std::sync::Mutex<Vec<&'static str>>>,
    }
    impl Fake {
        fn logged() -> (Self, std::sync::Arc<std::sync::Mutex<Vec<&'static str>>>) {
            let fake = Fake { elapsed: 0.1, ..Default::default() };
            let log = fake.log.clone();
            (fake, log)
        }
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
        fn cancel(&mut self) {
            self.log.lock().unwrap().push("cancel");
        }
        fn preserve(&mut self) {
            self.log.lock().unwrap().push("preserve");
        }
        fn committed(&mut self) {
            self.log.lock().unwrap().push("committed");
        }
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
        h.state_mut().set_narration_recorder(Box::new(Fake { elapsed: 0.1, ..Default::default() }));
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
        app.set_narration_recorder(Box::new(Fake { elapsed: 0.1, ..Default::default() }));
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
        app.set_narration_recorder(Box::new(Fake { elapsed: 0.1, ..Default::default() }));
        app.run("app.narration.start", json!({"consent":true})).unwrap();
        app.run("slide.new", json!({})).unwrap();
        let changed = app.session.active().unwrap().doc.clone();
        assert!(app.run("app.narration.stop", json!({})).is_err());
        assert_eq!(app.session.active().unwrap().doc, changed);
        app.set_narration_recorder(Box::new(Fake { failed: true, elapsed: 0.1, ..Default::default() }));
        app.run("app.narration.start", json!({"consent":true})).unwrap();
        app.poll_narration(&ctx);
        assert_eq!(app.run("app.narration.status", json!({})).unwrap()["recording"], false);
        assert_eq!(app.session.active().unwrap().doc, changed);
    }
    #[test]
    fn multi_slide_recording_keeps_segments_timings_and_one_undo_per_segment() {
        let mut h = crate::test_harness::harness(crate::Session::with_new(), crate::Services::default());
        let app = h.state_mut();
        app.set_narration_recorder(Box::new(Fake { elapsed: 0.1, ..Default::default() }));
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
        app.set_narration_recorder(Box::new(Fake::default()));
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

    /// BUG-1203: a confined agent's Discard must leave the person's capture and draft alone;
    /// the person's own Discard still releases it.
    #[test]
    fn a_confined_agent_cannot_discard_the_persons_recording() {
        let mut h = crate::test_harness::harness(crate::Session::with_new(), crate::Services::default());
        let app = h.state_mut();
        let (fake, log) = Fake::logged();
        app.set_narration_recorder(Box::new(fake));
        app.run("app.narration.start", json!({"consent":true})).unwrap();
        app.control_roots = Some(deckcraft_engine::file_access::AutomationRoots::none());
        assert!(app.run("app.narration.cancel", json!({})).is_err());
        app.control_roots = None;
        let roots = deckcraft_engine::file_access::AutomationRoots::none();
        assert!(deckcraft_engine::file_access::confine(Some(&roots), || app.run("app.narration.cancel", json!({}))).is_err());
        assert!(app.narration_active(), "the capture keeps running");
        assert!(log.lock().unwrap().is_empty(), "nothing was sealed or deleted: {:?}", log.lock().unwrap());
        app.run("app.narration.cancel", json!({})).unwrap();
        assert!(!app.narration_active());
        assert_eq!(*log.lock().unwrap(), ["cancel"]);
    }

    /// BUG-1204: Stop straight after a slide change, before any frame polls, keeps the segment
    /// on the slide it was recorded on, as one Undo step; one-slide recording still refuses
    /// another slide but keeps the audio as a draft.
    #[test]
    fn stop_right_after_a_slide_change_keeps_the_segment() {
        let mut h = crate::test_harness::harness(crate::Session::with_new(), crate::Services::default());
        let app = h.state_mut();
        let (fake, log) = Fake::logged();
        app.set_narration_recorder(Box::new(fake));
        let recorded_on = app.session.active().unwrap().current_slide().unwrap().id;
        app.run("app.narration.start", json!({"consent":true,"multiSlide":true})).unwrap();
        app.run("slide.new", json!({})).unwrap();
        let before_stop = app.session.active().unwrap().doc.clone();
        app.run("app.narration.stop", json!({})).unwrap();
        let doc = app.session.active().unwrap();
        let slide = doc.doc.slides.iter().find(|s| s.id == recorded_on).unwrap();
        assert!(slide.shapes.iter().any(|s| matches!(&s.kind, deckcraft_engine::model::ShapeKind::Media(m) if m.narration)));
        assert!(slide.transition.as_ref().and_then(|t| t.advance_after_ms).is_some(), "the segment sets its slide's timing");
        assert_eq!(doc.selection.slide, 1, "the selection stays where the person moved it");
        assert!(!app.narration_active());
        assert_eq!(*log.lock().unwrap(), ["committed"]);
        app.run("edit.undo", json!({})).unwrap();
        assert_eq!(app.session.active().unwrap().doc, before_stop, "one Undo removes the segment");

        let (fake, log) = Fake::logged();
        app.set_narration_recorder(Box::new(fake));
        app.run("app.narration.start", json!({"consent":true})).unwrap();
        app.run("slide.new", json!({})).unwrap();
        let changed = app.session.active().unwrap().doc.clone();
        assert!(app.run("app.narration.stop", json!({})).is_err());
        assert_eq!(app.session.active().unwrap().doc, changed, "nothing goes on another slide");
        assert_eq!(*log.lock().unwrap(), ["preserve"], "the audio is kept as a draft, not deleted");
    }
}
