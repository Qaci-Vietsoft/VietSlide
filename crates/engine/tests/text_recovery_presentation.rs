use engine::recovery::io::{read_recovery_snapshot, write_recovery_snapshot_atomic};
use engine::text_bridge::flatten_text_element;
use engine::{
    Command, CommandOutcome, EditorSession, PresentationSession, PresenterWindowMode,
    RecoveryError, RecoverySnapshot, TextEditBridge,
};
use model::{AffineTransform, ElementId, ElementKind, SlideId, TextElement};

fn setup_text_session(initial: &str) -> (EditorSession, SlideId, ElementId) {
    let mut session = EditorSession::new_blank();
    let slide_id = session.active_slide();
    let el_id = match session
        .execute(Command::InsertElement {
            slide_id,
            local_transform: AffineTransform::translate(100.0, 100.0),
            width: 800.0,
            height: 200.0,
            kind: ElementKind::Text(TextElement::from_plain_text(initial)),
        })
        .unwrap()
    {
        CommandOutcome::ElementInserted(id) => id,
        _ => unreachable!(),
    };
    (session, slide_id, el_id)
}

fn current_text(session: &EditorSession, slide_id: SlideId, el_id: ElementId) -> String {
    let el = session
        .deck()
        .slide(slide_id)
        .unwrap()
        .elements
        .iter()
        .find(|e| e.id == el_id)
        .unwrap();
    match &el.kind {
        ElementKind::Text(t) => flatten_text_element(t),
        _ => panic!("expected text element"),
    }
}

#[test]
fn task_3_1_nfc_nfd_grapheme_backspace_and_ime_cancel() {
    let nfd_word = "Tie\u{0302}\u{0301}ng"; // "Tiếng" in NFD (e + circumflex + acute)
    let (mut session, slide_id, el_id) = setup_text_session("");
    let mut bridge = TextEditBridge::open(&session, slide_id, el_id).unwrap();

    // IME preedit must NOT touch committed model or revision
    let rev_before_preedit = session.revision();
    let undo_before_preedit = session.undo_len();
    bridge.set_preedit("tieengs");
    assert_eq!(bridge.display_text(), "tieengs");
    assert_eq!(bridge.committed_text(), "");
    assert_eq!(current_text(&session, slide_id, el_id), "");
    assert_eq!(session.revision(), rev_before_preedit);

    // Cancel IME composition leaves committed text & history untouched
    bridge.cancel_preedit();
    assert_eq!(bridge.preedit(), None);
    assert_eq!(bridge.display_text(), "");
    assert_eq!(session.revision(), rev_before_preedit);
    assert_eq!(session.undo_len(), undo_before_preedit);

    // Commit NFD Vietnamese string atomically
    bridge.commit_ime(&mut session, nfd_word, 1000).unwrap();
    assert_eq!(current_text(&session, slide_id, el_id), nfd_word);

    // Move left 2 graphemes ("g", then "n") so cursor is right after "e\u{0302}\u{0301}"
    bridge.move_left(&mut session, false); // before 'g'
    bridge.move_left(&mut session, false); // before 'n'

    // Single Backspace must delete the entire NFD cluster "e\u{0302}\u{0301}" without leaving orphan marks!
    assert!(bridge.backspace(&mut session, 1100).unwrap());
    assert_eq!(current_text(&session, slide_id, el_id), "Ting");
    assert!(
        !current_text(&session, slide_id, el_id)
            .chars()
            .any(|c| matches!(c as u32, 0x0300..=0x036F))
    );

    // NFC Vietnamese fixture with all vowels & 6 tones + copy/paste
    let nfc_fixture = "Tiếng Việt: ă â đ ê ô ơ ư — à á ả ã ạ";
    bridge.move_home(&mut session, false);
    bridge.move_end(&mut session, true);
    bridge.paste(&mut session, nfc_fixture, 1200).unwrap();
    assert_eq!(current_text(&session, slide_id, el_id), nfc_fixture);

    // Select all and copy
    bridge.move_home(&mut session, false);
    bridge.move_end(&mut session, true);
    assert_eq!(bridge.copy_selected().as_deref(), Some(nfc_fixture));
}

