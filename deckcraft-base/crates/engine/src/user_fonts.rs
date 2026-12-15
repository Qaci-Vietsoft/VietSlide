//! User-selected fonts live in the application data folder, never in the system font folder.
use std::path::{Path, PathBuf};

pub const MAX_FONT_BYTES: usize = 20_000_000;

pub fn directory() -> Result<PathBuf, String> {
    #[cfg(target_os = "windows")]
    let base = std::env::var_os("LOCALAPPDATA").map(PathBuf::from);
    #[cfg(not(target_os = "windows"))]
    let base = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share")));
    base.map(|base| base.join("VietSlide/Fonts")).ok_or_else(|| "Application font folder is unavailable".into())
}

/// Validate before saving or registering: a filename alone never establishes a font's type.
pub fn validate(bytes: &[u8]) -> Result<String, String> {
    if bytes.len() > MAX_FONT_BYTES {
        return Err("Choose a font no larger than 20 MB".into());
    }
    if bytes.starts_with(b"ttcf") {
        return Err("Choose standalone TTF/OTF files; font collections are not supported".into());
    }
    let face = ttf_parser::Face::parse(bytes, 0).map_err(|_| "Invalid TTF/OTF font".to_string())?;
    let family = [16, 1]
        .into_iter()
        .find_map(|id| {
            face.names().into_iter().filter(|name| name.name_id == id).filter_map(|name| name.to_string()).find(|name| !name.trim().is_empty())
        })
        .ok_or_else(|| "The font has no readable family name".to_string())?;
    if face.number_of_glyphs() == 0 {
        return Err("The font contains no glyphs".into());
    }
    Ok(family)
}

pub fn import(path: &str) -> Result<serde_json::Value, String> {
    import_into(path, &directory()?)
}

fn import_into(path: &str, dir: &Path) -> Result<serde_json::Value, String> {
    let ext = Path::new(path).extension().and_then(|ext| ext.to_str()).unwrap_or_default();
    if !ext.eq_ignore_ascii_case("ttf") && !ext.eq_ignore_ascii_case("otf") {
        return Err("Extract ZIP downloads first, then select TTF or OTF files".into());
    }
    let bytes = crate::io::read_font(path)?;
    let family = validate(&bytes)?;
    let saved = crate::io::store_user_font(dir, &bytes, ext)?;
    let added = deckcraft_fonts::FontDb::global().add_font(bytes);
    Ok(serde_json::json!({"family": family, "addedFaces": added, "path": saved, "persistent": true}))
}

/// Restores only validated fonts, with a total input bound. Errors are reported to the caller.
pub fn restore() -> Vec<String> {
    let Ok(dir) = directory() else { return Vec::new() };
    let paths = match crate::io::user_font_paths(&dir) {
        Ok(paths) => paths,
        Err(error) => return vec![error],
    };
    let mut errors = Vec::new();
    let mut total = 0usize;
    for path in paths {
        let result = crate::io::read_font(&path.to_string_lossy()).and_then(|bytes| {
            total = total.saturating_add(bytes.len());
            if total > 128_000_000 {
                return Err("Application fonts exceed the 128 MB loading limit".into());
            }
            validate(&bytes)?;
            deckcraft_fonts::FontDb::global().add_font(bytes);
            Ok(())
        });
        if let Err(error) = result {
            errors.push(error);
        }
        if total > 128_000_000 {
            break;
        }
    }
    errors
}

#[cfg(test)]
mod tests {
    #[test]
    fn imported_font_survives_a_fresh_database_and_reimport_is_idempotent() {
        if crate::tests::isolated_font_process() {
            return;
        }
        let dir = std::env::temp_dir().join(format!("vietslide-font-import-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        // Existing generated fixture: its provenance belongs to the fonts crate.
        let bytes = include_bytes!("../../fonts/tests/fixtures/legacy-semibold.ttf");
        let input = dir.join("selected.ttf");
        std::fs::write(&input, bytes).unwrap();
        let library = dir.join("library");
        let result = super::import_into(input.to_str().unwrap(), &library).unwrap();
        assert_eq!(result["family"], "DeckCraft Legacy");
        let repeated = super::import_into(input.to_str().unwrap(), &library).unwrap();
        assert_eq!(result["path"], repeated["path"]);
        assert_eq!(crate::io::user_font_paths(&library).unwrap().len(), 1);
        let fresh = deckcraft_fonts::FontDb::with_font_dirs(vec![library.clone()]);
        fresh.load_system_fonts();
        assert!(fresh.has_family("DeckCraft Legacy"));
        let restored = fresh.face("DeckCraft Legacy", "Semibold");
        assert_eq!(restored.family, "DeckCraft Legacy");
        assert_eq!(restored.weight, 600.0);
        std::fs::write(&input, b"broken font").unwrap();
        assert!(super::import_into(input.to_str().unwrap(), &library).is_err());
        assert_eq!(crate::io::user_font_paths(&library).unwrap().len(), 1);
        std::fs::remove_file(result["path"].as_str().unwrap()).unwrap();
        std::fs::remove_file(input).unwrap();
        std::fs::remove_dir(library).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn rejects_nonfonts_and_collections() {
        assert!(super::validate(b"not a font").is_err());
        assert!(super::validate(b"ttcf fake collection").is_err());
        assert!(super::validate(&vec![0; super::MAX_FONT_BYTES + 1]).is_err());
    }
}
