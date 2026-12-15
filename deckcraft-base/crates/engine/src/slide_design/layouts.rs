use super::{Builder, Composition, Fill, PictureFill, Result, ShapeKind, SlotValue};

fn value<'a>(input: &'a Composition, key: &str) -> &'a str {
    match input.slot_values.get(key) {
        Some(SlotValue::Text(s)) => s,
        _ => "",
    }
}

pub(super) fn compose(b: &mut Builder<'_>, input: &Composition) -> Result<()> {
    // Full-page recipes draw their own heading; the rest share the standard header.
    let full_page = match b.recipe {
        "vs.cover" => Some(cover(b, input)),
        "vs.section" => Some(section(b, input)),
        "vs.quote" => Some(quote(b, input)),
        "vs.closing" => Some(closing(b, input)),
        _ => None,
    };
    if let Some(result) = full_page {
        result?;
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
            "vs.agenda" => agenda(b, input)?,
            "vs.big-number" => big_number(b, input)?,
            "vs.timeline" => timeline(b, input)?,
            "vs.grid" => grid(b, input)?,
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
    b.rect("cover-disc", [610., 60., 300., 300.], theme.panel, "ellipse")?;
    b.rect("cover-dot", [790., 290., 130., 130.], theme.accent, "ellipse")?;
    b.rect("cover-spark", [640., 340., 56., 56.], theme.accent2, "ellipse")?;
    b.rect("cover-bar", [60., 128., 64., 6.], theme.accent, "rect")?;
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

/// Column positions and width for two or three items across the content area.
fn spread(count: usize) -> (Vec<f64>, f64) {
    if count == 2 { (vec![60., 495.], 405.) } else { (vec![60., 350., 640.], 260.) }
}
/// How many of the numbered items are filled: the third is optional, so two is the minimum.
fn filled(input: &Composition, keys: [&str; 3]) -> usize {
    if value(input, keys[2]).trim().is_empty() { 2 } else { 3 }
}

fn cards(b: &mut Builder<'_>, input: &Composition) -> Result<()> {
    let t = b.theme;
    let (xs, w) = spread(filled(input, ["card1Title", "card2Title", "card3Title"]));
    for (i, x) in xs.into_iter().enumerate() {
        let key = format!("card{}", i + 1);
        b.rect(&format!("{key}-panel"), [x, 210., w, 244.], t.panel, "roundRect")?;
        b.rect(&format!("{key}-marker"), [x + 20., 230., 22., 22.], if i == 1 { t.accent2 } else { t.accent }, "ellipse")?;
        b.text(&format!("{key}Title"), value(input, &format!("{key}Title")), [x + 20., 264., w - 40., 63.], 23., true, t.ink)?;
        b.text(&key, value(input, &key), [x + 20., 339., w - 40., 95.], 20., false, t.ink)?;
    }
    Ok(())
}

fn flow(b: &mut Builder<'_>, input: &Composition) -> Result<()> {
    let t = b.theme;
    let count = filled(input, ["step1", "step2", "step3"]);
    let xs: &[f64] = if count == 2 { &[60., 510.] } else { &[60., 360., 660.] };
    for (i, &x) in xs.iter().enumerate() {
        let key = format!("step{}", i + 1);
        b.rect(&format!("{key}-badge"), [x, 206., 42., 38.], t.panel, "roundRect")?;
        b.text(&format!("{key}-number"), &(i + 1).to_string(), [x + 10., 211., 30., 30.], 20., true, t.accent)?;
        b.text(&key, value(input, &key), [x, 275., 230., 70.], 24., true, t.ink)?;
        b.text(&format!("{key}Body"), value(input, &format!("{key}Body")), [x, 363., 230., 90.], 20., false, t.muted)?;
        if i + 1 < count {
            b.rect(&format!("{key}-arrow"), [x + if count == 2 { 330. } else { 250. }, 283., 28., 22.], t.accent, "chevron")?;
        }
    }
    Ok(())
}

fn stats(b: &mut Builder<'_>, input: &Composition) -> Result<()> {
    let t = b.theme;
    let (xs, w) = spread(filled(input, ["value1", "value2", "value3"]));
    for (i, x) in xs.into_iter().enumerate() {
        let n = i + 1;
        b.rect(&format!("stat{n}-panel"), [x, 210., w, 244.], t.panel, "roundRect")?;
        b.text(&format!("value{n}"), value(input, &format!("value{n}")), [x + 20., 247., w - 40., 80.], 48., true, t.accent)?;
        b.text(&format!("label{n}"), value(input, &format!("label{n}")), [x + 20., 352., w - 40., 70.], 21., false, t.ink)?;
    }
    Ok(())
}

fn section(b: &mut Builder<'_>, input: &Composition) -> Result<()> {
    let t = b.theme;
    b.rect("section-band", [0., 0., 22., 540.], t.accent, "rect")?;
    b.rect("section-disc", [660., 70., 240., 240.], t.panel, "ellipse")?;
    b.rect("section-dot", [830., 250., 80., 80.], t.accent2, "ellipse")?;
    b.text("number", value(input, "number"), [80., 120., 400., 110.], 88., true, t.accent)?;
    b.text("title", value(input, "title"), [80., 250., 560., 130.], 44., true, t.ink)?;
    b.text("subtitle", value(input, "subtitle"), [80., 392., 560., 80.], 22., false, t.muted)
}

fn agenda(b: &mut Builder<'_>, input: &Composition) -> Result<()> {
    let t = b.theme;
    let items: Vec<(usize, &str)> = (1..=6).map(|n| (n, value(input, &format!("item{n}")))).filter(|(_, v)| !v.trim().is_empty()).collect();
    // Up to three rows fill one column; more use a second column.
    let rows = items.len().min(3);
    for (i, (n, text)) in items.into_iter().enumerate() {
        let (x, y) = (if i < rows { 60. } else { 495. }, 205. + (i % rows) as f64 * 88.);
        b.rect(&format!("item{n}-badge"), [x, y, 52., 52.], t.accent, "roundRect")?;
        b.text(&format!("item{n}-number"), &format!("{n:02}"), [x + 11., y + 13., 34., 28.], 20., true, t.background)?;
        b.text(&format!("item{n}"), text, [x + 72., y + 12., 340., 66.], 22., false, t.ink)?;
    }
    Ok(())
}

fn quote(b: &mut Builder<'_>, input: &Composition) -> Result<()> {
    let t = b.theme;
    b.rect("quote-disc", [790., 360., 120., 120.], t.panel, "ellipse")?;
    b.text("quote-mark", "\u{201C}", [60., 26., 120., 150.], 118., true, t.accent)?;
    b.text("quote", value(input, "quote"), [120., 150., 740., 230.], 30., false, t.ink)?;
    b.rect("quote-rule", [120., 398., 56., 4.], t.accent2, "rect")?;
    b.text("author", value(input, "author"), [120., 416., 620., 32.], 20., true, t.ink)?;
    b.text("role", value(input, "role"), [120., 450., 620., 28.], 16., false, t.muted)
}

fn big_number(b: &mut Builder<'_>, input: &Composition) -> Result<()> {
    let t = b.theme;
    b.rect("number-disc", [60., 196., 22., 22.], t.accent2, "ellipse")?;
    b.text("value", value(input, "value"), [60., 210., 430., 150.], 110., true, t.accent)?;
    b.text("label", value(input, "label"), [60., 372., 420., 80.], 22., true, t.ink)?;
    if !value(input, "body").trim().is_empty() {
        b.rect("body-panel", [520., 196., 380., 262.], t.panel, "roundRect")?;
        b.text("body", value(input, "body"), [546., 222., 330., 214.], 20., false, t.ink)?;
    }
    Ok(())
}

fn timeline(b: &mut Builder<'_>, input: &Composition) -> Result<()> {
    let t = b.theme;
    let marks: Vec<usize> = (1..=4).filter(|n| !value(input, &format!("m{n}")).trim().is_empty()).collect();
    let step = 840. / marks.len().max(1) as f64;
    b.rect("timeline-line", [60., 306., 840., 4.], t.panel, "rect")?;
    for (i, n) in marks.into_iter().enumerate() {
        let x = 60. + i as f64 * step;
        b.rect(&format!("m{n}-dot"), [x, 296., 24., 24.], if i % 2 == 1 { t.accent2 } else { t.accent }, "ellipse")?;
        b.text(&format!("m{n}"), value(input, &format!("m{n}")), [x, 222., step - 24., 64.], 22., true, t.ink)?;
        b.text(&format!("m{n}Body"), value(input, &format!("m{n}Body")), [x, 338., step - 24., 120.], 18., false, t.muted)?;
    }
    Ok(())
}

fn grid(b: &mut Builder<'_>, input: &Composition) -> Result<()> {
    let t = b.theme;
    for (i, (x, y)) in [(60., 194.), (495., 194.), (60., 336.), (495., 336.)].into_iter().enumerate() {
        let n = i + 1;
        b.rect(&format!("item{n}-panel"), [x, y, 405., 128.], t.panel, "roundRect")?;
        b.rect(&format!("item{n}-marker"), [x + 22., y + 24., 14., 14.], if n % 3 == 1 { t.accent } else { t.accent2 }, "ellipse")?;
        b.text(&format!("item{n}Title"), value(input, &format!("item{n}Title")), [x + 48., y + 16., 335., 32.], 22., true, t.ink)?;
        b.text(&format!("item{n}"), value(input, &format!("item{n}")), [x + 48., y + 56., 335., 60.], 18., false, t.ink)?;
    }
    Ok(())
}

fn closing(b: &mut Builder<'_>, input: &Composition) -> Result<()> {
    let t = b.theme;
    b.rect("closing-disc", [620., 150., 300., 300.], t.panel, "ellipse")?;
    b.rect("closing-dot", [580., 380., 90., 90.], t.accent2, "ellipse")?;
    b.rect("closing-sun", [800., 90., 110., 110.], t.accent, "ellipse")?;
    b.rect("closing-bar", [60., 150., 64., 6.], t.accent, "rect")?;
    b.text("title", value(input, "title"), [60., 176., 540., 140.], 54., true, t.ink)?;
    b.text("subtitle", value(input, "subtitle"), [60., 326., 500., 80.], 22., false, t.muted)?;
    b.text("contact", value(input, "contact"), [60., 420., 500., 40.], 18., true, t.accent)
}
