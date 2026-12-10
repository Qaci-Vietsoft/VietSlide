use std::collections::{BTreeMap, BTreeSet, HashMap};

use model::{
    AffineTransform, AssetId, ColorToken, Deck, Element, ElementId, ElementKind, FontToken,
    ImageElement, ImageFormat, RectangleElement, Rgba8, StrokeStyle, StyleValue, TextElement,
    TextParagraph, TextRun, TextStyle, Theme, ThemeColorSlot,
};
use quick_xml::Reader;
use quick_xml::events::{BytesStart, Event};

use crate::error::PptxError;
use crate::package::{
    ContentTypes, PackageRelGraph, PptxPackage, get_attr, local_name_str, xml_escape_attr,
    xml_escape_text,
};

/// Exact conversion factor mapping 1920x1080 logical units to 16:9 OOXML EMU (12192000x6858000).
pub const EMU_PER_UNIT: f64 = 6350.0;
pub const EMU_PER_PT: f64 = 12700.0;

pub const REL_OFFICE_DOCUMENT: &str =
    "http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument";
pub const REL_SLIDE_MASTER: &str =
    "http://schemas.openxmlformats.org/officeDocument/2006/relationships/slideMaster";
pub const REL_SLIDE_LAYOUT: &str =
    "http://schemas.openxmlformats.org/officeDocument/2006/relationships/slideLayout";
pub const REL_SLIDE: &str =
    "http://schemas.openxmlformats.org/officeDocument/2006/relationships/slide";
pub const REL_THEME: &str =
    "http://schemas.openxmlformats.org/officeDocument/2006/relationships/theme";
pub const REL_IMAGE: &str =
    "http://schemas.openxmlformats.org/officeDocument/2006/relationships/image";

pub const CT_RELS: &str = "application/vnd.openxmlformats-package.relationships+xml";
pub const CT_XML: &str = "application/xml";
pub const CT_PNG: &str = "image/png";
pub const CT_JPEG: &str = "image/jpeg";
pub const CT_PRESENTATION: &str =
    "application/vnd.openxmlformats-officedocument.presentationml.presentation.main+xml";
pub const CT_SLIDE_MASTER: &str =
    "application/vnd.openxmlformats-officedocument.presentationml.slideMaster+xml";
pub const CT_SLIDE_LAYOUT: &str =
    "application/vnd.openxmlformats-officedocument.presentationml.slideLayout+xml";
pub const CT_THEME: &str = "application/vnd.openxmlformats-officedocument.theme+xml";
pub const CT_SLIDE: &str = "application/vnd.openxmlformats-officedocument.presentationml.slide+xml";

pub fn units_to_emu(units: f64) -> i64 {
    (units * EMU_PER_UNIT).round() as i64
}

pub fn emu_to_units(emu: i64) -> f64 {
    emu as f64 / EMU_PER_UNIT
}

pub fn rgba_to_hex(c: Rgba8) -> String {
    format!("{:02X}{:02X}{:02X}", c.r, c.g, c.b)
}

pub fn hex_to_rgba(hex: &str) -> Option<Rgba8> {
    let trimmed = hex.trim().trim_start_matches('#');
    if trimmed.len() != 6 {
        return None;
    }
    let r = u8::from_str_radix(&trimmed[0..2], 16).ok()?;
    let g = u8::from_str_radix(&trimmed[2..4], 16).ok()?;
    let b = u8::from_str_radix(&trimmed[4..6], 16).ok()?;
    Some(Rgba8::rgb(r, g, b))
}

pub fn theme_slot_to_scheme_name(slot: ThemeColorSlot) -> &'static str {
    match slot {
        ThemeColorSlot::Background => "bg1",
        ThemeColorSlot::TextPrimary => "tx1",
        ThemeColorSlot::Accent1 => "accent1",
        ThemeColorSlot::Accent2 => "accent2",
    }
}

pub fn scheme_name_to_theme_slot(name: &str) -> Option<ThemeColorSlot> {
    match name {
        "bg1" | "lt1" => Some(ThemeColorSlot::Background),
        "tx1" | "dk1" => Some(ThemeColorSlot::TextPrimary),
        "accent1" => Some(ThemeColorSlot::Accent1),
        "accent2" => Some(ThemeColorSlot::Accent2),
        _ => None,
    }
}

pub fn image_format_ext(fmt: ImageFormat) -> &'static str {
    match fmt {
        ImageFormat::Png => "png",
        ImageFormat::Jpeg => "jpg",
    }
}

pub fn image_format_from_path(path: &str) -> Option<ImageFormat> {
    let ext = path.rsplit('.').next()?.to_ascii_lowercase();
    match ext.as_str() {
        "png" => Some(ImageFormat::Png),
        "jpg" | "jpeg" => Some(ImageFormat::Jpeg),
        _ => None,
    }
}

