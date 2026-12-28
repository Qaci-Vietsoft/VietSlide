//! Local, immutable native snapshots, separate from crash recovery.
//! Restoring opens an unsaved copy: neither the current edits nor the source file are replaced.
use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::{EngineError, Result, Session};

const LIMIT: usize = 50;
const MAX_BYTES: u64 = 512 * 1024 * 1024;

fn error(message: impl ToString) -> EngineError {
    EngineError::Other(message.to_string())
}

fn hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn directory(s: &Session) -> Result<PathBuf> {
    let doc = s.active().ok_or(EngineError::NoDocument)?;
    directory_for(s, doc.history_path())
}

fn directory_for(s: &Session, path: Option<&str>) -> Result<PathBuf> {
    if cfg!(target_arch = "wasm32") {
        return Err(error("Local version history requires the desktop app"));
    }
    let identity = match path {
        Some(path) => crate::io::canonical_read_path(path).map_err(error)?,
        None => return Err(error("Save the presentation to a file before using local version history")),
    };
    let recovery = s.recovery_dir.as_ref().ok_or_else(|| error("No local profile folder is configured"))?;
    let root = recovery.parent().ok_or_else(|| error("Invalid profile folder"))?.join("Versions");
    Ok(root.join(hash(identity.as_bytes())))
}

