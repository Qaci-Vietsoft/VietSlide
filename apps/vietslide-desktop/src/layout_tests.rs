use engine::{Command, EditorSession};
use model::{AffineTransform, ElementKind, LayoutKind, StyleValue, TextElement};
fn title(session: &mut EditorSession) {
    session
        .execute(Command::ApplyLayout {
            slide_id: session.active_slide(),
            kind: LayoutKind::Title,
        })
        .unwrap();
}
#[test]
fn layout_reset_and_change_preserve_content_and_undo_layout_table() {
    let mut s = EditorSession::new_blank();
    let original = s.deck().clone();
    let sid = s.active_slide();
    title(&mut s);
    assert_eq!(s.deck().slides[0].elements.len(), 2);
    let first = s.deck().slides[0].elements[0].clone();
    let subtitle = s.deck().slides[0].elements[1].id;
    let defaults = s.deck().text_defaults(sid, first.id);
    assert_eq!(defaults.font_size_pt, StyleValue::Explicit(64.0));
    let mut text = TextElement::from_plain_text("Tiêu đề tiếng Việt");
    text.paragraphs[0].runs[0].style.font_size_pt = StyleValue::Explicit(100.0);
    s.execute(Command::UpdateTextElement {
        slide_id: sid,
        element_id: first.id,
        text,
    })
    .unwrap();
    s.execute(Command::UpdateElementGeometry {
        slide_id: sid,
        element_id: first.id,
        local_transform: AffineTransform::translate(2.0, 3.0),
        width: 500.0,
        height: 70.0,
    })
    .unwrap();
    s.execute(Command::ResetLayout { slide_id: sid }).unwrap();
    let reset = &s.deck().slides[0].elements[0];
    assert_eq!(reset.local_transform, first.local_transform);
    assert_eq!(reset.width, first.width);
    let ElementKind::Text(text) = &reset.kind else {
        panic!()
    };
    assert_eq!(
        engine::text_bridge::flatten_text_element(text),
        "Tiêu đề tiếng Việt"
    );
    assert_eq!(
        text.paragraphs[0].runs[0].style.font_size_pt,
        StyleValue::Inherit
    );
    s.execute(Command::ApplyLayout {
        slide_id: sid,
        kind: LayoutKind::TwoContent,
    })
    .unwrap();
    assert_eq!(
        s.deck().slides[0]
            .elements
            .iter()
            .filter(|e| e.placeholder.is_some())
            .count(),
        3
    );
    assert!(
        s.deck().slides[0]
            .elements
            .iter()
            .any(|e| e.id == subtitle && e.placeholder.is_none())
    );
    assert_eq!(s.deck().slides[0].elements[0].id, first.id);
    while s.undo() {}
    assert_eq!(s.deck().slides, original.slides);
    assert_eq!(s.deck().layouts, original.layouts);
    s.deck().validate().unwrap();
}
#[test]
fn new_slide_instantiates_layout_and_duplicate_object_detaches_slot() {
    let mut s = EditorSession::new_blank();
    title(&mut s);
    let layout = s.deck().slides[0].layout_id;
    let revision = s.revision();
    title(&mut s);
    assert_eq!(s.revision(), revision);
    let id = s.deck().slides[0].elements[0].id;
    s.execute(Command::DuplicateElement {
        slide_id: s.active_slide(),
        element_id: id,
    })
    .unwrap();
    assert!(
        s.deck().slides[0]
            .elements
            .last()
            .unwrap()
            .placeholder
            .is_none()
    );
    s.execute(Command::AddSlide {
        layout_id: Some(layout),
        insert_at: None,
    })
    .unwrap();
    assert_eq!(s.deck().slides[1].elements.len(), 2);
    assert_ne!(s.deck().slides[1].elements[0].id, id);
}
#[test]
fn layouts_roundtrip_then_change_again_keeps_unknown_master_extension() {
    let mut s = crate::shell_io::blank_session();
    title(&mut s);
    let id = s.deck().slides[0].elements[0].id;
    s.execute(Command::UpdateTextElement {
        slide_id: s.active_slide(),
        element_id: id,
        text: TextElement::from_plain_text("Báo cáo có bố cục"),
    })
    .unwrap();
    let doc = pptx::PptxDocument::from_new_deck(s.deck().clone()).unwrap();
    let mut package = doc
        .save_to_bytes(pptx::SaveMode::PreserveInPlace)
        .unwrap()
        .package;
    let extension = r#"<p:extLst><p:ext uri="keep-this"><x:payload xmlns:x="urn:vietslide:test" value="untouched"/></p:ext></p:extLst>"#;
    let master_path = "ppt/slideMasters/slideMaster1.xml";
    let master = String::from_utf8(package.parts[master_path].clone())
        .unwrap()
        .replace("</p:sldMaster>", &format!("{extension}</p:sldMaster>"));
    package
        .parts
        .insert(master_path.into(), master.into_bytes());
    let mut opened = pptx::open_pptx_bytes(
        &package.to_zip_bytes().unwrap(),
        pptx::PackageLimits::default(),
    )
    .unwrap();
    let slide = &opened.deck.slides[0];
    let layout = opened
        .deck
        .layouts
        .iter()
        .find(|l| l.id == slide.layout_id)
        .unwrap();
    assert_eq!(layout.kind, LayoutKind::Title);
    assert_eq!(layout.placeholders.len(), 2);
    assert!(slide.elements[0].placeholder.is_some());
    let mut edit = EditorSession::from_deck(opened.deck.clone()).unwrap();
    edit.execute(Command::ApplyLayout {
        slide_id: edit.active_slide(),
        kind: LayoutKind::TitleContent,
    })
    .unwrap();
    opened.deck = edit.deck().clone();
    let output = opened
        .save_to_bytes(pptx::SaveMode::PreserveInPlace)
        .unwrap();
    output
        .package
        .graph
        .validate(&output.package.parts)
        .unwrap();
    assert!(String::from_utf8_lossy(&output.package.parts[master_path]).contains(extension));
    let reopened = pptx::open_pptx_bytes(&output.bytes, pptx::PackageLimits::default()).unwrap();
    let slide = &reopened.deck.slides[0];
    let layout = reopened
        .deck
        .layouts
        .iter()
        .find(|l| l.id == slide.layout_id)
        .unwrap();
    assert_eq!(layout.kind, LayoutKind::TitleContent);
    assert!(slide.elements.iter().any(|e|matches!(&e.kind,ElementKind::Text(t) if engine::text_bridge::flatten_text_element(t)=="Báo cáo có bố cục")));
    // Editor hints are overlays, not saved text or PDF contents.
    let mut fonts = crate::rendering::document_fonts();
    let pdf = render::pdf::export_deck_to_pdf_bytes(&reopened.deck, &mut fonts).unwrap();
    assert!(pdf.starts_with(b"%PDF-"));
    let dir =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/poc/artifacts/layouts");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("title-content.pptx"), &output.bytes).unwrap();
    std::fs::write(dir.join("title-content.pdf"), &pdf).unwrap();
}

