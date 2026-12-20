//! Parameters a command used to store or quietly replace (audit 2026-12-20): each is now refused
//! with a reason, or limited to what a saved presentation can hold, and a refusal changes nothing.

use deckcraft_model::text::Action;
use deckcraft_model::{ShapeKind, Xfrm};
use serde_json::{Value, json};

use crate::Session;

fn with_box() -> (Session, Value) {
    let mut s = Session::with_new();
    let id = s.execute("shape.insert", &json!({"preset": "rect", "rect": [100, 100, 200, 100], "text": "Hi"})).unwrap()["id"].clone();
    (s, id)
}

fn shape_count(s: &Session) -> usize {
    s.doc().unwrap().doc.slides[0].shapes.len()
}

/// BUG-0010, BUG-0050: an address that runs a script or embeds data, or no address at all, is
/// refused for links and action settings; web, e-mail and file links still work.
#[test]
fn links_refuse_script_data_and_empty_addresses() {
    for url in ["javascript:alert(1)", " JavaScript:alert(1)", "java\tscript:alert(1)", "vbscript:msgbox", "data:text/html,<b>x</b>", "", "   "] {
        let (mut s, id) = with_box();
        assert!(s.execute("insert.hyperlink", &json!({"url": url, "id": id})).is_err(), "{url:?} must be refused");
        assert!(s.execute("shape.action", &json!({"action": "url", "url": url, "id": id})).is_err(), "{url:?} must be refused");
        assert!(s.doc().unwrap().doc.slides[0].shapes.iter().all(|sh| sh.click.is_none() && sh.hover.is_none()), "{url:?} left a link");
    }
    for url in ["https://example.org", "mailto:a@example.org", "file:///C:/deck/notes.docx", "notes.docx"] {
        let (mut s, id) = with_box();
        s.execute("insert.hyperlink", &json!({"url": url, "id": id})).unwrap();
        let link = s.doc().unwrap().doc.slides[0].shapes.iter().find_map(|sh| sh.click.clone()).unwrap();
        assert_eq!(link.action, Action::Url { url: url.into() });
    }
}

/// BUG-0012: positions and sizes are limited to what PPTX can save (32-bit EMU).
#[test]
fn huge_positions_are_limited_to_what_a_file_can_hold() {
    let mut s = Session::with_new();
    s.execute("shape.insert", &json!({"preset": "rect", "rect": [1e9, -1e9, 1e9, 1e9]})).unwrap();
    let xfrm: Xfrm = s.doc().unwrap().doc.slides[0].shapes.last().unwrap().xfrm.unwrap();
    let emu = |pt: f64| pt * 12_700.0;
    for v in [xfrm.x, xfrm.y, xfrm.w, xfrm.h] {
        assert!(emu(v.abs()) <= f64::from(i32::MAX), "{v} pt does not fit a saved file");
    }
    assert!(xfrm.x > 0.0 && xfrm.y < 0.0, "the direction is kept");
}

/// BUG-0049, BUG-0052, BUG-0048: an unknown chart type or diagram kind is refused instead of
/// becoming a column chart or a process diagram, and an explicitly empty chart is refused.
#[test]
fn unknown_chart_types_and_diagram_kinds_and_empty_charts_are_refused() {
    let mut s = Session::with_new();
    let before = shape_count(&s);
    assert!(s.execute("insert.chart", &json!({"type": "banana_chart", "categories": ["A"], "series": [{"name": "S", "values": [1]}]})).is_err());
    assert!(s.execute("insert.chart", &json!({"type": "column", "categories": [], "series": []})).is_err());
    assert!(s.execute("insert.smartArt", &json!({"kind": "unknown_smartart_xyz", "items": ["A"]})).is_err());
    assert_eq!(shape_count(&s), before, "a refusal inserts nothing");
    // Every type the chart menus offer, by the name they send, and the sample chart, still work.
    let id = s.execute("insert.chart", &json!({})).unwrap()["id"].clone();
    for kind in deckcraft_model::chart::ChartType::MAIN.iter().chain(deckcraft_model::chart::ChartType::OFFICE_2016.iter()) {
        s.execute("chart.type", &json!({"type": format!("{kind:?}"), "id": id})).unwrap_or_else(|e| panic!("{kind:?}: {e}"));
        let shape = s.doc().unwrap().doc.slides[0].shapes.iter().find(|sh| json!(sh.id.0) == id).cloned().unwrap();
        assert!(matches!(&shape.kind, ShapeKind::Chart(c) if c.kind == *kind), "{kind:?}");
    }
    assert!(s.execute("chart.type", &json!({"type": "nope", "id": id})).is_err());
    s.execute("insert.smartArt", &json!({"kind": "cycle", "items": []})).unwrap();
}

/// BUG-0059, BUG-0060: a custom show needs a name and slides that exist.
#[test]
fn custom_shows_need_a_name_and_real_slides() {
    let mut s = Session::with_new();
    for bad in [
        json!({"name": "Bad", "slides": [999]}),
        json!({"name": "", "slides": [0]}),
        json!({"name": "  ", "slides": [0]}),
        json!({"name": "None", "slides": []}),
        json!({"name": "Neg", "slides": [-1]}),
    ] {
        assert!(s.execute("show.customShow", &bad).is_err(), "{bad}");
    }
    assert!(s.doc().unwrap().doc.custom_shows.is_empty(), "a refusal adds no show");
    s.execute("show.customShow", &json!({"name": "Short", "slides": [0]})).unwrap();
    assert_eq!(s.doc().unwrap().doc.custom_shows.len(), 1);
    s.execute("show.customShow", &json!({"name": "Short", "delete": true})).unwrap();
    assert!(s.doc().unwrap().doc.custom_shows.is_empty(), "delete needs no slides");
}

/// BUG-0039, BUG-0042, BUG-0056: blank comments and unknown themes are refused; a blank section
/// name is the default name.
#[test]
fn blank_comments_unknown_themes_and_blank_section_names() {
    let mut s = Session::with_new();
    assert!(s.execute("comment.add", &json!({"text": ""})).is_err());
    assert!(s.execute("comment.add", &json!({"text": "  \n"})).is_err());
    assert!(s.doc().unwrap().doc.slides[0].comments.is_empty());
    let docs = s.documents().len();
    assert!(s.execute("file.new", &json!({"theme": "nonexistent_theme_xyz"})).is_err());
    assert_eq!(s.documents().len(), docs, "no document was opened");
    s.execute("section.add", &json!({"name": "  "})).unwrap();
    assert_eq!(s.doc().unwrap().doc.sections.last().unwrap().name, "Untitled Section");
}

/// BUG-0038: a refused recipe preview names the preview, not the apply command, so a script
/// reading the error knows which call failed.
#[test]
fn recipe_preview_errors_name_the_preview() {
    let mut s = Session::with_new();
    for cmd in ["design.previewRecipe", "design.applyRecipe"] {
        let err = s.execute(cmd, &json!({"recipeId": 7})).expect_err("an invalid recipe input is refused");
        match err {
            crate::EngineError::BadParams { cmd: named, .. } => assert_eq!(named, cmd),
            other => panic!("{cmd}: unexpected error {other:?}"),
        }
    }
}
