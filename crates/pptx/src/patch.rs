use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::time::{Duration, Instant};

use model::{
    AssetId, Deck, Element, ElementId, ElementKind, ImageFormat, LayoutId, Slide, SlideId,
};
use quick_xml::Reader;
use quick_xml::events::{BytesStart, Event};

use crate::error::{LostFeature, PptxError, SaveMode};
use crate::ooxml::{
    CT_JPEG, CT_PNG, CT_SLIDE, REL_IMAGE, REL_OFFICE_DOCUMENT, REL_SLIDE, REL_SLIDE_LAYOUT,
    REL_SLIDE_MASTER, REL_THEME, build_fresh_package, collect_all_rel_ids_in_xml, image_format_ext,
    parse_presentation_xml, parse_slide_xml, parse_theme_xml, read_subtree_xml, render_element_xml,
    render_slide_xml,
};
use crate::package::{
    PackageLimits, PptxPackage, TargetMode, get_attr, local_name_str, xml_escape_attr,
};

/// Tracks the binding between an in-memory [`Slide`] and its original OOXML slide part.
#[derive(Debug, Clone)]
pub struct SlideBinding {
    pub part_path: String,
    pub element_shape_ids: HashMap<ElementId, u32>,
    pub original_shape_ids: BTreeSet<u32>,
    pub max_shape_id: u32,
    pub has_unsupported_nodes: bool,
    pub unsupported_node_names: Vec<String>,
    pub unsupported_rel_ids: BTreeSet<String>,
}

/// An opened PPTX document linking the editable [`Deck`] model with its original
/// [`PptxPackage`] so untouched XML extensions and media are preserved on save.
#[derive(Debug, Clone)]
pub struct PptxDocument {
    pub deck: Deck,
    pub source_package: Option<PptxPackage>,
    pub slide_bindings: HashMap<SlideId, SlideBinding>,
    pub layout_bindings: HashMap<LayoutId, String>,
    pub section_bindings: HashMap<model::SectionId, crate::sections::SectionBinding>,
    /// Original media part path -> `AssetId` loaded into `deck.assets` (for GC root tracking).
    pub media_asset_bindings: HashMap<String, AssetId>,
}

/// Result of a staged open measuring time-to-first-slide separately from full load.
#[derive(Debug)]
pub struct StagedOpenResult {
    pub document: PptxDocument,
    pub first_slide_duration: Duration,
    pub full_load_duration: Duration,
}

/// Result of saving/exporting a PPTX document to ZIP bytes.
#[derive(Debug, Clone)]
pub struct SaveOutput {
    pub bytes: Vec<u8>,
    pub package: PptxPackage,
    pub lost_features: Vec<LostFeature>,
}

impl PptxDocument {
    /// Wraps a newly created in-memory [`Deck`] with no backing original package.
    pub fn from_new_deck(deck: Deck) -> Result<Self, PptxError> {
        deck.validate()?;
        Ok(Self {
            deck,
            source_package: None,
            slide_bindings: HashMap::new(),
            layout_bindings: HashMap::new(),
            section_bindings: HashMap::new(),
            media_asset_bindings: HashMap::new(),
        })
    }

    /// Returns all [`AssetId`]s that are referenced by retained passthrough/unsupported
    /// XML nodes or extensions in the original package (GC roots).
    pub fn retained_passthrough_asset_ids(&self) -> HashSet<AssetId> {
        let mut roots = HashSet::new();
        let Some(pkg) = &self.source_package else {
            return roots;
        };

        for binding in self.slide_bindings.values() {
            for rid in &binding.unsupported_rel_ids {
                if let Some(rel) = pkg.graph.find_rel(&binding.part_path, rid)
                    && let Some(target) = &rel.resolved_target
                    && let Some(&asset_id) = self.media_asset_bindings.get(target)
                {
                    roots.insert(asset_id);
                }
            }
        }
        roots
    }

