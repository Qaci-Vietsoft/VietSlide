//! Reading and writing the files a command names by path.
//!
//! Every such read and write goes through [`read_file`] and [`write_file`], so the automation
//! roots ([`crate::file_access`]) are checked in one place. A command module that called
//! `std::fs` itself would bypass them; a test in `file_access` keeps that from happening.

/// Resolve the identity of an existing document, respecting automation read roots.
pub fn canonical_read_path(path: &str) -> Result<String, String> {
    crate::file_access::check_read(path)?;
    std::fs::canonicalize(path).map(|p| p.to_string_lossy().into_owned()).map_err(|e| e.to_string())
}

/// Make an application data directory after checking its write permission.
pub fn create_private_dir(path: &std::path::Path) -> Result<(), String> {
    crate::file_access::check_write(&path.to_string_lossy())?;
    let mut builder = std::fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
    builder.create(path).map_err(|e| e.to_string())
}

/// Delete an explicitly selected application snapshot, enforcing write roots.
pub fn remove_snapshot(path: &std::path::Path) -> Result<(), String> {
    crate::file_access::check_write(&path.to_string_lossy())?;
    std::fs::remove_file(path).map_err(|e| e.to_string())
}

/// Serialize snapshot writers across application instances without blocking the UI.
pub fn lock_snapshot_directory(dir: &std::path::Path) -> Result<std::fs::File, String> {
    create_private_dir(dir)?;
    let path = dir.join(".versions.lock");
    crate::file_access::check_write(&path.to_string_lossy())?;
    let mut options = std::fs::OpenOptions::new();
    options.read(true).write(true).create(true).truncate(false);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let file = options.open(path).map_err(|e| e.to_string())?;
    file.try_lock().map_err(|e| format!("Local version history is busy; retry after the other save finishes: {e}"))?;
    Ok(file)
}

/// List bounded immutable native snapshots. Ignore links and unrelated files.
pub fn native_snapshot_entries(dir: &std::path::Path, limit: usize) -> Result<Vec<(String, String, u64)>, String> {
    crate::file_access::check_read(&dir.to_string_lossy())?;
    let files = match std::fs::read_dir(dir) {
        Ok(files) => files,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(e.to_string()),
    };
    let mut result = Vec::new();
    for file in files {
        let file = file.map_err(|e| e.to_string())?;
        let path = file.path();
        let Some(id) = path.file_stem().and_then(|s| s.to_str()) else { continue };
        if id.len() != 64
            || !id.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
            || path.extension().and_then(|s| s.to_str()) != Some("deckcraft")
            || !file.file_type().map_err(|e| e.to_string())?.is_file()
        {
            continue;
        }
        crate::file_access::check_read(&path.to_string_lossy())?;
        let meta = file.metadata().map_err(|e| e.to_string())?;
        let saved =
            chrono::DateTime::<chrono::Utc>::from(meta.modified().map_err(|e| e.to_string())?).to_rfc3339_opts(chrono::SecondsFormat::Nanos, true);
        result.push((id.to_string(), saved, meta.len()));
        if result.len() > limit {
            return Err(format!("Local version history exceeds {limit} snapshots"));
        }
    }
    Ok(result)
}

/// A bounded font read, also used when restoring the application's font library.
#[cfg(not(target_arch = "wasm32"))]
pub fn read_font(path: &str) -> Result<Vec<u8>, String> {
    use std::io::Read;
    crate::file_access::check_read(path)?;
    let file = std::fs::File::open(path).map_err(|error| error.to_string())?;
    if !file.metadata().map_err(|error| error.to_string())?.is_file() {
        return Err("Choose a regular font file".into());
    }
    let mut bytes = Vec::new();
    file.take(crate::user_fonts::MAX_FONT_BYTES as u64 + 1).read_to_end(&mut bytes).map_err(|error| error.to_string())?;
    if bytes.len() > crate::user_fonts::MAX_FONT_BYTES {
        return Err("Choose a font no larger than 20 MB".into());
    }
    Ok(bytes)
}

