//! Editable ODP interchange for basic slides, from the public ODF 1.3 schema:
//! https://docs.oasis-open.org/office/OpenDocument/v1.3/os/part3-schema/OpenDocument-v1.3-os-part3-schema.html
//! The shared ODF package reader enforces ZIP limits. This adapter never fetches external links.
//! Unsupported imports report warnings; unsupported exports fail before the destination is written.
#![forbid(unsafe_code)]

use craft_odf::{Limits, Package, PackageWriter, mime};
use craft_xml::{Canonical, El, Node, Options};
use deckcraft_model::text::{Paragraph, Run};
use deckcraft_model::{
    ColorRef, Fill, Geom, Presentation, RunProps, Shape, ShapeId, ShapeKind, TextBody, Xfrm, defaults,
    resolve::{self, Ctx},
};
use std::{collections::HashMap, sync::Arc};

const NS: &[(&str, &str)] = &[
    ("office", "urn:oasis:names:tc:opendocument:xmlns:office:1.0"),
    ("draw", "urn:oasis:names:tc:opendocument:xmlns:drawing:1.0"),
    ("text", "urn:oasis:names:tc:opendocument:xmlns:text:1.0"),
    ("style", "urn:oasis:names:tc:opendocument:xmlns:style:1.0"),
    ("fo", "urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0"),
    ("svg", "urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0"),
    ("presentation", "urn:oasis:names:tc:opendocument:xmlns:presentation:1.0"),
    ("xlink", "http://www.w3.org/1999/xlink"),
];
#[derive(Debug, thiserror::Error)]
#[error("ODP: {0}")]
pub struct Error(String);
type Result<T> = std::result::Result<T, Error>;
fn err(e: impl std::fmt::Display) -> Error {
    Error(e.to_string())
}
fn parse(bytes: &[u8]) -> Result<El> {
    Options::canonical(&Canonical::new(NS)).strict().parse(bytes).map_err(err)
}
fn root(name: &str) -> El {
    let mut el = El::new(name).with_attr("office:version", "1.3");
    for (prefix, uri) in NS {
        el.set_attr(&format!("xmlns:{prefix}"), uri);
    }
    el
}
pub fn sniff(bytes: &[u8]) -> bool {
    Package::open(bytes, &Limits::DEFAULT).is_ok_and(|mut p| p.mimetype().as_deref() == Some(mime::PRESENTATION))
}
fn length(value: &str) -> Result<f64> {
    let value = value.trim();
    let (number, factor) = [("cm", 72.0 / 2.54), ("mm", 72.0 / 25.4), ("in", 72.0), ("pt", 1.0), ("pc", 12.0), ("px", 0.75)]
        .into_iter()
        .find_map(|(unit, factor)| value.strip_suffix(unit).map(|n| (n, factor)))
        .unwrap_or((value, 1.0));
    let n = number.parse::<f64>().map_err(err)? * factor;
    if !n.is_finite() || n.abs() > 100_000.0 {
        return Err(err("invalid or oversized geometry"));
    }
    Ok(n)
}
fn dimension(el: &El, key: &str, default: f64) -> Result<f64> {
    el.attr(key).map(length).transpose().map(|v| v.unwrap_or(default))
}
fn point(n: f64) -> String {
    format!("{n:.6}pt")
}
fn color(value: &str) -> Option<ColorRef> {
    let hex = value.strip_prefix('#')?;
    if hex.len() != 6 {
        return None;
    }
    u32::from_str_radix(hex, 16).ok().map(|n| ColorRef::rgb(deckcraft_model::Rgba::rgb((n >> 16) as u8, (n >> 8) as u8, n as u8)))
}
fn hex(c: deckcraft_model::Rgba) -> String {
    format!("#{:02x}{:02x}{:02x}", c.r, c.g, c.b)
}

#[cfg(test)]
mod tests;