    /// Saves the document to PPTX ZIP bytes using XML patching when a source package exists,
    /// or fresh generation otherwise.
    ///
    /// Never mutates `self.deck` or `self.deck.assets`.
    pub fn save_to_bytes(&self, mode: SaveMode) -> Result<SaveOutput, PptxError> {
        self.deck.validate()?;
        let Some(source_pkg) = &self.source_package else {
            let pkg = build_fresh_package(&self.deck)?;
            let bytes = pkg.to_zip_bytes()?;
            return Ok(SaveOutput {
                bytes,
                package: pkg,
                lost_features: Vec::new(),
            });
        };

        build_patched_package(
            &self.deck,
            source_pkg,
            &self.slide_bindings,
            &self.layout_bindings,
            &self.section_bindings,
            mode,
        )
    }
}

/// Opens a PPTX from bytes, enforcing [`PackageLimits`] and populating [`PptxDocument`].
pub fn open_pptx_bytes(bytes: &[u8], limits: PackageLimits) -> Result<PptxDocument, PptxError> {
    Ok(open_pptx_staged(bytes, limits)?.document)
}

/// Opens a PPTX from bytes while measuring first-slide load duration separately from full load.
pub fn open_pptx_staged(
    bytes: &[u8],
    limits: PackageLimits,
) -> Result<StagedOpenResult, PptxError> {
    let start = Instant::now();
    let package = PptxPackage::from_zip_bytes(bytes, limits)?;

    let pres_rel = package
        .graph
        .find_rel_by_type("", REL_OFFICE_DOCUMENT)
        .ok_or_else(|| PptxError::MissingPart("officeDocument relationship".to_string()))?;
    let pres_path = pres_rel
        .resolved_target
        .as_deref()
        .ok_or_else(|| PptxError::MissingPart("ppt/presentation.xml".to_string()))?;
    let pres_xml = package
        .parts
        .get(pres_path)
        .ok_or_else(|| PptxError::MissingPart(pres_path.to_string()))?;

    let (slide_width, slide_height, slide_rids) = parse_presentation_xml(pres_xml)?;

    let mut deck = Deck::new_default();
    deck.slide_width = slide_width;
    deck.slide_height = slide_height;

    // Parse theme if present via slideMaster -> theme relationship.
    if let Some(master_rel) = package.graph.find_rel_by_type(pres_path, REL_SLIDE_MASTER)
        && let Some(master_path) = master_rel.resolved_target.as_deref()
        && let Some(theme_rel) = package.graph.find_rel_by_type(master_path, REL_THEME)
        && let Some(theme_path) = theme_rel.resolved_target.as_deref()
        && let Some(theme_xml) = package.parts.get(theme_path)
    {
        deck.theme = parse_theme_xml(theme_xml, &deck.theme)?;
    }

    let default_layout_id: LayoutId = deck.default_layout_id();
    deck.slides.clear();

    let mut slide_bindings = HashMap::new();
    let mut layout_bindings: HashMap<LayoutId, String> = HashMap::new();
    let mut media_to_asset: HashMap<String, AssetId> = HashMap::new();
    let mut first_slide_duration: Option<Duration> = None;

    for rid in &slide_rids {
        let rel = package.graph.find_rel(pres_path, rid).ok_or_else(|| {
            PptxError::DanglingRelationship {
                source_part: pres_path.to_string(),
                rel_id: rid.clone(),
                target_part: "<missing>".to_string(),
            }
        })?;
        let slide_part = rel
            .resolved_target
            .as_deref()
            .ok_or_else(|| PptxError::MissingPart(rel.target.clone()))?;
        let slide_xml = package
            .parts
            .get(slide_part)
            .ok_or_else(|| PptxError::MissingPart(slide_part.to_string()))?;

        let layout_id = if let Some(path) = package
            .graph
            .find_rel_by_type(slide_part, REL_SLIDE_LAYOUT)
            .and_then(|r| r.resolved_target.as_deref())
        {
            if let Some(id) = layout_bindings
                .iter()
                .find_map(|(id, p)| (p == path).then_some(*id))
            {
                id
            } else {
                let id = if layout_bindings.is_empty() {
                    default_layout_id
                } else {
                    deck.alloc_layout_id()
                };
                let xml = package
                    .parts
                    .get(path)
                    .ok_or_else(|| PptxError::MissingPart(path.into()))?;
                let layout = crate::layout_io::parse_layout(xml, &mut deck, id)?;
                if let Some(existing) = deck.layouts.iter_mut().find(|l| l.id == id) {
                    *existing = layout;
                } else {
                    deck.layouts.push(layout);
                }
                layout_bindings.insert(id, path.to_owned());
                id
            }
        } else {
            default_layout_id
        };
        let parsed = parse_slide_xml(
            slide_xml,
            slide_part,
            &package,
            &mut deck,
            &mut media_to_asset,
            layout_id,
        )?;

        let slide_id = deck.alloc_slide_id();
        let mut element_shape_ids = HashMap::new();
        let mut original_shape_ids = BTreeSet::new();
        let mut elements = Vec::with_capacity(parsed.elements.len());

        for (shape_id, el) in parsed.elements {
            element_shape_ids.insert(el.id, shape_id);
            original_shape_ids.insert(shape_id);
            elements.push(el);
        }

        deck.slides.push(Slide {
            hidden: crate::slide_visibility::hidden(slide_xml)?,
            id: slide_id,
            layout_id,
            elements,
        });

        slide_bindings.insert(
            slide_id,
            SlideBinding {
                part_path: slide_part.to_string(),
                element_shape_ids,
                original_shape_ids,
                max_shape_id: parsed.max_shape_id,
                has_unsupported_nodes: parsed.has_unsupported_nodes,
                unsupported_node_names: parsed.unsupported_node_names,
                unsupported_rel_ids: parsed.unsupported_rel_ids,
            },
        );

        if first_slide_duration.is_none() {
            first_slide_duration = Some(start.elapsed());
        }
    }

    // Also register any media parts referenced by unsupported nodes into media_asset_bindings
    // if they are PNG/JPEG so GC roots can track them cleanly.
    for binding in slide_bindings.values() {
        for rid in &binding.unsupported_rel_ids {
            if let Some(rel) = package.graph.find_rel(&binding.part_path, rid)
                && let Some(target) = &rel.resolved_target
                && !media_to_asset.contains_key(target)
                && let Some(fmt) = crate::ooxml::image_format_from_path(target)
                && let Some(bytes) = package.parts.get(target)
            {
                let id = deck.assets.insert_image(fmt, bytes.clone());
                media_to_asset.insert(target.clone(), id);
            }
        }
    }

    if deck.slides.is_empty() {
        return Err(PptxError::Model(model::ModelError::EmptyDeck));
    }
    let section_bindings = crate::sections::load(pres_xml, &mut deck)?;
    deck.validate()?;

    let full_load_duration = start.elapsed();
    let first_slide_duration = first_slide_duration.unwrap_or(full_load_duration);

    Ok(StagedOpenResult {
        document: PptxDocument {
            deck,
            source_package: Some(package),
            slide_bindings,
            layout_bindings,
            section_bindings,
            media_asset_bindings: media_to_asset,
        },
        first_slide_duration,
        full_load_duration,
    })
}

