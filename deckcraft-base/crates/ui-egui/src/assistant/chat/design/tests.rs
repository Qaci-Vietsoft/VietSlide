use super::*;
use egui::accesskit::Role;
use egui_kittest::kittest::{NodeT, Queryable};

type TestResult = Result<(), Box<dyn std::error::Error>>;

fn harness() -> Result<egui_kittest::Harness<'static, SlideApp>, Box<dyn std::error::Error>> {
    let mut h = crate::test_harness::harness(deckcraft_engine::Session::with_new(), crate::Services::default());
    h.state_mut().run("view.pane", json!({"pane":"assistant"}))?;
    h.run_steps(3);
    Ok(h)
}
fn mount(app: &mut SlideApp, operations: Value) -> TestResult {
    let context = app.run("ai.designContext", json!({"scope":"slide"}))?;
    let preview = app.run(
        "ai.designPreview",
        json!({"contextId":context["contextId"],"plan":{"version":2,"summary":"Bản nháp kiểm thử","operations":operations}}),
    )?;
    let evidence = app.run("ai.designCheck", json!({"draftId":preview["draftId"]}))?;
    let s = app.session.doc()?;
    app.assistant.chat.design.review = Some(Review {
        uid: s.uid,
        revision: s.revision,
        preview,
        evidence,
        scope: Scope::Slide,
        page: 0,
        images: vec![],
        retained_reviewed: false,
        viewer: Viewer::default(),
    });
    Ok(())
}
fn cover() -> Value {
    json!({"kind":"compose_slide","append":true,"recipeId":"vs.cover","recipeVersion":1,"themeId":"vs.clean","slotValues":{"title":"Giữ nguyên 42 phiếu","subtitle":"Đề xuất chưa áp dụng"}})
}

#[test]
fn review_keyboard_apply_and_undo_keep_the_source_until_explicit_acceptance() -> TestResult {
    let mut h = harness()?;
    let before = h.state().session.doc()?.doc.clone();
    let history = h.state().session.doc()?.history.undo.len();
    mount(h.state_mut(), json!([cover()]))?;
    h.run_steps(3);
    assert!(std::sync::Arc::ptr_eq(&before, &h.state().session.doc()?.doc));
    let button = h.get_by_role_and_label(Role::Button, "Apply design proposal");
    assert!(!button.accesskit_node().is_disabled());
    button.focus();
    h.run_steps(2);
    h.key_press(egui::Key::Enter);
    h.run_steps(3);
    assert!(h.state().assistant.chat.design.review.is_none());
    assert_eq!(h.state().session.doc()?.doc.slides.len(), before.slides.len() + 1);
    assert_eq!(h.state().session.doc()?.history.undo.len(), history + 1);
    h.state_mut().run("edit.undo", json!({}))?;
    assert!(std::sync::Arc::ptr_eq(&before, &h.state().session.doc()?.doc));
    Ok(())
}

#[test]
fn enlarged_preview_takes_keyboard_focus_and_escape_returns_it_without_edits() -> TestResult {
    let mut h = harness()?;
    let original = h.state().session.doc()?.doc.clone();
    mount(h.state_mut(), json!([cover()]))?;
    h.run_steps(3);
    h.get_by_role_and_label(Role::Button, "Enlarge preview").focus();
    h.run_steps(2);
    h.key_press(egui::Key::Enter);
    h.run_steps(3);
    assert!(h.state().assistant.chat.design.review.as_ref().ok_or("Missing review")?.viewer.open);
    assert!(h.get_by_role_and_label(Role::Button, "Close design preview").is_focused());
    h.get_by_role_and_label(Role::Dialog, "Design preview");
    h.key_press(egui::Key::Escape);
    h.run_steps(3);
    assert!(!h.state().assistant.chat.design.review.as_ref().ok_or("Missing review")?.viewer.open);
    assert!(h.get_by_role_and_label(Role::Button, "Enlarge preview").is_focused());
    assert!(std::sync::Arc::ptr_eq(&original, &h.state().session.doc()?.doc));
    Ok(())
}

