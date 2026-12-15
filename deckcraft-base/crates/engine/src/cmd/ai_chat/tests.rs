#![allow(clippy::unwrap_used, clippy::expect_used)]
use super::*;

fn snapshot(s: &mut Session, scope: &str) -> Value {
    s.execute("ai.chatContext", &json!({"scope":scope,"notes":true})).unwrap()
}
fn plan(operations: Value) -> Value {
    json!({"version":1,"summary":"Changes","operations":operations})
}

#[test]
fn scopes_never_include_other_slides_or_private_paths() {
    let mut s = Session::with_new();
    s.execute("slide.notes", &json!({"text":"private notes"})).unwrap();
    s.execute("slide.new", &json!({"title":"Other page"})).unwrap();
    let v = s.execute("ai.chatContext", &json!({"scope":"slide"})).unwrap();
    assert_eq!(v["slides"].as_array().unwrap().len(), 1);
    assert!(!v.to_string().contains("private notes"));
    assert!(v["slides"][0]["notes"].is_null());
    assert!(s.execute("ai.chatContext", &json!({"scope":"selection"})).is_err());
    let text = serde_json::to_string(&v).unwrap();
    assert!(!text.contains("path"));
    assert!(s.execute("ai.chatContext", &json!({"scope":"invalid"})).is_err());
}

#[test]
fn batch_is_atomic_and_undoes_in_one_step() {
    let mut s = Session::with_new();
    let context = snapshot(&mut s, "deck");
    let slide = context["slides"][0]["id"].clone();
    let params = json!({"snapshot":context,"plan":plan(json!([
        {"kind":"set_notes","slideId":slide,"text":"New notes"},
        {"kind":"set_notes","slideId":999999,"text":"Invalid target"}
    ]))});
    let before = s.doc().unwrap().doc.clone();
    let revision = s.doc().unwrap().revision;
    let history = s.doc().unwrap().history.undo.len();
    assert!(s.execute("ai.chatApply", &params).is_err());
    assert!(std::sync::Arc::ptr_eq(&before, &s.doc().unwrap().doc));
    assert_eq!(revision, s.doc().unwrap().revision);
    assert_eq!(history, s.doc().unwrap().history.undo.len());
    let layout = context["layouts"][0][0].clone();
    let params = json!({"snapshot":context,"plan":plan(json!([
        {"kind":"set_notes","slideId":slide,"text":"New notes"},
        {"kind":"add_slide","layout":layout,"title":"Conclusion","body":"Next steps","notes":"Wrap up"}
    ]))});
    s.execute("ai.chatPreview", &params).unwrap();
    assert!(std::sync::Arc::ptr_eq(&before, &s.doc().unwrap().doc));
    s.execute("ai.chatApply", &params).unwrap();
    assert_eq!(s.doc().unwrap().doc.slides.len(), 2);
    assert_eq!(s.doc().unwrap().history.undo.len(), history + 1);
    s.execute("edit.undo", &json!({})).unwrap();
    assert!(std::sync::Arc::ptr_eq(&before, &s.doc().unwrap().doc));
    s.execute("edit.redo", &json!({})).unwrap();
    assert_eq!(s.doc().unwrap().doc.slides.len(), 2);
}

#[test]
fn old_plans_and_unknown_operations_cannot_change_document() {
    let mut s = Session::with_new();
    let context = snapshot(&mut s, "slide");
    let slide = context["slides"][0]["id"].clone();
    s.execute("slide.notes", &json!({"text":"Human notes"})).unwrap();
    let before = s.doc().unwrap().doc.clone();
    assert!(
        s.execute("ai.chatApply", &json!({"snapshot":context,"plan":plan(json!([{"kind":"set_notes","slideId":slide,"text":"Overwrite"}]))}))
            .is_err()
    );
    assert!(std::sync::Arc::ptr_eq(&before, &s.doc().unwrap().doc));
    let context = snapshot(&mut s, "slide");
    assert!(s.execute("ai.chatApply", &json!({"snapshot":context,"plan":plan(json!([{"kind":"file.open","path":"secret"}]))})).is_err());
    assert!(std::sync::Arc::ptr_eq(&before, &s.doc().unwrap().doc));
}

#[test]
fn cannot_edit_unapproved_notes_or_object() {
    let mut s = Session::with_new();
    let context = s.execute("ai.chatContext", &json!({})).unwrap();
    let slide = context["slides"][0]["id"].clone();
    for operation in
        [json!({"kind":"set_notes","slideId":slide,"text":"Hidden"}), json!({"kind":"set_text","slideId":slide,"shapeId":99999,"text":"Fake"})]
    {
        assert!(s.execute("ai.chatPreview", &json!({"snapshot":context,"plan":plan(json!([operation]))})).is_err());
    }
}