/// Builds an isolated output [`PptxPackage`] by patching `source_pkg` with edits from `deck`.
pub fn build_patched_package(
    deck: &Deck,
    source_pkg: &PptxPackage,
    slide_bindings: &HashMap<SlideId, SlideBinding>,
    layout_bindings: &HashMap<LayoutId, String>,
    section_bindings: &HashMap<model::SectionId, crate::sections::SectionBinding>,
    mode: SaveMode,
) -> Result<SaveOutput, PptxError> {
    // Detect if any slide containing unsupported content was deleted.
    let current_slide_ids: HashSet<SlideId> = deck.slides.iter().map(|s| s.id).collect();
    let mut lost_features = Vec::new();
    for (sid, binding) in slide_bindings {
        if !current_slide_ids.contains(sid) && binding.has_unsupported_nodes {
            for name in &binding.unsupported_node_names {
                lost_features.push(LostFeature {
                    part_path: binding.part_path.clone(),
                    feature: name.clone(),
                    reason: "slide containing unsupported OOXML content was deleted".to_string(),
                });
            }
        }
    }

    if !lost_features.is_empty() && mode == SaveMode::PreserveInPlace {
        return Err(PptxError::UnsupportedPreservation {
            lost_features,
            can_save_copy: true,
        });
    }

    // Clone source package into an isolated output package (never mutates RAM model or source).
    let mut out_pkg = source_pkg.clone();

    let pres_rel = out_pkg
        .graph
        .find_rel_by_type("", REL_OFFICE_DOCUMENT)
        .ok_or_else(|| PptxError::MissingPart("officeDocument relationship".to_string()))?;
    let pres_path = pres_rel
        .resolved_target
        .clone()
        .ok_or_else(|| PptxError::MissingPart("ppt/presentation.xml".to_string()))?;

    // Track existing media bytes by sha256 so we reuse existing media parts when possible.
    let mut sha_to_media: HashMap<String, String> = HashMap::new();
    let mut max_media_idx: u64 = 0;
    for (path, bytes) in &out_pkg.parts {
        if path.starts_with("ppt/media/") {
            let sha = model::asset::compute_sha256_hex(bytes);
            sha_to_media.insert(sha, path.clone());
            if let Some(num) = extract_trailing_number(path) {
                max_media_idx = max_media_idx.max(num);
            }
        }
    }

    let mut max_slide_num: u64 = 0;
    for path in out_pkg.parts.keys() {
        if path.starts_with("ppt/slides/slide")
            && path.ends_with(".xml")
            && let Some(num) = extract_trailing_number(path)
        {
            max_slide_num = max_slide_num.max(num);
        }
    }

    let layout_paths =
        crate::layout_io::ensure_layouts(deck, layout_bindings, &mut out_pkg, &pres_path)?;
    // Map existing presentation slide part -> rId.
    let mut part_to_pres_rid: HashMap<String, String> = HashMap::new();
    for rel in out_pkg.graph.relationships_for(&pres_path) {
        if rel.rel_type == REL_SLIDE
            && let Some(target) = &rel.resolved_target
        {
            part_to_pres_rid.insert(target.clone(), rel.id.clone());
        }
    }

    let mut ordered_pres_slide_rids: Vec<String> = Vec::with_capacity(deck.slides.len());
    let mut active_slide_parts: BTreeSet<String> = BTreeSet::new();

    for slide in &deck.slides {
        if let Some(binding) = slide_bindings.get(&slide.id) {
            let slide_part = binding.part_path.clone();
            active_slide_parts.insert(slide_part.clone());

            crate::layout_io::set_slide_layout(
                &mut out_pkg,
                &slide_part,
                &layout_paths[&slide.layout_id],
            )?;
            // Ensure all images currently on this slide have media parts and slide rels.
            let slide_asset_rels = ensure_slide_image_rels(
                &slide_part,
                &slide.elements,
                deck,
                &mut out_pkg,
                &mut sha_to_media,
                &mut max_media_idx,
            )?;

            let orig_xml = source_pkg
                .parts
                .get(&slide_part)
                .ok_or_else(|| PptxError::MissingPart(slide_part.clone()))?;

            let patched_xml =
                patch_slide_xml(orig_xml, slide, binding, &slide_asset_rels, &deck.theme)?;
            let patched_xml = crate::slide_visibility::set_hidden(&patched_xml, slide.hidden)?;

            // Collect ALL rIds referenced anywhere in the patched XML (including untouched extensions!).
            let used_rids = collect_all_rel_ids_in_xml(patched_xml.as_bytes())?;
            if let Some(rels) = out_pkg.graph.rels.get_mut(&slide_part) {
                rels.retain(|rel| {
                    rel.rel_type == REL_SLIDE_LAYOUT
                        || used_rids.contains(&rel.id)
                        || (rel.target_mode == TargetMode::External && used_rids.contains(&rel.id))
                });
            }

            out_pkg
                .parts
                .insert(slide_part.clone(), patched_xml.into_bytes());

            let pres_rid = if let Some(existing) = part_to_pres_rid.get(&slide_part) {
                existing.clone()
            } else {
                let rid = out_pkg.graph.next_rel_id(&pres_path);
                out_pkg.graph.add_internal_rel(
                    &pres_path,
                    rid.clone(),
                    REL_SLIDE.to_string(),
                    &slide_part,
                )?;
                rid
            };
            ordered_pres_slide_rids.push(pres_rid);
        } else {
            // Newly added slide
            max_slide_num += 1;
            let slide_part = format!("ppt/slides/slide{max_slide_num}.xml");
            active_slide_parts.insert(slide_part.clone());

            out_pkg
                .graph
                .content_types
                .set_override(&slide_part, CT_SLIDE);
            out_pkg.graph.add_internal_rel(
                &slide_part,
                "rId1".to_string(),
                REL_SLIDE_LAYOUT.to_string(),
                &layout_paths[&slide.layout_id],
            )?;

            let slide_asset_rels = ensure_slide_image_rels(
                &slide_part,
                &slide.elements,
                deck,
                &mut out_pkg,
                &mut sha_to_media,
                &mut max_media_idx,
            )?;

            let slide_xml = render_slide_xml(&slide.elements, &slide_asset_rels, &deck.theme);
            let slide_xml = crate::slide_visibility::set_hidden(&slide_xml, slide.hidden)?;
            out_pkg
                .parts
                .insert(slide_part.clone(), slide_xml.into_bytes());

            let pres_rid = out_pkg.graph.next_rel_id(&pres_path);
            out_pkg.graph.add_internal_rel(
                &pres_path,
                pres_rid.clone(),
                REL_SLIDE.to_string(),
                &slide_part,
            )?;
            ordered_pres_slide_rids.push(pres_rid);
        }
    }

    // Prune deleted slide relationships from presentation.xml.rels
    if let Some(pres_rels) = out_pkg.graph.rels.get_mut(&pres_path) {
        pres_rels.retain(|rel| {
            if rel.rel_type == REL_SLIDE {
                rel.resolved_target
                    .as_ref()
                    .is_some_and(|t| active_slide_parts.contains(t))
            } else {
                true
            }
        });
    }

    // Patch presentation.xml <p:sldIdLst> preserving untouched presentation extensions.
    let orig_pres_xml = out_pkg
        .parts
        .get(&pres_path)
        .ok_or_else(|| PptxError::MissingPart(pres_path.clone()))?
        .clone();
    let patched_pres = patch_presentation_sld_id_lst(&orig_pres_xml, &ordered_pres_slide_rids)?;
    let patched_pres = crate::sections::write(&patched_pres, deck, section_bindings)?;
    out_pkg
        .parts
        .insert(pres_path.clone(), patched_pres.into_bytes());

    // Remove rel entries for deleted slide parts.
    let deleted_slides: Vec<String> = out_pkg
        .parts
        .keys()
        .filter(|p| {
            p.starts_with("ppt/slides/slide")
                && p.ends_with(".xml")
                && !active_slide_parts.contains(*p)
        })
        .cloned()
        .collect();
    for del in &deleted_slides {
        out_pkg.parts.remove(del);
        out_pkg.graph.rels.remove(del);
        out_pkg.graph.content_types.remove_override(del);
    }

    // Prune unreachable media parts (ensuring ZERO dangling parts and preserving shared/private extension media!).
    let reachable = out_pkg.graph.reachable_parts();
    let unreachable_media: Vec<String> = out_pkg
        .parts
        .keys()
        .filter(|p| p.starts_with("ppt/media/") && !reachable.contains(*p))
        .cloned()
        .collect();
    for m in &unreachable_media {
        out_pkg.parts.remove(m);
        out_pkg.graph.content_types.remove_override(m);
    }

    let bytes = out_pkg.to_zip_bytes()?;
    Ok(SaveOutput {
        bytes,
        package: out_pkg,
        lost_features,
    })
}