#[cfg(not(target_arch = "wasm32"))]
pub fn user_font_paths(dir: &std::path::Path) -> Result<Vec<std::path::PathBuf>, String> {
    crate::file_access::check_read(&dir.to_string_lossy())?;
    if !dir.exists() {
        return Ok(Vec::new());
    }
    let mut paths = Vec::new();
    for entry in std::fs::read_dir(dir).map_err(|error| error.to_string())? {
        let entry = entry.map_err(|error| error.to_string())?;
        let path = entry.path();
        if path.extension().and_then(|ext| ext.to_str()).is_some_and(|ext| ext.eq_ignore_ascii_case("ttf") || ext.eq_ignore_ascii_case("otf")) {
            paths.push(path);
            if paths.len() > 128 {
                return Err("Application font library exceeds 128 files".into());
            }
        }
    }
    paths.sort();
    Ok(paths)
}

#[cfg(not(target_arch = "wasm32"))]
pub fn store_user_font(dir: &std::path::Path, bytes: &[u8], ext: &str) -> Result<String, String> {
    use std::hash::{Hash, Hasher};
    crate::file_access::check_write(&dir.to_string_lossy())?;
    let paths = user_font_paths(dir)?;
    let mut hash = std::collections::hash_map::DefaultHasher::new();
    bytes.hash(&mut hash);
    let path = dir.join(format!("{:016x}.{}", hash.finish(), ext.to_ascii_lowercase()));
    if path.exists() {
        if read_font(&path.to_string_lossy())? == bytes {
            return Ok(path.to_string_lossy().into_owned());
        }
        return Err("Font storage name collision".into());
    }
    let total = paths.iter().try_fold(bytes.len() as u64, |total, path| {
        crate::file_access::check_read(&path.to_string_lossy())?;
        std::fs::metadata(path).map(|metadata| total.saturating_add(metadata.len())).map_err(|error| error.to_string())
    })?;
    if paths.len() >= 128 || total > 128_000_000 {
        return Err("Application font library is full (128 files / 128 MB)".into());
    }
    std::fs::create_dir_all(dir).map_err(|error| error.to_string())?;
    write_file(&path.to_string_lossy(), bytes)?;
    Ok(path.to_string_lossy().into_owned())
}

#[cfg(target_arch = "wasm32")]
pub fn read_font(_: &str) -> Result<Vec<u8>, String> {
    Err("Adding application fonts requires the desktop app".into())
}
#[cfg(target_arch = "wasm32")]
pub fn user_font_paths(_: &std::path::Path) -> Result<Vec<std::path::PathBuf>, String> {
    Ok(Vec::new())
}
#[cfg(target_arch = "wasm32")]
pub fn store_user_font(_: &std::path::Path, _: &[u8], _: &str) -> Result<String, String> {
    Err("Adding application fonts requires the desktop app".into())
}

/// Reads a small user-selected report with a hard allocation/decompression input limit.
#[cfg(not(target_arch = "wasm32"))]
pub fn read_report(path: &str) -> Result<Vec<u8>, String> {
    use std::io::Read;
    crate::file_access::check_read(path)?;
    let file = std::fs::File::open(path).map_err(|error| error.to_string())?;
    let metadata = file.metadata().map_err(|error| error.to_string())?;
    if !metadata.is_file() || metadata.len() > 20_000_000 {
        return Err("Choose a report file no larger than 20 MB".into());
    }
    let mut bytes = Vec::new();
    file.take(20_000_001).read_to_end(&mut bytes).map_err(|error| error.to_string())?;
    if bytes.len() > 20_000_000 {
        return Err("Report exceeds 20 MB".into());
    }
    Ok(bytes)
}
#[cfg(target_arch = "wasm32")]
pub fn read_report(_: &str) -> Result<Vec<u8>, String> {
    Err("Report files are currently imported through the desktop application".into())
}

/// Files of the command-line AI tools: their own settings (a model list they cache) and the
/// app's private temporary folder they run in. Never a path a command names, so the automation
/// roots do not apply, like the AutoRecover and dictionary folders.
pub mod agent_files {
    use std::path::{Path, PathBuf};

