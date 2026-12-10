use engine::{Command, CommandOutcome, EditorSession};
use model::{
    AffineTransform, ElementKind, ImageElement, ImageFormat, StyleValue, TextElement,
    TextParagraph, TextRun, TextStyle,
};

#[test]
fn reorder_slides_preserves_identity_and_undo_selection() {
    let mut session = EditorSession::new_blank();
    let first = session.active_slide();
    session
        .execute(Command::AddSlide {
            layout_id: None,
            insert_at: None,
        })
        .unwrap();
    let second = session.active_slide();
    session
        .execute(Command::AddSlide {
            layout_id: None,
            insert_at: None,
        })
        .unwrap();
    let third = session.active_slide();
    let before = session.deck().slides.clone();
    session
        .execute(Command::MoveSlide {
            slide_id: first,
            to_index: 2,
        })
        .unwrap();
    assert_eq!(
        session
            .deck()
            .slides
            .iter()
            .map(|s| s.id)
            .collect::<Vec<_>>(),
        vec![second, third, first]
    );
    assert_eq!(session.active_slide(), third);
    assert!(session.undo());
    assert_eq!(session.deck().slides, before);
    assert!(session.redo());
    assert_eq!(session.deck().slides[2].id, first);
    let revision = session.revision();
    assert!(
        session
            .execute(Command::MoveSlide {
                slide_id: first,
                to_index: 3
            })
            .is_err()
    );
    assert_eq!(session.revision(), revision);
}

#[test]
fn duplicate_image_layer_and_delete_keep_assets_and_undo() {
    let mut session = EditorSession::new_blank();
    let slide_id = session.active_slide();
    let asset_id = session
        .deck_mut_assets()
        .insert_image(ImageFormat::Png, vec![1, 2, 3]);
    let CommandOutcome::ElementInserted(original) = session
        .execute(Command::InsertElement {
            slide_id,
            local_transform: AffineTransform::translate(100.0, 100.0),
            width: 200.0,
            height: 150.0,
            kind: ElementKind::Image(ImageElement { asset_id }),
        })
        .unwrap()
    else {
        panic!()
    };
    let CommandOutcome::ElementInserted(copy) = session
        .execute(Command::DuplicateElement {
            slide_id,
            element_id: original,
        })
        .unwrap()
    else {
        panic!()
    };
    assert_ne!(original, copy);
    assert_eq!(session.selection(), Some(copy));
    let elements = &session.deck().slides[0].elements;
    assert_eq!(elements[1].local_transform.tx(), 124.0);
    assert_eq!(elements[0].kind, elements[1].kind);
    session
        .execute(Command::MoveElement {
            slide_id,
            element_id: original,
            to_index: 1,
        })
        .unwrap();
    assert_eq!(session.deck().slides[0].elements[1].id, original);
    assert!(session.undo());
    assert_eq!(session.deck().slides[0].elements[0].id, original);
    session
        .execute(Command::DeleteElement {
            slide_id,
            element_id: original,
        })
        .unwrap();
    assert_eq!(session.collect_unused_assets(&[]), 0);
    assert!(session.undo());
    assert_eq!(session.deck().slides[0].elements.len(), 2);
}

#[test]
fn inline_reconciliation_preserves_unedited_runs_and_vietnamese() {
    let bold = TextStyle {
        bold: StyleValue::Explicit(true),
        ..Default::default()
    };
    let text = TextElement {
        paragraphs: vec![TextParagraph {
            alignment: Default::default(),
            runs: vec![
                TextRun {
                    text: "Xin chào ".into(),
                    style: Default::default(),
                },
                TextRun {
                    text: "Việt Nam".into(),
                    style: bold.clone(),
                },
            ],
        }],
    };
    let inserted = engine::text_bridge::reconcile_plain_text(&text, "Xin chào nước Việt Nam");
    let result =
        engine::text_bridge::reconcile_plain_text(&inserted, "Xin chào nước Việt Nam\nDòng hai");
    assert_eq!(
        engine::text_bridge::flatten_text_element(&result),
        "Xin chào nước Việt Nam\nDòng hai"
    );
    assert!(
        result.paragraphs[0]
            .runs
            .iter()
            .any(|r| r.text.ends_with("Việt Nam") && r.style == bold)
    );
    assert_eq!(
        engine::text_bridge::reconcile_plain_text(&text, "Xin chào Việt Nam"),
        text
    );
    let empty = engine::text_bridge::reconcile_plain_text(&text, "");
    assert_eq!(engine::text_bridge::flatten_text_element(&empty), "");
    assert!(!empty.paragraphs[0].runs.is_empty());
}
