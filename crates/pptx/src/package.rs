use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::io::{Cursor, Read, Write};

use quick_xml::Reader;
use quick_xml::events::{BytesStart, Event};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

use crate::error::PptxError;

/// Security and resource limits enforced when reading PPTX ZIP packages.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PackageLimits {
    pub max_entries: usize,
    pub max_total_uncompressed_bytes: u64,
    pub max_single_entry_bytes: u64,
}

impl Default for PackageLimits {
    fn default() -> Self {
        Self {
            max_entries: 10_000,
            max_total_uncompressed_bytes: 256 * 1024 * 1024,
            max_single_entry_bytes: 64 * 1024 * 1024,
        }
    }
}

/// Target mode for an OPC relationship.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TargetMode {
    Internal,
    /// External URI/reference (e.g. `https://...`, `mailto:...`). NEVER auto-fetched.
    External,
}

/// A single OPC relationship entry from a `.rels` part.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Relationship {
    pub id: String,
    pub rel_type: String,
    /// Raw target string as stored in the `.rels` XML.
    pub target: String,
    /// Normalized internal package path if `target_mode == TargetMode::Internal`.
    pub resolved_target: Option<String>,
    pub target_mode: TargetMode,
}

/// Parsed `[Content_Types].xml` entries.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ContentTypes {
    /// Lowercase extension (without dot) -> MIME content type.
    pub defaults: BTreeMap<String, String>,
    /// Normalized package path (without leading slash) -> MIME content type.
    pub overrides: BTreeMap<String, String>,
}

impl ContentTypes {
    pub fn content_type_for(&self, part_path: &str) -> Option<&str> {
        if let Some(ct) = self.overrides.get(part_path) {
            return Some(ct.as_str());
        }
        let ext = part_path.rsplit('.').next()?.to_ascii_lowercase();
        self.defaults.get(&ext).map(String::as_str)
    }

    pub fn ensure_default(&mut self, ext: &str, content_type: &str) {
        self.defaults
            .entry(ext.to_ascii_lowercase())
            .or_insert_with(|| content_type.to_string());
    }

    pub fn set_override(&mut self, part_path: &str, content_type: &str) {
        self.overrides.insert(
            part_path.trim_start_matches('/').to_string(),
            content_type.to_string(),
        );
    }

    pub fn remove_override(&mut self, part_path: &str) {
        self.overrides.remove(part_path.trim_start_matches('/'));
    }

    pub fn to_xml(&self) -> String {
        let mut out = String::from(r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>"#);
        out.push_str(
            r#"<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">"#,
        );
        for (ext, ct) in &self.defaults {
            out.push_str(&format!(
                r#"<Default Extension="{}" ContentType="{}"/>"#,
                xml_escape_attr(ext),
                xml_escape_attr(ct)
            ));
        }
        for (part, ct) in &self.overrides {
            out.push_str(&format!(
                r#"<Override PartName="/{}" ContentType="{}"/>"#,
                xml_escape_attr(part),
                xml_escape_attr(ct)
            ));
        }
        out.push_str("</Types>");
        out
    }

    pub fn parse_xml(xml: &[u8]) -> Result<Self, PptxError> {
        let mut reader = Reader::from_reader(xml);
        let mut buf = Vec::new();
        let mut ct = Self::default();

        loop {
            match reader.read_event_into(&mut buf) {
                Ok(Event::Empty(ref e)) | Ok(Event::Start(ref e)) => {
                    let local = local_name_str(e.name());
                    if local == "Default" {
                        let ext = get_attr(e, "Extension")?.unwrap_or_default();
                        let content_type = get_attr(e, "ContentType")?.unwrap_or_default();
                        if !ext.is_empty() && !content_type.is_empty() {
                            ct.defaults.insert(ext.to_ascii_lowercase(), content_type);
                        }
                    } else if local == "Override" {
                        let part = get_attr(e, "PartName")?.unwrap_or_default();
                        let content_type = get_attr(e, "ContentType")?.unwrap_or_default();
                        if !part.is_empty() && !content_type.is_empty() {
                            let norm = normalize_part_path(part.trim_start_matches('/'))?;
                            ct.overrides.insert(norm, content_type);
                        }
                    }
                }
                Ok(Event::Eof) => break,
                Err(err) => return Err(PptxError::Xml(err.to_string())),
                _ => {}
            }
            buf.clear();
        }

        Ok(ct)
    }
}

/// Complete OPC relationship and content-type graph for a PPTX package.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PackageRelGraph {
    /// Source part path (`""` for package root `_rels/.rels`) -> ordered list of relationships.
    pub rels: BTreeMap<String, Vec<Relationship>>,
    pub content_types: ContentTypes,
}