#[test]
fn placeholder_fonts_survive_clipboard_and_duplicate_without_saving_editor_hints() {
    let mut s = crate::shell_io::blank_session();
    title(&mut s);
    let sid = s.active_slide();
    let id = s.deck().slides[0].elements[0].id;
    let payload = engine::clipboard::ClipboardElement::copy(s.deck(), sid, id).unwrap();
    assert!(payload.element.placeholder.is_none());
    let ElementKind::Text(text) = &payload.element.kind else {
        panic!()
    };
    assert_eq!(
        text.paragraphs[0].runs[0].style.font_size_pt,
        StyleValue::Explicit(64.0)
    );
    s.execute(Command::DuplicateElement {
        slide_id: sid,
        element_id: id,
    })
    .unwrap();
    let ElementKind::Text(text) = &s.deck().slides[0].elements.last().unwrap().kind else {
        panic!()
    };
    assert_eq!(
        text.paragraphs[0].runs[0].style.font_size_pt,
        StyleValue::Explicit(64.0)
    );
    let mut fonts = crate::rendering::document_fonts();
    let list = render::layout::build_slide_display_list(s.deck(), sid, &mut fonts).unwrap();
    for item in &list.items {
        if let render::layout::DisplayItem::Text { runs, .. } = item {
            assert!(runs.is_empty());
        }
    }
    let bytes = pptx::PptxDocument::from_new_deck(s.deck().clone())
        .unwrap()
        .save_to_bytes(pptx::SaveMode::PreserveInPlace)
        .unwrap()
        .bytes;
    let doc = pptx::open_pptx_bytes(&bytes, pptx::PackageLimits::default()).unwrap();
    assert!(doc.deck.slides[0].elements.iter().all(|e|matches!(&e.kind,ElementKind::Text(t) if engine::text_bridge::flatten_text_element(t).is_empty())));
    let dir =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/poc/artifacts/layouts");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("empty-title-layout.pptx"), &bytes).unwrap();
    std::fs::write(
        dir.join("empty-title-layout.pdf"),
        render::pdf::export_deck_to_pdf_bytes(&doc.deck, &mut fonts).unwrap(),
    )
    .unwrap();
}

#[test]
fn slide_placeholder_without_explicit_geometry_inherits_its_own_layout() {
    let mut s = crate::shell_io::blank_session();
    title(&mut s);
    let source = s.deck().slides[0].elements[0].clone();
    let doc = pptx::PptxDocument::from_new_deck(s.deck().clone()).unwrap();
    let mut package = doc
        .save_to_bytes(pptx::SaveMode::PreserveInPlace)
        .unwrap()
        .package;
    let path = "ppt/slides/slide1.xml";
    let mut xml = String::from_utf8(package.parts[path].clone()).unwrap();
    let shape = xml.find("<p:spPr>").unwrap();
    let start = shape + xml[shape..].find("<a:xfrm>").unwrap();
    let end = start + xml[start..].find("</a:xfrm>").unwrap() + "</a:xfrm>".len();
    xml.replace_range(start..end, "");
    package.parts.insert(path.into(), xml.into_bytes());
    let opened = pptx::open_pptx_bytes(
        &package.to_zip_bytes().unwrap(),
        pptx::PackageLimits::default(),
    )
    .unwrap();
    let element = &opened.deck.slides[0].elements[0];
    assert_eq!(element.placeholder, source.placeholder);
    assert_eq!(element.local_transform, source.local_transform);
    assert_eq!(element.width, source.width);
    assert_eq!(element.height, source.height);
}
