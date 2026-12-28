//! The ODP reader. One object VietSlide can't read is skipped with a warning; it never costs the
//! user the rest of the presentation.
use super::{
    Arc, BezPath, ColorRef, El, Fill, Geom, HashMap, Limits, Node, Package, Paragraph, Presentation, Result, Run, RunProps, Shape, ShapeId,
    ShapeKind, TextBody, Xfrm, color, defaults, dimension, err, is_own, length, mime, parse, path_text,
};
use deckcraft_model::style::{Gradient, GradientShape, GradientStop, PictureFill};
use deckcraft_model::text::{Action, Align, Anchor, Bullet, Hyperlink, ParaProps, RunKind, Spacing, Strike};
use deckcraft_model::{Background, Cell, CustomPath, Line, Slide, Table};
use std::collections::BTreeSet;

const MAX_DEPTH: usize = 32;
const MAX_OBJECTS: usize = 100_000;

struct Reader<'a> {
    package: Package<'a>,
    /// Styles by name; fonts, gradients and pictures under `font:`, `gradient:` and `image:`.
    styles: HashMap<String, El>,
    /// Pictures already added, by package path.
    media: HashMap<String, deckcraft_model::MediaId>,
    warnings: BTreeSet<String>,
    objects: usize,
}

/// Imports the editable subset. Warnings make unsupported constructs visible to the host.
pub fn import_report(bytes: &[u8]) -> Result<(Presentation, Vec<String>)> {
    let mut package = Package::open(bytes, &Limits::DEFAULT).map_err(err)?;
    if package.mimetype().as_deref() != Some(mime::PRESENTATION) {
        return Err(err("not an OpenDocument presentation"));
    }
    if package.is_encrypted() {
        return Err(err("this presentation is password-protected"));
    }
    let content = parse(&package.read("content.xml").map_err(err)?.ok_or_else(|| err("missing content.xml"))?)?;
    let styles_xml = package.read("styles.xml").map_err(err)?.map(|b| parse(&b)).transpose()?;
    let mut styles = HashMap::new();
    for tree in styles_xml.iter().chain(std::iter::once(&content)) {
        for el in tree.descendants() {
            let (prefix, name) = match el.name.as_str() {
                "style:style" | "style:page-layout" | "style:master-page" | "text:list-style" => ("", "style:name"),
                "style:font-face" => ("font:", "style:name"),
                "draw:gradient" => ("gradient:", "draw:name"),
                "draw:fill-image" => ("image:", "draw:name"),
                _ => continue,
            };
            if let Some(name) = el.attr(name) {
                styles.insert(format!("{prefix}{name}"), el.clone());
            }
        }
    }
    let presentation =
        content.child("office:body").and_then(|body| body.child("office:presentation")).ok_or_else(|| err("missing presentation body"))?;
    let mut reader = Reader { package, styles, media: HashMap::new(), warnings: BTreeSet::new(), objects: 0 };
    let size = reader.page_size(presentation)?;
    let mut doc = defaults::blank_presentation(size, Default::default(), false);
    let layout = doc
        .masters
        .first()
        .and_then(|m| m.layouts.iter().find(|l| l.kind == deckcraft_model::LayoutType::Blank))
        .map(|l| l.id)
        .ok_or_else(|| err("missing blank layout"))?;
    for page in presentation.children("draw:page") {
        if doc.slides.len() >= 4096 {
            return Err(err("too many slides"));
        }
        let mut slide = defaults::new_slide(&mut doc, layout).ok_or_else(|| err("no free IDs"))?;
        reader.page(&mut doc, page, &mut slide)?;
        doc.slides.push(Arc::new(slide));
    }
    if doc.slides.is_empty() {
        return Err(err("no readable slides"));
    }
    let mut warnings: Vec<String> = reader.warnings.into_iter().collect();
    if !is_own(bytes) {
        warnings.insert(0, "ODP basic import: animations, advanced drawing and some formatting may differ. Keep the original file".into());
    }
    Ok((doc, warnings))
}