impl PackageRelGraph {
    pub fn relationships_for(&self, source_part: &str) -> &[Relationship] {
        self.rels.get(source_part).map(Vec::as_slice).unwrap_or(&[])
    }

    pub fn find_rel(&self, source_part: &str, rel_id: &str) -> Option<&Relationship> {
        self.relationships_for(source_part)
            .iter()
            .find(|r| r.id == rel_id)
    }

    pub fn find_rel_by_type(&self, source_part: &str, rel_type: &str) -> Option<&Relationship> {
        self.relationships_for(source_part)
            .iter()
            .find(|r| r.rel_type == rel_type)
    }

    pub fn next_rel_id(&self, source_part: &str) -> String {
        let existing: HashSet<&str> = self
            .relationships_for(source_part)
            .iter()
            .map(|r| r.id.as_str())
            .collect();
        let mut n = 1u64;
        loop {
            let candidate = format!("rId{n}");
            if !existing.contains(candidate.as_str()) {
                return candidate;
            }
            n += 1;
        }
    }

    pub fn add_internal_rel(
        &mut self,
        source_part: &str,
        rel_id: String,
        rel_type: String,
        target_part: &str,
    ) -> Result<(), PptxError> {
        let norm_target = normalize_part_path(target_part)?;
        let relative = relative_target_path(source_part, &norm_target);
        self.rels
            .entry(source_part.to_string())
            .or_default()
            .push(Relationship {
                id: rel_id,
                rel_type,
                target: relative,
                resolved_target: Some(norm_target),
                target_mode: TargetMode::Internal,
            });
        Ok(())
    }

    /// Collects all external relationship targets recorded in this package (never fetched).
    pub fn external_relationships(&self) -> Vec<(&str, &Relationship)> {
        let mut out = Vec::new();
        for (src, list) in &self.rels {
            for rel in list {
                if rel.target_mode == TargetMode::External {
                    out.push((src.as_str(), rel));
                }
            }
        }
        out
    }

    /// Validates that every internal relationship target exists in `parts`
    /// and that every non-rels, non-`[Content_Types].xml` part has a content type.
    pub fn validate(&self, parts: &BTreeMap<String, Vec<u8>>) -> Result<(), PptxError> {
        for (source_part, rels) in &self.rels {
            for rel in rels {
                if rel.target_mode == TargetMode::Internal {
                    let Some(target) = &rel.resolved_target else {
                        return Err(PptxError::DanglingRelationship {
                            source_part: source_part.clone(),
                            rel_id: rel.id.clone(),
                            target_part: rel.target.clone(),
                        });
                    };
                    if !parts.contains_key(target) {
                        return Err(PptxError::DanglingRelationship {
                            source_part: source_part.clone(),
                            rel_id: rel.id.clone(),
                            target_part: target.clone(),
                        });
                    }
                }
            }
        }

        for part_path in parts.keys() {
            if part_path == "[Content_Types].xml" {
                continue;
            }
            if self.content_types.content_type_for(part_path).is_none() {
                return Err(PptxError::MissingContentType(part_path.clone()));
            }
        }

        Ok(())
    }

    /// Computes all internal parts reachable from package root `""`.
    pub fn reachable_parts(&self) -> BTreeSet<String> {
        let mut visited = BTreeSet::new();
        let mut stack = vec![String::new()];

        while let Some(current) = stack.pop() {
            if let Some(rels) = self.rels.get(&current) {
                for rel in rels {
                    if rel.target_mode == TargetMode::Internal
                        && let Some(target) = &rel.resolved_target
                        && visited.insert(target.clone())
                    {
                        stack.push(target.clone());
                    }
                }
            }
        }

        visited
    }
}

/// Raw OPC/PPTX package stored in memory with its parsed [`PackageRelGraph`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PptxPackage {
    /// All normalized package parts (including `[Content_Types].xml` and `.rels` files).
    pub parts: BTreeMap<String, Vec<u8>>,
    pub graph: PackageRelGraph,
}

