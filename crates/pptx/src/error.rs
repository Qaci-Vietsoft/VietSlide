use std::path::PathBuf;
use thiserror::Error;

/// Controls how saving behaves when an edit cannot preserve unsupported OOXML content in-place.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SaveMode {
    /// Preserve all untouched extensions and unsupported objects; return
    /// [`PptxError::UnsupportedPreservation`] instead of silently dropping data.
    PreserveInPlace,
    /// Explicitly chosen by the user to write a copy that drops listed unsupported features.
    SaveCopyDropUnsupported,
}

/// Describes an unsupported OOXML feature or extension that would be lost by an operation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LostFeature {
    pub part_path: String,
    pub feature: String,
    pub reason: String,
}

/// Errors returned by PPTX reading, graph validation, XML patching, and export.
#[derive(Debug, Error)]
pub enum PptxError {
    #[error("zip archive error: {0}")]
    Zip(#[from] zip::result::ZipError),

    #[error("xml error: {0}")]
    Xml(String),

    #[error("io error: {0}")]
    Io(#[from] std::io::Error),

    #[error("model error: {0}")]
    Model(#[from] model::ModelError),

    #[error("zip entry count {count} exceeds limit {limit}")]
    TooManyEntries { count: usize, limit: usize },

    #[error("total uncompressed size {bytes} exceeds limit {limit}")]
    UncompressedSizeLimitExceeded { bytes: u64, limit: u64 },

    #[error("entry '{path}' uncompressed size {bytes} exceeds single-entry limit {limit}")]
    SingleEntrySizeLimitExceeded {
        path: String,
        bytes: u64,
        limit: u64,
    },

    #[error("invalid or unsafe package path '{path}': {reason}")]
    InvalidPath { path: String, reason: &'static str },

    #[error("duplicate normalized package path '{0}'")]
    DuplicatePath(String),

    #[error("missing required package part '{0}'")]
    MissingPart(String),

    #[error(
        "dangling internal relationship '{rel_id}' in '{source_part}' pointing to missing '{target_part}'"
    )]
    DanglingRelationship {
        source_part: String,
        rel_id: String,
        target_part: String,
    },

    #[error("unsupported or invalid content type for part '{0}'")]
    MissingContentType(String),

    #[error("cannot preserve unsupported content in-place ({} feature(s) would be lost); cancel or choose Save Copy", lost_features.len())]
    UnsupportedPreservation {
        lost_features: Vec<LostFeature>,
        can_save_copy: bool,
    },

    #[error("unsupported media format for part '{0}'")]
    UnsupportedMediaFormat(String),

    #[error("atomic save failed: {0}")]
    AtomicSave(#[from] AtomicSaveError),
}

/// Errors returned by OS-aware atomic file saving.
#[derive(Debug, Error)]
pub enum AtomicSaveError {
    #[error("invalid target path '{0}' (missing parent directory)")]
    InvalidTargetPath(PathBuf),

    #[error("failed before writing temp file for '{target}': {source}")]
    CreateTempFailed {
        target: PathBuf,
        #[source]
        source: std::io::Error,
    },

    #[error("failed while writing temp file for '{target}' (incomplete temp discarded): {source}")]
    WriteFailed {
        target: PathBuf,
        #[source]
        source: std::io::Error,
    },

    #[error("failed to flush/sync temp file for '{target}' (incomplete temp discarded): {source}")]
    SyncFailed {
        target: PathBuf,
        #[source]
        source: std::io::Error,
    },

    #[error(
        "failed to atomically replace '{target}' (original preserved; recovery_temp={recovery_temp:?}): {source}"
    )]
    ReplaceFailed {
        target: PathBuf,
        recovery_temp: Option<PathBuf>,
        #[source]
        source: std::io::Error,
    },
}

impl AtomicSaveError {
    /// Returns the path to a **complete, synced** temp file if replace failed.
    ///
    /// Incomplete temp files from write/finalize/sync failures are NEVER exposed here.
    pub fn recovery_temp_path(&self) -> Option<&PathBuf> {
        match self {
            Self::ReplaceFailed { recovery_temp, .. } => recovery_temp.as_ref(),
            _ => None,
        }
    }
}