#[test]
fn task_3_2_immediate_commit_500ms_coalesce_and_boundaries() {
    let (mut session, slide_id, el_id) = setup_text_session("");
    let mut bridge = TextEditBridge::open(&session, slide_id, el_id).unwrap();
    let undo_base = session.undo_len();

    // Consecutive typing within 500ms commits immediately to model but coalesces into 1 Undo step
    bridge.insert_text(&mut session, "Xin", 1000).unwrap();
    assert_eq!(current_text(&session, slide_id, el_id), "Xin");
    let rev1 = session.revision();

    bridge.insert_text(&mut session, " chào", 1300).unwrap(); // +300ms <= 500ms
    assert_eq!(current_text(&session, slide_id, el_id), "Xin chào");
    assert_eq!(session.revision(), rev1 + 1);
    assert_eq!(session.undo_len(), undo_base + 1);

    // Paste MUST break the coalesce group and form its own Undo step
    bridge.paste(&mut session, " Việt Nam", 1400).unwrap();
    assert_eq!(current_text(&session, slide_id, el_id), "Xin chào Việt Nam");
    assert_eq!(session.undo_len(), undo_base + 2);

    // 1 Undo removes ONLY the pasted phrase and keeps the typed words!
    assert!(session.undo());
    bridge.sync_from_session(&session).unwrap();
    assert_eq!(current_text(&session, slide_id, el_id), "Xin chào");

    // IME commit is atomic (never split per character)
    bridge.commit_ime(&mut session, " quý 4", 2000).unwrap();
    assert_eq!(current_text(&session, slide_id, el_id), "Xin chào quý 4");
    assert!(session.undo());
    bridge.sync_from_session(&session).unwrap();
    assert_eq!(current_text(&session, slide_id, el_id), "Xin chào");

    // Selection change & focus loss break coalescing even within 500ms
    bridge.insert_text(&mut session, "!", 3000).unwrap();
    let undo_before_blur = session.undo_len();
    bridge.blur(&mut session);
    bridge.insert_text(&mut session, "?", 3100).unwrap(); // +100ms, but after blur
    assert_eq!(session.undo_len(), undo_before_blur + 1);
}

#[test]
fn task_3_3_recovery_snapshot_while_focused_excludes_preedit_and_protects_future_schema() {
    let (mut session, slide_id, el_id) = setup_text_session("");
    let mut bridge = TextEditBridge::open(&session, slide_id, el_id).unwrap();

    // Commit "Báo cáo quý 4" while staying focused, then start an uncommitted preedit
    bridge
        .commit_ime(&mut session, "Báo cáo quý 4", 1000)
        .unwrap();
    bridge.set_preedit(" dang go");
    assert!(bridge.is_focused());
    assert_eq!(bridge.display_text(), "Báo cáo quý 4 dang go");

    let undo_before_snap = session.undo_len();
    let snap = RecoverySnapshot::capture(&session, vec!["ppt/slides/slide1.xml".to_string()]);

    // Taking a snapshot must NOT break the active Undo coalesce group!
    bridge.insert_text(&mut session, "!", 1200).unwrap();
    assert_eq!(session.undo_len(), undo_before_snap);

    // Atomic write & reload simulates crash/reopen
    let tmp_dir =
        std::env::temp_dir().join(format!("vietslide_recovery_test_{}", std::process::id()));
    let _ = std::fs::create_dir_all(&tmp_dir);
    let rec_path = tmp_dir.join("recovery.json");
    let _ = std::fs::remove_file(&rec_path);

    write_recovery_snapshot_atomic(&rec_path, &snap).unwrap();
    let loaded = read_recovery_snapshot(&rec_path).unwrap();
    let restored = loaded.restore_session().unwrap();
    assert_eq!(current_text(&restored, slide_id, el_id), "Báo cáo quý 4");
    assert!(!current_text(&restored, slide_id, el_id).contains("dang go"));

    // Future schema_version must be rejected on read AND never overwritten on write
    let future_json = r#"{"schema_version":99,"revision":10,"deck":{}}"#;
    std::fs::write(&rec_path, future_json).unwrap();

    assert!(matches!(
        read_recovery_snapshot(&rec_path),
        Err(RecoveryError::UnsupportedFutureSchema {
            found: 99,
            supported: 1
        })
    ));
    assert!(matches!(
        write_recovery_snapshot_atomic(&rec_path, &snap),
        Err(RecoveryError::UnsupportedFutureSchema {
            found: 99,
            supported: 1
        })
    ));
    // Verify original future-schema file was NOT overwritten!
    assert_eq!(std::fs::read_to_string(&rec_path).unwrap(), future_json);

    let _ = std::fs::remove_dir_all(&tmp_dir);
}

#[test]
fn task_6_1_and_6_2_presentation_sync_and_fallback_overlay() {
    let mut session = EditorSession::new_blank();
    let slide1 = session.active_slide();
    let slide2 = match session
        .execute(Command::AddSlide {
            layout_id: None,
            insert_at: None,
        })
        .unwrap()
    {
        CommandOutcome::SlideAdded(id) => id,
        _ => unreachable!(),
    };
    session.set_active_slide(slide1).unwrap();

    let mut presenter = PresentationSession::new(&session);
    let mut audience = PresentationSession::new(&session);

    // Secondary window opened
    let msg_start = presenter.start(&session, true);
    assert_eq!(
        presenter.window_mode(),
        &PresenterWindowMode::SecondaryWindow
    );
    assert!(audience.apply_sync_message(&msg_start));
    assert_eq!(audience.slide_id(), slide1);

    // Advance to slide 2
    let msg_next = presenter.next_slide(&session);
    assert!(audience.apply_sync_message(&msg_next));
    assert_eq!(audience.slide_id(), slide2);
    assert_eq!(audience.slide_index(), 1);

    // Out-of-order stale message is ignored
    assert!(!audience.apply_sync_message(&msg_start));
    assert_eq!(audience.slide_id(), slide2);

    // Fallback overlay when browser blocks secondary popup
    let mut web_presenter = PresentationSession::new(&session);
    let _ = web_presenter.start(&session, false);
    assert!(matches!(
        web_presenter.window_mode(),
        PresenterWindowMode::FallbackOverlay { .. }
    ));
}