impl PptxPackage {
    /// Reads and validates a PPTX ZIP package from bytes under [`PackageLimits`].
    pub fn from_zip_bytes(bytes: &[u8], limits: PackageLimits) -> Result<Self, PptxError> {
        let cursor = Cursor::new(bytes);
        let mut archive = ZipArchive::new(cursor)?;

        if archive.len() > limits.max_entries {
            return Err(PptxError::TooManyEntries {
                count: archive.len(),
                limit: limits.max_entries,
            });
        }

        let mut parts = BTreeMap::new();
        let mut total_uncompressed: u64 = 0;

        for i in 0..archive.len() {
            let mut entry = archive.by_index(i)?;
            let raw_name = entry.name()?.into_owned();

            if raw_name.ends_with('/') {
                // Validate directory entry path as well to block traversal even in empty dirs.
                let trimmed = raw_name.trim_end_matches('/');
                if !trimmed.is_empty() {
                    let _ = normalize_part_path(trimmed)?;
                }
                continue;
            }

            let norm_path = normalize_part_path(&raw_name)?;
            if parts.contains_key(&norm_path) {
                return Err(PptxError::DuplicatePath(norm_path));
            }

            // Stream with hard cap so spoofed ZIP headers cannot trigger OOM (zip bomb protection).
            let max_read = limits.max_single_entry_bytes.min(
                limits
                    .max_total_uncompressed_bytes
                    .saturating_sub(total_uncompressed),
            );
            let mut data = Vec::new();
            let mut limited = (&mut entry).take(max_read.saturating_add(1));
            limited.read_to_end(&mut data)?;

            let entry_len = data.len() as u64;
            if entry_len > limits.max_single_entry_bytes {
                return Err(PptxError::SingleEntrySizeLimitExceeded {
                    path: norm_path,
                    bytes: entry_len,
                    limit: limits.max_single_entry_bytes,
                });
            }
            total_uncompressed = total_uncompressed.saturating_add(entry_len);
            if total_uncompressed > limits.max_total_uncompressed_bytes {
                return Err(PptxError::UncompressedSizeLimitExceeded {
                    bytes: total_uncompressed,
                    limit: limits.max_total_uncompressed_bytes,
                });
            }

            parts.insert(norm_path, data);
        }

        let ct_bytes = parts
            .get("[Content_Types].xml")
            .ok_or_else(|| PptxError::MissingPart("[Content_Types].xml".to_string()))?;
        let content_types = ContentTypes::parse_xml(ct_bytes)?;

        let mut rels = BTreeMap::new();
        for (path, data) in &parts {
            if let Some(source_part) = rels_path_to_source_part(path) {
                let parsed = parse_rels_xml(&source_part, data)?;
                rels.insert(source_part, parsed);
            }
        }

        let graph = PackageRelGraph {
            rels,
            content_types,
        };
        graph.validate(&parts)?;

        Ok(Self { parts, graph })
    }

    /// Synchronizes `[Content_Types].xml` and all `.rels` parts from `self.graph`
    /// and validates that no dangling relationships exist before serializing to ZIP bytes.
    pub fn to_zip_bytes(&self) -> Result<Vec<u8>, PptxError> {
        let mut materialized = self.parts.clone();

        // Remove stale .rels files and rewrite from graph so parts and graph stay in sync.
        materialized.retain(|k, _| !k.ends_with(".rels"));
        for (source_part, list) in &self.graph.rels {
            if list.is_empty() && !source_part.is_empty() {
                continue;
            }
            let rels_path = source_part_to_rels_path(source_part);
            materialized.insert(rels_path, serialize_rels_xml(list).into_bytes());
        }
        materialized.insert(
            "[Content_Types].xml".to_string(),
            self.graph.content_types.to_xml().into_bytes(),
        );

        self.graph.validate(&materialized)?;

        let mut cursor = Cursor::new(Vec::new());
        {
            let mut writer = ZipWriter::new(&mut cursor);
            // Fixed timestamp for deterministic ZIP output / reproducible SHA-256 hashes.
            let options = SimpleFileOptions::default()
                .compression_method(CompressionMethod::Deflated)
                .last_modified_time(zip::DateTime::default_for_write());

            for (path, data) in &materialized {
                writer.start_file(path, options)?;
                writer.write_all(data)?;
            }
            writer.finish()?;
        }
        Ok(cursor.into_inner())
    }
}

