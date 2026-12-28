//! The ODP writer.
use super::{
    BezPath, Ctx, El, Error, Fill, GENERATOR, Geom, Node, PackageWriter, Paragraph, Presentation, Result, Run, Shape, ShapeKind, Xfrm, err, hex,
    mime, path_text, point, resolve, root,
};
use deckcraft_model::text::{Action, Align, Anchor, AutoFit, Bullet, ParaProps, RunKind, Spacing, Strike, TextDir};
use std::collections::BTreeSet;

/// What of a slide to draw as a picture, when ODP can't hold it as an object.
pub enum Part<'a> {
    /// The background with the master and layout graphics, over the whole page.
    Backdrop,
    Shape(&'a Shape),
}

/// A PNG picture and the box it covers on the slide, in points.
pub struct Picture {
    pub png: Vec<u8>,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

/// What [`export_simplified`] changed, as English names ("charts", "animations").
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Changes {
    /// Kept as pictures: they look the same but can't be edited.
    pub pictures: BTreeSet<&'static str>,
    /// Left out.
    pub dropped: BTreeSet<&'static str>,
}

impl Changes {
    pub fn is_empty(&self) -> bool {
        self.pictures.is_empty() && self.dropped.is_empty()
    }
}

type Raster<'a> = &'a dyn Fn(usize, Part<'_>) -> Option<Picture>;

/// Exports `doc` only if ODP keeps all of it; anything else is an error that names what would change.
pub fn export(doc: &Presentation) -> Result<Vec<u8>> {
    write(doc, None).map(|(bytes, _)| bytes)
}

/// Exports `doc`, drawing what ODP can't hold through `raster` and leaving out what has no picture.
pub fn export_simplified(doc: &Presentation, raster: Raster<'_>) -> Result<(Vec<u8>, Changes)> {
    write(doc, Some(raster))
}

struct Out<'a> {
    package: PackageWriter,
    /// `office:automatic-styles` of content.xml.
    styles: El,
    next: usize,
    raster: Option<Raster<'a>>,
    changes: Changes,
}

impl Out<'_> {
    fn id(&mut self, prefix: &str) -> String {
        self.next += 1;
        format!("{prefix}{}", self.next)
    }

    fn refuse(what: &str) -> Error {
        err(format!("ODP can't keep the {what} in this presentation; save as PPTX instead, or export a simplified copy"))
    }

    fn drop(&mut self, what: &'static str) -> Result<()> {
        if self.raster.is_none() {
            return Err(Self::refuse(what));
        }
        self.changes.dropped.insert(what);
        Ok(())
    }

    /// `part` of slide `index` as a picture frame, or nothing when it couldn't be drawn.
    fn picture(&mut self, index: usize, part: Part<'_>, what: &'static str) -> Result<Option<El>> {
        let Some(raster) = self.raster else { return Err(Self::refuse(what)) };
        let Some(p) = raster(index, part).filter(|p| p.w > 0.0 && p.h > 0.0) else {
            self.changes.dropped.insert(what);
            return Ok(None);
        };
        self.changes.pictures.insert(what);
        let style = self.graphic_style(no_paint());
        let href = self.image("png", "image/png", &p.png);
        Ok(Some(place(El::new("draw:frame"), &Xfrm::new(p.x, p.y, p.w, p.h)).with_attr("draw:style-name", style).with_child(href)))
    }

    fn image(&mut self, ext: &str, content_type: &str, data: &[u8]) -> El {
        let path = format!("Pictures/{}.{ext}", self.id("image"));
        self.package.file(&path, content_type, data);
        El::new("draw:image")
            .with_attr("xlink:href", path)
            .with_attr("xlink:type", "simple")
            .with_attr("xlink:show", "embed")
            .with_attr("xlink:actuate", "onLoad")
    }

    fn graphic_style(&mut self, properties: El) -> String {
        let name = self.id("g");
        self.styles.push(style(&name, "graphic").with_child(properties));
        name
    }
}

fn style(name: &str, family: &str) -> El {
    El::new("style:style").with_attr("style:name", name).with_attr("style:family", family)
}

fn no_paint() -> El {
    El::new("style:graphic-properties").with_attr("draw:stroke", "none").with_attr("draw:fill", "none")
}

fn percent(alpha: u8) -> String {
    format!("{:.0}%", f64::from(alpha) / 2.55)
}