    /// The empty temporary folder the tools run in, so they see no project files.
    pub fn work_dir() -> Result<PathBuf, String> {
        let dir = std::env::temp_dir().join("vietslide-ai-cli");
        std::fs::create_dir_all(&dir).map_err(|_| "Could not create a working folder for the AI tool".to_owned())?;
        Ok(dir)
    }
    /// Text of a tool's own settings or reply file; `None` when it is missing or unreadable.
    pub fn read_text(path: &Path) -> Option<String> {
        std::fs::read_to_string(path).ok()
    }
    /// Writes a temporary file inside [`work_dir`].
    pub fn write_temp(path: &Path, bytes: &[u8]) -> Result<(), String> {
        if !path.starts_with(work_dir()?) {
            return Err("AI tool files stay in their working folder".into());
        }
        std::fs::write(path, bytes).map_err(|e| e.to_string())
    }
    /// Removes a temporary file inside [`work_dir`]; anything else is left alone.
    pub fn remove_temp(path: &Path) {
        if work_dir().is_ok_and(|dir| path.starts_with(dir)) {
            let _ = std::fs::remove_file(path);
        }
    }
}

/// The bytes of the file at `path`, inside the automation read root when there is one.
#[cfg(not(target_arch = "wasm32"))]
pub fn read_file(path: &str) -> Result<Vec<u8>, String> {
    read_file_with(
        path,
        |path| std::fs::metadata(path).map(|metadata| (metadata.is_file(), metadata.len())).map_err(|error| error.to_string()),
        |path| std::fs::read(path).map_err(|error| error.to_string()),
    )
}

#[cfg(target_arch = "wasm32")]
pub fn read_file(path: &str) -> Result<Vec<u8>, String> {
    Err(format!("{path}: files are opened through the browser on the web"))
}

/// Write `bytes` to the file at `path`, inside the automation write root when there is one.
///
/// The bytes go to a temporary sibling first and are renamed over `path`, so a failed save never
/// truncates the old file. The sibling is in the same folder, so it is inside the root whenever
/// `path` is.
#[cfg(not(target_arch = "wasm32"))]
pub fn write_file(path: &str, bytes: &[u8]) -> Result<(), String> {
    use std::io::Write;
    use std::sync::atomic::{AtomicU64, Ordering};
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    crate::file_access::check_write(path)?;
    let err = |e: std::io::Error| format!("{path}: {e}");

    let target_path = match std::fs::canonicalize(path) {
        Ok(canonical) => canonical,
        Err(_) => std::path::PathBuf::from(path),
    };
    let existing_perms = std::fs::metadata(&target_path).ok().map(|m| m.permissions());

    let mut attempts = 0;
    let (tmp, mut file) = loop {
        // A short fixed-size name: appending to the target's name could exceed the file name limit.
        let tmp_name = format!(".deckcraft.{}.{}.saving", std::process::id(), COUNTER.fetch_add(1, Ordering::Relaxed));
        let tmp = target_path.with_file_name(tmp_name);
        // The sibling must pass the same check: when `path` is the write root itself it lands outside.
        crate::file_access::check_write(&tmp.to_string_lossy())?;
        match std::fs::OpenOptions::new().write(true).create_new(true).open(&tmp) {
            Ok(f) => break (tmp, f),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists && attempts < 16 => attempts += 1,
            Err(e) => return Err(err(e)),
        }
    };
    if let Some(perms) = existing_perms {
        let _ = file.set_permissions(perms);
    }
    let written = file.write_all(bytes).and_then(|()| file.sync_all());
    drop(file);
    let result = written.and_then(|()| std::fs::rename(&tmp, &target_path));
    if let Err(e) = result {
        let _ = std::fs::remove_file(&tmp);
        return Err(err(e));
    }
    Ok(())
}

#[cfg(target_arch = "wasm32")]
pub fn write_file(path: &str, _bytes: &[u8]) -> Result<(), String> {
    Err(format!("{path}: saving to a path is not available in the browser"))
}