/// Normalizes an OPC ZIP entry path and rejects path traversal, absolute paths, or NUL bytes.
pub fn normalize_part_path(raw: &str) -> Result<String, PptxError> {
    if raw.is_empty() {
        return Err(PptxError::InvalidPath {
            path: raw.to_string(),
            reason: "empty path",
        });
    }
    if raw.contains('\0') {
        return Err(PptxError::InvalidPath {
            path: raw.to_string(),
            reason: "contains NUL byte",
        });
    }
    if raw.starts_with('/') || raw.starts_with('\\') {
        return Err(PptxError::InvalidPath {
            path: raw.to_string(),
            reason: "absolute path is forbidden",
        });
    }
    if raw.len() >= 2 && raw.as_bytes()[1] == b':' {
        return Err(PptxError::InvalidPath {
            path: raw.to_string(),
            reason: "Windows drive prefix is forbidden",
        });
    }
    if raw.contains('\\') {
        return Err(PptxError::InvalidPath {
            path: raw.to_string(),
            reason: "backslash separator is forbidden in OPC paths",
        });
    }

    let mut segments: Vec<&str> = Vec::new();
    for seg in raw.split('/') {
        match seg {
            "" | "." => {
                return Err(PptxError::InvalidPath {
                    path: raw.to_string(),
                    reason: "empty or '.' segment is not normalized",
                });
            }
            ".." => {
                return Err(PptxError::InvalidPath {
                    path: raw.to_string(),
                    reason: "path traversal '..' is forbidden",
                });
            }
            other => segments.push(other),
        }
    }

    Ok(segments.join("/"))
}

/// Resolves a relative OPC relationship target against `source_part`, blocking escapes outside root.
pub fn resolve_rel_target(source_part: &str, target: &str) -> Result<String, PptxError> {
    if target.contains('\0') || target.contains('\\') {
        return Err(PptxError::InvalidPath {
            path: target.to_string(),
            reason: "invalid character in relationship target",
        });
    }
    if target.len() >= 2 && target.as_bytes()[1] == b':' {
        return Err(PptxError::InvalidPath {
            path: target.to_string(),
            reason: "drive prefix in relationship target",
        });
    }

    let mut stack: Vec<&str> = Vec::new();
    let target_trimmed = if let Some(stripped) = target.strip_prefix('/') {
        // OPC allows root-relative "/ppt/media/image1.png" inside package.
        stripped
    } else {
        if let Some((dir, _)) = source_part.rsplit_once('/') {
            for seg in dir.split('/') {
                if !seg.is_empty() {
                    stack.push(seg);
                }
            }
        }
        target
    };

    for seg in target_trimmed.split('/') {
        match seg {
            "" | "." => continue,
            ".." => {
                if stack.pop().is_none() {
                    return Err(PptxError::InvalidPath {
                        path: target.to_string(),
                        reason: "relationship target escapes package root",
                    });
                }
            }
            other => stack.push(other),
        }
    }

    if stack.is_empty() {
        return Err(PptxError::InvalidPath {
            path: target.to_string(),
            reason: "relationship target resolves to empty path",
        });
    }

    Ok(stack.join("/"))
}

/// Computes a relative OPC relationship target from `source_part` to `target_part`.
pub fn relative_target_path(source_part: &str, target_part: &str) -> String {
    if source_part.is_empty() {
        return target_part.to_string();
    }
    let src_dir: Vec<&str> = match source_part.rsplit_once('/') {
        Some((dir, _)) => dir.split('/').collect(),
        None => Vec::new(),
    };
    let tgt_parts: Vec<&str> = target_part.split('/').collect();

    let mut common = 0;
    while common < src_dir.len()
        && common + 1 < tgt_parts.len()
        && src_dir[common] == tgt_parts[common]
    {
        common += 1;
    }

    let mut rel = vec![".."; src_dir.len().saturating_sub(common)];
    for seg in &tgt_parts[common..] {
        rel.push(*seg);
    }
    rel.join("/")
}