/// Position and size of `el`; a turned object is given by its size and the transform that puts it in place.
fn place(mut el: El, x: &Xfrm) -> El {
    el.set_attr("svg:width", point(x.w));
    el.set_attr("svg:height", point(x.h));
    if x.rot == 0.0 {
        el.set_attr("svg:x", point(x.x));
        el.set_attr("svg:y", point(x.y));
    } else {
        let (sin, cos) = x.rot.to_radians().sin_cos();
        let (hw, hh) = (x.w / 2.0, x.h / 2.0);
        let (tx, ty) = (x.x + hw - (hw * cos - hh * sin), x.y + hh - (hw * sin + hh * cos));
        el.set_attr("draw:transform", format!("rotate ({:.9}) translate ({} {})", -x.rot.to_radians(), point(tx), point(ty)));
    }
    el
}

fn write(doc: &Presentation, raster: Option<Raster<'_>>) -> Result<(Vec<u8>, Changes)> {
    if doc.slides.is_empty() {
        return Err(err("there are no slides to export"));
    }
    let mut out = Out {
        package: PackageWriter::new(mime::PRESENTATION),
        styles: El::new("office:automatic-styles"),
        next: 0,
        raster,
        changes: Changes::default(),
    };
    let mut presentation = El::new("office:presentation");
    for (index, slide) in doc.slides.iter().enumerate() {
        if !slide.animations.is_empty() {
            out.drop("animations")?;
        }
        if slide.transition.is_some() {
            out.drop("transitions")?;
        }
        if !slide.comments.is_empty() {
            out.drop("comments")?;
        }
        let ctx = Ctx::for_slide(doc, slide).ok_or_else(|| err("missing slide layout"))?;
        let mut page = El::new("draw:page").with_attr("draw:name", format!("Slide {}", index + 1)).with_attr("draw:master-page-name", "Default");
        let (show_layout, show_master) = resolve::show_master_shapes(slide, ctx.layout);
        let graphics = (show_master && ctx.master.shapes.iter().any(|s| s.ph.is_none() && !s.hidden))
            || (show_layout && ctx.layout.is_some_and(|l| l.shapes.iter().any(|s| s.ph.is_none() && !s.hidden)));
        let (background, ph) = resolve::background(&ctx, Some(slide));
        let solid = match &background {
            Fill::Solid { color } => Some(ctx.color(color, ph)),
            Fill::None => Some(deckcraft_model::Rgba::WHITE),
            _ => None,
        };
        let page_style = format!("page{index}");
        let mut properties = El::new("style:drawing-page-properties")
            .with_attr("draw:fill", "solid")
            .with_attr("draw:fill-color", hex(solid.unwrap_or(deckcraft_model::Rgba::WHITE)));
        if slide.hidden {
            properties.set_attr("presentation:visibility", "hidden");
        }
        out.styles.push(style(&page_style, "drawing-page").with_child(properties));
        page.set_attr("draw:style-name", page_style);
        if (graphics || solid.is_none())
            && let Some(backdrop) = out.picture(index, Part::Backdrop, "slide backgrounds")?
        {
            page.push(backdrop);
        }
        for shape in &slide.shapes {
            if shape.hidden {
                out.drop("hidden objects")?;
                continue;
            }
            let empty = shape.text.as_ref().is_none_or(|t| t.paragraphs.iter().all(|p| p.runs.iter().all(|r| r.text.is_empty())));
            if shape.ph.is_some() && empty && matches!(shape.kind, ShapeKind::Shape) && !painted(&ctx, shape) {
                continue; // an unused placeholder shows nothing
            }
            let item = match picture_only(&ctx, doc, shape) {
                Some(what) => out.picture(index, Part::Shape(shape), what)?,
                None => Some(object(&mut out, &ctx, doc, shape)?),
            };
            if let Some(item) = item {
                page.push(item);
            }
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
    let Out { mut package, styles, changes, .. } = out;
    let content = root("office:document-content").with_child(styles).with_child(El::new("office:body").with_child(presentation));
    let page_layout = El::new("style:page-layout").with_attr("style:name", "Page").with_child(
        El::new("style:page-layout-properties")
            .with_attr("fo:page-width", point(doc.slide_size.width))
            .with_attr("fo:page-height", point(doc.slide_size.height))
            .with_attr("style:print-orientation", if doc.slide_size.width < doc.slide_size.height { "portrait" } else { "landscape" }),
    );
    let styles = root("office:document-styles")
        .with_child(El::new("office:styles"))
        .with_child(El::new("office:automatic-styles").with_child(page_layout))
        .with_child(
            El::new("office:master-styles")
                .with_child(El::new("style:master-page").with_attr("style:name", "Default").with_attr("style:page-layout-name", "Page")),
        );
    let meta = root("office:document-meta").with_child(El::new("office:meta").with_child(El::new("meta:generator").with_text(GENERATOR)));
    package.file("content.xml", "text/xml", content.to_xml().as_bytes());
    package.file("styles.xml", "text/xml", styles.to_xml().as_bytes());
    package.file("meta.xml", "text/xml", meta.to_xml().as_bytes());
    Ok((package.finish().map_err(err)?, changes))
}

fn painted(ctx: &Ctx, shape: &Shape) -> bool {
    !matches!(resolve::fill(ctx, shape).0, None | Some(Fill::None)) || !matches!(resolve::line(ctx, shape).0.fill, None | Some(Fill::None))
}

fn image_type(content_type: &str) -> Option<&'static str> {
    match content_type {
        "image/png" => Some("png"),
        "image/jpeg" => Some("jpg"),
        "image/svg+xml" => Some("svg"),
        _ => None,
    }
}

/// Why `shape` can't be an ODP object: the name of what is kept as a picture instead.
fn picture_only(ctx: &Ctx, doc: &Presentation, shape: &Shape) -> Option<&'static str> {
    let x = resolve::xfrm(ctx, shape);
    match &shape.kind {
        ShapeKind::Shape | ShapeKind::Connector { .. } => {}
        ShapeKind::Picture { fill } => {
            let plain = deckcraft_model::style::PictureFill { media: fill.media, upright: fill.upright, ..Default::default() };
            let embedded = doc.media.iter().any(|m| m.id == fill.media && m.link.is_none() && image_type(&m.content_type).is_some());
            let framed = !matches!(shape.geom.preset_name(), Some("rect")) || painted(ctx, shape);
            return (!embedded || *fill != plain || x.flip_h || x.flip_v || framed || !positive(&x)).then_some("edited pictures");
        }
        ShapeKind::Group { .. } => return Some(if shape.diagram.is_some() { "diagrams" } else { "groups" }),
        ShapeKind::Table(_) => return Some("tables"),
        ShapeKind::Chart(_) => return Some("charts"),
        ShapeKind::Media(_) => return Some("audio and video"),
        ShapeKind::Ink { .. } => return Some("ink"),
        ShapeKind::Model3d { .. } => return Some("3D models"),
        ShapeKind::Opaque { .. } => return Some("embedded objects"),
    }
    if !positive(&x) && !is_line(shape) {
        return Some("very thin shapes");
    }
    if !matches!(resolve::fill(ctx, shape).0, None | Some(Fill::None | Fill::Solid { .. })) {
        return Some("gradient and picture fills");
    }
    let line = resolve::line(ctx, shape).0;
    if !matches!(line.fill, None | Some(Fill::None | Fill::Solid { .. })) {
        return Some("gradient and picture fills");
    }
    let body = shape.text.as_ref().filter(|t| t.paragraphs.iter().any(|p| !p.runs.is_empty()))?;
    let props = resolve::body(ctx, shape);
    let turned = props.rot.is_some_and(|rot| rot != 0.0) || props.vert.is_some_and(|v| v != TextDir::Horizontal);
    if props.warp.is_some() || turned || props.columns.is_some_and(|n| n > 1) || x.flip_v {
        return Some("WordArt, vertical and multi-column text");
    }
    let math = body.paragraphs.iter().flat_map(|p| &p.runs).any(|r| matches!(r.kind, RunKind::Math { .. }));
    math.then_some("equations")
}

