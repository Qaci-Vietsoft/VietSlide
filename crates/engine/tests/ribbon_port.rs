use engine::{Command, CommandOutcome, EditorSession, clipboard::ClipboardElement};
use model::{
    AffineTransform, ElementKind, ImageElement, ImageFormat, StyleValue, TextElement,
    TextParagraph, TextRun, TextStyle,
};
fn insert(session: &mut EditorSession, kind: ElementKind) -> model::ElementId {
    let CommandOutcome::ElementInserted(id) = session
        .execute(Command::InsertElement {
            slide_id: session.active_slide(),
            local_transform: AffineTransform::translate(80.0, 100.0),
            width: 600.0,
            height: 180.0,
            kind,
        })
        .unwrap()
    else {
        panic!()
    };
    id
}
#[test]
fn clipboard_image_survives_source_document_and_remaps_destination_collision() {
    let mut source = EditorSession::new_blank();
    let bytes = vec![3, 4, 5];
    let asset = source
        .deck_mut_assets()
        .insert_image(ImageFormat::Png, bytes.clone());
    let id = insert(
        &mut source,
        ElementKind::Image(ImageElement { asset_id: asset }),
    );
    let payload = ClipboardElement::copy(source.deck(), source.active_slide(), id).unwrap();
    drop(source);
    let mut target = EditorSession::new_blank();
    let conflicting = target
        .deck_mut_assets()
        .insert_image(ImageFormat::Png, vec![9, 8, 7]);
    let before = target.deck().slides.clone();
    let CommandOutcome::ElementInserted(pasted) = target
        .execute(Command::PasteElement {
            slide_id: target.active_slide(),
            payload,
            offset: 24.0,
        })
        .unwrap()
    else {
        panic!()
    };
    let el = &target.deck().slides[0].elements[0];
    assert_eq!(el.id, pasted);
    assert_eq!(el.local_transform.tx(), 104.0);
    let ElementKind::Image(image) = &el.kind else {
        panic!()
    };
    assert_ne!(image.asset_id, conflicting);
    assert_eq!(
        target.deck().assets.get(image.asset_id).unwrap().bytes,
        bytes
    );
    assert!(target.undo());
    assert_eq!(target.deck().slides, before);
    assert_eq!(target.collect_unused_assets(&[]), 1);
    assert!(target.redo());
    assert_eq!(target.deck().slides[0].elements[0].id, pasted);
}
#[test]
fn invalid_paste_rolls_back_assets_history_and_dirty() {
    let mut source = EditorSession::new_blank();
    let id = insert(
        &mut source,
        ElementKind::Text(TextElement::from_plain_text("Nguồn")),
    );
    let mut payload = ClipboardElement::copy(source.deck(), source.active_slide(), id).unwrap();
    payload.element.width = -5.0;
    let mut target = EditorSession::new_blank();
    let before = target.deck().clone();
    let revision = target.revision();
    assert!(
        target
            .execute(Command::PasteElement {
                slide_id: target.active_slide(),
                payload,
                offset: 0.0
            })
            .is_err()
    );
    assert_eq!(target.deck(), &before);
    assert_eq!(target.revision(), revision);
    assert!(!target.can_undo());
}
#[test]
fn replace_across_runs_and_slides_is_one_undo_and_preserves_other_styles() {
    let mut session = EditorSession::new_blank();
    let bold = TextStyle {
        bold: StyleValue::Explicit(true),
        ..Default::default()
    };
    let text = TextElement {
        paragraphs: vec![TextParagraph {
            alignment: model::TextAlignment::Right,
            runs: vec![
                TextRun {
                    text: "Xin ".into(),
                    style: Default::default(),
                },
                TextRun {
                    text: "chào".into(),
                    style: Default::default(),
                },
                TextRun {
                    text: " Việt Nam".into(),
                    style: bold.clone(),
                },
            ],
        }],
    };
    insert(&mut session, ElementKind::Text(text));
    session
        .execute(Command::AddSlide {
            layout_id: None,
            insert_at: None,
        })
        .unwrap();
    insert(
        &mut session,
        ElementKind::Text(TextElement::from_plain_text("Xin chào")),
    );
    let before = session.deck().slides.clone();
    let undo = session.undo_len();
    assert_eq!(
        session
            .execute(Command::ReplaceAllText {
                find: "Xin chào".into(),
                replace: "Hello".into()
            })
            .unwrap(),
        CommandOutcome::TextReplaced(2)
    );
    assert_eq!(session.undo_len(), undo + 1);
    let ElementKind::Text(text) = &session.deck().slides[0].elements[0].kind else {
        panic!()
    };
    assert_eq!(text.paragraphs[0].alignment, model::TextAlignment::Right);
    assert!(
        text.paragraphs[0]
            .runs
            .iter()
            .any(|r| r.text == " Việt Nam" && r.style == bold)
    );
    assert!(session.undo());
    assert_eq!(session.deck().slides, before);
    let revision = session.revision();
    let undo = session.undo_len();
    assert_eq!(
        session
            .execute(Command::ReplaceAllText {
                find: "Không có".into(),
                replace: "x".into()
            })
            .unwrap(),
        CommandOutcome::TextReplaced(0)
    );
    assert_eq!(session.revision(), revision);
    assert_eq!(session.undo_len(), undo);
    assert!(
        session
            .execute(Command::ReplaceAllText {
                find: "".into(),
                replace: "x".into()
            })
            .is_err()
    );
}
