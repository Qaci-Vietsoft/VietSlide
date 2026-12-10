use std::collections::HashMap;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use crate::error::AtomicSaveError;

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(1);

/// Injection points for deterministic fault-injection testing of atomic save.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FaultPoint {
    BeforeCreateTemp,
    DuringWrite,
    AfterWriteBeforeFinalize,
    BeforeSync,
    AfterSyncBeforeReplace,
    DuringReplace,
}

/// Hook interface for injecting I/O faults during atomic save phases.
pub trait FaultInjector: Send + Sync {
    fn check(&self, point: FaultPoint) -> io::Result<()>;
}

/// Default no-op fault injector for production saves.
#[derive(Debug, Default, Clone, Copy)]
pub struct NoopFaultInjector;

impl FaultInjector for NoopFaultInjector {
    fn check(&self, _point: FaultPoint) -> io::Result<()> {
        Ok(())
    }
}

/// Fault injector that fails once at a specific [`FaultPoint`] with a configured `io::ErrorKind`.
#[derive(Debug, Clone)]
pub struct SingleFaultInjector {
    pub point: FaultPoint,
    pub kind: io::ErrorKind,
    pub message: String,
}

impl SingleFaultInjector {
    pub fn new(point: FaultPoint, kind: io::ErrorKind, message: impl Into<String>) -> Self {
        Self {
            point,
            kind,
            message: message.into(),
        }
    }
}

impl FaultInjector for SingleFaultInjector {
    fn check(&self, point: FaultPoint) -> io::Result<()> {
        if point == self.point {
            Err(io::Error::new(self.kind, self.message.clone()))
        } else {
            Ok(())
        }
    }
}

/// Outcome of a completed atomic save.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AtomicSaveResult {
    pub target_path: PathBuf,
    pub bytes_written: usize,
    pub sha256: String,
}

/// Coordinates per-target save serialization so concurrent saves to the same target file
/// execute strictly in order without racing on replace.
#[derive(Debug, Default, Clone)]
pub struct SaveCoordinator {
    locks: Arc<Mutex<HashMap<PathBuf, Arc<Mutex<()>>>>>,
}

impl SaveCoordinator {
    pub fn new() -> Self {
        Self::default()
    }

    fn lock_for(&self, target: &Path) -> Arc<Mutex<()>> {
        let key = normalize_lock_key(target);
        let mut map = self.locks.lock().expect("save coordinator lock poisoned");
        Arc::clone(map.entry(key).or_insert_with(|| Arc::new(Mutex::new(()))))
    }

    /// Atomically saves `payload` to `target_path` with per-target serialization.
    pub fn save_atomic(
        &self,
        target_path: &Path,
        payload: &[u8],
    ) -> Result<AtomicSaveResult, AtomicSaveError> {
        self.save_atomic_with_faults(target_path, payload, &NoopFaultInjector)
    }

    /// Atomically saves `payload` to `target_path` with an explicit [`FaultInjector`].
    ///
    /// Protocol:
    /// 1. Acquire per-target mutex.
    /// 2. Create a unique temp file in the **same directory** as `target_path`.
    /// 3. Write the full payload (on error, delete incomplete temp and return `recovery_temp: None`).
    /// 4. Flush + `sync_all()` + close handle (on error, delete incomplete temp and return `recovery_temp: None`).
    /// 5. Atomically replace `target_path` with the finalized temp file (on error, **preserve**
    ///    the finalized temp file and return `ReplaceFailed { recovery_temp: Some(temp_path), .. }`).
    pub fn save_atomic_with_faults(
        &self,
        target_path: &Path,
        payload: &[u8],
        faults: &dyn FaultInjector,
    ) -> Result<AtomicSaveResult, AtomicSaveError> {
        let parent = target_path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .ok_or_else(|| AtomicSaveError::InvalidTargetPath(target_path.to_path_buf()))?;

        let target_lock = self.lock_for(target_path);
        let _guard = target_lock.lock().expect("per-target save lock poisoned");

        faults
            .check(FaultPoint::BeforeCreateTemp)
            .map_err(|source| AtomicSaveError::CreateTempFailed {
                target: target_path.to_path_buf(),
                source,
            })?;

        let (temp_path, mut file) =
            create_unique_temp_file(parent, target_path).map_err(|source| {
                AtomicSaveError::CreateTempFailed {
                    target: target_path.to_path_buf(),
                    source,
                }
            })?;

        // Write in two halves so `DuringWrite` fault injection exercises real partial-write cleanup.
        let split = payload.len() / 2;
        if let Err(source) = file.write_all(&payload[..split]) {
            drop(file);
            let _ = fs::remove_file(&temp_path);
            return Err(AtomicSaveError::WriteFailed {
                target: target_path.to_path_buf(),
                source,
            });
        }

        if let Err(source) = faults.check(FaultPoint::DuringWrite) {
            drop(file);
            let _ = fs::remove_file(&temp_path);
            return Err(AtomicSaveError::WriteFailed {
                target: target_path.to_path_buf(),
                source,
            });
        }

        if let Err(source) = file.write_all(&payload[split..]) {
            drop(file);
            let _ = fs::remove_file(&temp_path);
            return Err(AtomicSaveError::WriteFailed {
                target: target_path.to_path_buf(),
                source,
            });
        }

        if let Err(source) = faults.check(FaultPoint::AfterWriteBeforeFinalize) {
            drop(file);
            let _ = fs::remove_file(&temp_path);
            return Err(AtomicSaveError::WriteFailed {
                target: target_path.to_path_buf(),
                source,
            });
        }

        if let Err(source) = file.flush() {
            drop(file);
            let _ = fs::remove_file(&temp_path);
            return Err(AtomicSaveError::SyncFailed {
                target: target_path.to_path_buf(),
                source,
            });
        }

        if let Err(source) = faults.check(FaultPoint::BeforeSync) {
            drop(file);
            let _ = fs::remove_file(&temp_path);
            return Err(AtomicSaveError::SyncFailed {
                target: target_path.to_path_buf(),
                source,
            });
        }

        if let Err(source) = file.sync_all() {
            drop(file);
            let _ = fs::remove_file(&temp_path);
            return Err(AtomicSaveError::SyncFailed {
                target: target_path.to_path_buf(),
                source,
            });
        }

        // Close handle before atomic replace (required on Windows).
        drop(file);

        // From this point on, `temp_path` is a COMPLETE, SYNCED artifact.
        // If replace fails, we MUST preserve `temp_path` for recovery and keep original intact.
        if let Err(source) = faults.check(FaultPoint::AfterSyncBeforeReplace) {
            return Err(AtomicSaveError::ReplaceFailed {
                target: target_path.to_path_buf(),
                recovery_temp: Some(temp_path),
                source,
            });
        }

        if let Err(source) = faults.check(FaultPoint::DuringReplace) {
            return Err(AtomicSaveError::ReplaceFailed {
                target: target_path.to_path_buf(),
                recovery_temp: Some(temp_path),
                source,
            });
        }

        if let Err(source) = os_atomic_replace(&temp_path, target_path) {
            return Err(AtomicSaveError::ReplaceFailed {
                target: target_path.to_path_buf(),
                recovery_temp: Some(temp_path),
                source,
            });
        }

        Ok(AtomicSaveResult {
            target_path: target_path.to_path_buf(),
            bytes_written: payload.len(),
            sha256: model::asset::compute_sha256_hex(payload),
        })
    }
}

