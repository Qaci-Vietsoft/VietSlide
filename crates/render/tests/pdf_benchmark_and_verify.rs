#![cfg(feature = "pdf")]

mod common;

use std::time::Instant;

use common::{
    FIXTURE_FONT_BOLD_PATH, FIXTURE_FONT_REGULAR_PATH, build_30_slide_benchmark_deck,
    build_vietnamese_fixture_deck, load_fixture_fonts, load_fixture_jpg_bytes,
    load_fixture_png_bytes,
};
use model::asset::compute_sha256_hex;
use render::layout::{DisplayItem, build_slide_display_list, transform_point};
use render::pdf::{export_deck_to_pdf_bytes, export_deck_to_pdf_file};

/// Run in release mode for Task 4.3 benchmark & PDF geometry export:
/// `cargo test --release -p render --no-default-features --features pdf --locked --test pdf_benchmark_and_verify -- --ignored --nocapture`
#[test]
#[ignore = "release benchmark and external PDF verification harness"]
fn benchmark_30_slide_pdf_and_emit_verification_artifacts() {
    let mut fonts = load_fixture_fonts();

    // 1. Emit single-slide Vietnamese fixture PDF + CPU DisplayList geometry manifest
    let fixture_deck = build_vietnamese_fixture_deck();
    let fixture_json = fixture_deck.to_json().expect("serialize fixture deck");
    let fixture_sha256 = compute_sha256_hex(fixture_json.as_bytes());

    let dl = build_slide_display_list(&fixture_deck, fixture_deck.slides[0].id, &mut fonts)
        .expect("build fixture display list");

    let out_dir = std::env::temp_dir().join("vietslide_poc_verify");
    std::fs::create_dir_all(&out_dir).expect("create verify dir");
    let pdf_path = out_dir.join("vietnamese_fixture.pdf");
    let pdf_len =
        export_deck_to_pdf_file(&fixture_deck, &mut fonts, &pdf_path).expect("export fixture PDF");
    let pdf_bytes = std::fs::read(&pdf_path).expect("read exported fixture PDF");
    let pdf_sha256 = compute_sha256_hex(&pdf_bytes);

    // Emit structured JSON of CPU DisplayList geometry for Python pypdfium2 comparison
    let mut lines_json = Vec::new();
    let mut rects_json = Vec::new();
    let mut images_json = Vec::new();
    for item in &dl.items {
        match item {
            DisplayItem::Rectangle {
                element_id,
                transform,
                rect,
                ..
            } => {
                let aabb = rect.transformed_aabb(*transform);
                rects_json.push(format!(
                    r#"{{"id":{},"x":{:.3},"y":{:.3},"w":{:.3},"h":{:.3}}}"#,
                    element_id.0, aabb.x, aabb.y, aabb.width, aabb.height
                ));
            }
            DisplayItem::Image {
                element_id,
                transform,
                rect,
                ..
            } => {
                let aabb = rect.transformed_aabb(*transform);
                images_json.push(format!(
                    r#"{{"id":{},"x":{:.3},"y":{:.3},"w":{:.3},"h":{:.3}}}"#,
                    element_id.0, aabb.x, aabb.y, aabb.width, aabb.height
                ));
            }
            DisplayItem::Text {
                transform,
                line_breaks,
                ..
            } => {
                for lb in line_breaks {
                    let (sx, sy) = transform_point(*transform, 0.0, lb.line_y);
                    let (_, top_y) = transform_point(*transform, 0.0, lb.line_top);
                    let escaped = lb.text.replace('\\', "\\\\").replace('"', "\\\"");
                    lines_json.push(format!(
                        r#"{{"line":{},"text":"{}","x":{:.3},"baseline_y":{:.3},"top_y":{:.3},"height":{:.3},"width":{:.3}}}"#,
                        lb.visual_line_index,
                        escaped,
                        sx,
                        sy,
                        top_y,
                        lb.line_height,
                        lb.line_width
                    ));
                }
            }
        }
    }

    let manifest_path = out_dir.join("display_list_geometry.json");
    let manifest_json = format!(
        r#"{{"referenceSize":[1920,1080],"pdfPath":"{}","pdfSha256":"{}","pdfBytes":{},"rects":[{}],"images":[{}],"lines":[{}]}}"#,
        pdf_path.display().to_string().replace('\\', "\\\\"),
        pdf_sha256,
        pdf_len,
        rects_json.join(","),
        images_json.join(","),
        lines_json.join(",")
    );
    std::fs::write(&manifest_path, &manifest_json).expect("write geometry manifest");

    // 2. Benchmark 30-slide PDF export (5 warm-up + 30 measured runs per design.md #9)
    let bench_deck = build_30_slide_benchmark_deck();
    let bench_json = bench_deck.to_json().expect("serialize 30-slide deck");
    let bench_sha256 = compute_sha256_hex(bench_json.as_bytes());

    let warmup_runs = 5usize;
    let measured_runs = 30usize;
    let mut last_len = 0usize;

    for _ in 0..warmup_runs {
        let bytes = export_deck_to_pdf_bytes(&bench_deck, &mut fonts).expect("warmup export");
        last_len = bytes.len();
    }

    let mut timings_ms = Vec::with_capacity(measured_runs);
    for _ in 0..measured_runs {
        let start = Instant::now();
        let bytes = export_deck_to_pdf_bytes(&bench_deck, &mut fonts).expect("measured export");
        let elapsed_ms = start.elapsed().as_secs_f64() * 1000.0;
        last_len = bytes.len();
        timings_ms.push(elapsed_ms);
    }

    timings_ms.sort_by(|a, b| a.total_cmp(b));
    let min_ms = timings_ms[0];
    let max_ms = timings_ms[measured_runs - 1];
    let median_ms = (timings_ms[14] + timings_ms[15]) / 2.0;
    let mean_ms = timings_ms.iter().sum::<f64>() / (measured_runs as f64);
    let p95_idx = ((measured_runs as f64) * 0.95).ceil() as usize - 1;
    let p95_ms = timings_ms[p95_idx.min(measured_runs - 1)];

    let png_sha = compute_sha256_hex(&load_fixture_png_bytes());
    let jpg_sha = compute_sha256_hex(&load_fixture_jpg_bytes());
    let reg_font_sha = compute_sha256_hex(&std::fs::read(FIXTURE_FONT_REGULAR_PATH).unwrap());
    let bold_font_sha = compute_sha256_hex(&std::fs::read(FIXTURE_FONT_BOLD_PATH).unwrap());

    println!("=== VIETSLIDE_PDF_BENCHMARK_BEGIN ===");
    println!("fixture_1slide_sha256={fixture_sha256}");
    println!("fixture_30slide_sha256={bench_sha256}");
    println!("fixture_png_sha256={png_sha}");
    println!("fixture_jpg_sha256={jpg_sha}");
    println!("font_segoeui_regular_sha256={reg_font_sha}");
    println!("font_segoeui_bold_sha256={bold_font_sha}");
    println!("verify_manifest_path={}", manifest_path.display());
    println!("verify_pdf_path={}", pdf_path.display());
    println!("pdf_30slide_bytes={last_len}");
    println!("warmup_runs={warmup_runs}");
    println!("measured_runs={measured_runs}");
    println!("min_ms={min_ms:.3}");
    println!("median_ms={median_ms:.3}");
    println!("mean_ms={mean_ms:.3}");
    println!("p95_ms={p95_ms:.3}");
    println!("max_ms={max_ms:.3}");
    println!("=== VIETSLIDE_PDF_BENCHMARK_END ===");

    assert!(
        p95_ms <= 5000.0,
        "30-slide PDF export p95 {p95_ms:.2}ms exceeded 5000ms target"
    );
}