impl Reader<'_> {
    fn page_size(&self, presentation: &El) -> Result<deckcraft_geom::Size> {
        let mut size = defaults::WIDE;
        let selected = presentation
            .children("draw:page")
            .next()
            .and_then(|page| page.attr("draw:master-page-name"))
            .and_then(|name| self.styles.get(name))
            .and_then(|master| master.attr("style:page-layout-name"))
            .and_then(|name| self.styles.get(name));
        let mut names: Vec<_> = self.styles.keys().collect();
        names.sort();
        let properties = selected
            .and_then(|layout| layout.child("style:page-layout-properties"))
            .or_else(|| names.iter().find_map(|name| self.styles.get(*name)?.child("style:page-layout-properties")));
        if let Some(layout) = properties {
            size.width = dimension(layout, "fo:page-width", size.width)?;
            size.height = dimension(layout, "fo:page-height", size.height)?;
        }
        if size.width <= 0.0 || size.height <= 0.0 {
            return Err(err("invalid page size"));
        }
        Ok(size)
    }

    /// `key` of style `name`'s `child` properties, or of the nearest parent style that sets it.
    fn property(&self, name: Option<&str>, child: &str, key: &str) -> Option<&str> {
        let mut name = name?;
        for _ in 0..MAX_DEPTH {
            let style = self.styles.get(name)?;
            if let Some(value) = style.child(child).and_then(|p| p.attr(key)) {
                return Some(value);
            }
            name = style.attr("style:parent-style-name")?;
        }
        None
    }

    fn page(&mut self, doc: &mut Presentation, page: &El, slide: &mut Slide) -> Result<()> {
        const PAGE: &str = "style:drawing-page-properties";
        slide.name = page.attr("draw:name").unwrap_or_default().into();
        let own = page.attr("draw:style-name").map(str::to_owned);
        let master = page.attr("draw:master-page-name").and_then(|name| self.styles.get(name)).cloned();
        slide.hidden = self.property(own.as_deref(), PAGE, "presentation:visibility") == Some("hidden");
        let mut fill = self.fill(doc, own.as_deref(), PAGE);
        if matches!(fill, None | Some(Fill::None))
            && let Some(style) = master.as_ref().and_then(|m| m.attr("draw:style-name"))
            && self.property(own.as_deref(), PAGE, "presentation:background-visible") != Some("false")
        {
            fill = self.fill(doc, Some(style), PAGE);
        }
        if let Some(fill) = fill.filter(|f| *f != Fill::None) {
            slide.background = Some(Background::Fill { fill });
        }
        if let Some(master) = &master
            && self.property(own.as_deref(), PAGE, "presentation:background-objects-visible") != Some("false")
        {
            // Title and outline frames on the master are prompts; everything else is decoration.
            for item in master.elements().filter(|el| el.attr("presentation:class").is_none() && el.name != "presentation:notes") {
                self.item(doc, item, &mut slide.shapes, 0)?;
            }
        }
        for item in page.elements() {
            if item.name == "presentation:notes" {
                let frame = item.children("draw:frame").find(|f| f.child("draw:text-box").is_some());
                if let Some(text) = frame.and_then(|frame| frame.child("draw:text-box")) {
                    slide.notes = self.text(text, None)?;
                }
                continue;
            }
            self.item(doc, item, &mut slide.shapes, 0)?;
        }
        if page.descendants().any(|el| el.name.starts_with("anim:")) {
            self.warnings.insert("Animations were not imported".into());
        }
        Ok(())
    }

    fn item(&mut self, doc: &mut Presentation, item: &El, shapes: &mut Vec<Shape>, depth: usize) -> Result<()> {
        self.objects += 1;
        if self.objects > MAX_OBJECTS {
            return Err(err("too many objects"));
        }
        let geom = match item.name.as_str() {
            "draw:g" | "draw:a" if depth < MAX_DEPTH => {
                for child in item.elements() {
                    self.item(doc, child, shapes, depth + 1)?;
                }
                return Ok(());
            }
            "draw:line" | "draw:connector" => return self.line(doc, item, shapes),
            "draw:ellipse" | "draw:circle" => Geom::preset("ellipse"),
            "draw:frame" => Geom::preset("rect"),
            "draw:rect" => match dimension(item, "draw:corner-radius", 0.0)? {
                r if r > 0.0 => {
                    let side = dimension(item, "svg:width", 100.0)?.min(dimension(item, "svg:height", 50.0)?);
                    Geom::Preset { name: "roundRect".into(), adj: vec![(r / side.max(1e-6) * 100_000.0).clamp(0.0, 50_000.0)] }
                }
                _ => Geom::preset("rect"),
            },
            "draw:custom-shape" => self.custom_shape(item),
            "draw:polygon" | "draw:polyline" | "draw:path" => match free_path(item) {
                Some(path) => Geom::Custom { paths: vec![path] },
                None => return self.skip(&item.name),
            },
            // Children of `draw:g`/`draw:a` and page settings that aren't objects.
            "svg:title" | "svg:desc" | "draw:glue-point" | "office:event-listeners" | "office:forms" | "presentation:animations" => return Ok(()),
            name if name.starts_with("anim:") => return Ok(()),
            name => return self.skip(name),
        };
        let mut xfrm = Xfrm::new(
            dimension(item, "svg:x", 0.0)?,
            dimension(item, "svg:y", 0.0)?,
            dimension(item, "svg:width", 100.0)?,
            dimension(item, "svg:height", 50.0)?,
        );
        if xfrm.w <= 0.0 || xfrm.h <= 0.0 {
            return self.skip("an object without a size");
        }
        if let Some(transform) = item.attr("draw:transform")
            && !apply_transform(transform, &mut xfrm)
        {
            self.warnings.insert("Some object transforms were not imported".into());
        }
        let mirrored = |key: &str| item.child("draw:enhanced-geometry").and_then(|g| g.attr(key)) == Some("true");
        xfrm.flip_h = mirrored("draw:mirror-horizontal");
        xfrm.flip_v = mirrored("draw:mirror-vertical");
        // Presentation objects (titles, outlines) are styled by `presentation:style-name`.
        let style = item.attr("draw:style-name").or_else(|| item.attr("presentation:style-name")).map(str::to_owned);
        let style = style.as_deref();
        let mut shape = Shape {
            id: ShapeId(doc.alloc_id().ok_or_else(|| err("no free IDs"))?),
            name: item.attr("draw:name").unwrap_or_default().into(),
            descr: item.child_text("svg:desc").map(|t| t.into_owned()).unwrap_or_default(),
            xfrm: Some(xfrm),
            geom,
            fill: Some(self.fill(doc, style, "style:graphic-properties").unwrap_or(Fill::None)),
            line: Some(self.stroke(style)),
            ..Default::default()
        };
        if let Some(table) = item.child("table:table") {
            shape.kind = ShapeKind::Table(self.table(doc, table, &xfrm)?);
            shape.fill = None;
            shape.line = None;
        } else if let Some(image) = item.child("draw:image") {
            let path = image.attr("xlink:href").unwrap_or_default().to_owned();
            let Some(media) = self.image(doc, &path)? else { return Ok(()) };
            shape.kind = ShapeKind::Picture { fill: PictureFill { media, ..Default::default() } };
            shape.fill = None;
            if self.property(style, "style:graphic-properties", "fo:clip").is_some_and(|c| c != "rect(0cm, 0cm, 0cm, 0cm)" && c != "auto") {
                self.warnings.insert("Cropped pictures are shown whole".into());
            }
        } else if item.name == "draw:frame" && item.child("draw:text-box").is_none() {
            return self.skip("an embedded object, sound or video");
        } else {
            let mut text = self.text(item.child("draw:text-box").unwrap_or(item), style)?;
            self.body(style, &mut text);
            shape.text = Some(text);
            shape.text_box = item.name == "draw:frame";
        }
        shapes.push(shape);
        Ok(())
    }

    fn skip(&mut self, what: &str) -> Result<()> {
        self.warnings.insert(format!("Not imported: {what}"));
        Ok(())
    }

    fn line(&mut self, doc: &mut Presentation, item: &El, shapes: &mut Vec<Shape>) -> Result<()> {
        let [x1, y1, x2, y2] = ["svg:x1", "svg:y1", "svg:x2", "svg:y2"].map(|key| dimension(item, key, 0.0));
        let (x1, y1, x2, y2) = (x1?, y1?, x2?, y2?);
        let mut xfrm = Xfrm::new(x1.min(x2), y1.min(y2), (x2 - x1).abs(), (y2 - y1).abs());
        xfrm.flip_h = x2 < x1;
        xfrm.flip_v = y2 < y1;
        if xfrm.w <= 0.0 && xfrm.h <= 0.0 {
            return self.skip("a line without a length");
        }
        shapes.push(Shape {
            id: ShapeId(doc.alloc_id().ok_or_else(|| err("no free IDs"))?),
            xfrm: Some(xfrm),
            geom: Geom::preset("line"),
            fill: Some(Fill::None),
            line: Some(self.stroke(item.attr("draw:style-name"))),
            ..Default::default()
        });
        Ok(())
    }

    /// The embedded picture at `href`, or `None` with a warning. A link outside the file is never followed.
    fn image(&mut self, doc: &mut Presentation, href: &str) -> Result<Option<deckcraft_model::MediaId>> {
        let path = href.trim_start_matches("./");
        if path.contains(':') || path.starts_with('/') || path.split('/').any(|c| c == "..") {
            self.warnings.insert("Pictures linked from outside the file were not loaded (external image links)".into());
            return Ok(None);
        }
        if let Some(media) = self.media.get(path) {
            return Ok(Some(*media));
        }
        let Some(data) = self.package.read(path).map_err(err)? else {
            self.warnings.insert("Some pictures are missing from the file".into());
            return Ok(None);
        };
        let listed = self.package.manifest().media_type(path).filter(|t| !t.is_empty()).map(str::to_owned);
        let content_type = listed.or_else(|| sniff_image(&data).map(str::to_owned)).unwrap_or_else(|| "application/octet-stream".into());
        let media = doc.add_media(path, &content_type, data).ok_or_else(|| err("no free media IDs"))?;
        self.media.insert(path.to_owned(), media);
        Ok(Some(media))
    }

    /// The fill of style `name`; `None` when the style says nothing about it.
    fn fill(&mut self, doc: &mut Presentation, name: Option<&str>, child: &str) -> Option<Fill> {
        let get = |key: &str| self.property(name, child, key).map(str::to_owned);
        let kind = get("draw:fill");
        let plain = get("draw:fill-color").and_then(|c| color(&c));
        match kind.as_deref() {
            Some("none") => Some(Fill::None),
            Some("bitmap") => {
                let href = self.styles.get(&format!("image:{}", get("draw:fill-image-name")?))?.attr("xlink:href")?.to_owned();
                let media = self.image(doc, &href).ok()??;
                Some(Fill::Picture(PictureFill { media, ..Default::default() }))
            }
            Some("gradient") => {
                let gradient = self.styles.get(&format!("gradient:{}", get("draw:fill-gradient-name")?))?;
                let stop = |key, pos| gradient.attr(key).and_then(color).map(|color| GradientStop { pos, color });
                // ODF turns the start edge anticlockwise from the top, in tenths of a degree unless it names a unit.
                let angle = gradient.attr("draw:angle").and_then(|a| match a.strip_suffix("deg") {
                    Some(degrees) => degrees.parse::<f64>().ok(),
                    None => a.parse::<f64>().ok().map(|tenths| tenths / 10.0),
                });
                let shape = GradientShape::Linear { angle: (90.0 - angle.unwrap_or(0.0)).rem_euclid(360.0), scaled: false };
                let stops = vec![stop("draw:start-color", 0.0)?, stop("draw:end-color", 1.0)?];
                Some(Fill::Gradient(Gradient { stops, shape, flip: None, rotate_with_shape: true, tile: [0.0; 4] }))
            }
            _ => plain.map(|color| Fill::solid(with_opacity(color, get("draw:opacity").as_deref()))),
        }
    }

    fn stroke(&self, name: Option<&str>) -> Line {
        let get = |key: &str| self.property(name, "style:graphic-properties", key);
        let color = get("svg:stroke-color").and_then(color);
        match (get("draw:stroke"), color) {
            (Some("none"), _) | (None, None) => Line::none(),
            (_, color) => {
                let color = with_opacity(color.unwrap_or(ColorRef::rgb(deckcraft_model::Rgba::BLACK)), get("svg:stroke-opacity"));
                let width = get("svg:stroke-width").and_then(|w| length(w).ok()).filter(|w| *w > 0.0).unwrap_or(0.75);
                Line::solid(color, width)
            }
        }
    }

    fn custom_shape(&mut self, item: &El) -> Geom {
        let Some(geometry) = item.child("draw:enhanced-geometry") else { return Geom::preset("rect") };
        let kind = geometry.attr("draw:type").unwrap_or_default();
        if let Some(name) = kind.strip_prefix("ooxml-").filter(|name| deckcraft_geom::preset::build(name, 100.0, 100.0, &[]).is_some()) {
            let adj = geometry.attr("draw:modifiers").unwrap_or_default().split_whitespace().map_while(|n| n.parse::<f64>().ok()).collect();
            return Geom::Preset { name: name.into(), adj };
        }
        let known = match kind {
            "rectangle" => "rect",
            "round-rectangle" => "roundRect",
            "ellipse" => "ellipse",
            "isosceles-triangle" => "triangle",
            "right-triangle" => "rtTriangle",
            "diamond" => "diamond",
            "parallelogram" => "parallelogram",
            "trapezoid" => "trapezoid",
            "hexagon" => "hexagon",
            "octagon" => "octagon",
            "pentagon" => "pentagon",
            "right-arrow" => "rightArrow",
            "left-arrow" => "leftArrow",
            "up-arrow" => "upArrow",
            "down-arrow" => "downArrow",
            "left-right-arrow" => "leftRightArrow",
            "up-down-arrow" => "upDownArrow",
            "pentagon-right" => "homePlate",
            "chevron" => "chevron",
            "star4" => "star4",
            "star5" => "star5",
            "star8" => "star8",
            "heart" => "heart",
            "sun" => "sun",
            "moon" => "moon",
            "cloud" => "cloud",
            "smiley" => "smileyFace",
            "can" => "can",
            "cube" => "cube",
            "rectangular-callout" => "wedgeRectCallout",
            "round-rectangular-callout" => "wedgeRoundRectCallout",
            "round-callout" => "wedgeEllipseCallout",
            "cloud-callout" => "cloudCallout",
            _ => "",
        };
        if !known.is_empty() {
            return Geom::preset(known);
        }
        if let Some(paths) = enhanced_path(geometry) {
            return Geom::Custom { paths };
        }
        self.warnings.insert("Some shapes were imported as rectangles".into());
        Geom::preset("rect")
    }

    fn table(&mut self, doc: &mut Presentation, table: &El, frame: &Xfrm) -> Result<Table> {
        let repeat = |el: &El, key: &str| el.attr_u32(key).unwrap_or(1).clamp(1, 1000) as usize;
        let rows: Vec<&El> = table.descendants().filter(|el| el.name == "table:table-row").take(1000).collect();
        let mut widths = Vec::new();
        for column in table.descendants().filter(|el| el.name == "table:table-column") {
            let width =
                self.property(column.attr("table:style-name"), "style:table-column-properties", "style:column-width").and_then(|w| length(w).ok());
            widths.extend(std::iter::repeat_n(width.unwrap_or(0.0), repeat(column, "table:number-columns-repeated")));
        }
        let cells = |row: &El| row.elements().map(|c| repeat(c, "table:number-columns-repeated")).sum::<usize>();
        let columns = widths.len().max(rows.iter().map(|row| cells(row)).max().unwrap_or(0)).clamp(1, 200);
        let mut result = Table::new(rows.len(), columns, frame.w, frame.h / rows.len().max(1) as f64);
        let total: f64 = widths.iter().take(columns).sum();
        if widths.len() == columns && total > 0.0 && widths.iter().all(|w| *w > 0.0) {
            result.cols = widths.iter().map(|w| w * frame.w / total).collect();
        }
        for (r, row) in rows.iter().enumerate() {
            let mut c = 0;
            for el in row.elements() {
                let covered = el.name == "table:covered-table-cell";
                if !covered && el.name != "table:table-cell" {
                    continue;
                }
                let style = el.attr("table:style-name").or_else(|| row.attr("table:default-cell-style-name")).map(str::to_owned);
                for _ in 0..repeat(el, "table:number-columns-repeated") {
                    let Some(cell) = result.cell_mut(r, c) else { break };
                    if !covered {
                        *cell = Cell { text: self.text(el, style.as_deref())?, ..Cell::new("") };
                        cell.fill = self.fill(doc, style.as_deref(), "style:graphic-properties");
                    }
                    c += 1;
                }
                if el.attr("table:number-columns-spanned").or(el.attr("table:number-rows-spanned")).is_some_and(|n| n != "1") {
                    self.warnings.insert("Merged table cells were imported as separate cells".into());
                }
            }
        }
        Ok(result)
    }

    fn body(&self, style: Option<&str>, text: &mut TextBody) {
        let get = |key: &str| self.property(style, "style:graphic-properties", key);
        let inset = |key: &str| get(key).or_else(|| get("fo:padding")).and_then(|v| length(v).ok()).filter(|v| *v >= 0.0);
        text.body.inset_l = inset("fo:padding-left");
        text.body.inset_t = inset("fo:padding-top");
        text.body.inset_r = inset("fo:padding-right");
        text.body.inset_b = inset("fo:padding-bottom");
        text.body.anchor = Some(match get("draw:textarea-vertical-align") {
            Some("middle") => Anchor::Middle,
            Some("bottom") => Anchor::Bottom,
            _ => Anchor::Top,
        });
        if get("fo:wrap-option") == Some("no-wrap") {
            text.body.wrap = Some(false);
        }
    }

    fn run_props(&self, name: Option<&str>, depth: usize) -> Result<RunProps> {
        if depth > MAX_DEPTH {
            return Err(err("cyclic or excessive style inheritance"));
        }
        let Some(style) = name.and_then(|n| self.styles.get(n)) else { return Ok(RunProps::default()) };
        let mut props = RunProps::default();
        if let Some(text) = style.child("style:text-properties") {
            // A percentage is relative to the parent style's size, which is inherited below.
            props.size = text.attr("fo:font-size").filter(|v| !v.ends_with('%')).map(length).transpose()?.filter(|size| *size > 0.0);
            props.font = text
                .attr("fo:font-family")
                .or_else(|| self.styles.get(&format!("font:{}", text.attr("style:font-name")?))?.attr("svg:font-family"))
                .map(|v| v.trim_matches(['\'', '"']).to_owned());
            props.bold = text.attr("fo:font-weight").map(|v| v == "bold" || v.parse::<u32>().is_ok_and(|w| w >= 600));
            props.italic = text.attr("fo:font-style").map(|v| v != "normal");
            props.fill = text.attr("fo:color").and_then(color).map(Fill::solid);
            props.underline = text.attr("style:text-underline-style").map(|v| if v == "none" { "none" } else { "sng" }.into());
            props.strike = text.attr("style:text-line-through-style").map(|v| if v == "none" { Strike::None } else { Strike::Single });
            props.baseline = text.attr("style:text-position").and_then(|v| match v.split_whitespace().next()? {
                "super" => Some(0.3),
                "sub" => Some(-0.25),
                raised => Some(raised.strip_suffix('%')?.parse::<f64>().ok()? / 100.0).filter(|b| b.abs() <= 1.0),
            });
        }
        props.inherit(&self.run_props(style.attr("style:parent-style-name"), depth + 1)?);
        Ok(props)
    }

    fn para_props(&self, names: [Option<&str>; 2]) -> ParaProps {
        let get = |key: &str| names.into_iter().find_map(|name| self.property(name, "style:paragraph-properties", key));
        let points = |key: &str| get(key).and_then(|v| length(v).ok());
        ParaProps {
            align: get("fo:text-align").map(|align| match align {
                "center" => Align::Center,
                "end" | "right" => Align::Right,
                "justify" => Align::Justify,
                _ => Align::Left,
            }),
            margin_left: points("fo:margin-left"),
            indent: points("fo:text-indent"),
            line_spacing: get("fo:line-height").and_then(|v| match v.strip_suffix('%') {
                Some(n) => n.parse::<f64>().ok().filter(|n| *n > 0.0 && *n <= 1000.0).map(|n| Spacing::Pct(n / 100.0)),
                None => length(v).ok().filter(|n| *n > 0.0).map(Spacing::Pts),
            }),
            space_before: points("fo:margin-top").map(Spacing::Pts),
            space_after: points("fo:margin-bottom").map(Spacing::Pts),
            ..Default::default()
        }
    }

    /// `frame` is the style of the object that holds the text, whose text settings its paragraphs inherit.
    fn text(&self, el: &El, frame: Option<&str>) -> Result<TextBody> {
        let mut body = TextBody::default();
        self.blocks(el, frame, None, 0, &mut body, 0)?;
        Ok(body)
    }

    /// The style paragraphs at list `level` inherit: outline objects have one per level.
    fn level_style(&self, frame: Option<&str>, level: usize) -> Option<String> {
        let mut name = frame?;
        for _ in 0..MAX_DEPTH {
            if let Some(base) = name.strip_suffix("-outline1") {
                let own = format!("{base}-outline{level}");
                return Some(if self.styles.contains_key(&own) { own } else { name.to_owned() });
            }
            let Some(parent) = self.styles.get(name).and_then(|s| s.attr("style:parent-style-name")) else { break };
            name = parent;
        }
        frame.map(str::to_owned)
    }

    /// Paragraphs under `el`; `level` is how many lists they are in, `start` their number in the innermost.
    fn blocks(&self, el: &El, frame: Option<&str>, list: Option<&str>, level: usize, body: &mut TextBody, depth: usize) -> Result<()> {
        if depth > 64 {
            return Err(err("text nesting too deep"));
        }
        for child in el.elements() {
            match child.name.as_str() {
                "text:p" | "text:h" => {
                    let start = (el.name == "text:list-item").then(|| el.attr_u32("text:start-value")).flatten();
                    let paragraph = self.paragraph(child, frame, list, level, start, body.paragraphs.last())?;
                    body.paragraphs.push(paragraph);
                }
                "text:list" => self.blocks(child, frame, child.attr("text:style-name").or(list), level + 1, body, depth + 1)?,
                "text:list-item" | "text:list-header" | "text:section" => self.blocks(child, frame, list, level, body, depth + 1)?,
                _ => {}
            }
        }
        Ok(())
    }

    fn paragraph(
        &self,
        p: &El,
        frame: Option<&str>,
        list: Option<&str>,
        level: usize,
        start: Option<u32>,
        before: Option<&Paragraph>,
    ) -> Result<Paragraph> {
        let name = p.attr("text:style-name");
        let inherited = self.level_style(frame, level.max(1));
        let mut defaults = self.run_props(name, 0)?;
        defaults.inherit(&self.run_props(inherited.as_deref(), 0)?);
        let mut props = self.para_props([name, inherited.as_deref()]);
        let outline_level = level.saturating_sub(1).min(8);
        props.bullet = Some(Bullet::None);
        if level > 0
            && let Some(mark) = list.and_then(|list| self.styles.get(list)).and_then(|list| {
                list.elements().find(|l| l.attr_u32("text:level") == Some(level as u32) && l.name.starts_with("text:list-level-style"))
            })
        {
            let number = || {
                let suffix = if mark.attr("style:num-suffix") == Some(")") { "ParenR" } else { "Period" };
                let scheme = match mark.attr("style:num-format")? {
                    "" => return None,
                    "I" => format!("romanUc{suffix}"),
                    "i" => format!("romanLc{suffix}"),
                    "A" => format!("alphaUc{suffix}"),
                    "a" => format!("alphaLc{suffix}"),
                    _ => format!("arabic{suffix}"),
                };
                // Paragraphs that go on counting share the first one's start.
                let start_at = match before.map(|b| (&b.props.bullet, usize::from(b.level) == outline_level)) {
                    Some((Some(Bullet::AutoNum { scheme: s, start_at }), true)) if *s == scheme => *start_at,
                    _ => start.unwrap_or(1),
                };
                Some(Bullet::AutoNum { scheme, start_at })
            };
            let bullet = match mark.attr("text:bullet-char") {
                Some(char) if !char.is_empty() => Some(Bullet::Char { char: symbol(char) }),
                Some(_) => None,
                None => number(),
            };
            if let Some(bullet) = bullet {
                props.bullet = Some(bullet);
                if let Some(at) = mark.child("style:list-level-properties") {
                    let points = |el: &El, key: &str| el.attr(key).and_then(|v| length(v).ok());
                    let label = at.child("style:list-level-label-alignment");
                    let width = points(at, "text:min-label-width").unwrap_or(0.0);
                    props.margin_left =
                        label.and_then(|l| points(l, "fo:margin-left")).or(Some(points(at, "text:space-before").unwrap_or(0.0) + width));
                    props.indent = label.and_then(|l| points(l, "fo:text-indent")).or(Some(-width));
                }
            }
        }
        let mut paragraph = Paragraph { level: outline_level as u8, props, def_props: defaults.clone(), ..Default::default() };
        self.runs(p, &defaults, &mut paragraph.runs, 0)?;
        Ok(paragraph)
    }

    fn runs(&self, el: &El, props: &RunProps, out: &mut Vec<Run>, depth: usize) -> Result<()> {
        if depth > 64 {
            return Err(err("text nesting too deep"));
        }
        for node in &el.children {
            let child = match node {
                Node::Text(text) => {
                    out.push(Run::with(text.clone(), props.clone()));
                    continue;
                }
                Node::El(child) => child,
                _ => continue,
            };
            let mut p = self.run_props(child.attr("text:style-name"), 0)?;
            p.inherit(props);
            match child.name.as_str() {
                "text:s" => out.push(Run::with(" ".repeat(child.attr_u32("text:c").unwrap_or(1).min(4096) as usize), p)),
                "text:tab" => out.push(Run::with("\t", p)),
                "text:line-break" => out.push(Run::with("\u{b}", p)),
                "text:page-number" => {
                    let mut run = Run::with("‹#›", p);
                    run.kind = RunKind::Field { field: "slidenum".into() };
                    out.push(run);
                }
                "text:a" => {
                    let url = child.attr("xlink:href").unwrap_or_default();
                    if ["http://", "https://", "mailto:"].iter().any(|scheme| url.starts_with(scheme)) {
                        p.link = Some(Hyperlink {
                            action: Action::Url { url: url.to_owned() },
                            tooltip: String::new(),
                            highlight_click: false,
                            sound: None,
                            stop_sound: false,
                            zoom_return: None,
                        });
                    }
                    self.runs(child, &p, out, depth + 1)?;
                }
                "office:annotation" => {}
                _ => self.runs(child, &p, out, depth + 1)?,
            }
        }
        Ok(())
    }
}

