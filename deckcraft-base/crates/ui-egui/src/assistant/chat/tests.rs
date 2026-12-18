#![allow(clippy::unwrap_used, clippy::expect_used)]
use super::*;
use egui::accesskit::Role;
use egui_kittest::kittest::{NodeT, Queryable};

fn harness() -> egui_kittest::Harness<'static, SlideApp> {
    let mut h = crate::test_harness::harness(deckcraft_engine::Session::with_new(), crate::Services::default());
    h.state_mut().run("view.pane", json!({"pane":"assistant"})).unwrap();
    h.run_steps(3);
    h
}

#[test]
fn gallery_keyboard_inserts_an_editable_slide_and_undo_preserves_existing_content() {
    let mut h = harness();
    let selected = h.state().session.doc().unwrap().doc.slides[0].shapes[0].id;
    h.state_mut().session.doc_mut().unwrap().selection.shapes = vec![selected];
    let original = h.state().session.doc().unwrap().doc.clone();
    let history = h.state().session.doc().unwrap().history.undo.len();
    h.get_by_role_and_label(Role::Button, "Layout gallery").focus();
    h.run_steps(2);
    h.key_press(egui::Key::Enter);
    h.run_steps(3);
    assert!(h.state().assistant.chat.gallery.open);
    h.get_by_role_and_label(Role::Button, "Tiêu đề và nội dung").focus();
    h.run_steps(2);
    assert!(h.get_by_role_and_label(Role::Button, "Tiêu đề và nội dung").is_focused(), "card must retain keyboard focus before navigation");
    h.key_press(egui::Key::ArrowRight);
    h.run_steps(3);
    assert!(
        h.get_by_role_and_label(Role::Button, "Hai cột nội dung").is_focused(),
        "focused buttons: {:?}",
        h.query_all_by_role(Role::Button).filter(|n| n.is_focused()).filter_map(|n| n.accesskit_node().label()).collect::<Vec<_>>()
    );
    assert!(Arc::ptr_eq(&original, &h.state().session.doc().unwrap().doc));
    h.get_by_role_and_label(Role::Button, "Insert sample slide").focus();
    h.run_steps(2);
    h.key_press(egui::Key::Enter);
    h.run_steps(3);
    let doc = h.state().session.doc().unwrap();
    assert_eq!(doc.doc.slides.len(), original.slides.len() + 1);
    assert!(Arc::ptr_eq(&doc.doc.slides[0], &original.slides[0]));
    assert_eq!(doc.history.undo.len(), history + 1);
    assert!(doc.doc.slides.last().unwrap().tags.iter().any(|(k, v)| k == "vietslide.recipe" && v == "vs.two-column@1"));
    assert!(doc.doc.slides.last().unwrap().shapes.iter().any(|s| s.text.is_some()));
    h.state_mut().run("edit.undo", json!({})).unwrap();
    assert!(Arc::ptr_eq(&original, &h.state().session.doc().unwrap().doc));
}

#[test]
fn gallery_refuses_four_by_three_and_escape_restores_focus() {
    let mut h = harness();
    h.state_mut().run("file.new", json!({"size":[720,540]})).unwrap();
    h.run_steps(3);
    h.get_by_role_and_label(Role::Button, "Layout gallery").click();
    h.run_steps(3);
    assert!(h.get_by_role_and_label(Role::Button, "Insert sample slide").accesskit_node().is_disabled());
    h.key_press(egui::Key::Escape);
    h.run_steps(3);
    assert!(!h.state().assistant.chat.gallery.open);
    assert!(h.get_by_role_and_label(Role::Button, "Layout gallery").is_focused());
}

#[test]
fn chat_drafts_and_messages_stay_with_the_document() {
    let mut h = harness();
    let uid = h.state().session.doc().unwrap().uid;
    h.state_mut().assistant.chat.input = "Original draft".into();
    h.state_mut()
        .assistant
        .chat
        .conversations
        .entry(uid)
        .or_default()
        .messages
        .push(Message { role: "assistant".into(), content: "Original conversation".into() });
    h.state_mut().run("file.new", json!({})).unwrap();
    h.run_steps(3);
    assert!(h.state().assistant.chat.input.is_empty());
    let other = h.state().session.doc().unwrap().uid;
    assert!(!h.state().assistant.chat.conversations.contains_key(&other));
    h.state_mut().session.set_active(0);
    h.run_steps(3);
    assert_eq!(h.state().assistant.chat.input, "Original draft");
    h.get_by_label("Original conversation");
}

