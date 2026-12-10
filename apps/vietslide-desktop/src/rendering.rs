use engine::PendingGeometryEdit;
use model::SlideId;
use render::{font::FontRegistry, layout::SlideDisplayList};
use std::collections::HashMap;

pub(crate) fn document_fonts() -> FontRegistry {
    let mut fonts = FontRegistry::new_empty();
    for file in [
        "segoeui.ttf",
        "segoeuib.ttf",
        "arial.ttf",
        "arialbd.ttf",
        "calibri.ttf",
        "calibrib.ttf",
        "times.ttf",
        "timesbd.ttf",
    ] {
        let path = std::path::Path::new("C:/Windows/Fonts").join(file);
        if path.exists() {
            let _ = fonts.register_font_file(path, "Local system font; not redistributed");
        }
    }
    fonts
}

pub(crate) struct RenderCache {
    pub fonts: FontRegistry,
    pub revision: Option<u64>,
    pub pending: Option<PendingGeometryEdit>,
    pub slides: HashMap<SlideId, Result<SlideDisplayList, String>>,
}
impl Default for RenderCache {
    fn default() -> Self {
        Self {
            fonts: document_fonts(),
            revision: None,
            pending: None,
            slides: HashMap::new(),
        }
    }
}