/// Builds a fresh, PowerPoint-valid [`PptxPackage`] from a Phase 0 [`Deck`].
///
/// Does not mutate `deck`. Media is deduplicated by `AssetId` inside `ppt/media/`.
pub fn build_fresh_package(deck: &Deck) -> Result<PptxPackage, PptxError> {
    deck.validate()?;

    let mut parts: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    let mut graph = PackageRelGraph {
        rels: BTreeMap::new(),
        content_types: ContentTypes::default(),
    };

    graph.content_types.ensure_default("rels", CT_RELS);
    graph.content_types.ensure_default("xml", CT_XML);

    // Root relationship -> presentation.xml
    graph.add_internal_rel(
        "",
        "rId1".to_string(),
        REL_OFFICE_DOCUMENT.to_string(),
        "ppt/presentation.xml",
    )?;

    // Theme
    let theme_path = "ppt/theme/theme1.xml";
    parts.insert(
        theme_path.to_string(),
        render_theme_xml(&deck.theme).into_bytes(),
    );
    graph.content_types.set_override(theme_path, CT_THEME);

    // Slide Master
    let master_path = "ppt/slideMasters/slideMaster1.xml";
    parts.insert(
        master_path.to_string(),
        render_slide_master_xml().into_bytes(),
    );
    graph
        .content_types
        .set_override(master_path, CT_SLIDE_MASTER);
    graph.add_internal_rel(
        master_path,
        "rId1".to_string(),
        REL_SLIDE_LAYOUT.to_string(),
        "ppt/slideLayouts/slideLayout1.xml",
    )?;
    graph.add_internal_rel(
        master_path,
        "rId2".to_string(),
        REL_THEME.to_string(),
        theme_path,
    )?;

    let mut layout_paths = HashMap::new();
    for (index, layout) in deck.layouts.iter().enumerate() {
        let path = format!("ppt/slideLayouts/slideLayout{}.xml", index + 1);
        if index == 0 {
            parts.insert(
                path.clone(),
                crate::layout_io::render_layout(layout, &deck.theme).into_bytes(),
            );
            graph.content_types.set_override(&path, CT_SLIDE_LAYOUT);
            graph.add_internal_rel(&path, "rId1".into(), REL_SLIDE_MASTER.into(), master_path)?;
        } else {
            let rid = graph.next_rel_id(master_path);
            graph.add_internal_rel(master_path, rid.clone(), REL_SLIDE_LAYOUT.into(), &path)?;
            let xml = String::from_utf8(parts[master_path].clone())
                .map_err(|e| PptxError::Xml(e.to_string()))?;
            parts.insert(
                master_path.into(),
                crate::layout_io::append_master_layout(&xml, &rid)?.into_bytes(),
            );
            parts.insert(
                path.clone(),
                crate::layout_io::render_layout(layout, &deck.theme).into_bytes(),
            );
            graph.content_types.set_override(&path, CT_SLIDE_LAYOUT);
            graph.add_internal_rel(&path, "rId1".into(), REL_SLIDE_MASTER.into(), master_path)?;
        }
        layout_paths.insert(layout.id, path);
    }
    // Presentation relationships: rId1 = slideMaster1, rId2.. = slides
    let pres_path = "ppt/presentation.xml";
    graph.content_types.set_override(pres_path, CT_PRESENTATION);
    graph.add_internal_rel(
        pres_path,
        "rId1".to_string(),
        REL_SLIDE_MASTER.to_string(),
        master_path,
    )?;

    // Map AssetId -> package media path so shared images are written once.
    let mut asset_to_media: HashMap<AssetId, String> = HashMap::new();
    let mut next_media_idx: u64 = 1;
    let mut slide_rel_entries: Vec<(u32, String)> = Vec::with_capacity(deck.slides.len());

    for (idx, slide) in deck.slides.iter().enumerate() {
        let slide_num = idx + 1;
        let slide_path = format!("ppt/slides/slide{slide_num}.xml");
        let pres_rel_id = format!("rId{}", slide_num + 1);
        let ooxml_slide_id = 256u32 + idx as u32;

        graph.content_types.set_override(&slide_path, CT_SLIDE);
        graph.add_internal_rel(
            pres_path,
            pres_rel_id.clone(),
            REL_SLIDE.to_string(),
            &slide_path,
        )?;
        slide_rel_entries.push((ooxml_slide_id, pres_rel_id));

        // Slide -> layout
        graph.add_internal_rel(
            &slide_path,
            "rId1".to_string(),
            REL_SLIDE_LAYOUT.to_string(),
            &layout_paths[&slide.layout_id],
        )?;

        // Slide image relationships
        let mut slide_asset_rels: HashMap<AssetId, String> = HashMap::new();
        for el in &slide.elements {
            if let ElementKind::Image(img) = &el.kind
                && let std::collections::hash_map::Entry::Vacant(e) =
                    slide_asset_rels.entry(img.asset_id)
            {
                let media_path = if let Some(existing) = asset_to_media.get(&img.asset_id) {
                    existing.clone()
                } else {
                    let record = deck.assets.get(img.asset_id).ok_or_else(|| {
                        PptxError::MissingPart(format!("asset:{}", img.asset_id.0))
                    })?;
                    let ext = image_format_ext(record.format);
                    match record.format {
                        ImageFormat::Png => graph.content_types.ensure_default("png", CT_PNG),
                        ImageFormat::Jpeg => graph.content_types.ensure_default("jpg", CT_JPEG),
                    }
                    let path = format!("ppt/media/image{next_media_idx}.{ext}");
                    next_media_idx += 1;
                    parts.insert(path.clone(), record.bytes.clone());
                    asset_to_media.insert(img.asset_id, path.clone());
                    path
                };

                let rel_id = graph.next_rel_id(&slide_path);
                graph.add_internal_rel(
                    &slide_path,
                    rel_id.clone(),
                    REL_IMAGE.to_string(),
                    &media_path,
                )?;
                e.insert(rel_id);
            }
        }

        let slide_xml = render_slide_xml(&slide.elements, &slide_asset_rels, &deck.theme);
        let slide_xml = crate::slide_visibility::set_hidden(&slide_xml, slide.hidden)?;
        parts.insert(slide_path, slide_xml.into_bytes());
    }

    let pres_xml = render_presentation_xml(deck.slide_width, deck.slide_height, &slide_rel_entries);
    let pres_xml = crate::sections::write(&pres_xml, deck, &HashMap::new())?;
    parts.insert(pres_path.to_string(), pres_xml.into_bytes());

    Ok(PptxPackage { parts, graph })
}

pub fn render_presentation_xml(
    slide_width: f64,
    slide_height: f64,
    slides: &[(u32, String)],
) -> String {
    let cx = units_to_emu(slide_width);
    let cy = units_to_emu(slide_height);
    let mut sld_id_lst = String::new();
    for (sld_id, r_id) in slides {
        sld_id_lst.push_str(&format!(
            r#"<p:sldId id="{sld_id}" r:id="{}"/>"#,
            xml_escape_attr(r_id)
        ));
    }
    format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><p:presentation xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main"><p:sldMasterIdLst><p:sldMasterId id="2147483648" r:id="rId1"/></p:sldMasterIdLst><p:sldIdLst>{sld_id_lst}</p:sldIdLst><p:sldSz cx="{cx}" cy="{cy}"/><p:notesSz cx="6858000" cy="9144000"/></p:presentation>"#
    )
}