#[test]
fn applied_slide_text_and_notes_survive_pptx() {
    let mut s = Session::with_new();
    let snapshot = snapshot(&mut s, "deck");
    let slide = snapshot["slides"][0]["id"].clone();
    let shape = snapshot["slides"][0]["objects"].as_array().unwrap().iter().find(|o| o["text"].is_string()).unwrap()["id"].clone();
    let layout = snapshot["layouts"][0][0].clone();
    let mut operations = vec![
        json!({"kind":"set_text","slideId":slide,"shapeId":shape,"text":"Nội dung đã duyệt"}),
        json!({"kind":"set_notes","slideId":slide,"text":"Ghi chú đã duyệt"}),
    ];
    for i in 1..=3 {
        operations.push(json!({"kind":"add_slide","title":format!("Trang {i}"),"body":"Nội dung mới","layout":layout,"notes":"Ghi chú mới"}));
    }
    s.execute("ai.chatApply", &json!({"snapshot":snapshot,"plan":plan(json!(operations))})).unwrap();
    let bytes = deckcraft_pptx::export(&s.doc().unwrap().doc).unwrap();
    let loaded = deckcraft_pptx::import(&bytes).unwrap();
    assert_eq!(loaded.slides.len(), 4);
    assert!(loaded.slides[0].shapes.iter().any(|shape| shape.text.as_ref().is_some_and(|t| t.text() == "Nội dung đã duyệt")));
    assert_eq!(loaded.slides[0].notes_text(), "Ghi chú đã duyệt");
    assert!(loaded.slides[1..].iter().all(|slide| slide.notes_text() == "Ghi chú mới"));
}

#[test]
fn provider_rejects_external_and_cancel_without_network() {
    use std::sync::atomic::AtomicBool;
    let config = crate::cmd::assistant::Config { provider: "openai".into(), endpoint: "https://example.invalid/v1".into(), ..Default::default() };
    let mut s = Session::with_new();
    let snapshot: Snapshot = serde_json::from_value(snapshot(&mut s, "slide")).unwrap();
    let messages = vec![transport::Message { role: "user".into(), content: "Help".into() }];
    assert!(transport::run(&config, &snapshot, &messages, false, None, &AtomicBool::new(false)).is_err());
    assert!(transport::run(&crate::cmd::assistant::Config::default(), &snapshot, &messages, false, None, &AtomicBool::new(true)).is_err());
}

#[test]
fn schema_limits_and_document_switch_do_not_mutate() {
    let mut s = Session::with_new();
    let context = snapshot(&mut s, "slide");
    for invalid in
        [json!({"version":2,"summary":"","operations":[]}), plan(json!([{"kind":"set_text","slideId":1,"shapeId":1,"text":"x".repeat(MAX_BYTES*2)}]))]
    {
        assert!(s.execute("ai.chatPreview", &json!({"snapshot":context,"plan":invalid})).is_err());
    }
    s.execute("file.new", &json!({})).unwrap();
    let before = s.doc().unwrap().doc.clone();
    let rev = s.doc().unwrap().revision;
    assert!(
        s.execute(
            "ai.chatApply",
            &json!({"snapshot":context,"plan":plan(json!([{"kind":"set_notes","slideId":context["slides"][0]["id"],"text":"No"}]))})
        )
        .is_err()
    );
    assert!(std::sync::Arc::ptr_eq(&before, &s.doc().unwrap().doc));
    assert_eq!(rev, s.doc().unwrap().revision);
}

#[cfg(not(target_arch = "wasm32"))]
fn server(replies: Vec<String>) -> (String, std::thread::JoinHandle<Vec<Value>>) {
    use std::io::{Read, Write};
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let endpoint = format!("http://{}", listener.local_addr().unwrap());
    let handle = std::thread::spawn(move || {
        let mut requests = Vec::new();
        for reply in replies {
            let (mut socket, _) = listener.accept().unwrap();
            socket.set_read_timeout(Some(std::time::Duration::from_secs(5))).unwrap();
            let mut raw = Vec::new();
            let mut byte = [0u8; 1];
            while !raw.ends_with(b"\r\n\r\n") {
                socket.read_exact(&mut byte).unwrap();
                raw.push(byte[0]);
            }
            let header = String::from_utf8(raw).unwrap();
            let length = header
                .lines()
                .find_map(|line| line.to_ascii_lowercase().strip_prefix("content-length:").map(|v| v.trim().parse::<usize>().unwrap()))
                .unwrap();
            let mut body = vec![0u8; length];
            socket.read_exact(&mut body).unwrap();
            requests.push(serde_json::from_slice(&body).unwrap());
            let status = if reply.starts_with("HTTP_ERROR ") { reply.split_whitespace().nth(1).unwrap_or("500") } else { "200" };
            let data = if status != "200" {
                json!({"error":"synthetic-private-provider-detail"})
            } else if header.starts_with("POST /chat/completions ") {
                json!({"choices":[{"message":{"role":"assistant","content":reply}}]})
            } else {
                json!({"message":{"content":reply}})
            }
            .to_string();
            let _ = write!(
                socket,
                "HTTP/1.1 {status} Test\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                data.len(),
                data
            );
        }
        requests
    });
    (endpoint, handle)
}

