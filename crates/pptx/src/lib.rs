//! PPTX subset reader/writer, package graph preservation, asset GC roots, and OS-aware atomic save.

pub mod atomic_save;
pub mod error;
pub mod fixture;
pub mod gc;
mod layout_io;
pub mod ooxml;
pub mod package;
pub mod patch;
mod sections;
mod slide_visibility;

pub use image;
pub use quick_xml;
pub use zip;

pub use atomic_save::{
    AtomicSaveResult, FaultInjector, FaultPoint, NoopFaultInjector, RevisionSaveTracker,
    SaveCoordinator, SingleFaultInjector,
};
pub use error::{AtomicSaveError, LostFeature, PptxError, SaveMode};
pub use gc::{
    AssetGcRoots, InFlightSnapshotGuard, InFlightSnapshotRegistry, collect_unused_assets,
    export_isolated_pptx,
};
pub use ooxml::{EMU_PER_UNIT, build_fresh_package};
pub use package::{
    ContentTypes, PackageLimits, PackageRelGraph, PptxPackage, Relationship, TargetMode,
    normalize_part_path, resolve_rel_target,
};
pub use patch::{
    PptxDocument, SaveOutput, SlideBinding, StagedOpenResult, open_pptx_bytes, open_pptx_staged,
};

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;
    use std::fs;
    use std::io::{self, Cursor, Write};
    use std::path::PathBuf;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicU64, Ordering};

    use model::{
        AffineTransform, Deck, Element, ElementKind, ImageElement, ImageFormat, TextElement,
    };
    use zip::write::SimpleFileOptions;
    use zip::{CompressionMethod, ZipWriter};

    static TEST_DIR_COUNTER: AtomicU64 = AtomicU64::new(1);

    fn temp_test_dir(label: &str) -> PathBuf {
        let seq = TEST_DIR_COUNTER.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "vietslide_pptx_test_{}_{}_{}",
            label,
            std::process::id(),
            seq
        ));
        fs::create_dir_all(&dir).expect("create temp test dir");
        dir
    }

    fn make_raw_zip(entries: &[(&str, &[u8])]) -> Vec<u8> {
        let mut cursor = Cursor::new(Vec::new());
        {
            let mut writer = ZipWriter::new(&mut cursor);
            let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
            for (name, data) in entries {
                writer.start_file(*name, opts).unwrap();
                writer.write_all(data).unwrap();
            }
            writer.finish().unwrap();
        }
        cursor.into_inner()
    }

    // =========================================================================
    // Task 5.1: Reader/Writer Subset + PackageRelGraph + Security Invariants
    // =========================================================================

    #[test]
    fn t5_1_roundtrip_subset_deck_vietnamese_images_and_rectangle() {
        let deck = fixture::build_basic_v1_deck();
        let pkg = build_fresh_package(&deck).expect("build fresh package");
        let bytes = pkg.to_zip_bytes().expect("serialize zip");

        let opened = open_pptx_bytes(&bytes, PackageLimits::default()).expect("open pptx");
        assert_eq!(opened.deck.slide_width, 1920.0);
        assert_eq!(opened.deck.slide_height, 1080.0);
        assert_eq!(opened.deck.slides.len(), 1);
        assert_eq!(opened.deck.slides[0].elements.len(), 4);
        assert_eq!(opened.deck.assets.len(), 2);

        // Verify Vietnamese NFC + NFD text preserved
        match &opened.deck.slides[0].elements[0].kind {
            ElementKind::Text(t) => {
                assert_eq!(t.paragraphs.len(), 2);
                assert!(
                    t.paragraphs[0].runs[0]
                        .text
                        .contains("Tiếng Việt chuẩn NFC")
                );
                assert!(
                    t.paragraphs[1].runs[0]
                        .text
                        .contains("Tie\u{0302}\u{0301}ng Vie\u{0323}\u{0302}t NFD")
                );
            }
            other => panic!("expected Text, got {other:?}"),
        }

        // Verify geometry within < 1 logical unit (actually exact at 6350 EMU/unit)
        let orig_el = &deck.slides[0].elements[1];
        let rt_el = &opened.deck.slides[0].elements[1];
        assert!((orig_el.local_transform.tx() - rt_el.local_transform.tx()).abs() < 1e-6);
        assert!((orig_el.local_transform.ty() - rt_el.local_transform.ty()).abs() < 1e-6);
        assert!((orig_el.width - rt_el.width).abs() < 1e-6);
        assert!((orig_el.height - rt_el.height).abs() < 1e-6);

        // Verify content types and relationships are complete
        let src_pkg = opened.source_package.as_ref().unwrap();
        assert!(src_pkg.graph.validate(&src_pkg.parts).is_ok());
        assert!(
            src_pkg
                .graph
                .content_types
                .content_type_for("ppt/presentation.xml")
                .is_some()
        );
        assert!(
            src_pkg
                .graph
                .content_types
                .content_type_for("ppt/slides/slide1.xml")
                .is_some()
        );
    }

    #[test]
    fn t5_1_enforces_zip_entry_count_and_uncompressed_size_limits() {
        let deck = fixture::build_basic_v1_deck();
        let bytes = build_fresh_package(&deck).unwrap().to_zip_bytes().unwrap();

        let tight_entries = PackageLimits {
            max_entries: 3,
            ..PackageLimits::default()
        };
        assert!(matches!(
            PptxPackage::from_zip_bytes(&bytes, tight_entries),
            Err(PptxError::TooManyEntries { .. })
        ));

        let tight_total = PackageLimits {
            max_total_uncompressed_bytes: 512,
            ..PackageLimits::default()
        };
        assert!(matches!(
            PptxPackage::from_zip_bytes(&bytes, tight_total),
            Err(PptxError::UncompressedSizeLimitExceeded { .. })
        ));

        let tight_single = PackageLimits {
            max_single_entry_bytes: 128,
            ..PackageLimits::default()
        };
        assert!(matches!(
            PptxPackage::from_zip_bytes(&bytes, tight_single),
            Err(PptxError::SingleEntrySizeLimitExceeded { .. })
        ));
    }

    #[test]
    fn t5_1_blocks_path_traversal_and_unsafe_paths() {
        for bad in [
            "../evil.xml",
            "ppt/../../evil.xml",
            "/etc/passwd",
            "\\windows\\system32\\cmd.exe",
            "C:\\Users\\evil.xml",
            "ppt\\slides\\slide1.xml",
            "ppt/./slides/slide1.xml",
            "ppt//slides/slide1.xml",
            "ppt/bad\0name.xml",
        ] {
            assert!(
                matches!(normalize_part_path(bad), Err(PptxError::InvalidPath { .. })),
                "expected InvalidPath for {bad:?}"
            );
        }

        // Relationship target escaping package root
        assert!(matches!(
            resolve_rel_target("ppt/slides/slide1.xml", "../../../etc/passwd"),
            Err(PptxError::InvalidPath { .. })
        ));

        // ZIP containing traversal entry is rejected before reading parts
        let evil_zip = make_raw_zip(&[("../escape.txt", b"pwned")]);
        assert!(matches!(
            PptxPackage::from_zip_bytes(&evil_zip, PackageLimits::default()),
            Err(PptxError::InvalidPath { .. })
        ));
    }

    #[test]
    fn t5_1_external_relationships_recorded_and_never_fetched() {
        let deck = fixture::build_basic_v1_deck();
        let mut pkg = build_fresh_package(&deck).unwrap();

        // Inject an external hyperlink relationship pointing to an unreachable non-routable host.
        pkg.graph
            .rels
            .entry("ppt/slides/slide1.xml".to_string())
            .or_default()
            .push(Relationship {
                id: "rId99".to_string(),
                rel_type:
                    "http://schemas.openxmlformats.org/officeDocument/2006/relationships/hyperlink"
                        .to_string(),
                target: "https://invalid.example.test/never-fetch-me".to_string(),
                resolved_target: None,
                target_mode: TargetMode::External,
            });

        let bytes = pkg.to_zip_bytes().expect("serialize with external rel");
        let reopened =
            PptxPackage::from_zip_bytes(&bytes, PackageLimits::default()).expect("open offline");

        let externals = reopened.graph.external_relationships();
        assert_eq!(externals.len(), 1);
        assert_eq!(externals[0].0, "ppt/slides/slide1.xml");
        assert_eq!(externals[0].1.id, "rId99");
        assert_eq!(externals[0].1.target_mode, TargetMode::External);
        assert_eq!(
            externals[0].1.target,
            "https://invalid.example.test/never-fetch-me"
        );
    }

    #[test]
    fn t5_1_rejects_dangling_internal_relationship() {
        let deck = fixture::build_basic_v1_deck();
        let mut pkg = build_fresh_package(&deck).unwrap();
        pkg.graph
            .add_internal_rel(
                "ppt/slides/slide1.xml",
                "rId77".to_string(),
                ooxml::REL_IMAGE.to_string(),
                "ppt/media/missing_image.png",
            )
            .unwrap();
        assert!(matches!(
            pkg.to_zip_bytes(),
            Err(PptxError::DanglingRelationship { .. })
        ));
    }

    // =========================================================================
    // Task 5.2: XML Patching, Unknown Extensions, Shared/Private Media, Save Copy
    // =========================================================================

    fn build_extension_fixture_bytes() -> Vec<u8> {
        let mut deck = Deck::new_default();
        let shared_png = deck.assets.insert_image(
            ImageFormat::Png,
            fixture::deterministic_png_bytes(64, 64, 42),
        );
        let private_supported_png = deck.assets.insert_image(
            ImageFormat::Png,
            fixture::deterministic_png_bytes(64, 64, 99),
        );

        let t_id = deck.alloc_element_id();
        let shared_pic_id = deck.alloc_element_id();
        let removable_pic_id = deck.alloc_element_id();
        deck.slides[0].elements.push(Element {
            placeholder: None,
            id: t_id,
            local_transform: AffineTransform::translate(100.0, 100.0),
            width: 600.0,
            height: 120.0,
            kind: ElementKind::Text(TextElement::from_plain_text("Bản gốc chưa sửa")),
        });
        deck.slides[0].elements.push(Element {
            placeholder: None,
            id: shared_pic_id,
            local_transform: AffineTransform::translate(100.0, 260.0),
            width: 240.0,
            height: 180.0,
            kind: ElementKind::Image(ImageElement {
                asset_id: shared_png,
            }),
        });
        deck.slides[0].elements.push(Element {
            placeholder: None,
            id: removable_pic_id,
            local_transform: AffineTransform::translate(400.0, 260.0),
            width: 240.0,
            height: 180.0,
            kind: ElementKind::Image(ImageElement {
                asset_id: private_supported_png,
            }),
        });

        let mut pkg = build_fresh_package(&deck).unwrap();

        // Add private media owned exclusively by an unsupported extension/object.
        let ext_private_bytes = fixture::deterministic_png_bytes(32, 32, 77);
        pkg.parts
            .insert("ppt/media/ext_private.png".to_string(), ext_private_bytes);
        pkg.graph
            .add_internal_rel(
                "ppt/slides/slide1.xml",
                "rId50".to_string(),
                ooxml::REL_IMAGE.to_string(),
                "ppt/media/ext_private.png",
            )
            .unwrap();

        // Find the rId of image1.png (shared with supported <p:pic>)
        let shared_rid = pkg
            .graph
            .relationships_for("ppt/slides/slide1.xml")
            .iter()
            .find(|r| r.resolved_target.as_deref() == Some("ppt/media/image1.png"))
            .unwrap()
            .id
            .clone();

        // Inject an unsupported <p:graphicFrame> (referencing shared_rid AND rId50)
        // plus a slide-level <p:extLst> unknown extension node.
        let orig_slide = String::from_utf8(pkg.parts["ppt/slides/slide1.xml"].clone()).unwrap();
        let unknown_graphic = format!(
            r#"<p:graphicFrame><p:nvGraphicFramePr><p:cNvPr id="900" name="UnknownChart"/><p:cNvGraphicFramePr/><p:nvPr/></p:nvGraphicFramePr><p:xfrm><a:off x="0" y="0"/><a:ext cx="100000" cy="100000"/></p:xfrm><a:graphic><a:graphicData uri="urn:vietslide:test:unknown"><extObj r:embed="{shared_rid}" r:id="rId50"/></a:graphicData></a:graphic></p:graphicFrame>"#
        );
        let unknown_ext_lst = r#"<p:extLst><p:ext uri="{12345678-ABCD-EF01-2345-6789ABCDEF01}"><v:customMeta xmlns:v="urn:vietslide:ext" keep="true"/></p:ext></p:extLst>"#;

        let mutated = orig_slide
            .replace("</p:spTree>", &format!("{unknown_graphic}</p:spTree>"))
            .replace("</p:sld>", &format!("{unknown_ext_lst}</p:sld>"));
        pkg.parts
            .insert("ppt/slides/slide1.xml".to_string(), mutated.into_bytes());

        pkg.to_zip_bytes().unwrap()
    }

    #[test]
    fn t5_2_patches_text_and_geometry_preserving_unknown_extensions_and_shared_private_media() {
        let fixture_bytes = build_extension_fixture_bytes();
        let mut doc = open_pptx_bytes(&fixture_bytes, PackageLimits::default()).unwrap();

        // Slide 1 should detect unsupported nodes/extensions
        let s1_id = doc.deck.slides[0].id;
        assert!(doc.slide_bindings[&s1_id].has_unsupported_nodes);
        assert_eq!(doc.deck.slides[0].elements.len(), 3);

        // Edit supported text AND move it; delete BOTH supported pictures:
        // - element[1] used shared media `image1.png` (ALSO referenced by unknown graphicFrame) -> MUST BE KEPT
        // - element[2] used private supported media `image2.png` (NOT referenced by any extension) -> MUST BE PRUNED
        doc.deck.slides[0].elements[0].local_transform = AffineTransform::translate(250.0, 150.0);
        doc.deck.slides[0].elements[0].kind =
            ElementKind::Text(TextElement::from_plain_text("Đã sửa nội dung Tiếng Việt!"));
        doc.deck.slides[0].elements.truncate(1);

        let saved = doc
            .save_to_bytes(SaveMode::PreserveInPlace)
            .expect("patch save succeeds");
        assert!(saved.lost_features.is_empty());

        // Validate graph has ZERO dangling relationships
        assert!(saved.package.graph.validate(&saved.package.parts).is_ok());

        let patched_xml =
            String::from_utf8(saved.package.parts["ppt/slides/slide1.xml"].clone()).unwrap();
        assert!(patched_xml.contains("Đã sửa nội dung Tiếng Việt!"));
        assert!(patched_xml.contains("UnknownChart"));
        assert!(patched_xml.contains("v:customMeta"));

        // Private extension media AND shared media MUST still exist in output package
        assert!(
            saved
                .package
                .parts
                .contains_key("ppt/media/ext_private.png")
        );
        assert!(saved.package.parts.contains_key("ppt/media/image1.png"));
        // Unreferenced media from deleted supported pic MUST be pruned (no dangling part)
        assert!(!saved.package.parts.contains_key("ppt/media/image2.png"));

        // Reopen patched PPTX to verify edited text & geometry round-tripped cleanly
        let reopened = open_pptx_bytes(&saved.bytes, PackageLimits::default()).unwrap();
        assert_eq!(reopened.deck.slides[0].elements.len(), 1);
        assert!((reopened.deck.slides[0].elements[0].local_transform.tx() - 250.0).abs() < 1e-6);
        assert!((reopened.deck.slides[0].elements[0].local_transform.ty() - 150.0).abs() < 1e-6);
    }

    #[test]
    fn t5_2_deleting_slide_with_unsupported_content_requires_save_copy() {
        let fixture_bytes = build_extension_fixture_bytes();
        let mut doc = open_pptx_bytes(&fixture_bytes, PackageLimits::default()).unwrap();

        // Add a second clean slide, then delete slide 1 (which contains UnknownChart + extLst)
        let new_slide_id = doc.deck.alloc_slide_id();
        let layout_id = doc.deck.default_layout_id();
        doc.deck.slides.push(model::Slide {
            hidden: false,
            id: new_slide_id,
            layout_id,
            elements: Vec::new(),
        });
        doc.deck.slides.remove(0);

        // PreserveInPlace MUST refuse and report lost features + can_save_copy = true
        let err = doc
            .save_to_bytes(SaveMode::PreserveInPlace)
            .expect_err("must block silent loss of unsupported content");
        match err {
            PptxError::UnsupportedPreservation {
                lost_features,
                can_save_copy,
            } => {
                assert!(can_save_copy);
                assert!(!lost_features.is_empty());
            }
            other => panic!("unexpected error: {other:?}"),
        }

        // SaveCopyDropUnsupported explicitly succeeds and lists the dropped features
        let copy_out = doc
            .save_to_bytes(SaveMode::SaveCopyDropUnsupported)
            .expect("save copy succeeds");
        assert!(!copy_out.lost_features.is_empty());
        assert!(
            copy_out
                .package
                .graph
                .validate(&copy_out.package.parts)
                .is_ok()
        );
    }

    // =========================================================================
    // Task 5.3: Asset GC Root Collector & Isolated Export Graph
    // =========================================================================

    #[test]
    fn t5_3_gc_preserves_history_passthrough_and_inflight_snapshot_assets_and_export_is_isolated() {
        let fixture_bytes = build_extension_fixture_bytes();
        let mut doc = open_pptx_bytes(&fixture_bytes, PackageLimits::default()).unwrap();

        let shared_asset_id = match &doc.deck.slides[0].elements[1].kind {
            ElementKind::Image(img) => img.asset_id,
            _ => unreachable!(),
        };
        let removable_asset_id = match &doc.deck.slides[0].elements[2].kind {
            ElementKind::Image(img) => img.asset_id,
            _ => unreachable!(),
        };

        let snapshots = InFlightSnapshotRegistry::new();
        // Pin an in-flight snapshot that references `removable_asset_id`
        let in_flight_guard = snapshots.pin(HashSet::from([removable_asset_id]));

        // Simulate Undo history retaining `removable_asset_id` after deleting element[2]
        let removed_el = doc.deck.slides[0].elements.remove(2);
        let mut history_roots = HashSet::from([removable_asset_id]);

        // Export isolated PPTX: must NOT mutate or GC RAM AssetStore, and output omits unreferenced media
        let ram_count_before = doc.deck.assets.len();
        let exported =
            export_isolated_pptx(&doc, SaveMode::PreserveInPlace, &snapshots).expect("export");
        assert_eq!(doc.deck.assets.len(), ram_count_before);
        assert!(doc.deck.assets.contains(removable_asset_id));
        assert!(!exported.package.parts.contains_key("ppt/media/image2.png"));

        // Run GC while BOTH history and in-flight snapshot hold `removable_asset_id` -> 0 collected
        assert_eq!(
            collect_unused_assets(&mut doc, &history_roots, &snapshots),
            0
        );
        assert!(doc.deck.assets.get(removable_asset_id).is_some());

        // Clear history while in-flight snapshot is STILL active -> binary still retained!
        history_roots.clear();
        assert_eq!(
            collect_unused_assets(&mut doc, &history_roots, &snapshots),
            0
        );
        assert!(doc.deck.assets.get(removable_asset_id).is_some());

        // Simulate Undo restoring the deleted image element: binary is still intact!
        doc.deck.slides[0].elements.push(removed_el.clone());
        assert!(doc.deck.validate().is_ok());

        // Simulate Redo deleting it again, then drop in-flight snapshot -> now GC collects it!
        doc.deck.slides[0].elements.pop();
        drop(in_flight_guard);
        assert_eq!(
            collect_unused_assets(&mut doc, &history_roots, &snapshots),
            1
        );
        assert!(!doc.deck.assets.contains(removable_asset_id));

        // Meanwhile, delete supported element[1] (shared_asset_id) — passthrough root STILL protects it!
        doc.deck.slides[0].elements.remove(1);
        assert_eq!(
            collect_unused_assets(&mut doc, &history_roots, &snapshots),
            0
        );
        assert!(doc.deck.assets.contains(shared_asset_id));
    }

    // =========================================================================
    // Task 5.4: OS-Aware Atomic Save, Fault Injection, Serialization, Revision Dirty Flag
    // =========================================================================

    #[test]
    fn t5_4_fault_injection_matrix_preserves_original_and_handles_recovery_temp_correctly() {
        let dir = temp_test_dir("faults");
        let target = dir.join("deck.pptx");

        let orig_bytes = build_fresh_package(&fixture::build_basic_v1_deck())
            .unwrap()
            .to_zip_bytes()
            .unwrap();
        let mut deck_v2 = fixture::build_basic_v1_deck();
        deck_v2.slides[0].elements[0].kind =
            ElementKind::Text(TextElement::from_plain_text("Phiên bản mới v2"));
        let new_bytes = build_fresh_package(&deck_v2)
            .unwrap()
            .to_zip_bytes()
            .unwrap();

        let coord = SaveCoordinator::new();
        coord
            .save_atomic(&target, &orig_bytes)
            .expect("initial atomic save");
        assert_eq!(fs::read(&target).unwrap(), orig_bytes);

        // 1) Pre-sync faults (BeforeCreateTemp, DuringWrite/disk-full, AfterWriteBeforeFinalize, BeforeSync):
        //    Original stays intact, incomplete temp is discarded (recovery_temp_path() == None).
        for (point, kind, msg) in [
            (
                FaultPoint::BeforeCreateTemp,
                io::ErrorKind::PermissionDenied,
                "injected before create",
            ),
            (
                FaultPoint::DuringWrite,
                io::ErrorKind::StorageFull,
                "simulated disk full ENOSPC",
            ),
            (
                FaultPoint::AfterWriteBeforeFinalize,
                io::ErrorKind::WriteZero,
                "injected before finalize",
            ),
            (
                FaultPoint::BeforeSync,
                io::ErrorKind::Interrupted,
                "injected before sync",
            ),
        ] {
            let injector = SingleFaultInjector::new(point, kind, msg);
            let err = coord
                .save_atomic_with_faults(&target, &new_bytes, &injector)
                .expect_err("fault must fail save");
            assert!(
                err.recovery_temp_path().is_none(),
                "incomplete temp must NOT be exposed as recovery for {point:?}"
            );
            assert_eq!(fs::read(&target).unwrap(), orig_bytes);
        }

        // Verify no leftover .tmp files from incomplete writes
        let leftover_tmps: Vec<_> = fs::read_dir(&dir)
            .unwrap()
            .filter_map(Result::ok)
            .filter(|e| e.file_name().to_string_lossy().ends_with(".tmp"))
            .collect();
        assert!(
            leftover_tmps.is_empty(),
            "incomplete temp files should be cleaned up"
        );

        // 2) Post-sync replace faults (AfterSyncBeforeReplace, DuringReplace):
        //    Original stays intact AND complete synced temp file IS preserved for recovery!
        for point in [
            FaultPoint::AfterSyncBeforeReplace,
            FaultPoint::DuringReplace,
        ] {
            let injector = SingleFaultInjector::new(
                point,
                io::ErrorKind::PermissionDenied,
                "injected replace fail",
            );
            let err = coord
                .save_atomic_with_faults(&target, &new_bytes, &injector)
                .expect_err("replace fault must fail");
            let recovery = err
                .recovery_temp_path()
                .expect("complete synced temp MUST be preserved on replace failure");
            assert!(recovery.exists());
            assert_eq!(fs::read(recovery).unwrap(), new_bytes);
            assert_eq!(fs::read(&target).unwrap(), orig_bytes);
            // Verify recovery file opens as valid PPTX
            let recovered_doc =
                open_pptx_bytes(&fs::read(recovery).unwrap(), PackageLimits::default()).unwrap();
            assert_eq!(recovered_doc.deck.slides.len(), 1);
            let _ = fs::remove_file(recovery);
        }

        // 3) Clean save succeeds and atomically replaces target
        let res = coord
            .save_atomic(&target, &new_bytes)
            .expect("clean replace");
        assert_eq!(res.bytes_written, new_bytes.len());
        assert_eq!(fs::read(&target).unwrap(), new_bytes);

        let _ = fs::remove_dir_all(&dir);
    }

    #[cfg(windows)]
    #[test]
    fn t5_4_windows_ntfs_locked_target_preserves_original_and_recovery_temp() {
        use std::os::windows::fs::OpenOptionsExt;

        let dir = temp_test_dir("winlock");
        let target = dir.join("locked.pptx");

        let orig_bytes = build_fresh_package(&fixture::build_basic_v1_deck())
            .unwrap()
            .to_zip_bytes()
            .unwrap();
        let mut deck_v2 = fixture::build_basic_v1_deck();
        deck_v2.slides[0].elements[0].kind =
            ElementKind::Text(TextElement::from_plain_text("Bản lưu khi file bị khóa"));
        let new_bytes = build_fresh_package(&deck_v2)
            .unwrap()
            .to_zip_bytes()
            .unwrap();

        let coord = SaveCoordinator::new();
        coord.save_atomic(&target, &orig_bytes).unwrap();

        // Hold an exclusive Windows NTFS lock (share_mode = 0) simulating PowerPoint/Excel lock.
        let lock_handle = fs::OpenOptions::new()
            .read(true)
            .write(true)
            .share_mode(0)
            .open(&target)
            .expect("open with exclusive share_mode(0)");

        let err = coord
            .save_atomic(&target, &new_bytes)
            .expect_err("locked Windows target must reject atomic replace");

        let recovery_path = err
            .recovery_temp_path()
            .expect("completed temp file must be preserved when Windows target is locked")
            .clone();
        assert!(recovery_path.exists());
        assert_eq!(fs::read(&recovery_path).unwrap(), new_bytes);

        // Release lock and verify original file was never corrupted
        drop(lock_handle);
        assert_eq!(fs::read(&target).unwrap(), orig_bytes);

        // Recovery temp is a valid PPTX
        let recovered =
            open_pptx_bytes(&fs::read(&recovery_path).unwrap(), PackageLimits::default()).unwrap();
        match &recovered.deck.slides[0].elements[0].kind {
            ElementKind::Text(t) => {
                assert_eq!(t.paragraphs[0].runs[0].text, "Bản lưu khi file bị khóa");
            }
            _ => panic!("expected text"),
        }

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn t5_4_per_target_save_serialization_handles_concurrent_saves() {
        let dir = temp_test_dir("concurrent");
        let target = Arc::new(dir.join("shared.pptx"));
        let coord = SaveCoordinator::new();

        let payload_a = Arc::new(
            build_fresh_package(&fixture::build_basic_v1_deck())
                .unwrap()
                .to_zip_bytes()
                .unwrap(),
        );
        let mut deck_b = fixture::build_basic_v1_deck();
        deck_b.slides[0].elements[0].kind =
            ElementKind::Text(TextElement::from_plain_text("Concurrent B"));
        let payload_b = Arc::new(
            build_fresh_package(&deck_b)
                .unwrap()
                .to_zip_bytes()
                .unwrap(),
        );

        let mut handles = Vec::new();
        for i in 0..8 {
            let c = coord.clone();
            let t = Arc::clone(&target);
            let p = if i % 2 == 0 {
                Arc::clone(&payload_a)
            } else {
                Arc::clone(&payload_b)
            };
            handles.push(std::thread::spawn(move || {
                c.save_atomic(&t, &p).expect("serialized save succeeds")
            }));
        }

        for h in handles {
            h.join().unwrap();
        }

        let final_bytes = fs::read(&*target).unwrap();
        assert!(final_bytes == *payload_a || final_bytes == *payload_b);
        assert!(open_pptx_bytes(&final_bytes, PackageLimits::default()).is_ok());

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn t5_4_editing_newer_revision_while_saving_older_snapshot_keeps_dirty_flag() {
        let mut tracker = RevisionSaveTracker::new(0, Some(0));
        assert!(!tracker.is_dirty());

        // Edit -> rev 1
        let rev1 = tracker.bump_revision();
        assert_eq!(rev1, 1);
        assert!(tracker.is_dirty());

        // Snapshot rev 1 begins saving asynchronously; meanwhile user edits -> rev 2
        let rev2 = tracker.bump_revision();
        assert_eq!(rev2, 2);

        // Save of rev 1 completes: saved_revision advances to 1, but dirty MUST remain true!
        tracker.mark_saved(rev1);
        assert_eq!(tracker.saved_revision(), Some(1));
        assert!(tracker.is_dirty());

        // Save of rev 2 completes: now dirty clears
        tracker.mark_saved(rev2);
        assert_eq!(tracker.saved_revision(), Some(2));
        assert!(!tracker.is_dirty());
    }

    // =========================================================================
    // Task 5.5: Deterministic Fixture Generation & Staged Open Verification
    // =========================================================================

    #[test]
    fn t5_5_deterministic_basic_v1_fixture_has_stable_sha256() {
        let deck1 = fixture::build_basic_v1_deck();
        let bytes1 = build_fresh_package(&deck1).unwrap().to_zip_bytes().unwrap();
        let sha1 = model::asset::compute_sha256_hex(&bytes1);

        let deck2 = fixture::build_basic_v1_deck();
        let bytes2 = build_fresh_package(&deck2).unwrap().to_zip_bytes().unwrap();
        let sha2 = model::asset::compute_sha256_hex(&bytes2);

        assert_eq!(sha1, sha2);
        assert_eq!(bytes1, bytes2);

        // Verify 30-slide benchmark fixture opens cleanly in staged mode
        let bench_deck = fixture::build_30_slide_benchmark_deck();
        let bench_bytes = build_fresh_package(&bench_deck)
            .unwrap()
            .to_zip_bytes()
            .unwrap();
        let staged = open_pptx_staged(&bench_bytes, PackageLimits::default()).unwrap();
        assert_eq!(staged.document.deck.slides.len(), 30);
        assert!(staged.first_slide_duration <= staged.full_load_duration);
    }
}