pub fn render_theme_xml(theme: &Theme) -> String {
    let bg = rgba_to_hex(theme.background);
    let tx = rgba_to_hex(theme.text_primary);
    let a1 = rgba_to_hex(theme.accent1);
    let a2 = rgba_to_hex(theme.accent2);
    let heading = xml_escape_attr(&theme.heading_font);
    let body = xml_escape_attr(&theme.body_font);
    let name = xml_escape_attr(&theme.name);

    format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><a:theme xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" name="{name}"><a:themeElements><a:clrScheme name="{name}"><a:dk1><a:srgbClr val="{tx}"/></a:dk1><a:lt1><a:srgbClr val="{bg}"/></a:lt1><a:dk2><a:srgbClr val="1F2937"/></a:dk2><a:lt2><a:srgbClr val="F3F4F6"/></a:lt2><a:accent1><a:srgbClr val="{a1}"/></a:accent1><a:accent2><a:srgbClr val="{a2}"/></a:accent2><a:accent3><a:srgbClr val="F59E0B"/></a:accent3><a:accent4><a:srgbClr val="EF4444"/></a:accent4><a:accent5><a:srgbClr val="8B5CF6"/></a:accent5><a:accent6><a:srgbClr val="06B6D4"/></a:accent6><a:hlink><a:srgbClr val="2563EB"/></a:hlink><a:folHlink><a:srgbClr val="7C3AED"/></a:folHlink></a:clrScheme><a:fontScheme name="{name}"><a:majorFont><a:latin typeface="{heading}"/><a:ea typeface=""/><a:cs typeface=""/></a:majorFont><a:minorFont><a:latin typeface="{body}"/><a:ea typeface=""/><a:cs typeface=""/></a:minorFont></a:fontScheme><a:fmtScheme name="{name}"><a:fillStyleLst><a:solidFill><a:schemeClr val="phClr"/></a:solidFill><a:solidFill><a:schemeClr val="phClr"/></a:solidFill><a:solidFill><a:schemeClr val="phClr"/></a:solidFill></a:fillStyleLst><a:lnStyleLst><a:ln w="9525"><a:solidFill><a:schemeClr val="phClr"/></a:solidFill></a:ln><a:ln w="19050"><a:solidFill><a:schemeClr val="phClr"/></a:solidFill></a:ln><a:ln w="25400"><a:solidFill><a:schemeClr val="phClr"/></a:solidFill></a:ln></a:lnStyleLst><a:effectStyleLst><a:effectStyle><a:effectLst/></a:effectStyle><a:effectStyle><a:effectLst/></a:effectStyle><a:effectStyle><a:effectLst/></a:effectStyle></a:effectStyleLst><a:bgFillStyleLst><a:solidFill><a:schemeClr val="phClr"/></a:solidFill><a:solidFill><a:schemeClr val="phClr"/></a:solidFill><a:solidFill><a:schemeClr val="phClr"/></a:solidFill></a:bgFillStyleLst></a:fmtScheme></a:themeElements></a:theme>"#
    )
}

pub fn render_slide_master_xml() -> String {
    r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><p:sldMaster xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main"><p:cSld><p:bg><p:bgRef idx="1001"><a:schemeClr val="bg1"/></p:bgRef></p:bg><p:spTree><p:nvGrpSpPr><p:cNvPr id="1" name=""/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr><p:grpSpPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="0" cy="0"/><a:chOff x="0" y="0"/><a:chExt cx="0" cy="0"/></a:xfrm></p:grpSpPr></p:spTree></p:cSld><p:clrMap bg1="lt1" tx1="dk1" bg2="lt2" tx2="dk2" accent1="accent1" accent2="accent2" accent3="accent3" accent4="accent4" accent5="accent5" accent6="accent6" hlink="hlink" folHlink="folHlink"/><p:sldLayoutIdLst><p:sldLayoutId id="2147483649" r:id="rId1"/></p:sldLayoutIdLst></p:sldMaster>"#.to_string()
}

pub fn render_blank_layout_xml() -> String {
    r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><p:sldLayout xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" type="blank" preserve="1"><p:cSld name="Blank"><p:spTree><p:nvGrpSpPr><p:cNvPr id="1" name=""/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr><p:grpSpPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="0" cy="0"/><a:chOff x="0" y="0"/><a:chExt cx="0" cy="0"/></a:xfrm></p:grpSpPr></p:spTree></p:cSld><p:clrMapOvr><a:masterClrMapping/></p:clrMapOvr></p:sldLayout>"#.to_string()
}

pub fn render_slide_xml(
    elements: &[Element],
    asset_rels: &HashMap<AssetId, String>,
    theme: &Theme,
) -> String {
    let mut shapes = String::new();
    for (idx, el) in elements.iter().enumerate() {
        let shape_id = (idx as u32) + 2;
        shapes.push_str(&render_element_xml(el, shape_id, asset_rels, theme));
    }

    format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><p:sld xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main"><p:cSld><p:spTree><p:nvGrpSpPr><p:cNvPr id="1" name=""/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr><p:grpSpPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="0" cy="0"/><a:chOff x="0" y="0"/><a:chExt cx="0" cy="0"/></a:xfrm></p:grpSpPr>{shapes}</p:spTree></p:cSld><p:clrMapOvr><a:masterClrMapping/></p:clrMapOvr></p:sld>"#
    )
}

