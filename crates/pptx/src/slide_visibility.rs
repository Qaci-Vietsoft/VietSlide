use crate::{PptxError, package::get_attr};
use quick_xml::{Reader, events::Event};

pub(crate) fn hidden(xml: &[u8]) -> Result<bool, PptxError> {
    let mut reader = Reader::from_reader(xml);
    loop {
        match reader
            .read_event()
            .map_err(|e| PptxError::Xml(e.to_string()))?
        {
            Event::Start(e) | Event::Empty(e) => {
                return Ok(matches!(
                    get_attr(&e, "show")?.as_deref(),
                    Some("0" | "false")
                ));
            }
            Event::Eof => return Err(PptxError::Xml("Missing slide root".into())),
            _ => {}
        }
    }
}

/// Change only the root attribute; keep all child XML and extension bytes intact.
pub(crate) fn set_hidden(xml: &str, hidden: bool) -> Result<String, PptxError> {
    let mut reader = Reader::from_str(xml);
    loop {
        let start = reader.buffer_position() as usize;
        match reader
            .read_event()
            .map_err(|e| PptxError::Xml(e.to_string()))?
        {
            Event::Start(e) | Event::Empty(e) => {
                let end = reader.buffer_position() as usize;
                if get_attr(&e, "show")?.is_none() && !hidden {
                    return Ok(xml.to_owned());
                }
                let mut root = e.to_owned();
                root.clear_attributes();
                for attr in e.attributes() {
                    let attr = attr.map_err(|err| PptxError::Xml(err.to_string()))?;
                    if attr.key.as_ref() != "show" {
                        root.push_attribute(attr);
                    }
                }
                if hidden {
                    root.push_attribute(("show", "0"));
                }
                let closing = if xml[..end].ends_with("/>") {
                    "/>"
                } else {
                    ">"
                };
                return Ok(format!(
                    "{}<{}{}{}",
                    &xml[..start],
                    root.as_ref(),
                    closing,
                    &xml[end..]
                ));
            }
            Event::Eof => return Err(PptxError::Xml("Missing slide root".into())),
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn preserves_root_attributes_and_opaque_children() {
        let xml = "<?xml version=\"1.0\"?><x:sld xmlns:x=\"urn:test\" show=\"false\" other=\"yes\"><opaque a='1'/></x:sld>";
        assert!(hidden(xml.as_bytes()).unwrap());
        let shown = set_hidden(xml, false).unwrap();
        assert!(!hidden(shown.as_bytes()).unwrap());
        assert!(shown.contains("other=\"yes\""));
        assert!(shown.ends_with("<opaque a='1'/></x:sld>"));
        assert!(hidden(set_hidden(&shown, true).unwrap().as_bytes()).unwrap());
    }
}