#[test]
fn gallery_choice_configures_design_without_editing_or_starting_a_provider() -> TestResult {
    let mut h = harness()?;
    let original = h.state().session.doc()?.doc.clone();
    h.get_by_role_and_label(Role::Button, "Layout gallery").focus();
    h.run_steps(2);
    h.key_press(egui::Key::Enter);
    h.run_steps(3);
    h.get_by_role_and_label(Role::Button, "Two content columns").focus();
    h.run_steps(2);
    h.get_by_role_and_label(Role::Button, "Use layout for AI").focus();
    h.run_steps(2);
    h.key_press(egui::Key::Enter);
    h.run_steps(3);
    assert!(h.state().assistant.chat.design.enabled);
    let index = h.state().assistant.chat.design.preferred_recipe.ok_or("No preferred recipe")?;
    assert_eq!(RECIPES[index].id, "vs.two-column");
    assert!(!busy(h.state()));
    assert!(h.state().assistant.chat.pending.is_none());
    assert!(std::sync::Arc::ptr_eq(&original, &h.state().session.doc()?.doc));
    assert!(h.get_by_role_and_label(Role::Button, "Layout gallery").is_focused());
    Ok(())
}

#[test]
fn selecting_all_message_text_does_not_select_or_replace_canvas_objects() -> TestResult {
    let mut h = harness()?;
    h.state_mut().run(
        "design.applyRecipe",
        json!({"recipeId":"vs.title-body","themeId":"vs.clean","slotValues":{"title":"Bài gốc","body":"Chỉ sửa tin nhắn"}}),
    )?;
    h.state_mut().assistant.chat.input = "Yêu cầu cũ".into();
    h.run_steps(3);
    let original = h.state().session.doc()?.doc.clone();
    let selection = h.state().session.doc()?.selection.shapes.clone();
    h.get_by_role_and_label(Role::MultilineTextInput, "Message").focus();
    h.run_steps(2);
    h.key_press_modifiers(egui::Modifiers { ctrl: true, command: true, ..Default::default() }, egui::Key::A);
    h.get_by_role_and_label(Role::MultilineTextInput, "Message").type_text("Yêu cầu thay thế");
    h.run_steps(3);
    assert_eq!(h.state().assistant.chat.input, "Yêu cầu thay thế");
    assert_eq!(h.state().session.doc()?.selection.shapes, selection);
    assert!(std::sync::Arc::ptr_eq(&original, &h.state().session.doc()?.doc));
    Ok(())
}

#[test]
fn compact_before_and_after_remain_visible_above_the_composer_in_small_and_large_windows() -> TestResult {
    for size in [egui::vec2(1280., 720.), egui::vec2(1920., 1080.)] {
        for dark in [false, true] {
            let mut h = crate::test_harness::harness_with(
                deckcraft_engine::Session::with_new(),
                crate::Services::default(),
                egui_kittest::Harness::builder().with_size(size),
                |_| {},
            );
            h.state_mut().run("view.dark", json!({"on":dark}))?;
            h.state_mut().run("view.pane", json!({"pane":"assistant"}))?;
            h.state_mut().assistant.chat.design.enabled = true;
            let page = h.state().session.doc()?.doc.slides[0].id;
            mount(
                h.state_mut(),
                json!([{"kind":"compose_slide","slideId":page,"recipeId":"vs.title-body","recipeVersion":1,"themeId":"vs.clean","slotValues":{"title":"Bản nháp","body":"Giữ 42 phiếu và 31 mục sách"}}]),
            )?;
            h.run_steps(4);
            let before = h.get_by_role_and_label(Role::Image, "Before").rect();
            let after = h.get_by_role_and_label(Role::Image, "After (proposal)").rect();
            let composer = h.get_by_role_and_label(Role::MultilineTextInput, "Message").rect();
            let scope = h.get_by_role_and_label(Role::Button, "View context").rect();
            let header = h.get_by_label("Design draft — not applied").rect();
            assert!(header.top() > scope.bottom(), "the pending-apply heading must remain visible above the previews");
            assert!(before.top() > scope.bottom() && after.top() > scope.bottom(), "preview must not scroll behind the scope toolbar");
            assert!(before.bottom() < composer.top() && after.bottom() < composer.top(), "both previews must remain above the composer");
            assert!(before.right() < after.left(), "before and after must be side by side");
        }
    }
    Ok(())
}