pub fn render_xfrm_xml(transform: AffineTransform, width: f64, height: f64) -> String {
    let x = units_to_emu(transform.tx());
    let y = units_to_emu(transform.ty());
    let cx = units_to_emu(width).max(1);
    let cy = units_to_emu(height).max(1);

    // Extract optional rotation from affine [a, b, c, d, tx, ty].
    let [a, b, _, _, _, _] = transform.matrix();
    let angle_rad = b.atan2(a);
    let rot_attr = if angle_rad.abs() > 1e-6 {
        let deg = angle_rad.to_degrees().rem_euclid(360.0);
        let rot_units = (deg * 60_000.0).round() as i64;
        format!(r#" rot="{rot_units}""#)
    } else {
        String::new()
    };

    format!(r#"<a:xfrm{rot_attr}><a:off x="{x}" y="{y}"/><a:ext cx="{cx}" cy="{cy}"/></a:xfrm>"#)
}

pub fn render_color_fill_xml(token: ColorToken) -> String {
    match token {
        ColorToken::Rgba(c) => {
            let hex = rgba_to_hex(c);
            if c.a < 255 {
                let alpha = ((c.a as f64 / 255.0) * 100_000.0).round() as u32;
                format!(
                    r#"<a:solidFill><a:srgbClr val="{hex}"><a:alpha val="{alpha}"/></a:srgbClr></a:solidFill>"#
                )
            } else {
                format!(r#"<a:solidFill><a:srgbClr val="{hex}"/></a:solidFill>"#)
            }
        }
        ColorToken::Theme(slot) => {
            let name = theme_slot_to_scheme_name(slot);
            format!(r#"<a:solidFill><a:schemeClr val="{name}"/></a:solidFill>"#)
        }
    }
}

pub fn render_tx_body_xml(text: &TextElement, theme: &Theme) -> String {
    let mut paras = String::new();
    if text.paragraphs.is_empty() {
        paras.push_str(r#"<a:p><a:endParaRPr lang="vi-VN"/></a:p>"#);
    } else {
        for para in &text.paragraphs {
            paras.push_str("<a:p>");
            if !para.alignment.is_left() {
                let align = match para.alignment {
                    model::TextAlignment::Left => "l",
                    model::TextAlignment::Center => "ctr",
                    model::TextAlignment::Right => "r",
                    model::TextAlignment::Justify => "just",
                };
                paras.push_str(&format!(r#"<a:pPr algn="{align}"/>"#));
            }
            for run in &para.runs {
                let mut rpr_attrs = String::from(r#" lang="vi-VN""#);
                if let StyleValue::Explicit(size_pt) = run.style.font_size_pt {
                    let sz = (size_pt * 100.0).round() as u32;
                    rpr_attrs.push_str(&format!(r#" sz="{sz}""#));
                }
                if let StyleValue::Explicit(bold) = run.style.bold {
                    rpr_attrs.push_str(if bold { r#" b="1""# } else { r#" b="0""# });
                }

                let mut rpr_children = String::new();
                if let StyleValue::Explicit(color) = run.style.color {
                    rpr_children.push_str(&render_color_fill_xml(color));
                }
                if let StyleValue::Explicit(font) = &run.style.font_family {
                    let typeface = match font {
                        FontToken::Heading => "+mj-lt",
                        FontToken::Body => "+mn-lt",
                        FontToken::Custom(name) => name.as_str(),
                    };
                    let _ = theme;
                    rpr_children.push_str(&format!(
                        r#"<a:latin typeface="{}"/>"#,
                        xml_escape_attr(typeface)
                    ));
                }

                let rpr = if rpr_children.is_empty() {
                    format!(r#"<a:rPr{rpr_attrs}/>"#)
                } else {
                    format!(r#"<a:rPr{rpr_attrs}>{rpr_children}</a:rPr>"#)
                };

                paras.push_str(&format!(
                    r#"<a:r>{rpr}<a:t>{}</a:t></a:r>"#,
                    xml_escape_text(&run.text)
                ));
            }
            paras.push_str(r#"<a:endParaRPr lang="vi-VN"/></a:p>"#);
        }
    }

    format!(r#"<p:txBody><a:bodyPr wrap="square"/><a:lstStyle/>{paras}</p:txBody>"#)
}

pub fn render_element_xml(
    el: &Element,
    shape_id: u32,
    asset_rels: &HashMap<AssetId, String>,
    theme: &Theme,
) -> String {
    let xfrm = render_xfrm_xml(el.local_transform, el.width, el.height);
    let xml = match &el.kind {
        ElementKind::Text(text) => {
            let tx_body = render_tx_body_xml(text, theme);
            format!(
                r#"<p:sp><p:nvSpPr><p:cNvPr id="{shape_id}" name="TextBox {shape_id}"/><p:cNvSpPr txBox="1"/><p:nvPr/></p:nvSpPr><p:spPr>{xfrm}<a:prstGeom prst="rect"><a:avLst/></a:prstGeom><a:noFill/></p:spPr>{tx_body}</p:sp>"#
            )
        }
        ElementKind::Rectangle(rect) => {
            let fill_xml = match rect.fill {
                Some(c) => render_color_fill_xml(c),
                None => "<a:noFill/>".to_string(),
            };
            let ln_xml = match &rect.stroke {
                Some(stroke) => {
                    let w = (stroke.width * EMU_PER_UNIT).round() as i64;
                    let fill = render_color_fill_xml(stroke.color);
                    format!(r#"<a:ln w="{w}">{fill}</a:ln>"#)
                }
                None => "<a:ln><a:noFill/></a:ln>".to_string(),
            };
            format!(
                r#"<p:sp><p:nvSpPr><p:cNvPr id="{shape_id}" name="Rectangle {shape_id}"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr>{xfrm}<a:prstGeom prst="rect"><a:avLst/></a:prstGeom>{fill_xml}{ln_xml}</p:spPr></p:sp>"#
            )
        }
        ElementKind::Image(img) => {
            let r_id = asset_rels
                .get(&img.asset_id)
                .map(String::as_str)
                .unwrap_or("rId1");
            format!(
                r#"<p:pic><p:nvPicPr><p:cNvPr id="{shape_id}" name="Picture {shape_id}"/><p:cNvPicPr><a:picLocks noChangeAspect="1"/></p:cNvPicPr><p:nvPr/></p:nvPicPr><p:blipFill><a:blip r:embed="{}"/><a:stretch><a:fillRect/></a:stretch></p:blipFill><p:spPr>{xfrm}<a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr></p:pic>"#,
                xml_escape_attr(r_id)
            )
        }
    };
    if let Some(key) = el.placeholder {
        let role = match key.role {
            model::layouts::PlaceholderRole::Title => "title",
            model::layouts::PlaceholderRole::Subtitle => "subTitle",
            model::layouts::PlaceholderRole::Content => "body",
        };
        xml.replace(
            "<p:nvPr/>",
            &format!(
                r#"<p:nvPr><p:ph type="{role}" idx="{}"/></p:nvPr>"#,
                key.idx
            ),
        )
    } else {
        xml
    }
}

/// Metadata collected while parsing a slide XML.
#[derive(Debug, Clone)]
pub struct ParsedSlide {
    pub elements: Vec<(u32, Element)>,
    pub has_unsupported_nodes: bool,
    pub unsupported_node_names: Vec<String>,
    /// All relationship IDs referenced by unsupported nodes or extensions on this slide.
    pub unsupported_rel_ids: BTreeSet<String>,
    /// Maximum `cNvPr id` seen on this slide so newly inserted shapes avoid ID collisions.
    pub max_shape_id: u32,
}

/// Parses `ppt/presentation.xml` for slide dimensions and ordered slide relationship IDs.
pub fn parse_presentation_xml(xml: &[u8]) -> Result<(f64, f64, Vec<String>), PptxError> {
    let mut reader = Reader::from_reader(xml);
    let mut buf = Vec::new();
    let mut slide_width = model::DEFAULT_SLIDE_WIDTH;
    let mut slide_height = model::DEFAULT_SLIDE_HEIGHT;
    let mut slide_rids = Vec::new();

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Empty(ref e)) | Ok(Event::Start(ref e)) => {
                let local = local_name_str(e.name());
                if local == "sldSz" {
                    if let Some(cx) = get_attr(e, "cx")?.and_then(|v| v.parse::<i64>().ok()) {
                        slide_width = emu_to_units(cx);
                    }
                    if let Some(cy) = get_attr(e, "cy")?.and_then(|v| v.parse::<i64>().ok()) {
                        slide_height = emu_to_units(cy);
                    }
                } else if local == "sldId"
                    && let Some(rid) = get_attr(e, "r:id")?
                {
                    slide_rids.push(rid);
                }
            }
            Ok(Event::Eof) => break,
            Err(err) => return Err(PptxError::Xml(err.to_string())),
            _ => {}
        }
        buf.clear();
    }

    Ok((slide_width, slide_height, slide_rids))
}

/// Parses `ppt/theme/theme1.xml` into a Phase 0 [`Theme`].
pub fn parse_theme_xml(xml: &[u8], base_theme: &Theme) -> Result<Theme, PptxError> {
    let mut theme = base_theme.clone();
    let mut reader = Reader::from_reader(xml);
    let mut buf = Vec::new();
    let mut current_clr_slot: Option<String> = None;
    let mut in_major_font = false;
    let mut in_minor_font = false;

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(ref e)) => {
                let local = local_name_str(e.name());
                match local {
                    "theme" => {
                        if let Some(name) = get_attr(e, "name")?
                            && !name.is_empty()
                        {
                            theme.name = name;
                        }
                    }
                    "dk1" | "lt1" | "accent1" | "accent2" => {
                        current_clr_slot = Some(local.to_string());
                    }
                    "majorFont" => in_major_font = true,
                    "minorFont" => in_minor_font = true,
                    _ => {}
                }
            }
            Ok(Event::Empty(ref e)) => {
                let local = local_name_str(e.name());
                if local == "srgbClr" {
                    if let (Some(slot), Some(val)) = (
                        current_clr_slot.as_deref(),
                        get_attr(e, "val")?.and_then(|v| hex_to_rgba(&v)),
                    ) {
                        match slot {
                            "lt1" => theme.background = val,
                            "dk1" => theme.text_primary = val,
                            "accent1" => theme.accent1 = val,
                            "accent2" => theme.accent2 = val,
                            _ => {}
                        }
                    }
                } else if local == "latin"
                    && let Some(tf) = get_attr(e, "typeface")?
                    && !tf.is_empty()
                {
                    if in_major_font {
                        theme.heading_font = tf;
                    } else if in_minor_font {
                        theme.body_font = tf;
                    }
                }
            }
            Ok(Event::End(ref e)) => {
                let local = local_name_str(e.name());
                match local {
                    "dk1" | "lt1" | "accent1" | "accent2" => current_clr_slot = None,
                    "majorFont" => in_major_font = false,
                    "minorFont" => in_minor_font = false,
                    _ => {}
                }
            }
            Ok(Event::Eof) => break,
            Err(err) => return Err(PptxError::Xml(err.to_string())),
            _ => {}
        }
        buf.clear();
    }

    Ok(theme)
}

/// Scans an entire XML document and collects every `r:id`, `r:embed`, and `r:link` value.
pub fn collect_all_rel_ids_in_xml(xml: &[u8]) -> Result<BTreeSet<String>, PptxError> {
    let mut reader = Reader::from_reader(xml);
    let mut buf = Vec::new();
    let mut ids = BTreeSet::new();

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(ref e)) | Ok(Event::Empty(ref e)) => {
                for attr in e.attributes() {
                    let attr = attr.map_err(|err| PptxError::Xml(err.to_string()))?;
                    let key = attr.key.as_ref();
                    if key == "r:id" || key == "r:embed" || key == "r:link" {
                        let val = attr
                            .normalized_value(quick_xml::XmlVersion::default())
                            .map_err(|err| PptxError::Xml(err.to_string()))?;
                        if !val.is_empty() {
                            ids.insert(val.into_owned());
                        }
                    }
                }
            }
            Ok(Event::Eof) => break,
            Err(err) => return Err(PptxError::Xml(err.to_string())),
            _ => {}
        }
        buf.clear();
    }

    Ok(ids)
}

/// Parses a slide XML, extracting supported Phase 0 elements and tracking unsupported nodes/extensions.
pub fn parse_slide_xml(
    xml: &[u8],
    slide_part: &str,
    package: &PptxPackage,
    deck: &mut Deck,
    media_to_asset: &mut HashMap<String, AssetId>,
    layout_id: model::LayoutId,
) -> Result<ParsedSlide, PptxError> {
    let mut reader = Reader::from_reader(xml);
    let mut buf = Vec::new();

    let mut elements = Vec::new();
    let mut has_unsupported_nodes = false;
    let mut unsupported_node_names = Vec::new();
    let mut unsupported_rel_ids = BTreeSet::new();
    let mut max_shape_id: u32 = 1;

    let mut in_sp_tree = false;
    let mut sp_tree_depth: usize = 0;

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(ref e)) => {
                let local = local_name_str(e.name()).to_string();
                if !in_sp_tree {
                    if local == "spTree" {
                        in_sp_tree = true;
                        sp_tree_depth = 0;
                    } else if local == "extLst" {
                        has_unsupported_nodes = true;
                        unsupported_node_names.push("extLst".to_string());
                        let sub = read_subtree_xml(&mut reader, e)?;
                        unsupported_rel_ids.extend(collect_all_rel_ids_in_xml(sub.as_bytes())?);
                    }
                } else if sp_tree_depth == 0 {
                    // Direct children of <p:spTree>
                    match local.as_str() {
                        "nvGrpSpPr" | "grpSpPr" => {
                            sp_tree_depth += 1;
                        }
                        "sp" => {
                            let sub = read_subtree_xml(&mut reader, e)?;
                            match parse_sp_element_with_layout(&sub, deck, Some(layout_id))? {
                                Some((sid, el)) => {
                                    max_shape_id = max_shape_id.max(sid);
                                    elements.push((sid, el));
                                }
                                None => {
                                    has_unsupported_nodes = true;
                                    unsupported_node_names.push("sp(unsupported)".to_string());
                                    unsupported_rel_ids
                                        .extend(collect_all_rel_ids_in_xml(sub.as_bytes())?);
                                }
                            }
                        }
                        "pic" => {
                            let sub = read_subtree_xml(&mut reader, e)?;
                            match parse_pic_element(
                                &sub,
                                slide_part,
                                package,
                                deck,
                                media_to_asset,
                            )? {
                                Some((sid, el)) => {
                                    max_shape_id = max_shape_id.max(sid);
                                    elements.push((sid, el));
                                }
                                None => {
                                    has_unsupported_nodes = true;
                                    unsupported_node_names.push("pic(unsupported)".to_string());
                                    unsupported_rel_ids
                                        .extend(collect_all_rel_ids_in_xml(sub.as_bytes())?);
                                }
                            }
                        }
                        other => {
                            has_unsupported_nodes = true;
                            unsupported_node_names.push(other.to_string());
                            let sub = read_subtree_xml(&mut reader, e)?;
                            unsupported_rel_ids.extend(collect_all_rel_ids_in_xml(sub.as_bytes())?);
                        }
                    }
                } else {
                    sp_tree_depth += 1;
                }
            }
            Ok(Event::Empty(ref e)) => {
                let local = local_name_str(e.name());
                if in_sp_tree && sp_tree_depth == 0 {
                    has_unsupported_nodes = true;
                    unsupported_node_names.push(local.to_string());
                    collect_rel_attrs(e, &mut unsupported_rel_ids)?;
                } else if !in_sp_tree && local == "extLst" {
                    has_unsupported_nodes = true;
                    unsupported_node_names.push("extLst".to_string());
                }
            }
            Ok(Event::End(ref e)) => {
                let local = local_name_str(e.name());
                if in_sp_tree {
                    if sp_tree_depth == 0 && local == "spTree" {
                        in_sp_tree = false;
                    } else {
                        sp_tree_depth = sp_tree_depth.saturating_sub(1);
                    }
                }
            }
            Ok(Event::Eof) => break,
            Err(err) => return Err(PptxError::Xml(err.to_string())),
            _ => {}
        }
        buf.clear();
    }

    Ok(ParsedSlide {
        elements,
        has_unsupported_nodes,
        unsupported_node_names,
        unsupported_rel_ids,
        max_shape_id,
    })
}

fn collect_rel_attrs(e: &BytesStart<'_>, out: &mut BTreeSet<String>) -> Result<(), PptxError> {
    for attr in e.attributes() {
        let attr = attr.map_err(|err| PptxError::Xml(err.to_string()))?;
        let key = attr.key.as_ref();
        if key == "r:id" || key == "r:embed" || key == "r:link" {
            let val = attr
                .normalized_value(quick_xml::XmlVersion::default())
                .map_err(|err| PptxError::Xml(err.to_string()))?;
            if !val.is_empty() {
                out.insert(val.into_owned());
            }
        }
    }
    Ok(())
}

/// Reads an entire XML element subtree starting from an already-opened `BytesStart` tag.
pub(crate) fn read_subtree_xml(
    reader: &mut Reader<&[u8]>,
    start: &BytesStart<'_>,
) -> Result<String, PptxError> {
    let mut out = String::new();
    out.push('<');
    out.push_str(start.as_ref());
    out.push('>');

    let mut depth: usize = 1;
    let mut buf = Vec::new();
    while depth > 0 {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(ref e)) => {
                depth += 1;
                out.push('<');
                out.push_str(e.as_ref());
                out.push('>');
            }
            Ok(Event::Empty(ref e)) => {
                out.push('<');
                out.push_str(e.as_ref());
                out.push_str("/>");
            }
            Ok(Event::End(ref e)) => {
                depth -= 1;
                out.push_str("</");
                out.push_str(e.as_ref());
                out.push('>');
            }
            Ok(Event::Text(ref e)) => {
                out.push_str(e.as_ref());
            }
            Ok(Event::CData(ref e)) => {
                out.push_str("<![CDATA[");
                out.push_str(e.as_ref());
                out.push_str("]]>");
            }
            Ok(Event::Comment(ref e)) => {
                out.push_str("<!--");
                out.push_str(e.as_ref());
                out.push_str("-->");
            }
            Ok(Event::Eof) => {
                return Err(PptxError::Xml(
                    "unexpected EOF inside XML subtree".to_string(),
                ));
            }
            Err(err) => return Err(PptxError::Xml(err.to_string())),
            _ => {}
        }
        buf.clear();
    }

    Ok(out)
}

fn parse_xfrm_from_xml(xml: &str) -> Result<Option<(AffineTransform, f64, f64)>, PptxError> {
    let mut reader = Reader::from_reader(xml.as_bytes());
    let mut buf = Vec::new();
    let mut in_xfrm = false;
    let mut rot_deg: f64 = 0.0;
    let mut off: Option<(f64, f64)> = None;
    let mut ext: Option<(f64, f64)> = None;

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(ref e)) => {
                if local_name_str(e.name()) == "xfrm" {
                    in_xfrm = true;
                    if let Some(rot) = get_attr(e, "rot")?.and_then(|v| v.parse::<i64>().ok()) {
                        rot_deg = rot as f64 / 60_000.0;
                    }
                }
            }
            Ok(Event::Empty(ref e)) if in_xfrm => {
                let local = local_name_str(e.name());
                if local == "off" {
                    let x = get_attr(e, "x")?
                        .and_then(|v| v.parse::<i64>().ok())
                        .unwrap_or(0);
                    let y = get_attr(e, "y")?
                        .and_then(|v| v.parse::<i64>().ok())
                        .unwrap_or(0);
                    off = Some((emu_to_units(x), emu_to_units(y)));
                } else if local == "ext" {
                    let cx = get_attr(e, "cx")?
                        .and_then(|v| v.parse::<i64>().ok())
                        .unwrap_or(0);
                    let cy = get_attr(e, "cy")?
                        .and_then(|v| v.parse::<i64>().ok())
                        .unwrap_or(0);
                    ext = Some((emu_to_units(cx), emu_to_units(cy)));
                }
            }
            Ok(Event::End(ref e)) => {
                if local_name_str(e.name()) == "xfrm" {
                    break;
                }
            }
            Ok(Event::Eof) => break,
            Err(err) => return Err(PptxError::Xml(err.to_string())),
            _ => {}
        }
        buf.clear();
    }

    let Some((tx, ty)) = off else {
        return Ok(None);
    };
    let Some((w, h)) = ext else {
        return Ok(None);
    };
    if w <= 0.0 || h <= 0.0 {
        return Ok(None);
    }

    let transform = if rot_deg.abs() > 1e-6 {
        let rad = rot_deg.to_radians();
        let (sin, cos) = rad.sin_cos();
        AffineTransform([cos, sin, -sin, cos, tx, ty])
    } else {
        AffineTransform::translate(tx, ty)
    };
    Ok(Some((transform, w, h)))
}