fn ensure_slide_image_rels(
    slide_part: &str,
    elements: &[Element],
    deck: &Deck,
    out_pkg: &mut PptxPackage,
    sha_to_media: &mut HashMap<String, String>,
    max_media_idx: &mut u64,
) -> Result<HashMap<AssetId, String>, PptxError> {
    let mut slide_asset_rels = HashMap::new();

    for el in elements {
        if let ElementKind::Image(img) = &el.kind {
            if slide_asset_rels.contains_key(&img.asset_id) {
                continue;
            }
            let record = deck
                .assets
                .get(img.asset_id)
                .ok_or_else(|| PptxError::MissingPart(format!("asset:{}", img.asset_id.0)))?;

            let media_path = if let Some(existing) = sha_to_media.get(&record.sha256) {
                existing.clone()
            } else {
                *max_media_idx += 1;
                let ext = image_format_ext(record.format);
                match record.format {
                    ImageFormat::Png => out_pkg.graph.content_types.ensure_default("png", CT_PNG),
                    ImageFormat::Jpeg => out_pkg.graph.content_types.ensure_default("jpg", CT_JPEG),
                }
                let path = format!("ppt/media/image{max_media_idx}.{ext}");
                out_pkg.parts.insert(path.clone(), record.bytes.clone());
                sha_to_media.insert(record.sha256.clone(), path.clone());
                path
            };

            // Reuse existing slide relationship to the same media part if present.
            let existing_rid = out_pkg
                .graph
                .relationships_for(slide_part)
                .iter()
                .find(|r| {
                    r.rel_type == REL_IMAGE
                        && r.target_mode == TargetMode::Internal
                        && r.resolved_target.as_deref() == Some(media_path.as_str())
                })
                .map(|r| r.id.clone());

            let rid = match existing_rid {
                Some(r) => r,
                None => {
                    let r = out_pkg.graph.next_rel_id(slide_part);
                    out_pkg.graph.add_internal_rel(
                        slide_part,
                        r.clone(),
                        REL_IMAGE.to_string(),
                        &media_path,
                    )?;
                    r
                }
            };

            slide_asset_rels.insert(img.asset_id, rid);
        }
    }

    Ok(slide_asset_rels)
}

