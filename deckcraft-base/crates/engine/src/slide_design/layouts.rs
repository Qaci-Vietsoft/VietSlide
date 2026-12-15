use super::{Builder, Composition, Fill, PictureFill, Result, ShapeKind, SlotValue};

fn value<'a>(input: &'a Composition, key: &str) -> &'a str {
    match input.slot_values.get(key) {
        Some(SlotValue::Text(s)) => s,
        _ => "",
    }
}

pub(super) fn compose(b: &mut Builder<'_>, input: &Composition) -> Result<()> {
    if b.recipe == "vs.cover" {
        cover(b, input)?;
    } else {
        header(b, input)?;
        match b.recipe {
            "vs.compare" => columns(b, input, true)?,
            "vs.two-column" => columns(b, input, false)?,
            "vs.image-text" => image_text(b, input)?,
            "vs.title-body" => b.text("body", value(input, "body"), [60., 202., 820., 255.], 24., false, b.theme.ink)?,
            "vs.cards" => cards(b, input)?,
            "vs.flow" => flow(b, input)?,
            "vs.stats" => stats(b, input)?,
            _ => return Err(super::fail("No native builder for recipe")),
        }
    }
    b.rect("footer-rule", [60., 490., 840., 1.], b.theme.panel, "rect")?;
    b.text("footer", value(input, "footer"), [60., 504., 800., 20.], 11., false, b.theme.muted)
}

fn header(b: &mut Builder<'_>, input: &Composition) -> Result<()> {
    b.rect("accent-rule", [60., 56., 42., 5.], b.theme.accent, "rect")?;
    b.text("eyebrow", value(input, "eyebrow"), [118., 49., 740., 24.], 13., true, b.theme.accent)?;
    b.text("title", value(input, "title"), [60., 92., 840., 86.], 36., true, b.theme.ink)
}

fn cover(b: &mut Builder<'_>, input: &Composition) -> Result<()> {
    let theme = b.theme;
    b.rect("cover-panel", [658., 70., 242., 362.], theme.panel, "roundRect")?;
    b.rect("cover-accent", [634., 130., 18., 210.], theme.accent, "rect")?;
    for (i, (x, y, w)) in [(696., 112., 132.), (696., 192., 162.), (696., 272., 104.)].into_iter().enumerate() {
        b.rect(&format!("cover-mark-{i}"), [x, y, w, 38.], if i == 1 { theme.accent } else { theme.background }, "roundRect")?;
    }
    b.text("eyebrow", value(input, "eyebrow"), [60., 72., 550., 30.], 14., true, theme.accent)?;
    b.text("title", value(input, "title"), [60., 140., 548., 170.], 48., true, theme.ink)?;
    b.text("subtitle", value(input, "subtitle"), [60., 326., 535., 108.], 23., false, theme.muted)
}

fn columns(b: &mut Builder<'_>, input: &Composition, panels: bool) -> Result<()> {
    let theme = b.theme;
    if !panels {
        b.rect("column-rule", [473., 206., 1., 240.], theme.panel, "rect")?;
    }
    for (key, head, x) in [("left", "leftTitle", 60.), ("right", "rightTitle", 495.)] {
        if panels {
            b.rect(&format!("{key}-panel"), [x, 200., 405., 254.], theme.panel, "roundRect")?;
        }
        b.rect(&format!("{key}-edge"), [x + 22., 222., 36., 4.], theme.accent, "rect")?;
        b.text(head, value(input, head), [x + 22., 241., 360., 34.], 22., true, theme.ink)?;
        b.text(key, value(input, key), [x + 22., 296., 360., 136.], 21., false, theme.ink)?;
    }
    Ok(())
}

fn image_text(b: &mut Builder<'_>, input: &Composition) -> Result<()> {
    let theme = b.theme;
    b.text("body", value(input, "body"), [60., 200., 385., 248.], 22., false, theme.ink)?;
    if let Some(SlotValue::Image(image)) = input.slot_values.get("image") {
        let mut shape = b.shape("image", [500., 190., 400., 264.], Fill::None, "rect")?;
        shape.kind = ShapeKind::Picture { fill: PictureFill { media: image.asset_ref, ..Default::default() } };
        shape.descr = "Image supplied for this slide".into();
        b.shapes.push(shape);
    } else {
        b.rect("image-placeholder", [500., 190., 400., 264.], theme.panel, "roundRect")?;
        b.text("image-hint", "Chọn ảnh cho vùng này", [535., 290., 330., 44.], 18., false, theme.muted)?;
    }
    b.text("caption", value(input, "caption"), [500., 463., 400., 24.], 12., false, theme.muted)
}

fn cards(b: &mut Builder<'_>, input: &Composition) -> Result<()> {
    let t = b.theme;
    for (i, x) in [60., 350., 640.].into_iter().enumerate() {
        let key = format!("card{}", i + 1);
        b.rect(&format!("{key}-panel"), [x, 210., 260., 244.], t.panel, "roundRect")?;
        b.rect(&format!("{key}-marker"), [x + 20., 232., 32., 5.], t.accent, "rect")?;
        b.text(&format!("{key}Title"), value(input, &format!("{key}Title")), [x + 20., 259., 220., 63.], 23., true, t.ink)?;
        b.text(&key, value(input, &key), [x + 20., 339., 220., 95.], 20., false, t.ink)?;
    }
    Ok(())
}

fn flow(b: &mut Builder<'_>, input: &Composition) -> Result<()> {
    let t = b.theme;
    for (i, x) in [60., 360., 660.].into_iter().enumerate() {
        let key = format!("step{}", i + 1);
        b.rect(&format!("{key}-badge"), [x, 206., 42., 38.], t.panel, "roundRect")?;
        b.text(&format!("{key}-number"), &(i + 1).to_string(), [x + 10., 211., 30., 30.], 20., true, t.accent)?;
        b.text(&key, value(input, &key), [x, 275., 230., 70.], 24., true, t.ink)?;
        b.text(&format!("{key}Body"), value(input, &format!("{key}Body")), [x, 363., 230., 90.], 20., false, t.muted)?;
        if i < 2 {
            b.rect(&format!("{key}-arrow"), [x + 250., 283., 28., 22.], t.accent, "chevron")?;
        }
    }
    Ok(())
}

fn stats(b: &mut Builder<'_>, input: &Composition) -> Result<()> {
    let t = b.theme;
    for (i, x) in [60., 350., 640.].into_iter().enumerate() {
        let n = i + 1;
        b.rect(&format!("stat{n}-panel"), [x, 210., 260., 244.], t.panel, "roundRect")?;
        b.text(&format!("value{n}"), value(input, &format!("value{n}")), [x + 20., 247., 220., 80.], 48., true, t.accent)?;
        b.text(&format!("label{n}"), value(input, &format!("label{n}")), [x + 20., 352., 220., 70.], 21., false, t.ink)?;
    }
    Ok(())
}