pub(crate) fn parse_sp_element(
    xml: &str,
    deck: &mut Deck,
) -> Result<Option<(u32, Element)>, PptxError> {
    parse_sp_element_with_layout(xml, deck, None)
}
fn parse_sp_element_with_layout(
    xml: &str,
    deck: &mut Deck,
    layout_id: Option<model::LayoutId>,
) -> Result<Option<(u32, Element)>, PptxError> {
    let mut reader = Reader::from_reader(xml.as_bytes());
    let mut buf = Vec::new();

    let mut placeholder = None;
    let mut shape_id: Option<u32> = None;
    let mut is_tx_box = false;
    let mut prst_geom: Option<String> = None;
    let mut has_tx_body = false;
    let mut has_ext_lst = false;

    let mut in_sp_pr = false;
    let mut in_ln = false;
    let mut rect_fill: Option<ColorToken> = None;
    let mut stroke_width: Option<f64> = None;
    let mut stroke_color: Option<ColorToken> = None;
    let mut stroke_no_fill = false;

    let mut in_tx_body = false;
    let mut paragraphs: Vec<TextParagraph> = Vec::new();
    let mut cur_runs: Vec<TextRun> = Vec::new();
    let mut cur_alignment = model::TextAlignment::Left;
    let mut in_r = false;
    let mut in_rpr = false;
    let mut in_t = false;
    let mut cur_style = TextStyle::default();
    let mut cur_text = String::new();

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(ref e)) => {
                let local = local_name_str(e.name());
                match local {
                    "extLst" => has_ext_lst = true,
                    "spPr" => in_sp_pr = true,
                    "ln" if in_sp_pr => {
                        in_ln = true;
                        if let Some(w) = get_attr(e, "w")?.and_then(|v| v.parse::<i64>().ok()) {
                            stroke_width = Some(emu_to_units(w));
                        }
                    }
                    "ph" => {
                        placeholder = Some(crate::layout_io::parse_key(e)?);
                    }
                    "prstGeom" if in_sp_pr => {
                        prst_geom = get_attr(e, "prst")?;
                    }
                    "txBody" => {
                        in_tx_body = true;
                        has_tx_body = true;
                    }
                    "p" if in_tx_body => {
                        cur_alignment = model::TextAlignment::Left;
                        cur_runs.clear();
                    }
                    "r" if in_tx_body => {
                        in_r = true;
                        cur_style = TextStyle::default();
                        cur_text.clear();
                    }
                    "pPr" if in_tx_body => {
                        cur_alignment = parse_paragraph_alignment(e)?;
                    }
                    "rPr" if in_r => {
                        in_rpr = true;
                        apply_rpr_attrs(e, &mut cur_style)?;
                    }
                    "t" if in_r => {
                        in_t = true;
                    }
                    "srgbClr" => {
                        if let Some(hex) = get_attr(e, "val")?
                            && let Some(c) = hex_to_rgba(&hex)
                        {
                            if in_rpr {
                                cur_style.color = StyleValue::Explicit(ColorToken::Rgba(c));
                            } else if in_ln {
                                stroke_color = Some(ColorToken::Rgba(c));
                            } else if in_sp_pr {
                                rect_fill = Some(ColorToken::Rgba(c));
                            }
                        }
                    }
                    "schemeClr" => {
                        if let Some(val) = get_attr(e, "val")?
                            && let Some(slot) = scheme_name_to_theme_slot(&val)
                        {
                            let tok = ColorToken::Theme(slot);
                            if in_rpr {
                                cur_style.color = StyleValue::Explicit(tok);
                            } else if in_ln {
                                stroke_color = Some(tok);
                            } else if in_sp_pr {
                                rect_fill = Some(tok);
                            }
                        }
                    }
                    _ => {}
                }
            }
            Ok(Event::Empty(ref e)) => {
                let local = local_name_str(e.name());
                match local {
                    "cNvPr" if shape_id.is_none() => {
                        shape_id = get_attr(e, "id")?.and_then(|v| v.parse::<u32>().ok());
                    }
                    "cNvSpPr" => {
                        if get_attr(e, "txBox")?.as_deref() == Some("1") {
                            is_tx_box = true;
                        }
                    }
                    "ph" => {
                        placeholder = Some(crate::layout_io::parse_key(e)?);
                    }
                    "prstGeom" if in_sp_pr => {
                        prst_geom = get_attr(e, "prst")?;
                    }
                    "noFill" if in_ln => {
                        stroke_no_fill = true;
                    }
                    "pPr" if in_tx_body => {
                        cur_alignment = parse_paragraph_alignment(e)?;
                    }
                    "rPr" if in_r => {
                        apply_rpr_attrs(e, &mut cur_style)?;
                    }
                    "srgbClr" => {
                        if let Some(hex) = get_attr(e, "val")?
                            && let Some(c) = hex_to_rgba(&hex)
                        {
                            if in_rpr {
                                cur_style.color = StyleValue::Explicit(ColorToken::Rgba(c));
                            } else if in_ln {
                                stroke_color = Some(ColorToken::Rgba(c));
                            } else if in_sp_pr {
                                rect_fill = Some(ColorToken::Rgba(c));
                            }
                        }
                    }
                    "schemeClr" => {
                        if let Some(val) = get_attr(e, "val")?
                            && let Some(slot) = scheme_name_to_theme_slot(&val)
                        {
                            let tok = ColorToken::Theme(slot);
                            if in_rpr {
                                cur_style.color = StyleValue::Explicit(tok);
                            } else if in_ln {
                                stroke_color = Some(tok);
                            } else if in_sp_pr {
                                rect_fill = Some(tok);
                            }
                        }
                    }
                    "latin" if in_rpr => {
                        if let Some(tf) = get_attr(e, "typeface")? {
                            cur_style.font_family = StyleValue::Explicit(match tf.as_str() {
                                "+mj-lt" => FontToken::Heading,
                                "+mn-lt" => FontToken::Body,
                                other => FontToken::Custom(other.to_string()),
                            });
                        }
                    }
                    _ => {}
                }
            }
            Ok(Event::Text(ref e)) if in_t => {
                let unescaped = quick_xml::escape::unescape(e.as_ref())
                    .map_err(|err| PptxError::Xml(err.to_string()))?;
                cur_text.push_str(&unescaped);
            }
            Ok(Event::End(ref e)) => {
                let local = local_name_str(e.name());
                match local {
                    "spPr" => {
                        in_sp_pr = false;
                        in_ln = false;
                    }
                    "ln" => in_ln = false,
                    "txBody" => in_tx_body = false,
                    "p" if in_tx_body => {
                        paragraphs.push(TextParagraph {
                            alignment: cur_alignment,
                            runs: std::mem::take(&mut cur_runs),
                        });
                    }
                    "r" if in_r => {
                        in_r = false;
                        in_rpr = false;
                        in_t = false;
                        cur_runs.push(TextRun {
                            text: std::mem::take(&mut cur_text),
                            style: std::mem::take(&mut cur_style),
                        });
                    }
                    "rPr" => in_rpr = false,
                    "t" => in_t = false,
                    _ => {}
                }
            }
            Ok(Event::Eof) => break,
            Err(err) => return Err(PptxError::Xml(err.to_string())),
            _ => {}
        }
        buf.clear();
    }

    if has_ext_lst {
        // Shape carries unknown extension XML; treat as unsupported so it is preserved verbatim.
        return Ok(None);
    }

    let Some(sid) = shape_id else {
        return Ok(None);
    };
    let geometry = parse_xfrm_from_xml(xml)?.or_else(|| {
        let key = placeholder?;
        let slot = deck
            .layouts
            .iter()
            .find(|l| Some(l.id) == layout_id)?
            .placeholders
            .iter()
            .find(|s| s.key == key)?;
        Some((slot.transform, slot.width, slot.height))
    });
    let Some((transform, width, height)) = geometry else {
        return Ok(None);
    };

    let kind = if is_tx_box || has_tx_body || placeholder.is_some() {
        ElementKind::Text(TextElement { paragraphs })
    } else if prst_geom.as_deref() == Some("rect") {
        let stroke = if stroke_no_fill {
            None
        } else {
            stroke_color.map(|color| StrokeStyle {
                color,
                width: stroke_width.unwrap_or(1.0).max(0.0),
            })
        };
        ElementKind::Rectangle(RectangleElement {
            fill: rect_fill,
            stroke,
        })
    } else {
        return Ok(None);
    };

    let id: ElementId = deck.alloc_element_id();
    Ok(Some((
        sid,
        Element {
            placeholder,
            id,
            local_transform: transform,
            width,
            height,
            kind,
        },
    )))
}