fn positive(x: &Xfrm) -> bool {
    x.w.is_finite() && x.h.is_finite() && x.w > 0.0 && x.h > 0.0
}

fn is_line(shape: &Shape) -> bool {
    matches!(shape.geom.preset_name(), Some("line" | "straightConnector1"))
}

fn object(out: &mut Out<'_>, ctx: &Ctx, doc: &Presentation, shape: &Shape) -> Result<El> {
    let x = resolve::xfrm(ctx, shape);
    if shape.click.is_some() || shape.hover.is_some() {
        out.drop("actions on objects")?;
    }
    if resolve::effects(ctx, shape).0.is_some_and(|e| e != Default::default()) {
        out.drop("shadows and effects")?;
    }
    let (fill, fill_ph) = resolve::fill(ctx, shape);
    let mut graphic = no_paint();
    if let Some(Fill::Solid { color }) = &fill {
        let c = ctx.color(color, fill_ph);
        graphic.set_attr("draw:fill", "solid");
        graphic.set_attr("draw:fill-color", hex(c));
        if c.a < 255 {
            graphic.set_attr("draw:opacity", percent(c.a));
        }
    }
    let (line, line_ph) = resolve::line(ctx, shape);
    if let Some(Fill::Solid { color }) = &line.fill {
        let c = ctx.color(color, line_ph);
        graphic.set_attr("draw:stroke", "solid");
        graphic.set_attr("svg:stroke-color", hex(c));
        graphic.set_attr("svg:stroke-width", point(line.width.unwrap_or(1.0)));
        if c.a < 255 {
            graphic.set_attr("svg:stroke-opacity", percent(c.a));
        }
        let ends = [&line.head, &line.tail].into_iter().flatten().any(|end| end.kind != "none");
        if ends || line.dash.as_ref().is_some_and(|d| !matches!(d, deckcraft_model::style::Dash::Preset { name } if name == "solid")) {
            out.drop("dashes and arrowheads")?;
        }
    }
    if let ShapeKind::Picture { fill } = &shape.kind {
        let media = doc.media.iter().find(|m| m.id == fill.media).ok_or_else(|| err("missing picture data"))?;
        let ext = image_type(&media.content_type).ok_or_else(|| err("unsupported ODP image type"))?;
        let image = out.image(ext, &media.content_type, media.data.as_slice());
        let style = out.graphic_style(graphic);
        return Ok(place(El::new("draw:frame"), &x).with_attr("draw:style-name", style).with_child(image));
    }
    if is_line(shape) && x.rot == 0.0 && shape.text.as_ref().is_none_or(|t| t.is_empty()) {
        let style = out.graphic_style(graphic);
        let (x1, x2) = if x.flip_h { (x.x + x.w, x.x) } else { (x.x, x.x + x.w) };
        let (y1, y2) = if x.flip_v { (x.y + x.h, x.y) } else { (x.y, x.y + x.h) };
        return Ok(El::new("draw:line")
            .with_attr("draw:style-name", style)
            .with_attr("svg:x1", point(x1))
            .with_attr("svg:y1", point(y1))
            .with_attr("svg:x2", point(x2))
            .with_attr("svg:y2", point(y2)));
    }
    let body = resolve::body(ctx, shape);
    graphic.set_attr(
        "draw:textarea-vertical-align",
        match body.anchor {
            Some(Anchor::Middle) => "middle",
            Some(Anchor::Bottom) => "bottom",
            _ => "top",
        },
    );
    graphic.set_attr("draw:auto-grow-height", "false");
    graphic.set_attr("fo:wrap-option", if body.wrap == Some(false) { "no-wrap" } else { "wrap" });
    for (key, inset) in
        [("fo:padding-left", body.inset_l), ("fo:padding-top", body.inset_t), ("fo:padding-right", body.inset_r), ("fo:padding-bottom", body.inset_b)]
    {
        graphic.set_attr(key, point(inset.unwrap_or(0.0).max(0.0)));
    }
    let style = out.graphic_style(graphic);
    let plain = shape.geom.preset_name() == Some("rect");
    let frame = plain && (shape.text_box || shape.ph.is_some());
    let name = match shape.geom.preset_name() {
        _ if frame => "draw:frame",
        Some("rect") => "draw:rect",
        Some("ellipse") => "draw:ellipse",
        _ => "draw:custom-shape",
    };
    let mut item = place(El::new(name), &x).with_attr("draw:style-name", style);
    let text = text(out, ctx, shape, &body)?;
    if frame {
        let mut text_box = El::new("draw:text-box");
        text.into_iter().for_each(|p| text_box.push(p));
        item.push(text_box);
    } else {
        text.into_iter().for_each(|p| item.push(p));
        if name == "draw:custom-shape" {
            item.push(geometry(shape, &x));
        }
    }
    Ok(item)
}

