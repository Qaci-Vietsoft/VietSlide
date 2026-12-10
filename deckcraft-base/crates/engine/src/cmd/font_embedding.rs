//! Explicit font packaging for editable documents; restrictive rights fail closed.
use super::{CommandSpec, cmd, has_doc};
use crate::{Result, Session};
use deckcraft_model::EmbeddedFont;
use serde_json::{Value, json};

pub fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(
            "font.import",
            "Add Fonts",
            ["Home"],
            None,
            "{path: TTF/OTF} → {family, addedFaces, path, persistent}; stores an application font",
            super::always,
            import
        ),
        cmd!(
            "font.embed",
            "Embed Editable Fonts",
            ["File"],
            None,
            "{} → {embedded, skipped: [{family, style, reason}]} (full SFNT faces; only installable/editable embedding rights)",
            has_doc,
            embed
        ),
    ]
}

fn import(_: &mut Session, params: &Value) -> Result<Value> {
    let path = params["path"].as_str().ok_or_else(|| super::bad("font.import", "path is required"))?;
    crate::user_fonts::import(path).map_err(crate::EngineError::Other)
}

fn editable(face: &ttf_parser::Face<'_>) -> bool {
    matches!(face.permissions(), Some(ttf_parser::Permissions::Installable | ttf_parser::Permissions::Editable))
        && face.is_outline_embedding_allowed()
}

fn embed(s: &mut Session, _: &Value) -> Result<Value> {
    let families = crate::fonts::used_fonts(&s.doc()?.doc);
    let db = deckcraft_fonts::FontDb::global();
    let mut skipped = Vec::new();
    let mut accepted = Vec::new();
    let mut total = 0usize;
    let mut packaged: Vec<String> = s.doc()?.doc.embedded_fonts.iter().map(|font| font.typeface.to_lowercase()).collect();
    for family in families {
        if !packaged.contains(&family.to_lowercase()) {
            if packaged.len() >= 64 {
                skipped.push(json!({"family":family,"reason":"PPTX font family limit (64) exceeded"}));
                continue;
            }
            packaged.push(family.to_lowercase());
        }
        for style in ["Regular", "Bold", "Italic", "Bold Italic"] {
            let face = db.face(&family, style);
            let matches =
                face.family.eq_ignore_ascii_case(&family) || face.legacy.as_ref().is_some_and(|(name, _)| name.eq_ignore_ascii_case(&family));
            let data = face.data();
            let reason = if !matches {
                Some("Font is unavailable; a fallback must not be embedded under its name")
            } else if data.starts_with(b"ttcf") {
                Some("Font collections are not packaged; use a standalone TTF/OTF")
            } else if data.len() > 20_000_000 || total.saturating_add(data.len()) > 80_000_000 {
                Some("Font packaging size limit exceeded")
            } else if !ttf_parser::Face::parse(data, face.index()).is_ok_and(|parsed| editable(&parsed)) {
                Some("Rights do not permit editable outline embedding, or permissions are unknown")
            } else {
                None
            };
            if let Some(reason) = reason {
                skipped.push(json!({"family":family,"style":style,"reason":reason}));
                continue;
            }
            // A substituted style would otherwise be falsely labelled bold/italic.
            if (style.contains("Bold") != (face.weight >= 600.0)) || (style.contains("Italic") != face.italic) {
                skipped.push(json!({"family":family,"style":style,"reason":"Requested style is unavailable"}));
                continue;
            }
            total += data.len();
            accepted.push((family.clone(), style, data.to_vec()));
        }
    }
    let count = accepted.len();
    if count > 0 {
        s.edit(|doc, _| {
            for (family, style, data) in accepted {
                let id = doc
                    .add_media("embedded-font.fntdata", "application/x-fontdata", data)
                    .ok_or_else(|| super::bad("font.embed", "No media id available"))?;
                let index = doc.embedded_fonts.iter().position(|font| font.typeface.eq_ignore_ascii_case(&family)).unwrap_or_else(|| {
                    doc.embedded_fonts.push(EmbeddedFont { typeface: family, ..Default::default() });
                    doc.embedded_fonts.len() - 1
                });
                let font = &mut doc.embedded_fonts[index];
                match style {
                    "Bold" => font.bold = Some(id),
                    "Italic" => font.italic = Some(id),
                    "Bold Italic" => font.bold_italic = Some(id),
                    _ => font.regular = Some(id),
                }
            }
            Ok(())
        })?;
    }
    Ok(json!({"embedded":count,"skipped":skipped,"bytes":total,
        "notice":"Only embedding permission flags were checked. Keep any additional font licence obligations. Save as PPTX or the native format; other formats may not retain embedded fonts."}))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn embedding_rejects_restricted_preview_and_bitmap_only_rights() {
        // Reuse the contributor-original CC0 fixture; only permission bits change in memory.
        let source = include_bytes!("../../../fonts/tests/fixtures/legacy-regular.ttf");
        let tables = u16::from_be_bytes(source[4..6].try_into().unwrap()) as usize;
        let record = (0..tables).map(|i| 12 + i * 16).find(|&at| &source[at..at + 4] == b"OS/2").unwrap();
        let offset = u32::from_be_bytes(source[record + 8..record + 12].try_into().unwrap()) as usize;
        for (rights, allowed) in [(0u16, true), (8, true), (2, false), (4, false), (0x208, false), (0x108, true)] {
            let mut data = source.to_vec();
            data[offset + 8..offset + 10].copy_from_slice(&rights.to_be_bytes());
            assert_eq!(editable(&ttf_parser::Face::parse(&data, 0).unwrap()), allowed, "rights={rights:x}");
        }
    }
}