fn apply_rpr_attrs(e: &BytesStart<'_>, style: &mut TextStyle) -> Result<(), PptxError> {
    if let Some(sz) = get_attr(e, "sz")?.and_then(|v| v.parse::<u32>().ok())
        && sz > 0
    {
        style.font_size_pt = StyleValue::Explicit(sz as f64 / 100.0);
    }
    if let Some(b) = get_attr(e, "b")? {
        style.bold = StyleValue::Explicit(b == "1" || b.eq_ignore_ascii_case("true"));
    }
    Ok(())
}

fn parse_pic_element(
    xml: &str,
    slide_part: &str,
    package: &PptxPackage,
    deck: &mut Deck,
    media_to_asset: &mut HashMap<String, AssetId>,
) -> Result<Option<(u32, Element)>, PptxError> {
    let mut reader = Reader::from_reader(xml.as_bytes());
    let mut buf = Vec::new();
    let mut shape_id: Option<u32> = None;
    let mut embed_rid: Option<String> = None;
    let mut has_ext_lst = false;

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(ref e)) | Ok(Event::Empty(ref e)) => {
                let local = local_name_str(e.name());
                match local {
                    "extLst" => has_ext_lst = true,
                    "cNvPr" if shape_id.is_none() => {
                        shape_id = get_attr(e, "id")?.and_then(|v| v.parse::<u32>().ok());
                    }
                    "blip" => {
                        if let Some(rid) = get_attr(e, "r:embed")? {
                            embed_rid = Some(rid);
                        }
                    }
                    _ => {}
                }
            }
            Ok(Event::Eof) => break,
            Err(err) => return Err(PptxError::Xml(err.to_string())),
            _ => {}
        }
        buf.clear();
    }

    if has_ext_lst {
        return Ok(None);
    }

    let Some(sid) = shape_id else {
        return Ok(None);
    };
    let Some(rid) = embed_rid else {
        return Ok(None);
    };
    let Some((transform, width, height)) = parse_xfrm_from_xml(xml)? else {
        return Ok(None);
    };

    let rel = package.graph.find_rel(slide_part, &rid).ok_or_else(|| {
        PptxError::DanglingRelationship {
            source_part: slide_part.to_string(),
            rel_id: rid.clone(),
            target_part: "<missing>".to_string(),
        }
    })?;
    let Some(media_path) = &rel.resolved_target else {
        // External image link: never auto-fetch; leave as unsupported passthrough!
        return Ok(None);
    };
    let Some(format) = image_format_from_path(media_path) else {
        // Non-PNG/JPEG (e.g. EMF/SVG): leave as unsupported passthrough!
        return Ok(None);
    };

    let asset_id = if let Some(&existing) = media_to_asset.get(media_path) {
        existing
    } else {
        let bytes = package
            .parts
            .get(media_path)
            .ok_or_else(|| PptxError::MissingPart(media_path.clone()))?
            .clone();
        let id = deck.assets.insert_image(format, bytes);
        media_to_asset.insert(media_path.clone(), id);
        id
    };

    let id = deck.alloc_element_id();
    Ok(Some((
        sid,
        Element {
            placeholder: None,
            id,
            local_transform: transform,
            width,
            height,
            kind: ElementKind::Image(ImageElement { asset_id }),
        },
    )))
}

fn parse_paragraph_alignment(e: &BytesStart<'_>) -> Result<model::TextAlignment, PptxError> {
    Ok(match get_attr(e, "algn")?.as_deref() {
        Some("ctr") => model::TextAlignment::Center,
        Some("r") => model::TextAlignment::Right,
        Some("just") | Some("dist") => model::TextAlignment::Justify,
        _ => model::TextAlignment::Left,
    })
}