/// The size in bytes of the file at `path`; `None` when it can't be read (or is outside the
/// automation read root, so File › Info doesn't reveal files the agent may not read).
#[cfg(not(target_arch = "wasm32"))]
pub fn file_len(path: &str) -> Option<u64> {
    crate::file_access::check_read(path).ok()?;
    std::fs::metadata(path).ok().map(|m| m.len())
}

#[cfg(target_arch = "wasm32")]
pub fn file_len(_path: &str) -> Option<u64> {
    None
}

/// Checks read access and regular-file metadata before reading through the callbacks.
/// Rejects metadata or returned bytes over 2 GiB, retaining the path in errors.
pub fn read_file_with<M, R>(path: &str, metadata: M, read: R) -> Result<Vec<u8>, String>
where
    M: FnOnce(&str) -> Result<(bool, u64), String>,
    R: FnOnce(&str) -> Result<Vec<u8>, String>,
{
    crate::file_access::check_read(path)?;
    let (regular, len) = metadata(path).map_err(|error| format!("{path}: {error}"))?;
    if !regular {
        return Err(format!("{path}: not a regular file"));
    }
    check_read_size(path, len)?;
    let bytes = read(path).map_err(|error| format!("{path}: {error}"))?;
    check_read_size(path, bytes.len() as u64)?;
    Ok(bytes)
}

fn check_read_size(path: &str, len: u64) -> Result<(), String> {
    const MAX_FILE_SIZE: u64 = 2 << 30;
    if len > MAX_FILE_SIZE { Err(format!("{path}: file size {len} exceeds 2 GiB limit")) } else { Ok(()) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn read_file_rejects_directory() {
        let dir = std::env::temp_dir();
        let res = read_file(dir.to_str().unwrap());
        assert!(res.is_err());
    }

    #[test]
    fn write_file_preserves_permissions_and_writes_content() {
        let tmp_dir = std::env::temp_dir().join("deckcraft_io_test");
        let _ = std::fs::create_dir_all(&tmp_dir);
        let test_file = tmp_dir.join("test_write.txt");
        let path_str = test_file.to_str().unwrap();

        assert!(write_file(path_str, b"hello world").is_ok());
        let read = read_file(path_str).unwrap();
        assert_eq!(read, b"hello world");

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let perms = std::fs::Permissions::from_mode(0o640);
            std::fs::set_permissions(&test_file, perms).unwrap();

            assert!(write_file(path_str, b"updated world").is_ok());
            let new_meta = std::fs::metadata(&test_file).unwrap();
            assert_eq!(new_meta.permissions().mode() & 0o777, 0o640);
        }

        let _ = std::fs::remove_file(&test_file);
        let _ = std::fs::remove_dir(&tmp_dir);
    }

    #[test]
    fn write_file_overwrites_file_with_name_near_the_length_limit() {
        let dir = std::env::temp_dir().join("deckcraft_io_long_name_test");
        let _ = std::fs::create_dir_all(&dir);
        let file = dir.join(format!("{}.pptx", "a".repeat(250)));
        std::fs::write(&file, b"old").unwrap();
        let path_str = file.to_str().unwrap();

        write_file(path_str, b"new").unwrap();
        assert_eq!(read_file(path_str).unwrap(), b"new");

        let _ = std::fs::remove_file(&file);
    }

    #[test]
    fn write_file_to_the_write_root_itself_creates_no_sibling_outside_it() {
        let base = std::env::temp_dir().join(format!("deckcraft_io_root_test_{}", std::process::id()));
        let root = base.join("root");
        std::fs::create_dir_all(&root).unwrap();
        let roots = crate::file_access::AutomationRoots::new(&[], std::slice::from_ref(&root)).unwrap().unwrap();
        let res = crate::file_access::confine(Some(&roots), || write_file(root.to_str().unwrap(), b"x"));
        assert!(res.unwrap_err().contains("outside the write root"));
        assert_eq!(std::fs::read_dir(&base).unwrap().count(), 1, "only the root is there");
        let _ = std::fs::remove_dir_all(&base);
    }
}