/// A shape's outline in hundredths of a point; the preset's name and adjustments come along, so
/// VietSlide and other programs that know them keep the shape adjustable.
fn geometry(shape: &Shape, x: &Xfrm) -> El {
    use deckcraft_geom::preset::{self, FillMode};
    const UNIT: f64 = 100.0;
    let mut paths = Vec::new();
    let mut el = El::new("draw:enhanced-geometry").with_attr("svg:viewBox", format!("0 0 {:.0} {:.0}", x.w * UNIT, x.h * UNIT));
    let mut add = |path: &BezPath, fill: FillMode, stroke: bool| {
        let (f, s) = (if fill == FillMode::None { "F " } else { "" }, if stroke { "" } else { "S " });
        paths.push(format!("{f}{s}{} N", path_text(path, UNIT)));
    };
    match &shape.geom {
        Geom::Preset { name, adj } => {
            el.set_attr("draw:type", format!("ooxml-{name}"));
            if !adj.is_empty() {
                el.set_attr("draw:modifiers", adj.iter().map(f64::to_string).collect::<Vec<_>>().join(" "));
            }
            for sub in preset::build(name, x.w, x.h, adj).into_iter().flat_map(|g| g.paths) {
                add(&sub.path, sub.fill, sub.stroke);
            }
        }
        Geom::Custom { paths } => {
            el.set_attr("draw:type", "non-primitive");
            for p in paths {
                let Ok(mut path) = BezPath::from_svg(&p.d) else { continue };
                let scale = |size: f64, own: f64| if own > 0.0 { size / own } else { 1.0 };
                path.apply_affine(deckcraft_geom::Affine::scale_non_uniform(scale(x.w, p.w), scale(x.h, p.h)));
                add(&path, p.fill, p.stroke);
            }
        }
    }
    el.set_attr("draw:enhanced-path", paths.join(" "));
    if x.flip_h {
        el.set_attr("draw:mirror-horizontal", "true");
    }
    if x.flip_v {
        el.set_attr("draw:mirror-vertical", "true");
    }
    el
}

