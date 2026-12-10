//! Shared CPU layout (`cosmic-text` + [`layout::SlideDisplayList`]),
//! optional screen (`egui` + `wgpu`) consumer, and optional headless PDF
//! (`krilla`) consumer.

pub mod font;
pub mod layout;

#[cfg(feature = "screen")]
pub mod screen;

#[cfg(feature = "pdf")]
pub mod pdf;

use model::{AssetId, SlideId};
use thiserror::Error;

/// Errors returned by CPU layout, font loading, or PDF export.
#[derive(Debug, Error)]
pub enum RenderError {
    #[error("document model validation failed: {0}")]
    Model(#[from] model::ModelError),

    #[error("slide not found: {0:?}")]
    SlideNotFound(SlideId),

    #[error("required font family '{family}' is not registered in FontRegistry")]
    MissingFont { family: String },

    #[error("invalid font '{source_name}': {reason}")]
    InvalidFont { source_name: String, reason: String },

    #[error("image asset not found in deck: {0:?}")]
    MissingAsset(AssetId),

    #[error("invalid image asset {asset_id:?}: {reason}")]
    InvalidImage { asset_id: AssetId, reason: String },

    #[error("PDF generation error: {0}")]
    PdfGeneration(String),

    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
}