#[test]
fn cancelled_worker_cannot_publish_a_late_proposal() {
    let mut h = harness();
    let snapshot: Snapshot = serde_json::from_value(h.state_mut().run("ai.chatContext", json!({})).unwrap()).unwrap();
    let (sender, receiver) = mpsc::channel();
    let cancelled = Arc::new(AtomicBool::new(false));
    let uid = snapshot.uid;
    h.state_mut().assistant.chat.pending =
        Some(Pending { receiver, cancel: cancelled.clone(), uid, generation: 0, snapshot, probe: false, prompt: Some("A request".into()) });
    h.run_steps(2);
    h.get_by_role_and_label(Role::Button, "Stop").click();
    h.run_steps(3);
    assert!(cancelled.load(Ordering::Relaxed));
    assert!(h.state().assistant.chat.pending.is_some(), "one worker remains occupied until transport exits");
    sender.send(Ok(Answer { text: "Late result".into(), plan: None, truncated: false })).unwrap();
    h.run_steps(3);
    assert!(h.state().assistant.chat.pending.is_none());
    assert!(!h.state().assistant.chat.conversations.contains_key(&uid));
}

#[test]
fn review_apply_and_undo_use_engine_commands() {
    let mut h = harness();
    let snapshot: Snapshot = serde_json::from_value(h.state_mut().run("ai.chatContext", json!({"notes":true})).unwrap()).unwrap();
    let plan = Plan {
        version: 1,
        summary: "Write speaker notes".into(),
        operations: vec![deckcraft_engine::cmd::ai_chat::Operation::SetNotes {
            slide: snapshot.slides[0].id,
            text: "Synthetic Vietnamese notes".into(),
        }],
    };
    let preview = h.state_mut().run("ai.chatPreview", json!({"snapshot":snapshot,"plan":plan})).unwrap();
    let uid = snapshot.uid;
    h.state_mut().assistant.chat.conversations.entry(uid).or_default().proposal = Some((snapshot, plan, preview));
    h.run_steps(3);
    assert_eq!(h.state().session.doc().unwrap().current_slide().unwrap().notes_text(), "");
    h.get_by_role_and_label(Role::Button, "Apply").click();
    h.run_steps(3);
    assert_eq!(h.state().session.doc().unwrap().current_slide().unwrap().notes_text(), "Synthetic Vietnamese notes");
    h.state_mut().run("edit.undo", json!({})).unwrap();
    h.run_steps(3);
    assert_eq!(h.state().session.doc().unwrap().current_slide().unwrap().notes_text(), "");
}

#[test]
fn consent_changes_with_provider_scope_and_notes() {
    let mut h = harness();
    let c = &h.state().ui.ai;
    assert_ne!(fingerprint(c, Scope::Slide, false), fingerprint(c, Scope::Deck, false));
    assert_ne!(fingerprint(c, Scope::Slide, false), fingerprint(c, Scope::Slide, true));
    h.state_mut().assistant.chat.allow = true;
    h.state_mut().assistant.chat.consent = consent_for(h.state());
    h.run_steps(3);
    assert!(h.state().assistant.chat.allow, "unchanged consent remains valid");
    h.state_mut().assistant.chat.scope = Scope::Deck;
    h.run_steps(3);
    assert!(!h.state().assistant.chat.allow);
}

#[test]
fn settings_save_uses_private_store_and_never_serializes_key() {
    let mut h = harness();
    h.state_mut().ui.ai = Config::gemini();
    h.get_by_role_and_label(Role::Button, "AI Settings").click();
    h.run_steps(3);
    assert!(h.state().assistant.chat.settings, "changing provider must not move the settings click target before input is handled");
    h.state_mut().assistant.chat.key_input = "synthetic-test-only-key".into();
    h.run_steps(2);
    h.get_by_role_and_label(Role::Window, "AI Settings").get_by_role_and_label(Role::Button, "Save AI configuration").click();
    h.run_steps(3);
    assert!(!h.state().assistant.chat.settings);
    assert!(h.state().assistant.chat.key_input.is_empty());
    assert_eq!(credentials::load(&h.state().ui.ai).unwrap().as_deref(), Some("synthetic-test-only-key"));
    assert!(!serde_json::to_string(&h.state().ui).unwrap().contains("synthetic-test-only-key"));
}

#[test]
fn keyboard_opens_settings_and_escape_restores_focus() {
    let mut h = harness();
    h.get_by_role_and_label(Role::Button, "AI Settings").focus();
    h.run_steps(2);
    h.key_press(egui::Key::Enter);
    h.run_steps(3);
    assert!(h.state().assistant.chat.settings);
    h.key_press(egui::Key::Escape);
    h.run_steps(3);
    assert!(!h.state().assistant.chat.settings);
    assert!(h.get_by_role_and_label(Role::Button, "AI Settings").is_focused());
}

