use engine::{Command, EditorSession, PresentationSession};
use pptx::{PackageLimits, PptxDocument, SaveMode, open_pptx_bytes};

fn three_slides() -> EditorSession {
    let mut s = EditorSession::new_blank();
    for _ in 0..2 {
        s.execute(Command::AddSlide {
            layout_id: None,
            insert_at: None,
        })
        .unwrap();
    }
    s
}

#[test]
fn sections_follow_slide_edits_and_undo_without_deleting_contents() {
    let mut s = three_slides();
    let ids: Vec<_> = s.deck().slides.iter().map(|s| s.id).collect();
    s.execute(Command::AddSection {
        slide_id: ids[1],
        name: "Body".into(),
    })
    .unwrap();
    assert_eq!(s.deck().sections[0].slides, vec![ids[0]]);
    assert_eq!(s.deck().sections[1].slides, vec![ids[1], ids[2]]);
    let section_id = s.deck().sections[1].id;
    let before = s.deck().clone();
    assert!(
        s.execute(Command::RenameSection {
            section_id,
            name: " ".into()
        })
        .is_err()
    );
    assert_eq!(s.deck(), &before);
    s.execute(Command::MoveSlide {
        slide_id: ids[0],
        to_index: 2,
    })
    .unwrap();
    assert!(s.deck().sections[0].slides.is_empty());
    assert_eq!(s.deck().sections[1].slides, vec![ids[1], ids[2], ids[0]]);
    s.execute(Command::DuplicateSlide { slide_id: ids[1] })
        .unwrap();
    let duplicate = s.active_slide();
    assert!(s.deck().sections[1].slides.contains(&duplicate));
    s.execute(Command::DeleteSlide {
        slide_id: duplicate,
    })
    .unwrap();
    assert!(!s.deck().sections[1].slides.contains(&duplicate));
    let slides = s.deck().slides.clone();
    s.execute(Command::RemoveSection { section_id }).unwrap();
    assert_eq!(s.deck().slides, slides);
    assert!(s.undo());
    assert_eq!(s.deck().sections.len(), 2);
    assert_eq!(s.deck().slides, slides);
    assert!(s.redo());
    s.deck().validate().unwrap();
}

#[test]
fn hidden_slides_skip_in_both_directions_and_roundtrip_with_undo() {
    let mut s = three_slides();
    let ids: Vec<_> = s.deck().slides.iter().map(|s| s.id).collect();
    s.execute(Command::SetSlideHidden {
        slide_id: ids[1],
        hidden: true,
    })
    .unwrap();
    let mut presentation = PresentationSession::new(&s);
    presentation.start(&s, true);
    presentation.goto_slide(&s, 0);
    assert_eq!(presentation.next_slide(&s).slide_id, ids[2]);
    assert_eq!(presentation.next_slide(&s).slide_id, ids[2]);
    assert_eq!(presentation.prev_slide(&s).slide_id, ids[0]);
    assert_eq!(presentation.prev_slide(&s).slide_id, ids[0]);
    let output = PptxDocument::from_new_deck(s.deck().clone())
        .unwrap()
        .save_to_bytes(SaveMode::PreserveInPlace)
        .unwrap();
    let mut doc = open_pptx_bytes(&output.bytes, PackageLimits::default()).unwrap();
    assert!(doc.deck.slides[1].hidden);
    doc.deck.slides[1].hidden = false;
    let output = doc.save_to_bytes(SaveMode::PreserveInPlace).unwrap();
    assert!(
        !open_pptx_bytes(&output.bytes, PackageLimits::default())
            .unwrap()
            .deck
            .slides[1]
            .hidden
    );
    s.undo();
    assert!(!s.deck().slides[1].hidden);
    s.redo();
    assert!(s.deck().slides[1].hidden);
    s.execute(Command::DuplicateSlide { slide_id: ids[1] })
        .unwrap();
    assert!(s.deck().slide(s.active_slide()).unwrap().hidden);
}

#[test]
fn sections_roundtrip_edit_and_preserve_unrelated_presentation_extension() {
    let mut s = three_slides();
    let sid = s.deck().slides[1].id;
    s.execute(Command::AddSection {
        slide_id: sid,
        name: "Text & images".into(),
    })
    .unwrap();
    let mut package = PptxDocument::from_new_deck(s.deck().clone())
        .unwrap()
        .save_to_bytes(SaveMode::PreserveInPlace)
        .unwrap()
        .package;
    let path = "ppt/presentation.xml";
    let opaque = r#"<p:ext uri="keep"><x:data xmlns:x="urn:test" value="opaque"/></p:ext>"#;
    let member_extra = r#"<vss:extLst><vss:ext uri="keep-section"><x:data xmlns:x="urn:section"/></vss:ext></vss:extLst>"#;
    let xml = String::from_utf8(package.parts[path].clone())
        .unwrap()
        .replacen(
            "</vss:section>",
            &format!("{member_extra}</vss:section>"),
            1,
        )
        .replace("</vss0:extLst>", &format!("{opaque}</vss0:extLst>"))
        // PowerPoint files need not use sequential numeric slide IDs.
        .replace("id=\"256\"", "id=\"901\"")
        .replace("id=\"257\"", "id=\"1001\"");
    package.parts.insert(path.into(), xml.into_bytes());
    let mut doc =
        open_pptx_bytes(&package.to_zip_bytes().unwrap(), PackageLimits::default()).unwrap();
    assert_eq!(doc.deck.sections[1].name, "Text & images");
    let guid = doc.section_bindings[&doc.deck.sections[0].id].guid.clone();
    let mut edit = EditorSession::from_deck(doc.deck.clone()).unwrap();
    edit.execute(Command::RenameSection {
        section_id: edit.deck().sections[1].id,
        name: "Renamed".into(),
    })
    .unwrap();
    edit.execute(Command::MoveSlide {
        slide_id: edit.deck().slides[2].id,
        to_index: 0,
    })
    .unwrap();
    doc.deck = edit.deck().clone();
    let output = doc.save_to_bytes(SaveMode::PreserveInPlace).unwrap();
    let xml = String::from_utf8_lossy(&output.package.parts[path]);
    assert!(xml.contains(opaque));
    assert!(xml.contains(member_extra));
    assert!(xml.contains(&guid));
    let reopened = open_pptx_bytes(&output.bytes, PackageLimits::default()).unwrap();
    reopened.deck.validate().unwrap();
    assert_eq!(reopened.deck.sections[1].name, "Renamed");
    let dir =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/poc/artifacts/sections");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("sections-roundtrip.pptx"), output.bytes).unwrap();
}
