use super::*;
use std::sync::Arc;

fn fixture() -> crate::Result<(Session, String)> {
    let mut session = Session::with_new();
    session.execute("slide.new", &json!({"title":"PRIVATE_OTHER_SLIDE"}))?;
    session.execute("slide.go", &json!({"index":0}))?;
    let context = session.execute("ai.designContext", &json!({"scope":"slide"}))?;
    let id = context["contextId"].as_str().ok_or_else(|| super::super::error("No context"))?.to_owned();
    Ok((session, id))
}
fn reply(long: bool) -> String {
    json!({"kind":"propose","text":"Bản nháp để duyệt","plan":{"version":2,"summary":"Thiết kế trang mới","operations":[{
        "kind":"compose_slide","append":true,"recipeId":"vs.title-body","recipeVersion":1,"themeId":"vs.clean",
        "slotValues":{"title":"Kết quả minh họa","body":if long {"Giữ 42 phiếu và 31 mục sách. ".repeat(150)} else {"Giữ 42 phiếu và 31 mục sách.".into()}}
    }]}}).to_string()
}
fn require_answer(outcome: Outcome) -> Result<Answer, String> {
    outcome.result
}

#[test]
fn design_request_is_scoped_and_never_commits_the_source() -> Result<(), Box<dyn std::error::Error>> {
    let (source, id) = fixture()?;
    let before = source.doc()?.doc.clone();
    let cancel = AtomicBool::new(false);
    let job = Job::capture(&source, &id)?;
    let result = job.run_with("Dựng trang kết quả", Options::default(), &cancel, |messages, tokens| {
        let payload = json!(messages).to_string();
        assert!(!payload.contains("PRIVATE_OTHER_SLIDE"));
        assert!(payload.contains("capabilities") && payload.contains("vs.compare"));
        assert!(!payload.contains("data:image") && !payload.contains("image_url"));
        assert!(payload.contains("version\\\":2") || payload.contains("version\":2"));
        assert!(matches!(tokens, 2048 | 4096));
        Ok(reply(false))
    });
    assert_eq!(result.calls_used, 1);
    let answer = require_answer(result)?;
    assert!(answer.plan.is_some() && answer.evidence.is_some());
    assert!(Arc::ptr_eq(&before, &source.doc()?.doc));
    Ok(())
}

#[test]
fn repeated_overflow_stops_at_the_user_approved_repair_limit() -> Result<(), Box<dyn std::error::Error>> {
    let (source, id) = fixture()?;
    let cancel = AtomicBool::new(false);
    let mut requests = 0;
    let outcome = Job::capture(&source, &id)?.run_with(
        "Giữ nguyên văn và các số",
        Options { output_tokens: 4096, max_repairs: 2, visual_review: false },
        &cancel,
        |messages, tokens| {
            if requests > 0 {
                assert!(json!(messages).to_string().contains("LOCAL CHECK"));
            }
            requests += 1;
            assert_eq!(tokens, 4096, "repairs cannot silently increase the output budget");
            Ok(reply(true))
        },
    );
    assert_eq!(outcome.calls_used, requests);
    assert!(requests <= 3 && requests > 1);
    let answer = require_answer(outcome)?;
    let evidence = answer.evidence.ok_or("Missing evidence")?;
    assert!(has_issues(&evidence), "the final proposal must still expose unresolved overflow");
    let plan = answer.plan.ok_or("Missing plan")?;
    assert!(json!(plan).to_string().contains("42 phiếu và 31 mục sách"));
    assert_eq!(source.doc()?.doc.slides.len(), 2, "isolated repairs cannot append live slides");
    Ok(())
}

#[test]
fn transport_error_cancel_and_late_results_never_trigger_hidden_calls() -> Result<(), Box<dyn std::error::Error>> {
    let (source, id) = fixture()?;
    let cancel = AtomicBool::new(false);
    let options = Options { max_repairs: 2, ..Options::default() };
    let failed = Job::capture(&source, &id)?.run_with("Thiết kế", options, &cancel, |_, _| Err("Transport timeout".into()));
    assert_eq!(failed.calls_used, 1);
    assert!(failed.result.is_err());
    cancel.store(true, Ordering::Relaxed);
    let stopped = Job::capture(&source, &id)?.run_with("Thiết kế", options, &cancel, |_, _| Err("Must not call".into()));
    assert_eq!(stopped.calls_used, 0);
    assert!(stopped.result.is_err());
    cancel.store(false, Ordering::Relaxed);
    let late = Job::capture(&source, &id)?.run_with("Thiết kế", options, &cancel, |_, _| {
        cancel.store(true, Ordering::Relaxed);
        Ok(reply(true))
    });
    assert_eq!(late.calls_used, 1);
    assert!(late.result.is_err());
    assert_eq!(source.doc()?.doc.slides.len(), 2);
    Ok(())
}

#[test]
fn invalid_options_or_external_consent_refuse_before_network() -> Result<(), Box<dyn std::error::Error>> {
    let (source, id) = fixture()?;
    let cancel = AtomicBool::new(false);
    let refused = Job::capture(&source, &id)?.run(&Config::gemini(), "Thiết kế", Options::default(), false, None, &cancel);
    assert_eq!(refused.calls_used, 0);
    assert!(refused.result.is_err());
    for options in
        [Options { output_tokens: 8192, max_repairs: 0, visual_review: false }, Options { output_tokens: 2048, max_repairs: 3, visual_review: false }]
    {
        let outcome = Job::capture(&source, &id)?.run_with("Thiết kế", options, &cancel, |_, _| Err("Must not call".into()));
        assert_eq!(outcome.calls_used, 0);
        assert!(outcome.result.is_err());
    }
    let unknown = Job::capture(&source, "forged-context");
    assert!(unknown.is_err());
    Ok(())
}

#[test]
fn visual_review_shows_the_passing_draft_once_and_keeps_it_when_the_second_look_fails() -> Result<(), Box<dyn std::error::Error>> {
    let (source, id) = fixture()?;
    let cancel = AtomicBool::new(false);
    let options = Options { visual_review: true, ..Options::default() };
    for second_look_valid in [true, false] {
        let mut calls = 0;
        let outcome = Job::capture(&source, &id)?.run_with("Làm đẹp hơn", options, &cancel, |messages, _| {
            calls += 1;
            let images = messages.last().and_then(|m| m["images"].as_array()).map_or(0, Vec::len);
            if calls == 1 {
                assert_eq!(images, 0, "the first request carries no images");
                return Ok(reply(false));
            }
            assert!(images > 0, "the second look must carry renders of the draft");
            Ok(if second_look_valid { reply(false).replace("Kết quả minh họa", "Kết quả sau khi xem") } else { "not an envelope".into() })
        });
        assert_eq!(outcome.calls_used, 2, "exactly one extra look");
        let plan = json!(require_answer(outcome)?.plan.ok_or("Missing plan")?).to_string();
        assert_eq!(plan.contains("Kết quả sau khi xem"), second_look_valid, "a failed second look keeps the passing draft");
    }
    Ok(())
}