fn text(out: &mut Out<'_>, ctx: &Ctx, shape: &Shape, body: &deckcraft_model::text::BodyProps) -> Result<Vec<El>> {
    let Some(text) = &shape.text else { return Ok(Vec::new()) };
    let shrink = match body.autofit {
        Some(AutoFit::Shrink { font_scale, .. }) => font_scale.unwrap_or(1.0),
        _ => 1.0,
    };
    let mut counts = [0u32; 9];
    let mut result = Vec::new();
    for paragraph in &text.paragraphs {
        let props = resolve::para(ctx, shape, paragraph);
        let level = usize::from(paragraph.level.min(8));
        let name = out.id("p");
        let mut p = El::new("text:p").with_attr("text:style-name", &name);
        for run in &paragraph.runs {
            write_run(out, ctx, shape, paragraph, run, shrink, &mut p)?;
        }
        let first = paragraph.runs.first().map(|r| resolve::run(ctx, shape, paragraph, &r.props));
        let bullet = first.as_ref().and(props.bullet.as_ref()).and_then(|bullet| bullet_style(bullet, level, &mut counts));
        out.styles.push(style(&name, "paragraph").with_child(paragraph_style(&props, bullet.is_some())));
        let Some((mut mark, start)) = bullet else {
            result.push(p);
            continue;
        };
        counts.iter_mut().skip(level + 1).for_each(|n| *n = 0);
        let (margin, indent) = (props.margin_left.unwrap_or(0.0), props.indent.unwrap_or(0.0));
        mark.set_attr("text:level", level + 1);
        mark.push(
            El::new("style:list-level-properties")
                .with_attr("text:space-before", point((margin + indent).max(0.0)))
                .with_attr("text:min-label-width", point((-indent).max(0.0))),
        );
        if let Some(first) = &first {
            mark.push(El::new("style:text-properties").with_attr("fo:color", hex(resolve::text_color(ctx, first))));
        }
        let list = out.id("l");
        out.styles.push(El::new("text:list-style").with_attr("style:name", &list).with_child(mark));
        let mut item = El::new("text:list-item");
        if let Some(start) = start {
            item.set_attr("text:start-value", start);
        }
        item.push(p);
        let mut nested = El::new("text:list").with_child(item);
        for _ in 0..level {
            nested = El::new("text:list").with_child(El::new("text:list-item").with_child(nested));
        }
        nested.set_attr("text:style-name", list);
        result.push(nested);
    }
    Ok(result)
}

/// The list-level style of a bullet and, for a numbered one, this paragraph's number.
fn bullet_style(bullet: &Bullet, level: usize, counts: &mut [u32; 9]) -> Option<(El, Option<u32>)> {
    match bullet {
        Bullet::None => {
            *counts.get_mut(level)? = 0;
            None
        }
        Bullet::AutoNum { scheme, start_at } => {
            let count = counts.get_mut(level)?;
            let number = start_at.saturating_add(*count);
            *count += 1;
            let format = match scheme {
                s if s.starts_with("romanUc") => "I",
                s if s.starts_with("romanLc") => "i",
                s if s.starts_with("alphaUc") => "A",
                s if s.starts_with("alphaLc") => "a",
                _ => "1",
            };
            let suffix = if scheme.contains("Paren") { ")" } else { "." };
            let mark = El::new("text:list-level-style-number").with_attr("style:num-format", format).with_attr("style:num-suffix", suffix);
            Some((mark, Some(number)))
        }
        Bullet::Char { char } => Some((El::new("text:list-level-style-bullet").with_attr("text:bullet-char", char), None)),
        _ => Some((El::new("text:list-level-style-bullet").with_attr("text:bullet-char", "•"), None)),
    }
}

