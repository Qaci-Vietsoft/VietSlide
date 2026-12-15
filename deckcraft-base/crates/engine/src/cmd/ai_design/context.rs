use super::{Asset, MAX_BYTES, Object, Page, RunStyle, Scope, Snapshot, TextBoxStyle, capability_data, digest, error};
use crate::{DocState, Result};
use deckcraft_color::Rgba;
use deckcraft_geom::{Affine, Rect};
use deckcraft_model::{
    Fill, MediaId, Shape, ShapeId, ShapeKind,
    resolve::{self, Ctx},
};
use serde_json::{Value, json};
use std::collections::BTreeSet;

fn rgba(c: Rgba) -> [u8; 4] {
    [c.r, c.g, c.b, c.a]
}

struct Frame {
    parent: Affine,
    lineage: Option<ShapeId>,
    locked: bool,
    hidden: bool,
    included: bool,
    fill: Value,
    depth: usize,
}
struct Visual {
    order: usize,
    fill: Value,
    locked: bool,
    hidden: bool,
}
struct Reader<'a> {
    ctx: Ctx<'a>,
    selected: &'a [ShapeId],
    scope: Scope,
    objects: Vec<Object>,
    assets: BTreeSet<MediaId>,
    bytes: usize,
    order: usize,
    background: (Fill, Option<Rgba>),
}

