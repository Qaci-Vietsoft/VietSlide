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
    assert!(warnings.is_empty(), "VietSlide reads back everything it writes: {warnings:?}");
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
fn external_images_are_reported_and_bad_dimensions_and_packages_rejected() {
    let external = own_fixture("<draw:page><draw:frame><draw:image xlink:href=\"https://example.invalid/a.png\"/></draw:frame></draw:page>");
    let (doc, warnings) = import_report(&external).unwrap();
    assert!(doc.media.is_empty() && doc.slides[0].shapes.is_empty(), "an external picture is never loaded");
    assert!(warnings.iter().any(|w| w.contains("external image")) && warnings[0].contains("Keep the original"), "{warnings:?}");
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

#[test]
fn simplified_export_keeps_shapes_editable_and_draws_the_rest_as_pictures() {
    let mut doc = Presentation::default();
    let mut bullets = TextBody::from_text("Một\nHai");
    for p in &mut bullets.paragraphs {
        p.props.bullet = Some(deckcraft_model::text::Bullet::Char { char: "•".into() });
        p.props.align = Some(deckcraft_model::text::Align::Center);
    }
    let mut turned = Xfrm::new(100.0, 60.0, 200.0, 80.0);
    turned.rot = 30.0;
    let card = Shape {
        id: ShapeId(900),
        xfrm: Some(turned),
        geom: Geom::Preset { name: "roundRect".into(), adj: vec![20_000.0] },
        fill: Some(Fill::solid(ColorRef::rgb(deckcraft_model::Rgba::rgb(20, 90, 200)))),
        text: Some(bullets),
        ..Default::default()
    };
    let table = Shape {
        id: ShapeId(901),
        kind: ShapeKind::Table(deckcraft_model::Table::new(2, 2, 300.0, 40.0)),
        xfrm: Some(Xfrm::new(10.0, 200.0, 300.0, 80.0)),
        ..Default::default()
    };
    let slide = Arc::make_mut(&mut doc.slides[0]);
    slide.shapes = vec![card, table];
    slide.hidden = true;
    let raster = |_: usize, part: Part<'_>| {
        assert!(matches!(part, Part::Shape(s) if s.id == ShapeId(901)), "only the table needs a picture");
        Some(Picture { png: vec![0x89, b'P', b'N', b'G'], x: 10.0, y: 200.0, w: 300.0, h: 80.0 })
    };
    let (bytes, changes) = export_simplified(&doc, &raster).unwrap();
    assert!(changes.pictures.contains("tables") && changes.dropped.is_empty(), "{changes:?}");
    assert!(is_own(&bytes));
    let (back, warnings) = import_report(&bytes).unwrap();
    assert!(warnings.is_empty(), "{warnings:?}");
    let [card, picture] = &back.slides[0].shapes[..] else { panic!("two objects") };
    assert!(back.slides[0].hidden);
    assert_eq!(card.geom.preset_name(), Some("roundRect"));
    let x = card.xfrm.unwrap();
    assert!((x.rot - 30.0).abs() < 1e-3 && (x.x - 100.0).abs() < 1e-3 && (x.y - 60.0).abs() < 1e-3, "{x:?}");
    let text = card.text.as_ref().unwrap();
    assert_eq!(text.text(), "Một\nHai");
    assert!(text.paragraphs.iter().all(|p| matches!(p.props.bullet, Some(deckcraft_model::text::Bullet::Char { .. }))));
    assert_eq!(text.paragraphs[0].props.align, Some(deckcraft_model::text::Align::Center));
    assert!(matches!(picture.kind, ShapeKind::Picture { .. }));
}

/// What office programs write and the reader once gave up on: one such object cost the whole file.
#[test]
fn objects_from_other_programs_do_not_stop_the_file_from_opening() {
    let mut package = PackageWriter::new(mime::PRESENTATION);
    let content = root("office:document-content").with_child(El::new("office:body").with_child(El::new("office:presentation"))).to_xml();
    let page = r##"<draw:page draw:master-page-name="M"><draw:g><draw:rect svg:x="1cm" svg:y="1cm" svg:width="4cm" svg:height="2cm"><text:p>Trong nhóm</text:p></draw:rect></draw:g><draw:line svg:x1="1cm" svg:y1="5cm" svg:x2="9cm" svg:y2="5cm"/><draw:rect svg:width="0cm" svg:height="0cm"/><draw:frame svg:width="8cm" svg:height="4cm"><table:table><table:table-column table:number-columns-repeated="2"/><table:table-row><table:table-cell><text:p>A1</text:p></table:table-cell><table:table-cell><text:p>B1</text:p></table:table-cell></table:table-row></table:table></draw:frame><draw:frame presentation:style-name="pr"><draw:text-box><text:p text:style-name="half">Tiêu đề</text:p></draw:text-box></draw:frame></draw:page>"##;
    let content = content.replace("<office:presentation/>", &format!("<office:presentation>{page}</office:presentation>"));
    let styles = r##"<office:automatic-styles><style:style style:name="bg" style:family="drawing-page"><style:drawing-page-properties draw:fill="solid" draw:fill-color="#102030"/></style:style><style:style style:name="pr" style:family="presentation"><style:text-properties fo:font-size="40pt"/></style:style><style:style style:name="half" style:family="paragraph"><style:text-properties fo:font-size="50%"/></style:style></office:automatic-styles><office:master-styles><style:master-page style:name="M" draw:style-name="bg"/></office:master-styles>"##;
    let styles = root("office:document-styles").with_child(El::new("office:styles")).to_xml().replace("<office:styles/>", styles);
    package.file("content.xml", "text/xml", content.as_bytes());
    package.file("styles.xml", "text/xml", styles.as_bytes());
    let (doc, warnings) = import_report(&package.finish().unwrap()).unwrap();
    let slide = &doc.slides[0];
    assert_eq!(slide.shapes.len(), 4, "group content, line, table and title: {warnings:?}");
    assert_eq!(slide.shapes[0].text.as_ref().unwrap().text(), "Trong nhóm");
    assert_eq!(slide.shapes[1].geom.preset_name(), Some("line"));
    let ShapeKind::Table(table) = &slide.shapes[2].kind else { panic!("a table") };
    assert_eq!(table.cell(0, 1).unwrap().text.text(), "B1");
    assert_eq!(slide.shapes[3].text.as_ref().unwrap().paragraphs[0].def_props.size, Some(40.0));
    assert!(slide.background.is_some(), "the master page's background");
    assert!(!is_own(&own_fixture("<draw:page/>")));
}
