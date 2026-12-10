#![cfg(feature = "pdf")]

mod common;

use common::{build_30_slide_benchmark_deck, build_vietnamese_fixture_deck, load_fixture_fonts};
use render::RenderError;
use render::pdf::{export_deck_to_pdf_bytes, export_deck_to_pdf_file};

fn count_subslice(haystack: &[u8], needle: &[u8]) -> usize {
    if needle.is_empty() || haystack.len() < needle.len() {
        return 0;
    }
    haystack
        .windows(needle.len())
        .filter(|w| *w == needle)
        .count()
}

#[test]
fn headless_pdf_exports_vietnamese_text_embedded_font_and_images_without_gpu() {
    let deck = build_vietnamese_fixture_deck();
    let mut fonts = load_fixture_fonts();

    let pdf_bytes =
        export_deck_to_pdf_bytes(&deck, &mut fonts).expect("headless PDF export must succeed");

    // Basic PDF container structure
    assert!(pdf_bytes.starts_with(b"%PDF-"), "missing PDF header");
    assert!(
        count_subslice(&pdf_bytes, b"%%EOF") >= 1,
        "missing PDF EOF marker"
    );

    // Embedded TrueType/CID font + ToUnicode CMap for Vietnamese text extraction
    assert!(
        count_subslice(&pdf_bytes, b"/FontFile2") >= 1
            || count_subslice(&pdf_bytes, b"/FontFile3") >= 1,
        "expected embedded font stream in PDF"
    );
    assert!(
        count_subslice(&pdf_bytes, b"/ToUnicode") >= 1,
        "expected ToUnicode CMap so Vietnamese text remains readable/extractable"
    );

    // Both PNG and JPEG images embedded as PDF Image XObjects
    let image_xobjects = count_subslice(&pdf_bytes, b"/Subtype/Image")
        + count_subslice(&pdf_bytes, b"/Subtype /Image");
    assert!(
        image_xobjects >= 2,
        "expected at least 2 embedded image XObjects (PNG + JPEG), found {image_xobjects}"
    );

    // Exact 16:9 MediaBox [0 0 1920 1080]
    assert!(
        count_subslice(&pdf_bytes, b"1920") >= 1 && count_subslice(&pdf_bytes, b"1080") >= 1,
        "expected 1920x1080 page dimensions in PDF"
    );
}

#[test]
fn font_error_does_not_overwrite_existing_pdf_file() {
    let temp_dir =
        std::env::temp_dir().join(format!("vietslide_pdf_atomic_test_{}", std::process::id()));
    std::fs::create_dir_all(&temp_dir).expect("create temp test dir");
    let target_pdf = temp_dir.join("existing_presentation.pdf");

    let sentinel = b"%PDF-1.7\n%SENTINEL_VALID_EXISTING_PDF\n%%EOF\n";
    std::fs::write(&target_pdf, sentinel).expect("write existing sentinel PDF");

    // Attempt export with missing font family.
    let mut bad_deck = build_vietnamese_fixture_deck();
    bad_deck.theme.body_font = "MissingFontShouldFail".to_string();
    bad_deck.theme.heading_font = "MissingFontShouldFail".to_string();
    let mut fonts = load_fixture_fonts();

    let err = export_deck_to_pdf_file(&bad_deck, &mut fonts, &target_pdf)
        .expect_err("missing font must fail PDF export");
    assert!(matches!(
        err,
        RenderError::MissingFont { ref family } if family == "MissingFontShouldFail"
    ));

    // Existing PDF file MUST remain byte-for-byte untouched!
    let after_error = std::fs::read(&target_pdf).expect("read sentinel after error");
    assert_eq!(
        after_error.as_slice(),
        sentinel,
        "failed export overwrote existing PDF file!"
    );

    // Now export a valid deck to the same path -> must atomically replace with valid PDF.
    let good_deck = build_vietnamese_fixture_deck();
    let written = export_deck_to_pdf_file(&good_deck, &mut fonts, &target_pdf)
        .expect("valid export must atomically replace target");
    assert!(written > 1024);

    let after_success = std::fs::read(&target_pdf).expect("read replaced PDF");
    assert_eq!(after_success.len(), written);
    assert!(after_success.starts_with(b"%PDF-"));

    // Verify no leftover temp files remain in temp_dir.
    let entries: Vec<_> = std::fs::read_dir(&temp_dir)
        .expect("read temp dir")
        .filter_map(|e| e.ok())
        .collect();
    assert_eq!(entries.len(), 1, "expected no leftover temp files");

    let _ = std::fs::remove_dir_all(&temp_dir);
}

#[test]
fn headless_pdf_exports_30_slides_cleanly() {
    let deck = build_30_slide_benchmark_deck();
    let mut fonts = load_fixture_fonts();

    let pdf_bytes = export_deck_to_pdf_bytes(&deck, &mut fonts)
        .expect("30-slide headless PDF export must succeed");
    assert!(pdf_bytes.starts_with(b"%PDF-"));
    let total_page_tokens =
        count_subslice(&pdf_bytes, b"/Type/Page") + count_subslice(&pdf_bytes, b"/Type /Page");
    let pages_tree_tokens =
        count_subslice(&pdf_bytes, b"/Type/Pages") + count_subslice(&pdf_bytes, b"/Type /Pages");
    assert_eq!(
        total_page_tokens.saturating_sub(pages_tree_tokens),
        30,
        "expected exactly 30 PDF pages"
    );
}