impl Reader<'_> {
    fn paint(&mut self, fill: Option<&Fill>, ph: Option<Rgba>, parent: &Value) -> Value {
        match fill {
            Some(Fill::Solid { color }) => json!({"kind":"solid","color":rgba(self.ctx.color(color,ph))}),
            Some(Fill::Gradient(g)) => {
                json!({"kind":"gradient","shape":g.shape,"stops":g.stops.iter().map(|s|json!({"position":s.pos,"color":rgba(self.ctx.color(&s.color,ph))})).collect::<Vec<_>>()})
            }
            Some(Fill::Picture(p)) => {
                json!({"kind":"picture","assetRef":p.media})
            }
            Some(Fill::Pattern(p)) => {
                json!({"kind":"pattern","preset":p.preset,"foreground":rgba(self.ctx.color(&p.fg,ph)),"background":rgba(self.ctx.color(&p.bg,ph))})
            }
            Some(Fill::Group) => parent.clone(),
            Some(Fill::Background) => {
                let (background, ph) = self.background.clone();
                if matches!(background, Fill::Background | Fill::Group) { json!({"kind":"none"}) } else { self.paint(Some(&background), ph, parent) }
            }
            _ => json!({"kind":"none"}),
        }
    }
    fn walk(&mut self, shapes: &[Shape], frame: &Frame) -> Result<()> {
        let Frame { parent, lineage, locked: parent_locked, hidden: parent_hidden, included: ancestor_included, fill: parent_fill, depth } = frame;
        if *depth > 64 {
            return Err(error("Group nesting exceeds context limit"));
        }
        for shape in shapes {
            let order = self.order;
            self.order = self.order.saturating_add(1);
            let included = self.scope != Scope::Selection || *ancestor_included || self.selected.contains(&shape.id);
            let x = resolve::xfrm(&self.ctx, shape);
            if !x.is_finite() {
                return Err(error("Invalid object geometry"));
            }
            let world = *parent * x.affine();
            let bounds = world.transform_rect_bbox(Rect::new(0., 0., x.w, x.h));
            if !world.as_coeffs().iter().all(|v| v.is_finite()) || ![bounds.x0, bounds.y0, bounds.x1, bounds.y1].iter().all(|v| v.is_finite()) {
                return Err(error("Nonfinite world geometry"));
            }
            let (fill, ph) = resolve::fill(&self.ctx, shape);
            // Resolve ancestor paint for selected descendants, without collecting ancestor assets.
            let paint = self.paint(fill.as_ref(), ph, parent_fill);
            let locked = *parent_locked || shape.locked;
            let hidden = *parent_hidden || shape.hidden;
            if included {
                self.object(
                    shape,
                    *lineage,
                    world,
                    [bounds.x0, bounds.y0, bounds.x1, bounds.y1],
                    Visual { order, fill: paint.clone(), locked, hidden },
                )?;
            }
            if let ShapeKind::Group { children, child } = &shape.kind {
                let transform = *parent * deckcraft_geom::group_child_affine(&x, Rect::new(child.x, child.y, child.x + child.w, child.y + child.h));
                self.walk(children, &Frame { parent: transform, lineage: Some(shape.id), locked, hidden, included, fill: paint, depth: depth + 1 })?;
            }
        }
        Ok(())
    }
    fn object(&mut self, s: &Shape, parent: Option<ShapeId>, world: Affine, bounds: [f64; 4], visual: Visual) -> Result<()> {
        let Visual { order, fill, locked, hidden } = visual;
        if self.objects.len() >= 1000 {
            return Err(error("Too many scoped objects; choose a smaller scope"));
        }
        let mut styles = Vec::new();
        if let Some(body) = &s.text {
            for (pi, paragraph) in body.paragraphs.iter().enumerate() {
                let mut start = 0;
                for run in &paragraph.runs {
                    self.bytes = self.bytes.saturating_add(run.text.len());
                    if self.bytes > MAX_BYTES {
                        return Err(error("Text exceeds context budget"));
                    }
                    let props = resolve::run(&self.ctx, s, paragraph, &run.props);
                    let size = props.size.unwrap_or(18.).clamp(0.5, 4000.);
                    if !size.is_finite() {
                        return Err(error("Invalid text size"));
                    }
                    let end = start + run.text.chars().count();
                    styles.push(RunStyle {
                        paragraph: pi,
                        range: [start, end],
                        font: resolve::font_family(&self.ctx, &props),
                        size,
                        bold: props.bold.unwrap_or(false),
                        italic: props.italic.unwrap_or(false),
                        color: rgba(resolve::text_color(&self.ctx, &props)),
                        align: format!("{:?}", resolve::para(&self.ctx, s, paragraph).align.unwrap_or(deckcraft_model::text::Align::Left))
                            .to_lowercase(),
                    });
                    start = end;
                }
            }
        }
        let text_box = if s.text.is_some() {
            let b = resolve::body(&self.ctx, s);
            let insets = [b.inset_l.unwrap_or(7.2), b.inset_t.unwrap_or(3.6), b.inset_r.unwrap_or(7.2), b.inset_b.unwrap_or(3.6)];
            let rotation = b.rot.unwrap_or(0.);
            if !insets.iter().all(|v| v.is_finite()) || !rotation.is_finite() {
                return Err(error("Invalid text box geometry"));
            }
            Some(TextBoxStyle {
                insets,
                wrap: b.wrap.unwrap_or(true),
                anchor: format!("{:?}", b.anchor.unwrap_or(deckcraft_model::text::Anchor::Top)).to_lowercase(),
                autofit: format!("{:?}", b.autofit.unwrap_or(deckcraft_model::text::AutoFit::None)).to_lowercase(),
                rotation,
                columns: b.columns.unwrap_or(1),
            })
        } else {
            None
        };
        let (line, ph) = resolve::line(&self.ctx, s);
        let stroke_width = line.width.unwrap_or(0.75);
        if !stroke_width.is_finite() {
            return Err(error("Invalid stroke width"));
        }
        let stroke_paint = self.paint(line.fill.as_ref(), ph, &json!({"kind":"none"}));
        let asset_ref = match &s.kind {
            ShapeKind::Picture { fill } => {
                self.assets.insert(fill.media);
                Some(fill.media)
            }
            _ => None,
        };
        // Collect only effective paints actually exposed for an approved object.
        for paint in [&fill, &stroke_paint] {
            if let Some(id) = paint.get("assetRef").and_then(Value::as_u64).and_then(|v| u32::try_from(v).ok()) {
                self.assets.insert(MediaId(id));
            }
        }
        self.objects.push(Object {
            id: s.id,
            parent_id: parent,
            kind: kind(s).into(),
            role: s.ph_type().map(|p| format!("{p:?}")),
            local_transform: resolve::xfrm(&self.ctx, s),
            world_transform: world.as_coeffs(),
            world_bounds: bounds,
            z_order: order,
            locked,
            hidden,
            slot: s.tags.iter().find(|(k, _)| k == "vietslide.slot").map(|(_, v)| v.clone()),
            text: s.text.as_ref().map(|t| t.text()),
            styles,
            text_box,
            fill,
            stroke: json!({"width":stroke_width.max(0.),"paint":stroke_paint}),
            asset_ref,
        });
        Ok(())
    }
}

