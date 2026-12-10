//! Standard PresentationML layout/placeholder persistence; unknown XML outside
//! newly created layout parts is retained byte-for-byte by targeted edits.
use crate::ooxml::*;
use crate::package::{get_attr, local_name_str, xml_escape_attr};
use crate::{PptxError, PptxPackage};
use model::layouts::{PlaceholderKey, PlaceholderRole, PlaceholderSpec};
use model::{
    Deck, Element, ElementId, ElementKind, LayoutId, LayoutKind, SlideLayout, TextElement,
};
use quick_xml::{
    Reader,
    events::{BytesStart, Event},
};
use std::collections::HashMap;

pub(crate) fn parse_key(e: &BytesStart<'_>) -> Result<PlaceholderKey, PptxError> {
    let idx = get_attr(e, "idx")?
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);
    let role = match get_attr(e, "type")?.as_deref() {
        Some("title") | Some("ctrTitle") => PlaceholderRole::Title,
        Some("subTitle") => PlaceholderRole::Subtitle,
        _ => PlaceholderRole::Content,
    };
    Ok(PlaceholderKey { idx, role })
}
pub(crate) fn render_layout(layout: &SlideLayout, theme: &model::Theme) -> String {
    let mut xml = render_blank_layout_xml();
    let kind = match layout.kind {
        LayoutKind::Blank => "blank",
        LayoutKind::Title => "title",
        LayoutKind::TitleContent => "obj",
        LayoutKind::TwoContent => "twoObj",
        LayoutKind::Custom => "cust",
    };
    xml = xml.replace("type=\"blank\"", &format!("type=\"{kind}\""));
    if layout.kind != LayoutKind::Blank || !layout.placeholders.is_empty() {
        xml = xml.replace(
            "name=\"Blank\"",
            &format!("name=\"{}\"", xml_escape_attr(&layout.name)),
        );
    }
    let mut shapes = String::new();
    for (index, slot) in layout.placeholders.iter().enumerate() {
        let mut text = TextElement::from_plain_text("");
        text.paragraphs[0].runs[0].style = slot.style.clone();
        let element = Element {
            id: ElementId(index as u64 + 2),
            placeholder: Some(slot.key),
            local_transform: slot.transform,
            width: slot.width,
            height: slot.height,
            kind: ElementKind::Text(text),
        };
        let mut shape = render_element_xml(&element, index as u32 + 2, &HashMap::new(), theme);
        // A layout's empty run also declares paragraph defaults for other PPTX consumers.
        if let Some(start) = shape.find("<a:rPr") {
            let tag_end = start + shape[start..].find('>').unwrap_or(0) + 1;
            let end = if shape[..tag_end].ends_with("/>") {
                tag_end
            } else {
                shape[start..]
                    .find("</a:rPr>")
                    .map(|n| start + n + "</a:rPr>".len())
                    .unwrap_or(tag_end)
            };
            let defaults = shape[start..end].replace("a:rPr", "a:defRPr");
            shape = shape.replace("<a:p>", &format!("<a:p><a:pPr>{defaults}</a:pPr>"));
        }
        shapes.push_str(&shape);
    }
    xml.replace("</p:spTree>", &format!("{shapes}</p:spTree>"))
}
pub(crate) fn parse_layout(
    xml: &[u8],
    deck: &mut Deck,
    id: LayoutId,
) -> Result<SlideLayout, PptxError> {
    let mut layout = SlideLayout {
        id,
        name: "Imported layout".into(),
        master_id: deck.masters[0].id,
        kind: LayoutKind::Custom,
        placeholders: Vec::new(),
    };
    let mut reader = Reader::from_reader(xml);
    let mut buf = Vec::new();
    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(ref e)) | Ok(Event::Empty(ref e)) => match local_name_str(e.name()) {
                "sldLayout" => {
                    layout.kind = match get_attr(e, "type")?.as_deref() {
                        Some("blank") => LayoutKind::Blank,
                        Some("title") => LayoutKind::Title,
                        Some("obj") => LayoutKind::TitleContent,
                        Some("twoObj") => LayoutKind::TwoContent,
                        _ => LayoutKind::Custom,
                    };
                }
                "cSld" => {
                    if let Some(name) = get_attr(e, "name")? {
                        layout.name = name;
                    }
                }
                "sp" => {
                    let sub = read_subtree_xml(&mut reader, e)?;
                    if let Some((_, element)) = parse_sp_element(&sub, deck)?
                        && let Some(key) = element.placeholder
                        && let ElementKind::Text(text) = element.kind
                        && !layout.placeholders.iter().any(|p| p.key == key)
                    {
                        layout.placeholders.push(PlaceholderSpec {
                            key,
                            transform: element.local_transform,
                            width: element.width,
                            height: element.height,
                            style: text
                                .paragraphs
                                .first()
                                .and_then(|p| p.runs.first())
                                .map(|r| r.style.clone())
                                .unwrap_or_default(),
                        });
                    }
                }
                _ => {}
            },
            Ok(Event::Eof) => break,
            Err(e) => return Err(PptxError::Xml(e.to_string())),
            _ => {}
        }
        buf.clear();
    }
    Ok(layout)
}
pub(crate) fn append_master_layout(xml: &str, rid: &str) -> Result<String, PptxError> {
    let mut reader = Reader::from_reader(xml.as_bytes());
    let mut buf = Vec::new();
    let mut in_list = false;
    let mut max = 2147483647u32;
    let mut prefix = String::new();
    let mut insert_at = None;
    let mut depth = 0usize;
    let node = |prefix: &str, id: u32| {
        format!(
            r#"<{prefix}sldLayoutId xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" id="{id}" r:id="{}"/>"#,
            xml_escape_attr(rid)
        )
    };
    loop {
        let at = reader.buffer_position() as usize;
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(ref e)) => {
                let local = local_name_str(e.name());
                if depth == 0 && local == "sldMaster" {
                    prefix = e
                        .name()
                        .as_ref()
                        .rsplit_once(':')
                        .map(|(p, _)| format!("{p}:"))
                        .unwrap_or_default();
                }
                if depth == 1
                    && matches!(
                        local,
                        "transition" | "timing" | "hf" | "txStyles" | "extLst"
                    )
                {
                    insert_at.get_or_insert(at);
                }
                if depth == 1 && local == "sldLayoutIdLst" {
                    in_list = true;
                }
                if in_list && local == "sldLayoutId" {
                    max = max.max(
                        get_attr(e, "id")?
                            .and_then(|s| s.parse().ok())
                            .unwrap_or(max),
                    );
                }
                depth += 1;
            }
            Ok(Event::Empty(ref e)) => {
                let local = local_name_str(e.name());
                if depth == 1 && local == "sldLayoutIdLst" {
                    let end = reader.buffer_position() as usize;
                    let name = e.name().as_ref().to_owned();
                    let replacement = format!(
                        "<{}>{}</{}>",
                        e.as_ref().trim_end(),
                        node(&prefix, max + 1),
                        name
                    );
                    return Ok(format!("{}{}{}", &xml[..at], replacement, &xml[end..]));
                }
                if in_list && local == "sldLayoutId" {
                    max = max.max(
                        get_attr(e, "id")?
                            .and_then(|s| s.parse().ok())
                            .unwrap_or(max),
                    );
                }
                if depth == 1
                    && matches!(
                        local,
                        "transition" | "timing" | "hf" | "txStyles" | "extLst"
                    )
                {
                    insert_at.get_or_insert(at);
                }
            }
            Ok(Event::End(ref e)) => {
                depth = depth.saturating_sub(1);
                if in_list && depth == 1 && local_name_str(e.name()) == "sldLayoutIdLst" {
                    let id = max
                        .checked_add(1)
                        .ok_or_else(|| PptxError::Xml("layout id exhausted".into()))?;
                    return Ok(format!("{}{}{}", &xml[..at], node(&prefix, id), &xml[at..]));
                }
                if depth == 0 && local_name_str(e.name()) == "sldMaster" {
                    let at = insert_at.unwrap_or(at);
                    let list = format!(
                        "<{prefix}sldLayoutIdLst>{}</{prefix}sldLayoutIdLst>",
                        node(&prefix, max + 1)
                    );
                    return Ok(format!("{}{}{}", &xml[..at], list, &xml[at..]));
                }
            }
            Ok(Event::Eof) => return Err(PptxError::Xml("missing slide master root".into())),
            Err(e) => return Err(PptxError::Xml(e.to_string())),
            _ => {}
        }
        buf.clear();
    }
}
pub(crate) fn ensure_layouts(
    deck: &Deck,
    bindings: &HashMap<LayoutId, String>,
    package: &mut PptxPackage,
    pres_path: &str,
) -> Result<HashMap<LayoutId, String>, PptxError> {
    let mut paths = bindings.clone();
    let master_path = package
        .graph
        .find_rel_by_type(pres_path, REL_SLIDE_MASTER)
        .and_then(|r| r.resolved_target.clone())
        .ok_or_else(|| PptxError::MissingPart("slide master".into()))?;
    for layout in &deck.layouts {
        if paths
            .get(&layout.id)
            .is_some_and(|p| package.parts.contains_key(p))
        {
            continue;
        }
        let mut index = 1;
        while package
            .parts
            .contains_key(&format!("ppt/slideLayouts/slideLayout{index}.xml"))
        {
            index += 1;
        }
        let path = format!("ppt/slideLayouts/slideLayout{index}.xml");
        let rid = package.graph.next_rel_id(&master_path);
        package.graph.add_internal_rel(
            &master_path,
            rid.clone(),
            REL_SLIDE_LAYOUT.into(),
            &path,
        )?;
        let master = String::from_utf8(
            package
                .parts
                .get(&master_path)
                .ok_or_else(|| PptxError::MissingPart(master_path.clone()))?
                .clone(),
        )
        .map_err(|e| PptxError::Xml(e.to_string()))?;
        package.parts.insert(
            master_path.clone(),
            append_master_layout(&master, &rid)?.into_bytes(),
        );
        package.parts.insert(
            path.clone(),
            render_layout(layout, &deck.theme).into_bytes(),
        );
        package
            .graph
            .content_types
            .set_override(&path, CT_SLIDE_LAYOUT);
        package.graph.add_internal_rel(
            &path,
            "rId1".into(),
            REL_SLIDE_MASTER.into(),
            &master_path,
        )?;
        paths.insert(layout.id, path);
    }
    Ok(paths)
}
pub(crate) fn set_slide_layout(
    package: &mut PptxPackage,
    slide_path: &str,
    layout_path: &str,
) -> Result<(), PptxError> {
    let rid = package
        .graph
        .find_rel_by_type(slide_path, REL_SLIDE_LAYOUT)
        .map(|r| r.id.clone())
        .unwrap_or_else(|| package.graph.next_rel_id(slide_path));
    if let Some(rels) = package.graph.rels.get_mut(slide_path) {
        rels.retain(|r| r.rel_type != REL_SLIDE_LAYOUT);
    }
    package
        .graph
        .add_internal_rel(slide_path, rid, REL_SLIDE_LAYOUT.into(), layout_path)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn master_layout_insertion_supports_empty_missing_and_nonempty_lists_without_changing_extensions()
     {
        for list in [
            "",
            "<q:sldLayoutIdLst/>",
            r#"<q:sldLayoutIdLst><q:sldLayoutId id="2147483650" r:id="rId4"></q:sldLayoutId></q:sldLayoutIdLst>"#,
        ] {
            let extension = r#"<q:extLst><q:ext uri="preserve"><other:payload xmlns:other="urn:test">opaque</other:payload></q:ext></q:extLst>"#;
            let xml = format!(
                r#"<q:sldMaster xmlns:q="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><q:cSld/><q:clrMap/>{list}<q:txStyles/>{extension}</q:sldMaster>"#
            );
            let output = append_master_layout(&xml, "rId9").unwrap();
            assert!(output.contains(extension));
            assert!(output.contains("r:id=\"rId9\""));
            assert!(output.find("q:sldLayoutIdLst").unwrap() < output.find("q:txStyles").unwrap());
            let mut reader = Reader::from_reader(output.as_bytes());
            let mut buf = Vec::new();
            let mut ids = std::collections::HashSet::new();
            loop {
                match reader.read_event_into(&mut buf) {
                    Ok(Event::Start(ref e)) | Ok(Event::Empty(ref e))
                        if local_name_str(e.name()) == "sldLayoutId" =>
                    {
                        assert!(ids.insert(get_attr(e, "id").unwrap().unwrap()));
                    }
                    Ok(Event::Eof) => break,
                    Err(e) => panic!("invalid XML: {e}"),
                    _ => {}
                }
                buf.clear();
            }
        }
    }
}