/// Bullets saved for a symbol font sit in a private Unicode range other fonts don't draw.
fn symbol(char: &str) -> String {
    if char.chars().all(|c| ('\u{e000}'..='\u{f8ff}').contains(&c)) { "•".into() } else { char.into() }
}

fn with_opacity(color: ColorRef, opacity: Option<&str>) -> ColorRef {
    match opacity.and_then(|o| o.strip_suffix('%')).and_then(|o| o.parse::<f64>().ok()) {
        Some(o) if (0.0..100.0).contains(&o) => color.with(deckcraft_model::ColorTransform::Alpha((o * 1000.0) as i32)),
        _ => color,
    }
}

fn sniff_image(data: &[u8]) -> Option<&'static str> {
    match data {
        [0x89, b'P', b'N', b'G', ..] => Some("image/png"),
        [0xff, 0xd8, ..] => Some("image/jpeg"),
        [b'G', b'I', b'F', b'8', ..] => Some("image/gif"),
        [b'<', ..] => Some("image/svg+xml"),
        _ => None,
    }
}

/// `rotate (a) translate (x y)`, the form office programs write for a turned object. False when
/// the transform holds anything else, which leaves the box with what was understood.
fn apply_transform(transform: &str, xfrm: &mut Xfrm) -> bool {
    let (mut angle, mut dx, mut dy, mut complete) = (0.0, 0.0, 0.0, true);
    for part in transform.split(')').map(str::trim).filter(|p| !p.is_empty()) {
        let (name, args) = part.split_once('(').unwrap_or((part, ""));
        let args: Vec<&str> = args.split([' ', ',']).filter(|a| !a.is_empty()).collect();
        match (name.trim(), args.as_slice()) {
            ("rotate", [a]) if dx == 0.0 && dy == 0.0 => match a.parse::<f64>() {
                Ok(a) if a.is_finite() => angle += a,
                _ => complete = false,
            },
            ("translate", [x, rest @ ..]) => match (length(x), rest.first().map_or(Ok(0.0), |y| length(y))) {
                (Ok(x), Ok(y)) => (dx, dy) = (dx + x, dy + y),
                _ => complete = false,
            },
            ("skewX" | "skewY", [a]) if a.parse::<f64>().is_ok_and(|a| a.abs() < 1e-6) => {}
            _ => complete = false,
        }
    }
    let turn = -angle;
    let (sin, cos) = turn.sin_cos();
    let (cx, cy) = (xfrm.x + xfrm.w / 2.0, xfrm.y + xfrm.h / 2.0);
    let (x, y) = (cx * cos - cy * sin + dx, cx * sin + cy * cos + dy);
    xfrm.x = x - xfrm.w / 2.0;
    xfrm.y = y - xfrm.h / 2.0;
    xfrm.rot = turn.to_degrees().rem_euclid(360.0);
    if xfrm.rot < 1e-6 || xfrm.rot > 360.0 - 1e-6 {
        xfrm.rot = 0.0;
    }
    complete
}

