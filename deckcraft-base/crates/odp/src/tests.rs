#![allow(clippy::unwrap_used)]
use super::*;

#[test]
fn editable_vietnamese_text_and_geometry_survive_real_odp_package() {
    let mut doc = Presentation::default();
    let page = Arc::make_mut(&mut doc.slides[0]);
    page.shapes.clear();
    page.shapes.push(Shape {
        id: ShapeId(900),
        text_box: true,
        xfrm: Some(Xfrm::new(45.0, 60.0, 300.0, 90.0)),
        text: Some(TextBody::from_text("Tiếng Việt có dấu\nHàng thứ hai")),
        ..Default::default()
    });
    page.notes = TextBody::from_text("Ghi chú diễn giả");
    let bytes = export(&doc).unwrap();
    let mut package = Package::open(&bytes, &Limits::DEFAULT).unwrap();
    assert_eq!(package.mimetype().as_deref(), Some(mime::PRESENTATION));
    let content = parse(&package.read("content.xml").unwrap().unwrap()).unwrap();
    assert!(content.descendants().any(|e| e.name == "draw:text-box"));
    assert!(!content.descendants().any(|e| e.name == "draw:image"), "text stays editable, not a slide screenshot");
    let (restored, warnings) = import_report(&bytes).unwrap();
    assert!(!warnings.is_empty(), "basic import communicates its limits");
    assert_eq!(restored.slides[0].shapes[0].text.as_ref().unwrap().text(), "Tiếng Việt có dấu\nHàng thứ hai");
    assert_eq!(restored.slides[0].notes.text(), "Ghi chú diễn giả");
    let geometry = restored.slides[0].shapes[0].xfrm.unwrap();
    assert!((geometry.x - 45.0).abs() < 1e-5 && (geometry.w - 300.0).abs() < 1e-5);
}

fn own_fixture(inner: &str) -> Vec<u8> {
    let mut package = PackageWriter::new(mime::PRESENTATION);
    let content = root("office:document-content").with_child(El::new("office:body").with_child(El::new("office:presentation")));
    let xml = content.to_xml().replace("<office:presentation/>", &format!("<office:presentation>{inner}</office:presentation>"));
    package.file("content.xml", "text/xml", xml.as_bytes());
    package.finish().unwrap()
}

#[test]
fn rejects_external_images_bad_dimensions_and_malformed_packages() {
    let external = own_fixture("<draw:page><draw:frame><draw:image xlink:href=\"https://example.invalid/a.png\"/></draw:frame></draw:page>");
    assert!(import_report(&external).unwrap_err().to_string().contains("external image"));
    let huge = own_fixture("<draw:page><draw:rect svg:width=\"NaNpt\"/></draw:page>");
    assert!(import_report(&huge).is_err());
    for bytes in [&b""[..], &b"PK invalid"[..], &b"<xml/>"[..]] {
        assert!(import_report(bytes).is_err());
    }
}

#[test]
fn exporter_refuses_complex_objects_instead_of_flattening_them() {
    let mut doc = Presentation::default();
    let shape = Shape {
        id: ShapeId(900),
        kind: ShapeKind::Table(deckcraft_model::Table::new(2, 2, 300.0, 40.0)),
        xfrm: Some(Xfrm::new(10.0, 10.0, 300.0, 80.0)),
        ..Default::default()
    };
    Arc::make_mut(&mut doc.slides[0]).shapes = vec![shape];
    assert!(export(&doc).unwrap_err().to_string().contains("save as PPTX"));
}

#[test]
fn embedded_picture_bytes_survive_without_external_fetches() {
    let mut doc = Presentation::default();
    let svg = b"<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"10\" height=\"10\"><rect width=\"10\" height=\"10\" fill=\"red\"/></svg>".to_vec();
    let media = doc.add_media("original.svg", "image/svg+xml", svg.clone()).unwrap();
    Arc::make_mut(&mut doc.slides[0]).shapes = vec![Shape {
        id: ShapeId(900),
        kind: ShapeKind::Picture { fill: deckcraft_model::style::PictureFill { media, ..Default::default() } },
        xfrm: Some(Xfrm::new(20.0, 25.0, 150.0, 100.0)),
        ..Default::default()
    }];
    let bytes = export(&doc).unwrap();
    let (restored, _) = import_report(&bytes).unwrap();
    assert!(matches!(restored.slides[0].shapes[0].kind, ShapeKind::Picture { .. }));
    assert_eq!(restored.media.len(), 1);
    assert_eq!(restored.media[0].data.as_slice(), svg.as_slice());
}

#[test]
fn namespace_prefixes_are_not_assumed_and_whitespace_remains_editable() {
    let mut package = PackageWriter::new(mime::PRESENTATION);
    let xml = root("office:document-content").with_child(El::new("office:body").with_child(El::new("office:presentation").with_child(
        El::new("draw:page").with_child(El::new("draw:frame").with_child(El::new("draw:text-box").with_child(
            El::new("text:p").with_text("A").with_child(El::new("text:s").with_attr("text:c", "3")).with_child(El::new("text:span").with_text("B")),
        ))),
    )));
    // Rename qualified names, not the namespace URIs (which also contain "office:").
    let mut xml = xml.to_xml();
    for (before, after) in [("office", "o"), ("draw", "d")] {
        xml = xml
            .replace(&format!("<{before}:"), &format!("<{after}:"))
            .replace(&format!("</{before}:"), &format!("</{after}:"))
            .replace(&format!(" {before}:"), &format!(" {after}:"))
            .replace(&format!("xmlns:{before}="), &format!("xmlns:{after}="));
    }
    package.file("content.xml", "text/xml", xml.as_bytes());
    let (doc, _) = import_report(&package.finish().unwrap()).unwrap();
    assert_eq!(doc.slides[0].shapes[0].text.as_ref().unwrap().text(), "A   B");
    let (again, _) = import_report(&export(&doc).unwrap()).unwrap();
    assert_eq!(again.slides[0].shapes[0].text.as_ref().unwrap().text(), "A   B");
}