/// Imports the basic editable subset. Warnings make unsupported constructs visible to the host.
pub fn import_report(bytes: &[u8]) -> Result<(Presentation, Vec<String>)> {
    let mut package = Package::open(bytes, &Limits::DEFAULT).map_err(err)?;
    if package.mimetype().as_deref() != Some(mime::PRESENTATION) {
        return Err(err("not an OpenDocument presentation"));
    }
    let content = parse(&package.read("content.xml").map_err(err)?.ok_or_else(|| err("missing content.xml"))?)?;
    let styles_xml = package.read("styles.xml").map_err(err)?.map(|b| parse(&b)).transpose()?;
    let mut styles = HashMap::new();
    for tree in styles_xml.iter().chain(std::iter::once(&content)) {
        for el in tree.descendants() {
            if matches!(el.name.as_str(), "style:style" | "style:page-layout" | "style:master-page")
                && let Some(name) = el.attr("style:name")
            {
                styles.insert(name.to_owned(), el.clone());
            }
        }
    }
    let presentation =
        content.child("office:body").and_then(|body| body.child("office:presentation")).ok_or_else(|| err("missing presentation body"))?;
    let mut size = defaults::WIDE;
    let selected_layout = presentation
        .children("draw:page")
        .next()
        .and_then(|page| page.attr("draw:master-page-name"))
        .and_then(|name| styles.get(name))
        .and_then(|master| master.attr("style:page-layout-name"))
        .and_then(|name| styles.get(name));
    let mut layout_names: Vec<_> = styles.keys().collect();
    layout_names.sort();
    let properties = selected_layout
        .and_then(|layout| layout.child("style:page-layout-properties"))
        .or_else(|| layout_names.iter().find_map(|name| styles.get(*name)?.child("style:page-layout-properties")));
    if let Some(layout) = properties {
        size.width = dimension(layout, "fo:page-width", size.width)?;
        size.height = dimension(layout, "fo:page-height", size.height)?;
    }
    if size.width <= 0.0 || size.height <= 0.0 {
        return Err(err("invalid page size"));
    }
    let mut doc = defaults::blank_presentation(size, Default::default(), false);
    let layout = doc
        .masters
        .first()
        .and_then(|m| m.layouts.iter().find(|l| l.kind == deckcraft_model::LayoutType::Blank))
        .map(|l| l.id)
        .ok_or_else(|| err("missing blank layout"))?;
    let mut warnings = vec!["ODP basic import: masters, advanced drawing, animations and some formatting may differ. Keep the original file.".into()];
    for page in presentation.children("draw:page") {
        if doc.slides.len() >= 4096 {
            return Err(err("too many slides"));
        }
        let mut slide = defaults::new_slide(&mut doc, layout).ok_or_else(|| err("no free IDs"))?;
        slide.name = page.attr("draw:name").unwrap_or_default().into();
        if let Some(properties) =
            page.attr("draw:style-name").and_then(|name| styles.get(name)).and_then(|s| s.child("style:drawing-page-properties"))
            && let Some(color) = properties.attr("draw:fill-color").and_then(color)
        {
            slide.background = Some(deckcraft_model::Background::Fill { fill: Fill::solid(color) });
        }
        for item in page.elements() {
            if item.name == "presentation:notes" {
                if let Some(frame) = item.children("draw:frame").find(|f| f.child("draw:text-box").is_some())
                    && let Some(text) = frame.child("draw:text-box")
                {
                    slide.notes = read_text(text, &styles)?;
                }
                continue;
            }
            if !matches!(item.name.as_str(), "draw:frame" | "draw:rect" | "draw:ellipse" | "draw:custom-shape") {
                warnings.push(format!("Slide {}: unsupported {} was not imported", doc.slides.len() + 1, item.name));
                continue;
            }
            let xfrm = Xfrm::new(
                dimension(item, "svg:x", 0.0)?,
                dimension(item, "svg:y", 0.0)?,
                dimension(item, "svg:width", 100.0)?,
                dimension(item, "svg:height", 50.0)?,
            );
            if xfrm.w <= 0.0 || xfrm.h <= 0.0 {
                return Err(err("invalid object size"));
            }
            let mut shape = Shape {
                id: ShapeId(doc.alloc_id().ok_or_else(|| err("no free IDs"))?),
                xfrm: Some(xfrm),
                geom: Geom::preset(if item.name == "draw:ellipse" { "ellipse" } else { "rect" }),
                ..Default::default()
            };
            let props = item.attr("draw:style-name").and_then(|name| styles.get(name)).and_then(|s| s.child("style:graphic-properties"));
            shape.fill = props.and_then(|p| p.attr("draw:fill-color")).and_then(color).map(Fill::solid).or(Some(Fill::None));
            shape.line = Some(if let Some((props, color)) = props.and_then(|p| p.attr("svg:stroke-color").and_then(color).map(|c| (p, c))) {
                deckcraft_model::Line::solid(color, dimension(props, "svg:stroke-width", 1.0)?)
            } else {
                deckcraft_model::Line::none()
            });
            if let Some(image) = item.child("draw:image") {
                let path = image.attr("xlink:href").unwrap_or_default().trim_start_matches("./");
                if path.contains(':') || path.starts_with('/') || path.split('/').any(|c| c == "..") {
                    return Err(err("external image links are not supported"));
                }
                let data = package.read(path).map_err(err)?.ok_or_else(|| err("missing embedded image"))?;
                let media_type = package.manifest().media_type(path).unwrap_or("application/octet-stream").to_owned();
                let media = doc.add_media(path, &media_type, data).ok_or_else(|| err("no free media IDs"))?;
                shape.kind = ShapeKind::Picture { fill: deckcraft_model::style::PictureFill { media, ..Default::default() } };
                shape.fill = None;
            } else {
                let text = item.child("draw:text-box").unwrap_or(item);
                shape.text = Some(read_text(text, &styles)?);
                shape.text_box = item.name == "draw:frame";
            }
            if item.attr("draw:transform").is_some() {
                warnings.push("ODP object transform was not imported".into());
            }
            slide.shapes.push(shape);
        }
        doc.slides.push(Arc::new(slide));
    }
    if doc.slides.is_empty() {
        return Err(err("no readable slides"));
    }
    Ok((doc, warnings))
}
fn run_props(name: Option<&str>, styles: &HashMap<String, El>, depth: usize) -> Result<RunProps> {
    if depth > 32 {
        return Err(err("cyclic or excessive style inheritance"));
    }
    let Some(style) = name.and_then(|n| styles.get(n)) else { return Ok(RunProps::default()) };
    let mut props = RunProps::default();
    if let Some(text) = style.child("style:text-properties") {
        props.size = text.attr("fo:font-size").map(length).transpose()?;
        props.font = text.attr("fo:font-family").map(|v| v.trim_matches('\'').to_owned());
        props.bold = text.attr("fo:font-weight").map(|v| v == "bold");
        props.italic = text.attr("fo:font-style").map(|v| v == "italic");
        props.fill = text.attr("fo:color").and_then(color).map(Fill::solid);
    }
    props.inherit(&run_props(style.attr("style:parent-style-name"), styles, depth + 1)?);
    Ok(props)
}
fn read_text(el: &El, styles: &HashMap<String, El>) -> Result<TextBody> {
    fn runs(el: &El, props: &RunProps, styles: &HashMap<String, El>, out: &mut Vec<Run>, depth: usize) -> Result<()> {
        if depth > 64 {
            return Err(err("text nesting too deep"));
        }
        for node in &el.children {
            match node {
                Node::Text(text) => out.push(Run::with(text.clone(), props.clone())),
                Node::El(child) => {
                    let mut p = run_props(child.attr("text:style-name"), styles, 0)?;
                    p.inherit(props);
                    match child.name.as_str() {
                        "text:s" => {
                            let n = child.attr_u32("text:c").unwrap_or(1).min(4096);
                            out.push(Run::with(" ".repeat(n as usize), p));
                        }
                        "text:tab" => out.push(Run::with("\t", p)),
                        "text:line-break" => out.push(Run::with("\u{b}", p)),
                        _ => runs(child, &p, styles, out, depth + 1)?,
                    }
                }
                _ => {}
            }
        }
        Ok(())
    }
    let mut body = TextBody::default();
    for p in el.descendants().filter(|e| matches!(e.name.as_str(), "text:p" | "text:h")) {
        let props = run_props(p.attr("text:style-name"), styles, 0)?;
        let mut paragraph = Paragraph { def_props: props.clone(), ..Default::default() };
        runs(p, &props, styles, &mut paragraph.runs, 0)?;
        body.paragraphs.push(paragraph);
    }
    Ok(body)
}

