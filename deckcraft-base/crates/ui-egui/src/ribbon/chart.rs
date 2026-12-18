use super::arrange::arrange_group;
use super::insert::chart_menu_types;
use super::{Icon, SlideApp, json};
use craft::menu::ribbon::{RibbonGroup, RibbonRow};
use craft::ui::buttons::{Arrangement, Button};
use craft::ui::contract::{Props as _, Show as _, ShowContainer as _, Trigger};
use craft::ui::controls::disclosure::DisclosureGlyph;
use craft::ui::display::Divider;
use craft::ui::menu::{Menu, MenuItem};
use craft::ui::runtime::commands::CommandRef;

/// Opens the chart's editing and arrangement groups.
pub(crate) fn chart_design(app: &mut SlideApp, row: &mut RibbonRow<'_>) {
    row.group(RibbonGroup::new("chart.design", tl!("Chart"), Icon::ChangeChartType.id().into()), |ui| {
        let opener = Button::new(tl!("Change Chart Type"))
            .icon(Icon::ChangeChartType.id())
            .arrangement(Arrangement::Stacked)
            .trailing_icon(DisclosureGlyph::menu_button())
            .show(ui);
        Menu::new(tl!("Change Chart Type")).opened_by(&opener.response, Trigger::Click).show(ui, |ui, cx| {
            let id = app.session.active().and_then(|d| d.selection.shapes.first().copied());
            for kind in chart_menu_types() {
                let Some(kind) = kind else {
                    Divider::horizontal().show(ui);
                    continue;
                };
                let mut params = json!({"type": format!("{kind:?}")});
                if let Some(id) = id {
                    params["id"] = json!(id.0);
                }
                if MenuItem::command(CommandRef::with_params("chart.type", params)).label(kind.label()).show(ui).ran {
                    cx.request_close();
                }
            }
        });
        Button::command(CommandRef::with_params("app.dialog", json!({"id": "chartData"})))
            .icon(Icon::EditData.id())
            .label(tl!("Edit Data"))
            .arrangement(Arrangement::Stacked)
            .show(ui);
        if Button::new(crate::i18n::t_flat(tl!("Paste from Spreadsheet"))).icon(Icon::Paste.id()).arrangement(Arrangement::Stacked).show(ui).clicked()
        {
            match craft::ui::runtime::commands::ClipboardHandle::of(ui.ctx()).read_text() {
                Ok(Some(tsv)) if !tsv.trim().is_empty() => {
                    let mut params = json!({"tsv": tsv});
                    if let Some(id) = app.session.active().and_then(|d| d.selection.shapes.first().copied()) {
                        params["id"] = json!(id.0);
                    }
                    match app.run("chart.pasteTsv", params) {
                        Ok(_) => app.set_status(tl!("Pasted the spreadsheet data into the chart.")),
                        Err(e) => app.set_status(crate::i18n::fmt(tl!("Couldn't paste the chart data: {reason}"), &[("reason", &e.to_string())])),
                    }
                }
                Ok(_) => app.set_status(tl!("The clipboard is empty. Copy cells from a spreadsheet first.")),
                Err(e) => app.set_status(crate::i18n::fmt(tl!("Couldn't read the clipboard: {reason}"), &[("reason", &e.to_string())])),
            }
        }
    });
    arrange_group(app, row);
}