fn paragraph_style(props: &ParaProps, listed: bool) -> El {
    let align = match props.align {
        Some(Align::Center) => "center",
        Some(Align::Right) => "end",
        Some(Align::Justify | Align::JustLow | Align::Distributed | Align::ThaiDistributed) => "justify",
        _ => "start",
    };
    let mut el = El::new("style:paragraph-properties").with_attr("fo:text-align", align);
    if !listed {
        el.set_attr("fo:margin-left", point(props.margin_left.unwrap_or(0.0)));
        el.set_attr("fo:text-indent", point(props.indent.unwrap_or(0.0)));
    }
    match props.line_spacing {
        Some(Spacing::Pct(n)) => el.set_attr("fo:line-height", format!("{:.0}%", n * 100.0)),
        Some(Spacing::Pts(n)) => el.set_attr("fo:line-height", point(n)),
        None => {}
    }
    for (key, space) in [("fo:margin-top", &props.space_before), ("fo:margin-bottom", &props.space_after)] {
        if let Some(Spacing::Pts(n)) = space {
            el.set_attr(key, point(*n));
        }
    }
    el
}

fn write_run(out: &mut Out<'_>, ctx: &Ctx, shape: &Shape, paragraph: &Paragraph, run: &Run, shrink: f64, p: &mut El) -> Result<()> {
    if run.kind == RunKind::Break {
        p.push(El::new("text:line-break"));
        return Ok(());
    }
    let props = resolve::run(ctx, shape, paragraph, &run.props);
    let mut text = El::new("style:text-properties")
        .with_attr("fo:font-family", resolve::font_family(ctx, &props))
        .with_attr("fo:font-size", point(props.size.unwrap_or(18.0) * shrink))
        .with_attr("fo:font-weight", if props.bold.unwrap_or(false) { "bold" } else { "normal" })
        .with_attr("fo:font-style", if props.italic.unwrap_or(false) { "italic" } else { "normal" })
        .with_attr("fo:color", hex(resolve::text_color(ctx, &props)));
    if props.underline.as_deref().is_some_and(|u| u != "none") {
        text.set_attr("style:text-underline-style", "solid");
    }
    if matches!(props.strike, Some(Strike::Single | Strike::Double)) {
        text.set_attr("style:text-line-through-style", "solid");
    }
    if let Some(baseline) = props.baseline.filter(|b| *b != 0.0) {
        text.set_attr("style:text-position", format!("{:.0}% 66%", baseline * 100.0));
    }
    let id = out.id("t");
    out.styles.push(style(&id, "text").with_child(text));
    let mut span = El::new("text:span").with_attr("text:style-name", id);
    if matches!(&run.kind, RunKind::Field { field } if field == "slidenum") {
        span.push(El::new("text:page-number").with_text(&*run.text));
    } else {
        write_chars(&run.text, &mut span);
    }
    if run.props.hover.is_some() {
        out.drop("actions on text")?;
    }
    match run.props.link.as_ref().map(|link| &link.action) {
        Some(Action::Url { url }) => {
            p.push(El::new("text:a").with_attr("xlink:href", url).with_attr("xlink:type", "simple").with_child(span));
        }
        other => {
            if other.is_some() {
                out.drop("actions on text")?;
            }
            p.push(span);
        }
    }
    Ok(())
}

/// Spaces, tabs and line breaks as elements: ODF collapses the characters themselves.
fn write_chars(text: &str, span: &mut El) {
    let mut part = String::new();
    for ch in text.chars() {
        let element = match ch {
            ' ' => "text:s",
            '\t' => "text:tab",
            '\n' | '\u{b}' => "text:line-break",
            _ => {
                part.push(ch);
                continue;
            }
        };
        if !part.is_empty() {
            span.push(Node::Text(std::mem::take(&mut part)));
        }
        span.push(El::new(element));
    }
    if !part.is_empty() {
        span.push(Node::Text(part));
    }
}