/// Exports editable basic text, rectangles/ellipses and embedded pictures. Complex decks are
/// explicitly refused rather than silently flattened or saved under a misleading extension.
pub fn export(doc: &Presentation) -> Result<Vec<u8>> {
    if doc.slides.is_empty() {
        return Err(err("there are no slides to export"));
    }
    let mut writer = PackageWriter::new(mime::PRESENTATION);
    let mut automatic = El::new("office:automatic-styles");
    let mut presentation = El::new("office:presentation");
    let mut counter = 0usize;
    for (index, slide) in doc.slides.iter().enumerate() {
        if slide.hidden || !slide.animations.is_empty() || slide.transition.is_some() || !slide.comments.is_empty() {
            return Err(err("basic ODP export does not preserve animations, transitions or comments; save as PPTX instead"));
        }
        let ctx = Ctx::for_slide(doc, slide).ok_or_else(|| err("missing slide layout"))?;
        let mut page = El::new("draw:page").with_attr("draw:name", format!("Slide {}", index + 1)).with_attr("draw:master-page-name", "Default");
        let (show_layout, show_master) = resolve::show_master_shapes(slide, ctx.layout);
        if (show_master && ctx.master.shapes.iter().any(|s| s.ph.is_none() && !s.hidden))
            || (show_layout && ctx.layout.is_some_and(|l| l.shapes.iter().any(|s| s.ph.is_none() && !s.hidden)))
        {
            return Err(err("master/layout graphics require PPTX; basic ODP export would lose them"));
        }
        let (background, ph) = resolve::background(&ctx, Some(slide));
        let background = match background {
            Fill::Solid { color } => ctx.color(&color, ph),
            Fill::None => deckcraft_model::Rgba::rgb(255, 255, 255),
            _ => return Err(err("complex slide backgrounds require PPTX")),
        };
        let page_style = format!("page{index}");
        automatic.push(
            El::new("style:style")
                .with_attr("style:name", &page_style)
                .with_attr("style:family", "drawing-page")
                .with_child(El::new("style:drawing-page-properties").with_attr("draw:fill", "solid").with_attr("draw:fill-color", hex(background))),
        );
        page.set_attr("draw:style-name", page_style);
        for shape in &slide.shapes {
            let x = resolve::xfrm(&ctx, shape);
            if !x.is_finite() || x.w <= 0.0 || x.h <= 0.0 {
                return Err(err("invalid object geometry"));
            }
            if x.rot != 0.0 || x.flip_h || x.flip_v || shape.hidden || !matches!(shape.kind, ShapeKind::Shape | ShapeKind::Picture { .. }) {
                return Err(err("basic ODP export supports unrotated text, rectangles, ellipses and pictures only; save as PPTX instead"));
            }
            if !matches!(shape.geom.preset_name(), Some("rect" | "ellipse")) {
                return Err(err("this shape geometry is not supported by basic ODP export; save as PPTX instead"));
            }
            counter += 1;
            let style = format!("g{counter}");
            let (mut fill, resolved) = resolve::fill(&ctx, shape);
            if let ShapeKind::Picture { fill: picture } = &shape.kind {
                fill = Some(Fill::Picture(picture.clone()));
            }
            let mut graphic = El::new("style:graphic-properties").with_attr("draw:stroke", "none").with_attr("draw:fill", "none");
            if let Some(Fill::Solid { color }) = &fill {
                let c = ctx.color(color, resolved);
                graphic.set_attr("draw:fill", "solid");
                graphic.set_attr("draw:fill-color", hex(c));
            } else if !matches!(fill, None | Some(Fill::None | Fill::Picture(_))) {
                return Err(err("gradient and pattern fills are not supported by basic ODP export"));
            }
            let (line, ph) = resolve::line(&ctx, shape);
            if let Some(Fill::Solid { color }) = line.fill {
                graphic.set_attr("draw:stroke", "solid");
                graphic.set_attr("svg:stroke-color", hex(ctx.color(&color, ph)));
                graphic.set_attr("svg:stroke-width", point(line.width.unwrap_or(1.0)));
            }
            automatic.push(El::new("style:style").with_attr("style:name", &style).with_attr("style:family", "graphic").with_child(graphic));
            let name = if matches!(shape.kind, ShapeKind::Picture { .. }) || shape.text_box {
                "draw:frame"
            } else if shape.geom.preset_name() == Some("ellipse") {
                "draw:ellipse"
            } else {
                "draw:rect"
            };
            let mut item = El::new(name)
                .with_attr("draw:style-name", style)
                .with_attr("svg:x", point(x.x))
                .with_attr("svg:y", point(x.y))
                .with_attr("svg:width", point(x.w))
                .with_attr("svg:height", point(x.h));
            if let Some(Fill::Picture(picture)) = fill {
                if !matches!(shape.kind, ShapeKind::Picture { .. }) {
                    return Err(err("picture fills on shapes require PPTX"));
                }
                let media = doc.media.iter().find(|m| m.id == picture.media).ok_or_else(|| err("missing picture data"))?;
                if media.link.is_some() || picture.crop != [0.0; 4] {
                    return Err(err("linked or cropped images are not supported by basic ODP export"));
                }
                let ext = match media.content_type.as_str() {
                    "image/png" => "png",
                    "image/jpeg" => "jpg",
                    "image/svg+xml" => "svg",
                    _ => return Err(err("unsupported ODP image type")),
                };
                let path = format!("Pictures/image{counter}.{ext}");
                writer.file(&path, &media.content_type, media.data.as_slice());
                item.push(
                    El::new("draw:image")
                        .with_attr("xlink:href", path)
                        .with_attr("xlink:type", "simple")
                        .with_attr("xlink:show", "embed")
                        .with_attr("xlink:actuate", "onLoad"),
                );
            } else if let Some(body) = &shape.text {
                if body.body.warp.is_some() || body.body.rot.is_some_and(|rotation| rotation != 0.0) || body.body.columns.is_some_and(|n| n > 1) {
                    return Err(err("WordArt, rotated or multi-column text requires PPTX"));
                }
                let mut text = El::new("draw:text-box");
                for paragraph in &body.paragraphs {
                    let mut p = El::new("text:p");
                    for run in &paragraph.runs {
                        if !matches!(run.kind, deckcraft_model::text::RunKind::Text | deckcraft_model::text::RunKind::Break)
                            || run.props.link.is_some()
                            || run.props.hover.is_some()
                        {
                            return Err(err("fields, equations and text actions require PPTX"));
                        }
                        if run.kind == deckcraft_model::text::RunKind::Break {
                            p.push(El::new("text:line-break"));
                            continue;
                        }
                        counter += 1;
                        let id = format!("t{counter}");
                        let props = resolve::run(&ctx, shape, paragraph, &run.props);
                        let text_props = El::new("style:text-properties")
                            .with_attr("fo:font-family", resolve::font_family(&ctx, &props))
                            .with_attr("fo:font-size", point(props.size.unwrap_or(18.0)))
                            .with_attr("fo:font-weight", if props.bold.unwrap_or(false) { "bold" } else { "normal" })
                            .with_attr("fo:font-style", if props.italic.unwrap_or(false) { "italic" } else { "normal" })
                            .with_attr("fo:color", hex(resolve::text_color(&ctx, &props)));
                        automatic.push(El::new("style:style").with_attr("style:name", &id).with_attr("style:family", "text").with_child(text_props));
                        let mut span = El::new("text:span").with_attr("text:style-name", id);
                        let mut part = String::new();
                        for ch in run.text.chars() {
                            let element = match ch {
                                ' ' => Some("text:s"),
                                '\t' => Some("text:tab"),
                                '\n' | '\u{b}' => Some("text:line-break"),
                                _ => None,
                            };
                            if let Some(element) = element {
                                if !part.is_empty() {
                                    span.push(Node::Text(std::mem::take(&mut part)));
                                }
                                span.push(El::new(element));
                            } else {
                                part.push(ch);
                            }
                        }
                        if !part.is_empty() {
                            span.push(Node::Text(part));
                        }
                        p.push(span);
                    }
                    text.push(p);
                }
                if name == "draw:frame" {
                    item.push(text);
                } else {
                    for node in text.children {
                        item.push(node);
                    }
                }
            }
            page.push(item);
        }
        if !slide.notes.is_empty() {
            let mut notes = El::new("draw:text-box");
            for p in &slide.notes.paragraphs {
                notes.push(El::new("text:p").with_text(p.text()));
            }
            page.push(El::new("presentation:notes").with_child(El::new("draw:frame").with_child(notes)));
        }
        presentation.push(page);
    }
    let content = root("office:document-content").with_child(automatic).with_child(El::new("office:body").with_child(presentation));
    let page_layout = El::new("style:page-layout").with_attr("style:name", "Page").with_child(
        El::new("style:page-layout-properties")
            .with_attr("fo:page-width", point(doc.slide_size.width))
            .with_attr("fo:page-height", point(doc.slide_size.height))
            .with_attr("style:print-orientation", "landscape"),
    );
    let styles = root("office:document-styles")
        .with_child(El::new("office:styles"))
        .with_child(El::new("office:automatic-styles").with_child(page_layout))
        .with_child(
            El::new("office:master-styles")
                .with_child(El::new("style:master-page").with_attr("style:name", "Default").with_attr("style:page-layout-name", "Page")),
        );
    writer.file("content.xml", "text/xml", content.to_xml().as_bytes());
    writer.file("styles.xml", "text/xml", styles.to_xml().as_bytes());
    writer.finish().map_err(err)
}
