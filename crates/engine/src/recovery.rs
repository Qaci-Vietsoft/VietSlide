use crate::EditorSession;
use model::{Deck, ElementId, ModelError, SCHEMA_VERSION, SlideId};
use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Revisioned recovery snapshot persisted independently of text focus or Undo coalescing.
///
/// Transient IME preedit strings are NEVER stored in this snapshot.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RecoverySnapshot {
    pub schema_version: u32,
    pub revision: u64,
    pub saved_revision: Option<u64>,
    pub active_slide: SlideId,
    pub selection: Option<ElementId>,
    pub deck: Deck,
    pub passthrough_parts: Vec<String>,
}

#[derive(Debug, Error)]
pub enum RecoveryError {
    #[error("unsupported future recovery schema_version {found} (supported: {supported})")]
    UnsupportedFutureSchema { found: u32, supported: u32 },

    #[error("model validation error: {0}")]
    Model(#[from] ModelError),

    #[error("serialization error: {0}")]
    Serialization(String),

    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
}

#[derive(Deserialize)]
struct SchemaProbe {
    schema_version: u32,
}

impl RecoverySnapshot {
    /// Captures an immutable snapshot of the current committed session state.
    ///
    /// Safe to call while a text editor is focused: includes all committed text,
    /// excludes any transient IME preedit, and does NOT close the active Undo group.
    pub fn capture(session: &EditorSession, passthrough_parts: Vec<String>) -> Self {
        Self {
            schema_version: SCHEMA_VERSION,
            revision: session.revision(),
            saved_revision: session.saved_revision(),
            active_slide: session.active_slide(),
            selection: session.selection(),
            deck: session.deck().clone(),
            passthrough_parts,
        }
    }

    pub fn to_json(&self) -> Result<String, RecoveryError> {
        if self.schema_version != SCHEMA_VERSION {
            return Err(RecoveryError::UnsupportedFutureSchema {
                found: self.schema_version,
                supported: SCHEMA_VERSION,
            });
        }
        self.deck.validate()?;
        serde_json::to_string(self).map_err(|e| RecoveryError::Serialization(e.to_string()))
    }

    pub fn from_json(json: &str) -> Result<Self, RecoveryError> {
        let probe: SchemaProbe =
            serde_json::from_str(json).map_err(|e| RecoveryError::Serialization(e.to_string()))?;
        if probe.schema_version != SCHEMA_VERSION {
            return Err(RecoveryError::UnsupportedFutureSchema {
                found: probe.schema_version,
                supported: SCHEMA_VERSION,
            });
        }
        let snapshot: Self =
            serde_json::from_str(json).map_err(|e| RecoveryError::Serialization(e.to_string()))?;
        snapshot.deck.validate()?;
        Ok(snapshot)
    }

    /// Reconstructs an [`EditorSession`] from a validated recovery snapshot.
    pub fn restore_session(self) -> Result<EditorSession, crate::EngineError> {
        let mut session = EditorSession::from_deck(self.deck)?;
        let _ = session.set_active_slide(self.active_slide);
        let _ = session.select_element(self.active_slide, self.selection);
        Ok(session)
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub mod io {
    use super::*;
    use std::fs::{self, OpenOptions};
    use std::io::Write;
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicU64, Ordering};

    static TEMP_COUNTER: AtomicU64 = AtomicU64::new(1);

    /// Writes a recovery snapshot atomically (temp file in target directory -> flush/sync -> replace).
    ///
    /// If an existing recovery file at `path` has a newer unsupported `schema_version`,
    /// returns [`RecoveryError::UnsupportedFutureSchema`] WITHOUT overwriting the file.
    pub fn write_recovery_snapshot_atomic(
        path: &Path,
        snapshot: &RecoverySnapshot,
    ) -> Result<(), RecoveryError> {
        if path.exists() {
            let existing = fs::read_to_string(path)?;
            if let Ok(probe) = serde_json::from_str::<SchemaProbe>(&existing)
                && probe.schema_version > SCHEMA_VERSION
            {
                return Err(RecoveryError::UnsupportedFutureSchema {
                    found: probe.schema_version,
                    supported: SCHEMA_VERSION,
                });
            }
        }

        let payload = snapshot.to_json()?;
        let parent = path.parent().unwrap_or_else(|| Path::new("."));
        fs::create_dir_all(parent)?;

        let file_name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("recovery.json");
        let seq = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
        let tmp_path: PathBuf =
            parent.join(format!(".{file_name}.tmp.{}.{seq}", std::process::id()));

        let write_result = (|| -> Result<(), std::io::Error> {
            let mut file = OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&tmp_path)?;
            file.write_all(payload.as_bytes())?;
            file.flush()?;
            file.sync_all()?;
            Ok(())
        })();

        if let Err(err) = write_result {
            let _ = fs::remove_file(&tmp_path);
            return Err(RecoveryError::Io(err));
        }

        replace_file_atomic(&tmp_path, path)?;
        Ok(())
    }

    pub fn read_recovery_snapshot(path: &Path) -> Result<RecoverySnapshot, RecoveryError> {
        let json = fs::read_to_string(path)?;
        RecoverySnapshot::from_json(&json)
    }

    fn replace_file_atomic(tmp_path: &Path, target_path: &Path) -> Result<(), std::io::Error> {
        match fs::rename(tmp_path, target_path) {
            Ok(()) => Ok(()),
            Err(first_err) => {
                // On Windows, `fs::rename` fails with AlreadyExists when destination exists.
                #[cfg(windows)]
                {
                    if target_path.exists() {
                        let backup_path = target_path.with_extension("bak.tmp");
                        let _ = fs::remove_file(&backup_path);
                        fs::rename(target_path, &backup_path)?;
                        match fs::rename(tmp_path, target_path) {
                            Ok(()) => {
                                let _ = fs::remove_file(&backup_path);
                                Ok(())
                            }
                            Err(err) => {
                                let _ = fs::rename(&backup_path, target_path);
                                Err(err)
                            }
                        }
                    } else {
                        Err(first_err)
                    }
                }
                #[cfg(not(windows))]
                {
                    Err(first_err)
                }
            }
        }
    }
}
