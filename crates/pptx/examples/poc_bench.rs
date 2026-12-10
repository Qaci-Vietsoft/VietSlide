use std::fs;
use std::time::Instant;

use pptx::{
    PackageLimits, SaveCoordinator, SaveMode, build_fresh_package, fixture, open_pptx_staged,
};

fn percentile_ms(samples_ms: &mut [f64], p: f64) -> f64 {
    samples_ms.sort_by(|a, b| a.total_cmp(b));
    let idx = ((samples_ms.len() as f64 - 1.0) * p).round() as usize;
    samples_ms[idx.min(samples_ms.len() - 1)]
}

fn main() {
    let out_dir = std::env::temp_dir().join("vietslide_poc_pptx");
    fs::create_dir_all(&out_dir).expect("create temp poc dir");

    // 1. Deterministic basic-v1.pptx
    let basic_deck = fixture::build_basic_v1_deck();
    let basic_bytes = build_fresh_package(&basic_deck)
        .expect("build basic-v1")
        .to_zip_bytes()
        .expect("zip basic-v1");
    let basic_sha = model::asset::compute_sha256_hex(&basic_bytes);
    let basic_path = out_dir.join("basic-v1.pptx");
    let coord = SaveCoordinator::new();
    coord
        .save_atomic(&basic_path, &basic_bytes)
        .expect("save basic-v1");

    // 2. Deterministic 30-slide benchmark fixture
    let bench_deck = fixture::build_30_slide_benchmark_deck();
    let bench_bytes = build_fresh_package(&bench_deck)
        .expect("build bench-30")
        .to_zip_bytes()
        .expect("zip bench-30");
    let bench_sha = model::asset::compute_sha256_hex(&bench_bytes);
    let bench_path = out_dir.join("bench-30-slides.pptx");
    coord
        .save_atomic(&bench_path, &bench_bytes)
        .expect("save bench-30");

    // First-read timing (warm OS page cache; OS cache flush not run without admin elevation)
    let t_first_read = Instant::now();
    let raw = fs::read(&bench_path).expect("read bench-30");
    let first_staged = open_pptx_staged(&raw, PackageLimits::default()).expect("open bench-30");
    let first_total_ms = t_first_read.elapsed().as_secs_f64() * 1000.0;
    let first_slide_cold_ms = first_staged.first_slide_duration.as_secs_f64() * 1000.0;
    let full_load_cold_ms = first_staged.full_load_duration.as_secs_f64() * 1000.0;

    // 5 warm-up runs
    let save_target = out_dir.join("bench-30-save-target.pptx");
    for _ in 0..5 {
        let bytes = fs::read(&bench_path).unwrap();
        let staged = open_pptx_staged(&bytes, PackageLimits::default()).unwrap();
        let out = staged
            .document
            .save_to_bytes(SaveMode::PreserveInPlace)
            .unwrap();
        coord.save_atomic(&save_target, &out.bytes).unwrap();
    }

    // 30 measured runs
    let mut open_first_ms = Vec::with_capacity(30);
    let mut open_full_ms = Vec::with_capacity(30);
    let mut save_ms = Vec::with_capacity(30);

    for _ in 0..30 {
        let t0 = Instant::now();
        let bytes = fs::read(&bench_path).unwrap();
        let io_ms = t0.elapsed().as_secs_f64() * 1000.0;
        let staged = open_pptx_staged(&bytes, PackageLimits::default()).unwrap();
        open_first_ms.push(io_ms + staged.first_slide_duration.as_secs_f64() * 1000.0);
        open_full_ms.push(io_ms + staged.full_load_duration.as_secs_f64() * 1000.0);

        let ts = Instant::now();
        let out = staged
            .document
            .save_to_bytes(SaveMode::PreserveInPlace)
            .unwrap();
        coord.save_atomic(&save_target, &out.bytes).unwrap();
        save_ms.push(ts.elapsed().as_secs_f64() * 1000.0);
    }

    let p50_first = percentile_ms(&mut open_first_ms.clone(), 0.50);
    let p95_first = percentile_ms(&mut open_first_ms.clone(), 0.95);
    let p50_full = percentile_ms(&mut open_full_ms.clone(), 0.50);
    let p95_full = percentile_ms(&mut open_full_ms.clone(), 0.95);
    let p50_save = percentile_ms(&mut save_ms.clone(), 0.50);
    let p95_save = percentile_ms(&mut save_ms.clone(), 0.95);

    println!("=== VietSlide Phase 0 PPTX PoC Benchmark (Release) ===");
    println!("basic_v1_path={}", basic_path.display());
    println!("basic_v1_bytes={}", basic_bytes.len());
    println!("basic_v1_sha256={basic_sha}");
    println!("bench_30_path={}", bench_path.display());
    println!("bench_30_bytes={}", bench_bytes.len());
    println!("bench_30_sha256={bench_sha}");
    println!(
        "initial_run_ms: total={first_total_ms:.2}, first_slide={first_slide_cold_ms:.2}, full_load={full_load_cold_ms:.2}"
    );
    println!("open_to_first_slide_ms (n=30, warm): p50={p50_first:.2}, p95={p95_first:.2}");
    println!("open_full_load_ms      (n=30, warm): p50={p50_full:.2}, p95={p95_full:.2}");
    println!("atomic_save_ms         (n=30, warm): p50={p50_save:.2}, p95={p95_save:.2}");
}