#[test]
#[cfg(not(target_arch = "wasm32"))]
fn agent_reads_within_scope_and_keeps_multi_turn_history() {
    let mut s = Session::with_new();
    let snapshot: Snapshot = serde_json::from_value(snapshot(&mut s, "slide")).unwrap();
    let read = json!({"kind":"read","slideIds":[snapshot.slides[0].id]}).to_string();
    let (endpoint, thread) = server(vec![read, json!({"kind":"final","text":"Summary"}).to_string()]);
    let config = crate::cmd::assistant::Config { endpoint, ..Default::default() };
    let history = vec![
        transport::Message { role: "user".into(), content: "Summarize".into() },
        transport::Message { role: "assistant".into(), content: "Earlier answer".into() },
        transport::Message { role: "user".into(), content: "Shorter".into() },
    ];
    let answer = transport::run(&config, &snapshot, &history, false, None, &std::sync::atomic::AtomicBool::new(false)).unwrap();
    assert_eq!(answer.text, "Summary");
    assert!(answer.plan.is_none());
    let requests = thread.join().unwrap();
    assert_eq!(requests.len(), 2);
    assert!(requests[0]["messages"].to_string().contains("Earlier answer"));
    assert!(requests[1]["messages"].to_string().contains("READ TOOL RESULT"));
}

#[test]
#[cfg(not(target_arch = "wasm32"))]
fn agent_refuses_seventh_tool_and_unknown_responses() {
    let mut s = Session::with_new();
    let snapshot: Snapshot = serde_json::from_value(snapshot(&mut s, "slide")).unwrap();
    let read = json!({"kind":"read","slideIds":[snapshot.slides[0].id]}).to_string();
    let (endpoint, thread) = server(vec![read; 7]);
    let config = crate::cmd::assistant::Config { endpoint, ..Default::default() };
    let history = vec![transport::Message { role: "user".into(), content: "Help".into() }];
    assert!(transport::run(&config, &snapshot, &history, false, None, &std::sync::atomic::AtomicBool::new(false)).err().unwrap().contains("6-tool"));
    assert_eq!(thread.join().unwrap().len(), 7);
    let (endpoint, thread) = server(vec![json!({"kind":"shell","command":"do something"}).to_string()]);
    let config = crate::cmd::assistant::Config { endpoint, ..Default::default() };
    assert!(transport::run(&config, &snapshot, &history, false, None, &std::sync::atomic::AtomicBool::new(false)).is_err());
    thread.join().unwrap();
}

#[test]
#[cfg(not(target_arch = "wasm32"))]
fn compatible_api_uses_chat_messages_and_an_explicit_test_credential() {
    let mut s = Session::with_new();
    let snapshot: Snapshot = serde_json::from_value(snapshot(&mut s, "slide")).unwrap();
    let (endpoint, thread) = server(vec![json!({"kind":"final","text":"Connected"}).to_string()]);
    let config = crate::cmd::assistant::Config {
        provider: "openai".into(),
        endpoint,
        model: "synthetic-model".into(),
        key_env: "UNUSED_SYNTHETIC_ENV".into(),
    };
    let history = vec![transport::Message { role: "user".into(), content: "Hello".into() }];
    let reply = transport::run(&config, &snapshot, &history, false, Some("synthetic-test-only"), &std::sync::atomic::AtomicBool::new(false)).unwrap();
    assert_eq!(reply.text, "Connected");
    let requests = thread.join().unwrap();
    assert_eq!(requests[0]["messages"].as_array().unwrap().last().unwrap()["content"], "Hello");
    assert!(!requests[0].to_string().contains("synthetic-test-only"), "credential is a header, never model context");
}

#[test]
#[cfg(not(target_arch = "wasm32"))]
fn provider_errors_and_limits_never_echo_credentials_or_retry() {
    let mut s = Session::with_new();
    let snapshot: Snapshot = serde_json::from_value(snapshot(&mut s, "slide")).unwrap();
    let history = vec![transport::Message { role: "user".into(), content: "Hello".into() }];
    for reply in ["HTTP_ERROR 401".to_owned(), "HTTP_ERROR 408".to_owned(), "x".repeat(1_000_001)] {
        let (endpoint, thread) = server(vec![reply]);
        let config = crate::cmd::assistant::Config { provider: "openai".into(), endpoint, ..Default::default() };
        let error = transport::run(&config, &snapshot, &history, false, Some("synthetic-private-key"), &std::sync::atomic::AtomicBool::new(false))
            .err()
            .unwrap();
        assert!(!error.contains("synthetic-private"));
        assert_eq!(thread.join().unwrap().len(), 1, "failed requests must not retry or fall back");
    }
    let config = crate::cmd::assistant::Config {
        provider: "openai".into(),
        endpoint: "http://127.0.0.1:9".into(),
        key_env: "VIETSLIDE_NONEXISTENT_SYNTHETIC_KEY_20261212".into(),
        ..Default::default()
    };
    assert!(transport::run(&config, &snapshot, &history, false, None, &std::sync::atomic::AtomicBool::new(false)).is_err());
    let deceptive = crate::cmd::assistant::Config { endpoint: "http://localhost:11434@external.invalid".into(), ..Default::default() };
    assert!(crate::cmd::assistant::validate_config(&deceptive, false).is_err());
}
