//! `deckcraft-cli convert` writes the format OUT's extension names, or fails without writing.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn cli(args: &[&Path]) -> Output {
    Command::new(crate::deckcraft_cli()).args(args).output().unwrap()
}

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("deckcraft-cli-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn convert_rejects_output_formats_it_cannot_write_faithfully() {
    let dir = temp_dir("convert-unsupported");
    let input = dir.join("in.pptx");
    let out = Command::new(crate::deckcraft_cli()).args(["run", "--sample", "--export"]).arg(&input).output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));

    // ODP is written for basic decks only: the sample's transitions and animations would be lost,
    // so it is refused with the reason and nothing is written.
    let target = dir.join("out.odp");
    let out = cli(&[Path::new("convert"), &input, &target]);
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success() && err.contains("ODP") && err.contains("PPTX"), "out.odp: {err}");
    assert!(!target.exists(), "out.odp: nothing is written");

    for name in ["out.bmp", "out.svg", "out.outline", "out"] {
        let target = dir.join(name);
        let out = cli(&[Path::new("convert"), &input, &target]);
        assert!(!out.status.success(), "{name}: convert should fail");
        let err = String::from_utf8_lossy(&out.stderr);
        assert!(err.contains("unsupported output format") && err.contains(".pptx"), "{name}: {err}");
        assert!(!target.exists(), "{name}: nothing is written");
    }

    let target = dir.join("out.deckcraft");
    let out = cli(&[Path::new("convert"), &input, &target]);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert!(std::fs::read(&target).unwrap().starts_with(b"PK\x03\x04"));

    let target = dir.join("out.txt");
    let out = cli(&[Path::new("convert"), &input, &target]);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert!(!std::fs::read(&target).unwrap().starts_with(b"PK"), "an outline is text, not a zip");

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn run_refuses_an_odp_path_that_would_lose_content_before_writing() {
    let dir = temp_dir("run-unsupported");
    for flag in ["--save", "--export"] {
        let target = dir.join("deck.odp");
        let out = Command::new(crate::deckcraft_cli()).args(["run", "--sample", flag]).arg(&target).output().unwrap();
        assert!(!out.status.success(), "{flag}: run should fail");
        // The sample has transitions and animations that basic ODP cannot keep.
        let err = String::from_utf8_lossy(&out.stderr);
        assert!(err.contains("ODP") && err.contains("PPTX"), "{flag}: {err}");
        assert!(!target.exists(), "{flag}: nothing is written");
    }
    let _ = std::fs::remove_dir_all(&dir);
}