#[test]
fn overflow_blocks_apply_and_discard_keeps_original_text_numbers_and_history() -> TestResult {
    let mut h = harness()?;
    let original = h.state().session.doc()?.doc.clone();
    let page = original.slides[0].id;
    let verbatim = "Giữ nguyên 42 phiếu và 31 mục sách có dấu tiếng Việt. ".repeat(150);
    mount(
        h.state_mut(),
        json!([{"kind":"compose_slide","slideId":page,"recipeId":"vs.title-body","recipeVersion":1,"themeId":"vs.clean","slotValues":{"title":"Nguyên văn","body":verbatim}}]),
    )?;
    h.run_steps(3);
    assert!(h.get_by_role_and_label(Role::Button, "Apply design proposal").accesskit_node().is_disabled());
    let review = h.state().assistant.chat.design.review.as_ref().ok_or("Missing review")?;
    assert!(blocked(&review.evidence));
    assert!(review.evidence["reports"][0]["overflow"][0]["shapeId"].is_number());
    assert!(review.evidence["reports"][0]["overflow"][0]["bounds"].is_array());
    h.get_by_role_and_label(Role::Button, "Discard design draft").focus();
    h.run_steps(2);
    h.key_press(egui::Key::Enter);
    h.run_steps(3);
    assert!(h.state().assistant.chat.design.review.is_none());
    assert!(std::sync::Arc::ptr_eq(&original, &h.state().session.doc()?.doc));
    Ok(())
}

#[test]
fn retained_unmapped_content_requires_acknowledging_its_placement() -> TestResult {
    let mut h = harness()?;
    h.state_mut().run(
        "design.applyRecipe",
        json!({"recipeId":"vs.title-body","themeId":"vs.clean","slotValues":{"title":"Bản gốc","body":"Nội dung cần giữ 42, 31"}}),
    )?;
    let page = h.state().session.doc()?.doc.slides[0].id;
    mount(
        h.state_mut(),
        json!([{"kind":"compose_slide","slideId":page,"recipeId":"vs.compare","recipeVersion":1,"themeId":"vs.clean","slotValues":{"title":"So sánh","left":"A","right":"B"}}]),
    )?;
    h.run_steps(3);
    assert!(h.get_by_role_and_label(Role::Button, "Apply design proposal").accesskit_node().is_disabled());
    h.get_by_role_and_label(Role::CheckBox, "I checked the retained content placement").focus();
    h.run_steps(2);
    h.key_press(egui::Key::Space);
    h.run_steps(3);
    assert!(!h.get_by_role_and_label(Role::Button, "Apply design proposal").accesskit_node().is_disabled());
    assert!(h.state().session.doc()?.doc.slides[0].shapes.iter().any(|s| s.text.as_ref().is_some_and(|t| t.text().contains("42, 31"))));
    Ok(())
}

#[test]
fn stale_worker_response_is_counted_but_never_becomes_an_applicable_proposal() -> TestResult {
    let mut h = harness()?;
    let context = h.state_mut().run("ai.designContext", json!({"scope":"slide"}))?;
    let before = h.state().session.doc()?;
    let (uid, revision) = (before.uid, before.revision);
    let consent = consent_for(h.state());
    let (tx, receiver) = mpsc::channel();
    let cancel = Arc::new(AtomicBool::new(false));
    let generation = h.state().assistant.chat.generation;
    h.state_mut().assistant.chat.design.pending = Some(Pending {
        receiver,
        cancel: cancel.clone(),
        uid,
        revision,
        generation,
        context_id: context["contextId"].as_str().ok_or("Missing context ID")?.into(),
        consent,
        prompt: "Yêu cầu cũ".into(),
        scope: Scope::Slide,
        reserved_calls: 1,
    });
    h.state_mut().run("slide.notes", json!({"text":"Sửa tay trong lúc chờ"}))?;
    let manually_edited = h.state().session.doc()?.doc.clone();
    tx.send(deckcraft_engine::cmd::ai_design::agent::Outcome {
        calls_used: 1,
        result: Ok(deckcraft_engine::cmd::ai_design::agent::Answer {
            text: "Kết quả muộn".into(),
            plan: Some(serde_json::from_value(json!({"version":2,"summary":"Không được áp dụng","operations":[cover()]}))?),
            evidence: None,
        }),
    })
    .map_err(|_| "Test channel closed")?;
    h.run_steps(3);
    assert!(cancel.load(Ordering::Relaxed));
    assert!(h.state().assistant.chat.design.review.is_none());
    assert_eq!(h.state().assistant.chat.design.calls_used, 1);
    assert!(std::sync::Arc::ptr_eq(&manually_edited, &h.state().session.doc()?.doc));
    Ok(())
}

