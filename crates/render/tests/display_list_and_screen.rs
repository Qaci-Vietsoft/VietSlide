mod common;

use common::{FIXTURE_FONT_FAMILY, build_vietnamese_fixture_deck, load_fixture_fonts};
use render::RenderError;
use render::font::FontRegistry;
use render::layout::{DisplayItem, build_slide_display_list};

#[test]
fn font_provenance_records_sha256_and_rejects_missing_or_corrupt_font() {
    let mut registry = load_fixture_fonts();
    assert_eq!(registry.records().len(), 2);
    for rec in registry.records() {
        assert_eq!(rec.provenance.sha256.len(), 64);
        assert!(rec.provenance.byte_len > 100_000);
        assert!(rec.family.eq_ignore_ascii_case(FIXTURE_FONT_FAMILY));
    }

    // Corrupt / empty font bytes must be rejected explicitly.
    let err = registry
        .register_font_bytes(b"not-a-ttf".to_vec(), "corrupt.ttf", "test")
        .expect_err("corrupt font must fail");
    assert!(matches!(err, RenderError::InvalidFont { .. }));

    // Unregistered font family must fail layout with MissingFont (never silently drop glyphs).
    let mut deck = build_vietnamese_fixture_deck();
    deck.theme.body_font = "NonExistentVietFont".to_string();
    deck.theme.heading_font = "NonExistentVietFont".to_string();
    let slide_id = deck.slides[0].id;
    let err = build_slide_display_list(&deck, slide_id, &mut registry)
        .expect_err("missing font must fail layout");
    assert!(matches!(
        err,
        RenderError::MissingFont { ref family } if family == "NonExistentVietFont"
    ));

    // Empty registry also rejects fixture deck.
    let mut empty = FontRegistry::new_empty();
    let valid_deck = build_vietnamese_fixture_deck();
    let err2 = build_slide_display_list(&valid_deck, valid_deck.slides[0].id, &mut empty)
        .expect_err("empty registry must fail");
    assert!(matches!(err2, RenderError::MissingFont { .. }));
}

#[test]
fn cpu_display_list_resolves_inheritance_vietnamese_glyphs_and_line_breaks() {
    let deck = build_vietnamese_fixture_deck();
    let mut fonts = load_fixture_fonts();
    let dl =
        build_slide_display_list(&deck, deck.slides[0].id, &mut fonts).expect("build display list");

    assert_eq!(dl.slide_width, 1920.0);
    assert_eq!(dl.slide_height, 1080.0);
    assert_eq!(dl.items.len(), 5);

    let mut rect_count = 0usize;
    let mut image_count = 0usize;
    let mut text_count = 0usize;

    for item in &dl.items {
        match item {
            DisplayItem::Rectangle {
                rect, fill, stroke, ..
            } => {
                rect_count += 1;
                assert!(rect.width > 0.0 && rect.height > 0.0);
                assert!(fill.is_some());
                assert!(stroke.is_some());
            }
            DisplayItem::Image {
                rect, clip_rect, ..
            } => {
                image_count += 1;
                assert_eq!(*clip_rect, Some(*rect));
            }
            DisplayItem::Text {
                bounds,
                clip_rect,
                runs,
                line_breaks,
                ..
            } => {
                text_count += 1;
                assert_eq!(*clip_rect, *bounds);
                assert!(
                    line_breaks.len() >= 4,
                    "expected wrapped multi-paragraph Vietnamese text (>=4 visual lines), got {}",
                    line_breaks.len()
                );
                assert!(!runs.is_empty());

                // Verify all runs resolved through provenance-tracked Segoe UI and produced non-zero glyphs.
                let total_glyphs: usize = runs.iter().map(|r| r.glyphs.len()).sum();
                assert!(
                    total_glyphs > 100,
                    "expected >100 shaped glyphs, got {total_glyphs}"
                );

                for run in runs {
                    assert!(run.font_family.eq_ignore_ascii_case(FIXTURE_FONT_FAMILY));
                    assert_eq!(run.font_sha256.len(), 64);
                    // Monotonically non-decreasing X positions along each LTR run.
                    for pair in run.glyphs.windows(2) {
                        assert!(
                            pair[1].x >= pair[0].x - 1e-3,
                            "glyphs out of order: {} -> {}",
                            pair[0].x,
                            pair[1].x
                        );
                    }
                }
            }
        }
    }

    assert_eq!(rect_count, 2);
    assert_eq!(image_count, 2);
    assert_eq!(text_count, 1);
}