#[test]
fn chat_composer_and_send_stay_inside_small_and_large_windows() {
    for size in [egui::vec2(1280.0, 720.0), egui::vec2(1920.0, 1080.0)] {
        for dark in [false, true] {
            let mut h = crate::test_harness::harness_with(
                deckcraft_engine::Session::with_new(),
                crate::Services::default(),
                egui_kittest::Harness::builder().with_size(size),
                |_| {},
            );
            h.state_mut().run("view.dark", json!({"on":dark})).unwrap();
            h.state_mut().run("view.pane", json!({"pane":"assistant"})).unwrap();
            h.run_steps(3);
            let field = h.get_by_role_and_label(Role::MultilineTextInput, "Message");
            field.focus();
            h.run_steps(2);
            h.get_by_role_and_label(Role::MultilineTextInput, "Message").type_text("Kiểm tra tiếng Việt có dấu");
            h.run_steps(3);
            assert_eq!(h.state().assistant.chat.input, "Kiểm tra tiếng Việt có dấu");
            let bounds = egui::Rect::from_min_size(egui::Pos2::ZERO, size);
            assert!(bounds.contains_rect(h.get_by_role_and_label(Role::MultilineTextInput, "Message").rect()));
            assert!(bounds.contains_rect(h.get_by_role_and_label(Role::Button, "Send").rect()));
            assert!(
                h.get_by_role_and_label(Role::Button, "Send").rect().bottom()
                    <= h.get_by_role_and_label(Role::Button, crate::i18n::tc("compact", "Fit")).rect().top(),
                "composer action must stay above the status bar: send={:?} status={:?}",
                h.get_by_role_and_label(Role::Button, "Send").rect(),
                h.get_by_role_and_label(Role::Button, crate::i18n::tc("compact", "Fit")).rect()
            );
            let snapshot: Snapshot = serde_json::from_value(h.state_mut().run("ai.chatContext", json!({"notes":true})).unwrap()).unwrap();
            let plan = Plan {
                version: 1,
                summary: "Long conversation proposal".into(),
                operations: vec![deckcraft_engine::cmd::ai_chat::Operation::SetNotes {
                    slide: snapshot.slides[0].id,
                    text: "Reviewed speaker notes".into(),
                }],
            };
            let preview = h.state_mut().run("ai.chatPreview", json!({"snapshot":snapshot,"plan":plan})).unwrap();
            let c = h.state_mut().assistant.chat.conversations.entry(snapshot.uid).or_default();
            c.messages = (0..8)
                .map(|i| Message {
                    role: if i % 2 == 0 { "user".into() } else { "assistant".into() },
                    content: "Một cuộc trò chuyện dài cần cuộn để xem nội dung. ".repeat(8),
                })
                .collect();
            c.proposal = Some((snapshot, plan, preview));
            h.run_steps(8);
            let apply = h.get_by_role_and_label(Role::Button, "Apply").rect();
            let send = h.get_by_role_and_label(Role::Button, "Send").rect();
            assert!(bounds.contains_rect(apply), "the current proposal remains visible after a long chat");
            assert!(bounds.contains_rect(send), "long history must not push the composer out of view");
            assert!(apply.bottom() < send.top(), "proposal actions and composer must not overlap");
        }
    }
}

#[test]
fn short_proposal_keeps_the_request_and_slide_metadata_visible_together() {
    let mut h = harness();
    let snapshot: Snapshot = serde_json::from_value(h.state_mut().run("ai.chatContext", json!({"notes":true})).unwrap()).unwrap();
    let plan = Plan {
        version: 1,
        summary: "Short proposal".into(),
        operations: vec![deckcraft_engine::cmd::ai_chat::Operation::SetNotes { slide: snapshot.slides[0].id, text: "Reviewed notes".into() }],
    };
    let preview = h.state_mut().run("ai.chatPreview", json!({"snapshot":snapshot,"plan":plan})).unwrap();
    let conversation = h.state_mut().assistant.chat.conversations.entry(snapshot.uid).or_default();
    conversation.messages.push(Message { role: "user".into(), content: "Synthetic short request".into() });
    conversation.proposal = Some((snapshot, plan, preview));
    h.run_steps(4);
    let request = h.get_by_label("Synthetic short request").rect();
    let header = h.get_by_role_and_label(Role::Button, "AI Settings").rect();
    let apply = h.get_by_role_and_label(Role::Button, "Apply").rect();
    assert!(request.top() >= header.bottom(), "short request must not be scrolled above the drawer header: {request:?}");
    assert!(request.bottom() < apply.top(), "the short request and proposal fit without metadata filling the history");
}
