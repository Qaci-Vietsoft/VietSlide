use crate::{
    PptxError,
    ooxml::read_subtree_xml,
    package::{get_attr, local_name_str, xml_escape_attr},
};
use model::{Deck, Section, SectionId, SlideId};
use quick_xml::{Reader, events::Event};
use std::collections::HashMap;

const URI: &str = "{521415D9-36F7-43E2-AB2F-B90AF26B5E84}";
#[derive(Debug, Clone)]
pub struct SectionBinding {
    pub guid: String,
    pub extra_xml: String,
    pub namespace_attributes: String,
}

fn xml_error(message: impl ToString) -> PptxError {
    PptxError::Xml(message.to_string())
}

pub(crate) fn load(
    xml: &[u8],
    deck: &mut Deck,
) -> Result<HashMap<SectionId, SectionBinding>, PptxError> {
    let mut reader = Reader::from_reader(xml);
    let mut buf = Vec::new();
    let mut numeric = Vec::new();
    let mut sections = Vec::new();
    let mut inside = false;
    let mut inherited_namespaces = HashMap::<String, String>::new();
    loop {
        match reader.read_event_into(&mut buf).map_err(xml_error)? {
            Event::Start(ref e) | Event::Empty(ref e) if local_name_str(e.name()) == "sldId" => {
                if get_attr(e, "r:id")?.is_some() {
                    numeric.push(get_attr(e, "id")?.ok_or_else(|| xml_error("slide ID missing"))?);
                }
            }
            Event::Start(ref e)
                if local_name_str(e.name()) == "ext"
                    && get_attr(e, "uri")?.as_deref() == Some(URI) =>
            {
                inside = true;
                inherited_namespaces.clear();
                for a in e.attributes() {
                    let a = a.map_err(xml_error)?;
                    if a.key.as_ref().starts_with("xmlns") {
                        inherited_namespaces.insert(a.key.as_ref().into(), a.value.into_owned());
                    }
                }
            }
            Event::Start(ref e) if inside && local_name_str(e.name()) == "sectionLst" => {
                for a in e.attributes() {
                    let a = a.map_err(xml_error)?;
                    if a.key.as_ref().starts_with("xmlns") {
                        inherited_namespaces.insert(a.key.as_ref().into(), a.value.into_owned());
                    }
                }
            }
            Event::End(ref e) if local_name_str(e.name()) == "ext" => inside = false,
            Event::Start(ref e) | Event::Empty(ref e)
                if inside && local_name_str(e.name()) == "section" =>
            {
                let name = get_attr(e, "name")?.unwrap_or_default();
                let guid = get_attr(e, "id")?.ok_or_else(|| xml_error("section GUID missing"))?;
                let raw = if xml[..reader.buffer_position() as usize].ends_with(b"/>") {
                    format!("<{}></{}>", e.as_ref(), e.name().as_ref())
                } else {
                    read_subtree_xml(&mut reader, e)?
                };
                let mut child = Reader::from_str(&raw);
                let mut members = Vec::new();
                let mut extra = String::new();
                loop {
                    match child.read_event().map_err(xml_error)? {
                        Event::Start(ref e) | Event::Empty(ref e)
                            if local_name_str(e.name()) == "sldId" =>
                        {
                            members.push(get_attr(e, "id")?.unwrap_or_default())
                        }
                        Event::Start(ref e) if local_name_str(e.name()) == "extLst" => {
                            extra.push_str(&read_subtree_xml(&mut child, e)?)
                        }
                        Event::Empty(ref e) if local_name_str(e.name()) == "extLst" => {
                            extra.push_str(&format!("<{}/>", e.as_ref()))
                        }
                        Event::Eof => break,
                        _ => {}
                    }
                }
                let mut namespaces = inherited_namespaces.clone();
                for a in e.attributes() {
                    let a = a.map_err(xml_error)?;
                    if a.key.as_ref().starts_with("xmlns") {
                        namespaces.insert(a.key.as_ref().into(), a.value.into_owned());
                    }
                }
                let mut namespaces: Vec<_> = namespaces.into_iter().collect();
                namespaces.sort_by(|a, b| a.0.cmp(&b.0));
                let namespace_attributes = namespaces
                    .iter()
                    .map(|(key, value)| format!(" {key}=\"{}\"", xml_escape_attr(value)))
                    .collect::<String>();
                sections.push((name, guid, members, extra, namespace_attributes));
            }
            Event::Eof => break,
            _ => {}
        }
        buf.clear();
    }
    if numeric.len() != deck.slides.len() {
        return Err(xml_error("slide ID mapping mismatch"));
    }
    let map: HashMap<_, _> = numeric
        .into_iter()
        .zip(deck.slides.iter().map(|s| s.id))
        .collect();
    let mut bindings = HashMap::new();
    for (name, guid, members, extra_xml, namespace_attributes) in sections {
        let slides = members
            .iter()
            .map(|id| {
                map.get(id)
                    .copied()
                    .ok_or_else(|| xml_error("section references a missing slide"))
            })
            .collect::<Result<Vec<SlideId>, _>>()?;
        let id = deck.alloc_section_id();
        deck.sections.push(Section { id, name, slides });
        bindings.insert(
            id,
            SectionBinding {
                guid,
                extra_xml,
                namespace_attributes,
            },
        );
    }
    Ok(bindings)
}