/// Tracks document revision vs. saved revision so finishing an older snapshot save
/// never clears the dirty flag of a newer edit revision.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RevisionSaveTracker {
    revision: u64,
    saved_revision: Option<u64>,
}

impl RevisionSaveTracker {
    pub fn new(initial_revision: u64, saved_revision: Option<u64>) -> Self {
        Self {
            revision: initial_revision,
            saved_revision,
        }
    }

    pub fn revision(&self) -> u64 {
        self.revision
    }

    pub fn saved_revision(&self) -> Option<u64> {
        self.saved_revision
    }

    pub fn is_dirty(&self) -> bool {
        self.saved_revision != Some(self.revision)
    }

    pub fn bump_revision(&mut self) -> u64 {
        self.revision += 1;
        self.revision
    }

    /// Records that `snapshot_revision` completed saving successfully.
    /// Does NOT clear dirty state if `self.revision > snapshot_revision`.
    pub fn mark_saved(&mut self, snapshot_revision: u64) {
        if snapshot_revision <= self.revision
            && self
                .saved_revision
                .is_none_or(|prev| snapshot_revision > prev)
        {
            self.saved_revision = Some(snapshot_revision);
        }
    }
}

fn normalize_lock_key(target: &Path) -> PathBuf {
    let parent = target.parent().unwrap_or_else(|| Path::new("."));
    let canon_parent = fs::canonicalize(parent).unwrap_or_else(|_| parent.to_path_buf());
    match target.file_name() {
        Some(name) => canon_parent.join(name),
        None => canon_parent,
    }
}

fn create_unique_temp_file(parent: &Path, target: &Path) -> io::Result<(PathBuf, File)> {
    let stem = target
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("deck.pptx");
    let pid = std::process::id();

    for _ in 0..64 {
        let seq = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
        let name = format!(".vietslide.{stem}.{pid}.{seq}.tmp");
        let candidate = parent.join(name);
        match OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&candidate)
        {
            Ok(file) => return Ok((candidate, file)),
            Err(err) if err.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(err) => return Err(err),
        }
    }

    Err(io::Error::new(
        io::ErrorKind::AlreadyExists,
        "failed to allocate unique temp file name",
    ))
}

#[cfg(windows)]
fn os_atomic_replace(temp_path: &Path, target_path: &Path) -> io::Result<()> {
    use std::os::windows::ffi::OsStrExt;

    const MOVEFILE_REPLACE_EXISTING: u32 = 0x0000_0001;
    const MOVEFILE_WRITE_THROUGH: u32 = 0x0000_0008;

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn MoveFileExW(
            lp_existing_file_name: *const u16,
            lp_new_file_name: *const u16,
            dw_flags: u32,
        ) -> i32;
    }

    let src: Vec<u16> = temp_path
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let dst: Vec<u16> = target_path
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();

    // SAFETY: `src` and `dst` are valid NUL-terminated UTF-16 buffers that outlive the call.
    let ok = unsafe {
        MoveFileExW(
            src.as_ptr(),
            dst.as_ptr(),
            MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH,
        )
    };
    if ok == 0 {
        Err(io::Error::last_os_error())
    } else {
        Ok(())
    }
}

#[cfg(not(windows))]
fn os_atomic_replace(temp_path: &Path, target_path: &Path) -> io::Result<()> {
    fs::rename(temp_path, target_path)?;
    if let Some(parent) = target_path.parent() {
        if let Ok(dir) = File::open(parent) {
            let _ = dir.sync_all();
        }
    }
    Ok(())
}
