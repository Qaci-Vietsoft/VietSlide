//! Chart Options: the selected chart's type, title, legend, labels, gridlines and colours.
use craft::i18n::Word;
use craft::ui::contract::Bind;
use craft::ui::dialog::DialogHost;
use craft::ui::patterns::form_dialogs::{DialogFields, HostedParamDialog, Param, ParamDialog, ParamKind, ParamLayout, ParamResult};
use craft::ui::runtime::env::Label;
use deckcraft_model::ShapeKind;
use deckcraft_model::chart::ChartType;
use serde_json::{Value, json};

use crate::SlideApp;

/// What the dialog shows for a chart; also what [`finish`] compares the fields with, so only a
/// setting the user changed is sent (the palette of an imported chart stays as it is).
struct Shown {
    kind: String,
    title: String,
    legend: String,
    labels: bool,
    gridlines: bool,
    palette: &'static str,
}

fn selected(app: &SlideApp) -> Option<(u32, Shown)> {
    let shape = app.session.active()?.selected_shapes().into_iter().find(|shape| matches!(shape.kind, ShapeKind::Chart(_)))?;
    let ShapeKind::Chart(chart) = &shape.kind else { return None };
    let shown = Shown {
        kind: format!("{:?}", chart.kind),
        title: chart.title.clone().unwrap_or_default(),
        legend: chart.legend.clone().unwrap_or_else(|| "none".into()),
        labels: chart.data_labels,
        gridlines: chart.gridlines,
        palette: if chart.palette.starts_with("monochrome") { "monochrome1" } else { "colorful1" },
    };
    Some((shape.id.0, shown))
}

fn options(values: &[(&str, &'static str)]) -> Vec<(String, Label)> {
    values.iter().map(|(key, label)| ((*key).to_owned(), crate::i18n::t(label).into())).collect()
}

pub(crate) fn open(app: &SlideApp, ctx: &egui::Context, _params: &Value) -> HostedParamDialog {
    let shown = selected(app);
    // The rows are built on each pass, so their translated labels follow a language switch.
    HostedParamDialog::new(ctx, "chartOptions", DialogFields::new(), move |fields| {
        let rows = match &shown {
            None => vec![Param::read_only_text("note", "", Word::plain(tl!("Select a chart first."))).full_width()],
            Some((id, shown)) => rows(*id, shown),
        };
        ParamDialog::new("chartOptions", Word::plain(tl!("Chart Options")), rows)
            .values(Bind::bound(fields))
            .layout(ParamLayout::Document)
            .caption_column(true)
    })
}

fn rows(id: u32, shown: &Shown) -> Vec<Param> {
    let mut kinds: Vec<(String, Label)> =
        ChartType::MAIN.iter().chain(&ChartType::OFFICE_2016).map(|kind| (format!("{kind:?}"), crate::i18n::t(kind.label()).into())).collect();
    if !kinds.iter().any(|(key, _)| *key == shown.kind) {
        kinds.insert(0, (shown.kind.clone(), shown.kind.clone().into()));
    }
    let legend = [("none", "None"), ("r", "Right"), ("b", "Bottom"), ("t", "Top"), ("l", "Left")];
    let mut legend = options(&legend);
    if !legend.iter().any(|(key, _)| *key == shown.legend) {
        legend.push((shown.legend.clone(), shown.legend.clone().into()));
    }
    let colors = options(&[("colorful1", "Theme colours"), ("monochrome1", "Shades of one colour")]);
    vec![
        Param::new("id", "", ParamKind::int(None, None, i64::from(id))).shown(false),
        Param::new("kind", tl!("Chart type:"), ParamKind::choice(kinds, Some(shown.kind.clone()))),
        Param::new("title", tl!("Chart title:"), ParamKind::text(shown.title.clone())),
        Param::new("legend", tl!("Legend:"), ParamKind::choice(legend, Some(shown.legend.clone()))),
        Param::new("palette", tl!("Colours:"), ParamKind::choice(colors, Some(shown.palette.into()))),
        Param::new("labels", tl!("Show values on the chart"), ParamKind::bool(shown.labels)),
        Param::new("gridlines", tl!("Gridlines"), ParamKind::bool(shown.gridlines)),
    ]
}

pub(crate) fn finish(app: &mut SlideApp, result: &ParamResult, _host: &mut DialogHost) -> Result<(), String> {
    let fields = &result.fields;
    let Some((id, shown)) = selected(app).filter(|(id, _)| fields.int("id") == Some(i64::from(*id))) else { return Ok(()) };
    if let Some(kind) = fields.text("kind").filter(|kind| *kind != shown.kind) {
        app.run("chart.type", json!({"id": id, "type": kind}))?;
    }
    let mut changed = serde_json::Map::new();
    if let Some(title) = fields.text("title").map(str::trim).filter(|title| *title != shown.title) {
        changed.insert("title".into(), if title.is_empty() { Value::Null } else { title.into() });
    }
    if let Some(legend) = fields.text("legend").filter(|legend| *legend != shown.legend) {
        changed.insert("legend".into(), if legend == "none" { Value::Null } else { legend.into() });
    }
    if let Some(palette) = fields.text("palette").filter(|palette| *palette != shown.palette) {
        changed.insert("palette".into(), palette.into());
    }
    if let Some(labels) = fields.bool("labels").filter(|on| *on != shown.labels) {
        changed.insert("dataLabels".into(), labels.into());
    }
    if let Some(gridlines) = fields.bool("gridlines").filter(|on| *on != shown.gridlines) {
        changed.insert("gridlines".into(), gridlines.into());
    }
    if !changed.is_empty() {
        changed.insert("id".into(), id.into());
        app.run("chart.options", Value::Object(changed))?;
    }
    Ok(())
}