/// Maps a `.rels` path back to its owning source part (`_rels/.rels` -> `""`,
/// `ppt/slides/_rels/slide1.xml.rels` -> `ppt/slides/slide1.xml`).
pub fn rels_path_to_source_part(rels_path: &str) -> Option<String> {
    if rels_path == "_rels/.rels" {
        return Some(String::new());
    }
    let stripped = rels_path.strip_suffix(".rels")?;
    let (prefix, file) = stripped.rsplit_once("/_rels/")?;
    if prefix.is_empty() {
        Some(file.to_string())
    } else {
        Some(format!("{prefix}/{file}"))
    }
}

/// Maps a source part path to its OPC `.rels` path.
pub fn source_part_to_rels_path(source_part: &str) -> String {
    if source_part.is_empty() {
        "_rels/.rels".to_string()
    } else if let Some((dir, file)) = source_part.rsplit_once('/') {
        format!("{dir}/_rels/{file}.rels")
    } else {
        format!("_rels/{source_part}.rels")
    }
}

pub fn parse_rels_xml(source_part: &str, xml: &[u8]) -> Result<Vec<Relationship>, PptxError> {
    let mut reader = Reader::from_reader(xml);
    let mut buf = Vec::new();
    let mut out = Vec::new();

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Empty(ref e)) | Ok(Event::Start(ref e)) => {
                if local_name_str(e.name()) == "Relationship" {
                    let id = get_attr(e, "Id")?.unwrap_or_default();
                    let rel_type = get_attr(e, "Type")?.unwrap_or_default();
                    let target = get_attr(e, "Target")?.unwrap_or_default();
                    let mode_attr = get_attr(e, "TargetMode")?;

                    let is_external = mode_attr
                        .as_deref()
                        .is_some_and(|m| m.eq_ignore_ascii_case("External"))
                        || looks_like_external_uri(&target);

                    let (target_mode, resolved_target) = if is_external {
                        (TargetMode::External, None)
                    } else {
                        let resolved = resolve_rel_target(source_part, &target)?;
                        (TargetMode::Internal, Some(resolved))
                    };

                    out.push(Relationship {
                        id,
                        rel_type,
                        target,
                        resolved_target,
                        target_mode,
                    });
                }
            }
            Ok(Event::Eof) => break,
            Err(err) => return Err(PptxError::Xml(err.to_string())),
            _ => {}
        }
        buf.clear();
    }

    Ok(out)
}

pub fn serialize_rels_xml(rels: &[Relationship]) -> String {
    let mut out = String::from(r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>"#);
    out.push_str(
        r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">"#,
    );
    for rel in rels {
        if rel.target_mode == TargetMode::External {
            out.push_str(&format!(
                r#"<Relationship Id="{}" Type="{}" Target="{}" TargetMode="External"/>"#,
                xml_escape_attr(&rel.id),
                xml_escape_attr(&rel.rel_type),
                xml_escape_attr(&rel.target),
            ));
        } else {
            out.push_str(&format!(
                r#"<Relationship Id="{}" Type="{}" Target="{}"/>"#,
                xml_escape_attr(&rel.id),
                xml_escape_attr(&rel.rel_type),
                xml_escape_attr(&rel.target),
            ));
        }
    }
    out.push_str("</Relationships>");
    out
}

fn looks_like_external_uri(target: &str) -> bool {
    let lower = target.to_ascii_lowercase();
    lower.starts_with("http://")
        || lower.starts_with("https://")
        || lower.starts_with("mailto:")
        || lower.starts_with("ftp://")
        || lower.starts_with("file://")
}

pub(crate) fn local_name_str<'a>(name: quick_xml::name::QName<'a>) -> &'a str {
    name.local_name().into_inner()
}

pub(crate) fn get_attr(e: &BytesStart<'_>, name: &str) -> Result<Option<String>, PptxError> {
    for attr in e.attributes() {
        let attr = attr.map_err(|err| PptxError::Xml(err.to_string()))?;
        if attr.key.as_ref() == name {
            let val = attr
                .normalized_value(quick_xml::XmlVersion::default())
                .map_err(|err| PptxError::Xml(err.to_string()))?;
            return Ok(Some(val.into_owned()));
        }
    }
    Ok(None)
}

pub(crate) fn xml_escape_attr(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            _ => out.push(ch),
        }
    }
    out
}

pub(crate) fn xml_escape_text(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            _ => out.push(ch),
        }
    }
    out
}