#[cfg(feature = "screen")]
#[test]
fn screen_consumer_matches_display_list_glyphs_transforms_and_clips() {
    use render::layout::transform_point;
    use render::screen::{ScreenDrawCommand, ViewportTransform, build_screen_draw_commands};

    let deck = build_vietnamese_fixture_deck();
    let mut fonts = load_fixture_fonts();
    let dl =
        build_slide_display_list(&deck, deck.slides[0].id, &mut fonts).expect("build display list");

    for viewport in [
        ViewportTransform::identity(),
        ViewportTransform::new(40.0, 24.0, 0.5),
    ] {
        let cmds = build_screen_draw_commands(&dl, viewport);
        assert!(matches!(cmds[0], ScreenDrawCommand::Background { .. }));

        // Collect all TextRun commands and verify every glyph position and clip rect
        // matches the CPU DisplayList within < 1e-3 logical units (spec requires < 2.0).
        let mut max_error = 0.0_f64;
        let mut checked_glyphs = 0usize;
        let mut checked_rects = 0usize;
        let mut checked_images = 0usize;

        for item in &dl.items {
            match item {
                DisplayItem::Rectangle {
                    element_id,
                    transform,
                    rect,
                    ..
                } => {
                    let cmd = cmds
                        .iter()
                        .find_map(|c| match c {
                            ScreenDrawCommand::Rectangle {
                                element_id: id,
                                quad,
                                aabb,
                                ..
                            } if id == element_id => Some((quad, aabb)),
                            _ => None,
                        })
                        .expect("matching rectangle draw command");

                    let expected_corners = [
                        transform_point(*transform, rect.x, rect.y),
                        transform_point(*transform, rect.right(), rect.y),
                        transform_point(*transform, rect.right(), rect.bottom()),
                        transform_point(*transform, rect.x, rect.bottom()),
                    ];
                    for (actual, (ex, ey)) in cmd.0.iter().zip(expected_corners.iter()) {
                        let back_x = ((actual.x - viewport.origin_x) / viewport.scale) as f64;
                        let back_y = ((actual.y - viewport.origin_y) / viewport.scale) as f64;
                        max_error = max_error.max((back_x - ex).abs()).max((back_y - ey).abs());
                    }

                    let expected_aabb = rect.transformed_aabb(*transform);
                    let back_min_x = ((cmd.1.min.x - viewport.origin_x) / viewport.scale) as f64;
                    let back_min_y = ((cmd.1.min.y - viewport.origin_y) / viewport.scale) as f64;
                    max_error = max_error
                        .max((back_min_x - expected_aabb.x).abs())
                        .max((back_min_y - expected_aabb.y).abs());
                    checked_rects += 1;
                }
                DisplayItem::Image {
                    element_id,
                    transform,
                    rect,
                    clip_rect,
                    ..
                } => {
                    let (aabb, screen_clip) = cmds
                        .iter()
                        .find_map(|c| match c {
                            ScreenDrawCommand::Image {
                                element_id: id,
                                aabb,
                                clip_rect,
                                ..
                            } if id == element_id => Some((aabb, clip_rect)),
                            _ => None,
                        })
                        .expect("matching image draw command");

                    let expected_aabb = rect.transformed_aabb(*transform);
                    let back_w = (aabb.width() / viewport.scale) as f64;
                    let back_h = (aabb.height() / viewport.scale) as f64;
                    max_error = max_error
                        .max((back_w - expected_aabb.width).abs())
                        .max((back_h - expected_aabb.height).abs());
                    assert_eq!(screen_clip.is_some(), clip_rect.is_some());
                    checked_images += 1;
                }
                DisplayItem::Text {
                    element_id,
                    transform,
                    clip_rect,
                    runs,
                    ..
                } => {
                    let text_cmds: Vec<_> = cmds
                        .iter()
                        .filter_map(|c| match c {
                            ScreenDrawCommand::TextRun {
                                element_id: id,
                                clip_rect,
                                glyphs,
                                ..
                            } if id == element_id => Some((clip_rect, glyphs)),
                            _ => None,
                        })
                        .collect();
                    assert_eq!(text_cmds.len(), runs.len());

                    let expected_clip = clip_rect.transformed_aabb(*transform);
                    for ((screen_clip, screen_glyphs), run) in text_cmds.iter().zip(runs.iter()) {
                        let back_clip_x =
                            ((screen_clip.min.x - viewport.origin_x) / viewport.scale) as f64;
                        let back_clip_y =
                            ((screen_clip.min.y - viewport.origin_y) / viewport.scale) as f64;
                        let back_clip_w = (screen_clip.width() / viewport.scale) as f64;
                        let back_clip_h = (screen_clip.height() / viewport.scale) as f64;
                        max_error = max_error
                            .max((back_clip_x - expected_clip.x).abs())
                            .max((back_clip_y - expected_clip.y).abs())
                            .max((back_clip_w - expected_clip.width).abs())
                            .max((back_clip_h - expected_clip.height).abs());

                        assert_eq!(screen_glyphs.len(), run.glyphs.len());
                        for (sg, lg) in screen_glyphs.iter().zip(run.glyphs.iter()) {
                            assert_eq!(sg.glyph_id, lg.glyph_id);
                            let (ex, ey) =
                                transform_point(*transform, lg.x + lg.x_offset, lg.y - lg.y_offset);
                            let back_x = ((sg.pos.x - viewport.origin_x) / viewport.scale) as f64;
                            let back_y = ((sg.pos.y - viewport.origin_y) / viewport.scale) as f64;
                            max_error = max_error.max((back_x - ex).abs()).max((back_y - ey).abs());
                            checked_glyphs += 1;
                        }
                    }
                }
            }
        }

        assert_eq!(checked_rects, 2);
        assert_eq!(checked_images, 2);
        assert!(checked_glyphs > 100);
        assert!(
            max_error < 1e-3,
            "screen consumer geometry error {max_error} exceeded tolerance"
        );
    }
}