pub(crate) fn write(
    xml: &str,
    deck: &Deck,
    bindings: &HashMap<SectionId, SectionBinding>,
) -> Result<String, PptxError> {
    let mut section_xml = String::new();
    for section in &deck.sections {
        let binding = bindings.get(&section.id);
        let guid = binding.map(|b| b.guid.clone()).unwrap_or_else(|| {
            format!(
                "{{56534C44-0000-4000-{:04X}-{:012X}}}",
                section.id.0 >> 48,
                section.id.0 & 0xFFFF_FFFF_FFFF
            )
        });
        let ids = section
            .slides
            .iter()
            .map(|id| {
                let index = deck.slide_index(*id).expect("validated section member");
                format!("<vss:sldId id=\"{}\"/>", 256 + index)
            })
            .collect::<String>();
        section_xml.push_str(&format!("<vss:section name=\"{}\" id=\"{}\"{}><vss:sldIdLst>{ids}</vss:sldIdLst>{}</vss:section>", xml_escape_attr(&section.name), xml_escape_attr(&guid), binding.map(|b| b.namespace_attributes.as_str()).unwrap_or(""), binding.map(|b| b.extra_xml.as_str()).unwrap_or("")));
    }
    let extension = if section_xml.is_empty() {
        String::new()
    } else {
        format!(
            "<vss0:ext xmlns:vss0=\"http://schemas.openxmlformats.org/presentationml/2006/main\" uri=\"{URI}\"><vss:sectionLst xmlns:vss=\"http://schemas.microsoft.com/office/powerpoint/2010/main\">{section_xml}</vss:sectionLst></vss0:ext>"
        )
    };
    let mut reader = Reader::from_str(xml);
    let mut depth = 0usize;
    let mut ext_start = None;
    let mut list_end = None;
    let mut root_end = None;
    loop {
        let start = reader.buffer_position() as usize;
        match reader.read_event().map_err(xml_error)? {
            Event::Start(ref e) => {
                if depth == 2
                    && local_name_str(e.name()) == "ext"
                    && get_attr(e, "uri")?.as_deref() == Some(URI)
                {
                    ext_start = Some(start);
                }
                depth += 1;
            }
            Event::Empty(ref e) => {
                if depth == 2
                    && local_name_str(e.name()) == "ext"
                    && get_attr(e, "uri")?.as_deref() == Some(URI)
                {
                    let end = reader.buffer_position() as usize;
                    return Ok(format!("{}{}{}", &xml[..start], extension, &xml[end..]));
                }
                if depth == 1 && local_name_str(e.name()) == "extLst" {
                    if extension.is_empty() {
                        return Ok(xml.into());
                    }
                    let end = reader.buffer_position() as usize;
                    return Ok(format!(
                        "{}<vss0:extLst xmlns:vss0=\"http://schemas.openxmlformats.org/presentationml/2006/main\">{extension}</vss0:extLst>{}",
                        &xml[..start],
                        &xml[end..]
                    ));
                }
            }
            Event::End(ref e) => {
                depth -= 1;
                if depth == 2
                    && local_name_str(e.name()) == "ext"
                    && let Some(begin) = ext_start
                {
                    let end = reader.buffer_position() as usize;
                    return Ok(format!("{}{}{}", &xml[..begin], extension, &xml[end..]));
                }
                if depth == 1 && local_name_str(e.name()) == "extLst" {
                    list_end = Some(start);
                }
                if depth == 0 {
                    root_end = Some(start);
                }
            }
            Event::Eof => break,
            _ => {}
        }
    }
    if extension.is_empty() {
        return Ok(xml.into());
    }
    let (position, insertion) = if let Some(position) = list_end {
        (position, extension)
    } else {
        (
            root_end.ok_or_else(|| xml_error("presentation root missing"))?,
            format!(
                "<vss0:extLst xmlns:vss0=\"http://schemas.openxmlformats.org/presentationml/2006/main\">{extension}</vss0:extLst>"
            ),
        )
    };
    Ok(format!(
        "{}{}{}",
        &xml[..position],
        insertion,
        &xml[position..]
    ))
}