fn valid_id(id: &str) -> bool {
    id.len() == 64 && id.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

fn entries(dir: &Path) -> Result<Vec<Value>> {
    let mut result: Vec<Value> = crate::io::native_snapshot_entries(dir, LIMIT)
        .map_err(error)?
        .into_iter()
        .map(|(id, saved, bytes)| json!({"id": id, "saved": saved, "bytes": bytes}))
        .collect();
    result.sort_by(|a, b| b["saved"].as_str().cmp(&a["saved"].as_str()).then_with(|| a["id"].as_str().cmp(&b["id"].as_str())));
    Ok(result)
}

pub fn list(s: &Session) -> Result<Value> {
    Ok(json!({"versions": entries(&directory(s)?)?, "limit": LIMIT}))
}

pub fn snapshot(s: &Session) -> Result<Value> {
    let doc = s.active().ok_or(EngineError::NoDocument)?;
    save_snapshot(s, doc.history_path(), &doc.doc)
}

/// Also used by the host's asynchronous save completion, with exactly the saved snapshot.
pub fn save_snapshot(s: &Session, path: Option<&str>, doc: &crate::model::Presentation) -> Result<Value> {
    let dir = directory_for(s, path)?;
    crate::file_access::check_write(&dir.to_string_lossy()).map_err(error)?;
    let _lock = crate::io::lock_snapshot_directory(&dir).map_err(error)?;
    let rows = entries(&dir)?;
    let bytes = deckcraft_format::save(doc).map_err(error)?;
    let id = hash(&bytes);
    if rows.iter().any(|row| row["id"].as_str() == Some(&id)) {
        return Ok(json!({"id": id, "created": false}));
    }
    let total = rows.iter().filter_map(|r| r["bytes"].as_u64()).fold(0u64, u64::saturating_add);
    if rows.len() >= LIMIT || total.saturating_add(bytes.len() as u64) > MAX_BYTES {
        return Err(error("Local version history is full (50 snapshots / 512 MiB per presentation)"));
    }
    crate::io::write_file(&dir.join(format!("{id}.deckcraft")).to_string_lossy(), &bytes).map_err(error)?;
    Ok(json!({"id": id, "created": true}))
}

pub fn open_copy(s: &mut Session, id: &str) -> Result<Value> {
    if !valid_id(id) {
        return Err(error("Invalid version id"));
    }
    let path = directory(s)?.join(format!("{id}.deckcraft"));
    let bytes = crate::io::read_file(&path.to_string_lossy()).map_err(error)?;
    if hash(&bytes) != id {
        return Err(error("The version snapshot is damaged; the current presentation was kept"));
    }
    let mut doc = deckcraft_format::load(&bytes).map_err(error)?;
    deckcraft_format::repair(&mut doc);
    let index = crate::cmd::file::add_opened(s, "Restored version", None, doc);
    Ok(json!({"index": index, "restoredAsCopy": true}))
}

pub fn delete(s: &Session, id: &str) -> Result<Value> {
    if !valid_id(id) {
        return Err(error("Invalid version id"));
    }
    let dir = directory(s)?;
    let _lock = crate::io::lock_snapshot_directory(&dir).map_err(error)?;
    crate::io::remove_snapshot(&dir.join(format!("{id}.deckcraft"))).map_err(error)?;
    Ok(json!({"deleted": id}))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn versions_do_not_escape_automation_roots_or_capture_later_unsaved_edits() {
        let root = std::env::temp_dir().join(format!("vietslide-version-access-{}-{}", std::process::id(), crate::recovery::instance_id()));
        let allowed = root.join("documents");
        std::fs::create_dir_all(&allowed).unwrap();
        let mut s = Session { recovery_dir: Some(root.join("profile/Recovery")), ..Session::default() };
        s.execute("file.new", &json!({})).unwrap();
        s.execute("file.save", &json!({"path": allowed.join("source.pptx")})).unwrap();
        let saved = s.active().unwrap().doc.clone();
        s.execute("file.properties", &json!({"title": "Unsaved later edits"})).unwrap();
        let uid = s.active().unwrap().uid;
        let path = s.active().unwrap().path.clone();
        let roots = crate::file_access::AutomationRoots::new(std::slice::from_ref(&allowed), std::slice::from_ref(&allowed)).unwrap();
        crate::file_access::confine(roots.as_ref(), || {
            assert!(s.execute("file.versions.snapshot", &json!({})).is_err());
            assert!(s.execute("file.versions.list", &json!({})).is_err());
            assert!(s.execute("file.versions.delete", &json!({"id": "a".repeat(64)})).is_err());
        });
        let current = s.active().unwrap().doc.clone();
        crate::cmd::file::mark_saved_snapshot(&mut s, uid, saved.clone(), path).unwrap();
        assert!(s.active().unwrap().is_dirty());
        assert_eq!(s.active().unwrap().doc, current);
        let rows = s.execute("file.versions.list", &json!({})).unwrap();
        assert_eq!(rows["versions"].as_array().unwrap().len(), 1);
        s.execute("file.versions.open", &json!({"id": rows["versions"][0]["id"]})).unwrap();
        assert_eq!(s.active().unwrap().doc, saved);
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn versions_preserve_current_edits_and_survive_new_session() {
        let root = std::env::temp_dir().join(format!("vietslide-versions-{}-{}", std::process::id(), crate::recovery::instance_id()));
        let mut s = Session { recovery_dir: Some(root.join("Recovery")), ..Session::default() };
        s.execute("file.new", &json!({})).unwrap();
        let path = root.join("source.pptx");
        std::fs::create_dir_all(&root).unwrap();
        s.execute("file.save", &json!({"path":path})).unwrap();
        let first = snapshot(&s).unwrap();
        assert_eq!(snapshot(&s).unwrap()["created"], false);
        s.execute("slide.new", &json!({})).unwrap();
        let before = s.active().unwrap().doc.clone();
        let source = std::fs::read(&path).unwrap();
        assert!(open_copy(&mut s, "../source").is_err());
        let original = s.docs.len() - 1;
        open_copy(&mut s, first["id"].as_str().unwrap()).unwrap();
        assert_eq!(s.docs[original].doc, before);
        assert!(s.active().unwrap().path.is_none());
        assert_eq!(std::fs::read(&path).unwrap(), source);
        let mut reopened = Session { recovery_dir: Some(root.join("Recovery")), ..Session::default() };
        reopened.execute("file.open", &json!({"path":path})).unwrap();
        assert_eq!(list(&reopened).unwrap()["versions"].as_array().unwrap().len(), 1);
        let snapshot_path = directory(&reopened).unwrap().join(format!("{}.deckcraft", first["id"].as_str().unwrap()));
        std::fs::write(snapshot_path, b"damaged").unwrap();
        let count = reopened.docs.len();
        assert!(open_copy(&mut reopened, first["id"].as_str().unwrap()).is_err());
        assert_eq!(reopened.docs.len(), count);
        assert!(delete(&reopened, "../source").is_err());
        reopened.execute("file.versions.delete", &json!({"id": first["id"]})).unwrap();
        assert!(list(&reopened).unwrap()["versions"].as_array().unwrap().is_empty());
        assert_eq!(std::fs::read(&path).unwrap(), source);
        std::fs::remove_dir_all(root).unwrap();
    }

    /// Every type Save writes keeps its history after the file is closed and opened again.
    #[test]
    fn versions_are_kept_for_every_saved_file_type() {
        let root = std::env::temp_dir().join(format!("vietslide-version-types-{}-{}", std::process::id(), crate::recovery::instance_id()));
        std::fs::create_dir_all(&root).unwrap();
        for format in ["deckcraft", "pptx", "odp"] {
            let path = root.join(format!("source.{format}"));
            let mut s = Session { recovery_dir: Some(root.join("Recovery")), ..Session::default() };
            s.execute("file.new", &json!({})).unwrap();
            s.execute("insert.chart", &json!({"type": "column"})).unwrap();
            s.execute("file.save", &json!({"path": path, "simplify": true})).unwrap();
            let mut reopened = Session { recovery_dir: Some(root.join("Recovery")), ..Session::default() };
            reopened.execute("file.open", &json!({"path": path})).unwrap();
            assert_eq!(list(&reopened).unwrap()["versions"].as_array().unwrap().len(), 1, "{format}");
        }
        std::fs::remove_dir_all(root).unwrap();
    }

    /// An older or another program's ODP opens as an unsaved copy, but its history is still there
    /// the next time the same file is opened, and the file itself isn't touched.
    #[test]
    fn versions_belong_to_the_file_an_unsaved_copy_came_from() {
        let root = std::env::temp_dir().join(format!("vietslide-version-source-{}-{}", std::process::id(), crate::recovery::instance_id()));
        std::fs::create_dir_all(&root).unwrap();
        let path = root.join("old.odp");
        let mut s = Session { recovery_dir: Some(root.join("Recovery")), ..Session::default() };
        s.execute("file.new", &json!({})).unwrap();
        let (bytes, _) = crate::cmd::file::save_bytes_simplified(&s.active().unwrap().doc, "odp").unwrap();
        let open = |s: &mut Session| {
            let doc = crate::cmd::file::open_presentation("old.odp", &bytes).unwrap();
            let damaged = crate::cmd::file::Damage { warnings: vec!["Other program".into()], converted: true, ..Default::default() };
            let path = path.to_string_lossy().into_owned();
            let token = s.stage_loaded(crate::cmd::file::LoadedFile { path: path.clone(), doc, native: false, damaged });
            s.execute("file.adopt", &json!({"path": path, "token": token})).unwrap();
        };
        std::fs::write(&path, &bytes).unwrap();
        open(&mut s);
        assert!(s.active().unwrap().path.is_none(), "Save must ask for a new file");
        assert_eq!(s.execute("file.versions.snapshot", &json!({})).unwrap()["created"], true);
        let mut again = Session { recovery_dir: Some(root.join("Recovery")), ..Session::default() };
        open(&mut again);
        let rows = again.execute("file.versions.list", &json!({})).unwrap();
        assert_eq!(rows["versions"].as_array().unwrap().len(), 1);
        again.execute("file.versions.open", &json!({"id": rows["versions"][0]["id"]})).unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        std::fs::remove_dir_all(root).unwrap();
    }
}
