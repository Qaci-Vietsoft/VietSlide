//! Notes page content inherits the notes master's body placeholder without changing saved notes.
use crate::{PhType, Presentation, Shape};

/// Actual notes in their master placeholder, preserving direct formatting on the notes.
pub fn body_shape(pres: &Presentation, index: usize) -> Option<Shape> {
    let slide = pres.slides.get(index)?;
    let master = pres.notes_master.as_deref()?;
    let mut shape = master.shapes.iter().find(|s| s.ph_type() == Some(PhType::Body))?.clone();
    let mut body = slide.notes.clone();
    if let Some(parent) = &shape.text {
        body.body.inherit(&parent.body);
        for paragraph in &mut body.paragraphs {
            let base = parent.paragraphs.iter().find(|p| p.level == paragraph.level).or_else(|| parent.paragraphs.first());
            if let Some(base) = base {
                paragraph.props.inherit(&base.props);
                let mut props = base.runs.first().map(|r| r.props.clone()).unwrap_or_default();
                props.inherit(&base.def_props);
                paragraph.def_props.inherit(&props);
                paragraph.end_props.inherit(&props);
            }
        }
        // A missing level on the notes still inherits through the placeholder/master resolver.
        for (level, style) in parent.list_style.levels.iter().enumerate() {
            if body.list_style.level(level as u8).is_none()
                && let Some(style) = style
            {
                body.list_style.set(level as u8, style.clone());
            }
        }
    }
    shape.text = Some(body);
    Some(shape)
}
