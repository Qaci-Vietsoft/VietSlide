//! Provenance-tracked font registry shared between CPU layout (`cosmic-text`)
//! and headless PDF export (`krilla`).

use std::path::Path;
use std::sync::Arc;

use cosmic_text::{FontSystem, fontdb};
use model::asset::compute_sha256_hex;

use crate::RenderError;

/// Recorded provenance metadata for a loaded font binary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FontProvenance {
    /// Human-readable source path or identifier (e.g. `C:\Windows\Fonts\segoeui.ttf`).
    pub source: String,
    /// SHA-256 hex digest of the raw font file bytes.
    pub sha256: String,
    /// Raw byte length of the font binary.
    pub byte_len: usize,
    /// License / embedding rights note.
    pub license_note: String,
}

/// A single font face registered in [`FontRegistry`].
#[derive(Debug, Clone)]
pub struct FontRecord {
    /// Stable index inside [`FontRegistry`].
    pub index: usize,
    /// `fontdb` face identifier used by `cosmic-text`.
    pub fontdb_id: fontdb::ID,
    /// Primary family name reported by `fontdb` (or overridden alias).
    pub family: String,
    /// Face weight (e.g. 400 regular, 700 bold).
    pub weight: u16,
    /// Face index inside a TTC/OTC collection (0 for single-face TTF/OTF).
    pub face_index: u32,
    /// Shared raw font bytes (reused by both `cosmic-text` and `krilla`).
    pub bytes: Arc<Vec<u8>>,
    /// Provenance record for auditability and embedding verification.
    pub provenance: FontProvenance,
}

/// Deterministic, provenance-tracked font registry.
///
/// Starts with an empty `fontdb::Database` so that layout and PDF export never
/// silently fall back to untracked system fonts.
pub struct FontRegistry {
    font_system: FontSystem,
    records: Vec<FontRecord>,
}

impl FontRegistry {
    /// Creates an empty font registry with locale `"vi-VN"` and no system fonts.
    pub fn new_empty() -> Self {
        let db = fontdb::Database::new();
        let font_system = FontSystem::new_with_locale_and_db("vi-VN".to_string(), db);
        Self {
            font_system,
            records: Vec::new(),
        }
    }

    /// Registers a font binary from raw bytes with explicit provenance.
    pub fn register_font_bytes(
        &mut self,
        bytes: Vec<u8>,
        source: impl Into<String>,
        license_note: impl Into<String>,
    ) -> Result<Vec<usize>, RenderError> {
        let source = source.into();
        let license_note = license_note.into();
        if bytes.is_empty() {
            return Err(RenderError::InvalidFont {
                source_name: source,
                reason: "font binary is empty".to_string(),
            });
        }

        let sha256 = compute_sha256_hex(&bytes);
        let byte_len = bytes.len();
        let shared = Arc::new(bytes);

        let before_ids: Vec<fontdb::ID> = self.font_system.db().faces().map(|f| f.id).collect();

        self.font_system
            .db_mut()
            .load_font_source(fontdb::Source::Binary(shared.clone()));

        let new_faces: Vec<(fontdb::ID, String, u16, u32)> = self
            .font_system
            .db()
            .faces()
            .filter(|f| !before_ids.contains(&f.id))
            .map(|f| {
                let family = f
                    .families
                    .first()
                    .map(|(name, _)| name.clone())
                    .unwrap_or_default();
                (f.id, family, f.weight.0, f.index)
            })
            .collect();

        if new_faces.is_empty() {
            return Err(RenderError::InvalidFont {
                source_name: source,
                reason: "no valid OpenType/TrueType font faces found".to_string(),
            });
        }

        let provenance = FontProvenance {
            source,
            sha256,
            byte_len,
            license_note,
        };

        let mut added = Vec::with_capacity(new_faces.len());
        for (fontdb_id, family, weight, face_index) in new_faces {
            let index = self.records.len();
            self.records.push(FontRecord {
                index,
                fontdb_id,
                family,
                weight,
                face_index,
                bytes: shared.clone(),
                provenance: provenance.clone(),
            });
            added.push(index);
        }

        Ok(added)
    }

    /// Reads a font file from disk and registers it with provenance.
    pub fn register_font_file(
        &mut self,
        path: impl AsRef<Path>,
        license_note: impl Into<String>,
    ) -> Result<Vec<usize>, RenderError> {
        let path_ref = path.as_ref();
        let bytes = std::fs::read(path_ref).map_err(|err| RenderError::InvalidFont {
            source_name: path_ref.display().to_string(),
            reason: err.to_string(),
        })?;
        self.register_font_bytes(bytes, path_ref.display().to_string(), license_note)
    }

    /// Returns all registered font records.
    pub fn records(&self) -> &[FontRecord] {
        &self.records
    }

    /// Looks up a registered font record by its stable index.
    pub fn get(&self, index: usize) -> Option<&FontRecord> {
        self.records.get(index)
    }

    /// Looks up a registered font record by `fontdb::ID`.
    pub fn get_by_fontdb_id(&self, id: fontdb::ID) -> Option<&FontRecord> {
        self.records.iter().find(|r| r.fontdb_id == id)
    }

    /// Verifies that `family` is registered and returns the best-matching record
    /// for the requested `bold` weight.
    ///
    /// Returns [`RenderError::MissingFont`] if no face with `family` is registered.
    pub fn resolve_family(&self, family: &str, bold: bool) -> Result<&FontRecord, RenderError> {
        let target_weight: u16 = if bold { 700 } else { 400 };
        let matches: Vec<&FontRecord> = self
            .records
            .iter()
            .filter(|r| r.family.eq_ignore_ascii_case(family))
            .collect();

        if matches.is_empty() {
            return Err(RenderError::MissingFont {
                family: family.to_string(),
            });
        }

        let best = matches
            .into_iter()
            .min_by_key(|r| r.weight.abs_diff(target_weight))
            .expect("matches is non-empty");
        Ok(best)
    }

    /// Mutable access to the underlying `cosmic-text` [`FontSystem`].
    pub fn font_system_mut(&mut self) -> &mut FontSystem {
        &mut self.font_system
    }

    /// Read-only access to the underlying `cosmic-text` [`FontSystem`].
    pub fn font_system(&self) -> &FontSystem {
        &self.font_system
    }
}