fn kind(s: &Shape) -> &'static str {
    match s.kind {
        ShapeKind::Shape => "shape",
        ShapeKind::Picture { .. } => "picture",
        ShapeKind::Group { .. } => "group",
        ShapeKind::Connector { .. } => "connector",
        ShapeKind::Table(_) => "table",
        ShapeKind::Chart(_) => "chart",
        ShapeKind::Media(_) => "media",
        ShapeKind::Ink { .. } => "ink",
        _ => "other",
    }
}

pub(super) fn build(st: &DocState, scope: Scope, notes: bool) -> Result<Snapshot> {
    if !st.doc.slide_size.width.is_finite()
        || !st.doc.slide_size.height.is_finite()
        || st.doc.slide_size.width <= 0.
        || st.doc.slide_size.height <= 0.
    {
        return Err(error("Invalid slide dimensions"));
    }
    let mut pages = Vec::new();
    let mut asset_ids = BTreeSet::new();
    for (i, page) in st.doc.slides.iter().enumerate() {
        if scope != Scope::Deck && i != st.selection.slide {
            continue;
        }
        let ctx = Ctx::for_slide(&st.doc, page).ok_or_else(|| error("Slide master unavailable"))?;
        let background_fill = resolve::background(&ctx, Some(page));
        let mut reader = Reader {
            ctx,
            selected: &st.selection.shapes,
            scope,
            objects: Vec::new(),
            assets: BTreeSet::new(),
            bytes: 0,
            order: 0,
            background: background_fill,
        };
        let background = if scope == Scope::Selection {
            None
        } else {
            let (fill, ph) = resolve::background(&reader.ctx, Some(page));
            Some(reader.paint(Some(&fill), ph, &Value::Null))
        };
        if let Some(id) = background.as_ref().and_then(|p| p.get("assetRef")).and_then(Value::as_u64).and_then(|v| u32::try_from(v).ok()) {
            reader.assets.insert(MediaId(id));
        }
        reader.walk(
            &page.shapes,
            &Frame { parent: Affine::IDENTITY, lineage: None, locked: false, hidden: false, included: false, fill: json!({"kind":"none"}), depth: 0 },
        )?;
        if scope == Scope::Selection && reader.objects.is_empty() {
            return Err(error("Selected objects are unavailable"));
        }
        asset_ids.extend(reader.assets);
        pages.push(Page {
            id: page.id,
            layout_id: page.layout.0,
            background,
            objects: reader.objects,
            notes: (notes && scope != Scope::Selection).then(|| page.notes_text()),
        });
    }
    if pages.is_empty() {
        return Err(error("No slides in scope"));
    }
    let mut assets = Vec::new();
    for id in asset_ids {
        let asset = st.doc.media(id).ok_or_else(|| error("Scoped asset is missing"))?;
        assets.push(Asset { id, media_type: asset.content_type.clone(), size_bytes: asset.data.len(), digest: digest(&asset.data) });
    }
    let font_revision = deckcraft_fonts::FontDb::global().user_revision();
    let asset_digest = digest(&serde_json::to_vec(&(&assets, font_revision)).map_err(|e| error(e.to_string()))?);
    Ok(Snapshot {
        version: 2,
        context_id: String::new(),
        uid: st.uid,
        revision: st.revision,
        scope,
        size: [st.doc.slide_size.width, st.doc.slide_size.height],
        slides: pages,
        assets,
        asset_digest,
        font_revision,
        capabilities: capability_data(),
    })
}