/// Patches a slide XML in-place: updates/deletes tracked supported shapes, appends new shapes,
/// and preserves ALL untouched XML nodes, unknown shapes, and `<p:extLst>` extensions verbatim.
fn patch_slide_xml(
    orig_xml: &[u8],
    slide: &Slide,
    binding: &SlideBinding,
    asset_rels: &HashMap<AssetId, String>,
    theme: &model::Theme,
) -> Result<String, PptxError> {
    // Map original shape_id -> current Element (if still present on this slide).
    let mut shape_id_to_el: BTreeMap<u32, &Element> = BTreeMap::new();
    let mut new_elements: Vec<&Element> = Vec::new();
    for el in &slide.elements {
        if let Some(&sid) = binding.element_shape_ids.get(&el.id) {
            shape_id_to_el.insert(sid, el);
        } else {
            new_elements.push(el);
        }
    }

    let mut reader = Reader::from_reader(orig_xml);
    let mut buf = Vec::new();
    let mut out = String::with_capacity(orig_xml.len() + 512);

    let mut in_sp_tree = false;
    let mut sp_tree_depth: usize = 0;

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Decl(ref e)) => {
                out.push_str("<?");
                out.push_str(e.as_ref());
                out.push_str("?>");
            }
            Ok(Event::Start(ref e)) => {
                let local = local_name_str(e.name()).to_string();
                if !in_sp_tree {
                    if local == "spTree" {
                        in_sp_tree = true;
                        sp_tree_depth = 0;
                    }
                    write_start_tag(&mut out, e)?;
                } else if sp_tree_depth == 0 && (local == "sp" || local == "pic") {
                    let sub = read_subtree_xml(&mut reader, e)?;
                    if let Some(sid) = extract_first_cnvpr_id(&sub)?
                        && binding.original_shape_ids.contains(&sid)
                    {
                        if let Some(el) = shape_id_to_el.get(&sid) {
                            out.push_str(&render_element_xml(el, sid, asset_rels, theme));
                        }
                        // else: tracked element was deleted -> omit shape only
                    } else {
                        // Untouched / unsupported shape -> preserve verbatim!
                        out.push_str(&sub);
                    }
                } else {
                    sp_tree_depth += 1;
                    write_start_tag(&mut out, e)?;
                }
            }
            Ok(Event::Empty(ref e)) => {
                out.push('<');
                out.push_str(e.as_ref());
                out.push_str("/>");
            }
            Ok(Event::End(ref e)) => {
                let local = local_name_str(e.name());
                if in_sp_tree && sp_tree_depth == 0 && local == "spTree" {
                    // Append newly inserted elements right before </p:spTree>
                    let mut next_sid = binding.max_shape_id.max(1);
                    for el in &new_elements {
                        next_sid += 1;
                        out.push_str(&render_element_xml(el, next_sid, asset_rels, theme));
                    }
                    in_sp_tree = false;
                } else if in_sp_tree && sp_tree_depth > 0 {
                    sp_tree_depth -= 1;
                }
                out.push_str("</");
                out.push_str(e.as_ref());
                out.push('>');
            }
            Ok(Event::Text(ref e)) => {
                out.push_str(e.as_ref());
            }
            Ok(Event::CData(ref e)) => {
                out.push_str("<![CDATA[");
                out.push_str(e.as_ref());
                out.push_str("]]>");
            }
            Ok(Event::Comment(ref e)) => {
                out.push_str("<!--");
                out.push_str(e.as_ref());
                out.push_str("-->");
            }
            Ok(Event::Eof) => break,
            Err(err) => return Err(PptxError::Xml(err.to_string())),
            _ => {}
        }
        buf.clear();
    }

    Ok(out)
}