fn view_box(el: &El) -> Option<(f64, f64, f64, f64)> {
    let numbers: Vec<f64> = el.attr("svg:viewBox")?.split([' ', ',']).filter_map(|n| n.parse().ok()).collect();
    match numbers.as_slice() {
        [x, y, w, h] if *w > 0.0 && *h > 0.0 => Some((*x, *y, *w, *h)),
        _ => None,
    }
}

fn custom_path(mut path: BezPath, (x, y, w, h): (f64, f64, f64, f64)) -> CustomPath {
    path.apply_affine(deckcraft_geom::Affine::translate((-x, -y)));
    CustomPath { w, h, d: path_text(&path, 1.0), ..Default::default() }
}

/// The outline of a polygon, polyline or path object.
fn free_path(item: &El) -> Option<CustomPath> {
    let view = view_box(item)?;
    let path = if item.name == "draw:path" {
        BezPath::from_svg(item.attr("svg:d")?).ok()?
    } else {
        let mut path = BezPath::new();
        for (i, point) in item.attr("draw:points")?.split_whitespace().enumerate() {
            let (x, y) = point.split_once(',')?;
            let at = (x.parse::<f64>().ok()?, y.parse::<f64>().ok()?);
            if i == 0 { path.move_to(at) } else { path.line_to(at) }
        }
        if item.name == "draw:polygon" && !path.elements().is_empty() {
            path.close_path();
        }
        path
    };
    (path.elements().len() > 1).then(|| custom_path(path, view))
}

/// An enhanced path of plain moves, lines and curves; formulas and arcs give `None`.
fn enhanced_path(geometry: &El) -> Option<Vec<CustomPath>> {
    let view = view_box(geometry)?;
    let mut paths = Vec::new();
    for sub in geometry.attr("draw:enhanced-path")?.split('N').map(str::trim).filter(|s| !s.is_empty()) {
        let words: Vec<&str> = sub.split_whitespace().collect();
        if words.iter().any(|w| !matches!(*w, "M" | "L" | "C" | "Z" | "F" | "S") && w.parse::<f64>().is_err()) {
            return None;
        }
        let drawn: Vec<&str> = words.iter().copied().filter(|w| !matches!(*w, "F" | "S")).collect();
        let mut path = custom_path(BezPath::from_svg(&drawn.join(" ")).ok()?, view);
        if words.contains(&"F") {
            path.fill = deckcraft_geom::preset::FillMode::None;
        }
        path.stroke = !words.contains(&"S");
        paths.push(path);
    }
    (!paths.is_empty()).then_some(paths)
}