#[test]
fn fake_http_provider_routes_design_to_v2_and_ordinary_chat_to_v1_without_edits() -> TestResult {
    use std::io::{Read, Write};
    for design_mode in [false, true] {
        let mut h = harness()?;
        h.state_mut().run("slide.new", json!({"title":"PRIVATE_OTHER_SLIDE"}))?;
        h.state_mut().run("slide.go", json!({"index":0}))?;
        let original = h.state().session.doc()?.doc.clone();
        let listener = std::net::TcpListener::bind("127.0.0.1:0")?;
        h.state_mut().ui.ai.endpoint = format!("http://{}", listener.local_addr()?);
        // The prompt alone picks the design agent; no switch is needed.
        h.state_mut().assistant.chat.input =
            if design_mode { "Thiết kế lại trang hiện tại cho đẹp hơn" } else { "Đề xuất cho trang hiện tại" }.into();
        let worker = std::thread::spawn(move || -> Result<Value, String> {
            let (mut stream, _) = listener.accept().map_err(|e| e.to_string())?;
            stream.set_read_timeout(Some(std::time::Duration::from_secs(5))).map_err(|e| e.to_string())?;
            let mut data = Vec::new();
            let payload = loop {
                let mut buf = [0; 4096];
                let n = stream.read(&mut buf).map_err(|e| e.to_string())?;
                if n == 0 || data.len() > 200_000 {
                    return Err("Incomplete/oversized fixture request".into());
                }
                data.extend_from_slice(&buf[..n]);
                if let Some(end) = data.windows(4).position(|b| b == b"\r\n\r\n") {
                    let headers = std::str::from_utf8(&data[..end]).map_err(|e| e.to_string())?;
                    let len = headers
                        .lines()
                        .find_map(|line| line.to_ascii_lowercase().strip_prefix("content-length:").and_then(|n| n.trim().parse::<usize>().ok()))
                        .ok_or("Missing request length")?;
                    if data.len() >= end + 4 + len {
                        break serde_json::from_slice::<Value>(&data[end + 4..end + 4 + len]).map_err(|e| e.to_string())?;
                    }
                }
            };
            let envelope = if design_mode {
                json!({"kind":"propose","text":"Bản nháp giả lập","plan":{"version":2,"summary":"Kiểm tra route","operations":[cover()]}})
            } else {
                json!({"kind":"final","text":"Hội thoại thường dùng v1"})
            };
            let body = json!({"message":{"content":envelope.to_string()}}).to_string();
            write!(stream, "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()).map_err(|e| e.to_string())?;
            Ok(payload)
        });
        let ctx = egui::Context::default();
        super::super::send(h.state_mut(), &ctx, false, None);
        // Wait for the real worker's channel, then put its exact result back for the UI poll.
        // The deadline only prevents a hung test; assertions concern routing/state, not speed.
        if design_mode {
            let pending = h.state_mut().assistant.chat.design.pending.as_mut().ok_or("Design worker was not selected")?;
            let result = pending.receiver.recv_timeout(std::time::Duration::from_secs(10))?;
            let (tx, rx) = mpsc::channel();
            pending.receiver = rx;
            assert!(tx.send(result).is_ok());
        } else {
            let pending = h.state_mut().assistant.chat.pending.as_mut().ok_or("Chat v1 worker was not selected")?;
            let result = pending.receiver.recv_timeout(std::time::Duration::from_secs(10))?;
            let (tx, rx) = mpsc::channel();
            pending.receiver = rx;
            assert!(tx.send(result).is_ok());
        }
        let request = worker.join().map_err(|_| "Fixture server panicked")??;
        let messages = request["messages"].to_string();
        assert!(!messages.contains("PRIVATE_OTHER_SLIDE"));
        assert!(!messages.contains("image_url") && !messages.contains("data:image"));
        assert_eq!(messages.contains("APPROVED DESIGN CONTEXT"), design_mode);
        assert_eq!(messages.contains("APPROVED SNAPSHOT"), !design_mode);
        h.run_steps(3);
        assert_eq!(h.state().assistant.chat.design.review.is_some(), design_mode);
        assert!(std::sync::Arc::ptr_eq(&original, &h.state().session.doc()?.doc));
    }
    Ok(())
}