fn patch_presentation_sld_id_lst(
    orig_xml: &[u8],
    ordered_slide_rids: &[String],
) -> Result<String, PptxError> {
    let mut sld_id_lst = String::from(
        "<p:sldIdLst xmlns:p=\"http://schemas.openxmlformats.org/presentationml/2006/main\" xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\">",
    );
    for (idx, rid) in ordered_slide_rids.iter().enumerate() {
        let ooxml_id = 256u32 + idx as u32;
        sld_id_lst.push_str(&format!(
            r#"<p:sldId id="{ooxml_id}" r:id="{}"/>"#,
            xml_escape_attr(rid)
        ));
    }
    sld_id_lst.push_str("</p:sldIdLst>");

    // Only replace the direct presentation child, never section member lists.
    let raw = std::str::from_utf8(orig_xml).map_err(|e| PptxError::Xml(e.to_string()))?;
    let mut reader = Reader::from_str(raw);
    let mut depth = 0usize;
    let mut begin = None;
    loop {
        let position = reader.buffer_position() as usize;
        match reader
            .read_event()
            .map_err(|e| PptxError::Xml(e.to_string()))?
        {
            Event::Start(ref e) => {
                if depth == 1 && local_name_str(e.name()) == "sldIdLst" {
                    begin = Some(position);
                }
                depth += 1;
            }
            Event::Empty(ref e) if depth == 1 && local_name_str(e.name()) == "sldIdLst" => {
                let end = reader.buffer_position() as usize;
                return Ok(format!("{}{}{}", &raw[..position], sld_id_lst, &raw[end..]));
            }
            Event::End(ref e) => {
                depth -= 1;
                if depth == 1
                    && local_name_str(e.name()) == "sldIdLst"
                    && let Some(begin) = begin
                {
                    let end = reader.buffer_position() as usize;
                    return Ok(format!("{}{}{}", &raw[..begin], sld_id_lst, &raw[end..]));
                }
            }
            Event::Eof => break,
            _ => {}
        }
    }
    Err(PptxError::Xml("presentation.xml missing slide list".into()))
}

fn write_start_tag(out: &mut String, e: &BytesStart<'_>) -> Result<(), PptxError> {
    out.push('<');
    out.push_str(e.as_ref());
    out.push('>');
    Ok(())
}

fn extract_first_cnvpr_id(xml: &str) -> Result<Option<u32>, PptxError> {
    let mut reader = Reader::from_reader(xml.as_bytes());
    let mut buf = Vec::new();
    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(ref e)) | Ok(Event::Empty(ref e)) => {
                if local_name_str(e.name()) == "cNvPr" {
                    return Ok(get_attr(e, "id")?.and_then(|v| v.parse::<u32>().ok()));
                }
            }
            Ok(Event::Eof) => break,
            Err(err) => return Err(PptxError::Xml(err.to_string())),
            _ => {}
        }
        buf.clear();
    }
    Ok(None)
}

fn extract_trailing_number(path: &str) -> Option<u64> {
    let stem = path.rsplit('/').next()?.split('.').next()?;
    let digits: String = stem
        .chars()
        .rev()
        .take_while(|c| c.is_ascii_digit())
        .collect::<String>()
        .chars()
        .rev()
        .collect();
    if digits.is_empty() {
        None
    } else {
        digits.parse::<u64>().ok()
    }
}
