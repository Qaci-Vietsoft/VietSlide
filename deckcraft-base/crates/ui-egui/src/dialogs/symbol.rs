use craft::ui::contract::Bind;
use craft::ui::dialog::DialogHost;
use craft::ui::patterns::form_dialogs::{DialogFields, HostedParamDialog, Param, ParamDialog, ParamLayout, ParamResult};
use craft::ui::pickers::{IconPicker, IconPickerGroup, IconPickerGroups, IconPickerItem, IconPickerSearch};
use egui::Context;
use serde_json::{Value, json};

use crate::SlideApp;

/// Opens a modeless symbol palette that inserts at the text caret.
pub(crate) fn open(_app: &SlideApp, ctx: &Context, _params: &Value) -> HostedParamDialog {
    let groups: Vec<_> = [
        (tl!("Punctuation"), "–—‘’“”…•·§¶†‡‰′″‹›«»¡¿"),
        (tl!("Currency"), "$€£¥¢₹₩₽₺₿₫"),
        (tl!("Math"), "±×÷≠≈≤≥∞√∑∏∫∂∆∇∈∉∩∪⊂⊃∀∃¬∧∨⇒⇔°′"),
        (tl!("Greek"), "αβγδεζηθικλμνξοπρστυφχψωΓΔΘΛΞΠΣΦΨΩ"),
        (tl!("Arrows"), "←↑→↓↔↕⇐⇑⇒⇓↖↗↘↙⟵⟶"),
        (tl!("Geometric Shapes"), "■□▪▫▲△▶▷▼▽◀◁◆◇○●◎★☆✓✔✗✘♠♣♥♦"),
    ]
    .into_iter()
    .map(|(name, characters)| {
        IconPickerGroup::new(
            name,
            characters
                .chars()
                .map(|character| {
                    let glyph = character.to_string();
                    IconPickerItem::new(glyph.clone(), glyph.clone()).glyph(glyph)
                })
                .collect(),
        )
    })
    .collect();
    HostedParamDialog::new(ctx, "symbol", DialogFields::new(), move |fields| {
        let groups = groups.clone();
        let params = vec![
            Param::custom("instructions", "", |ui, _, _| {
                ui.set_max_width(380.0);
                ui.add(egui::Label::new(tl!("Click a symbol to insert it at the insertion point.")).wrap())
            })
            .full_width(),
            Param::custom("symbol", "", move |ui, _, cx| {
                let mut picked = None;
                let resp = egui::ScrollArea::vertical()
                    .id_salt("vietslide-symbol-scroll")
                    .max_height(300.0)
                    .show(ui, |ui| {
                        let out = IconPicker::new("Symbols", Bind::given(None::<String>), &groups)
                            .group_display(IconPickerGroups::Headings)
                            .natural_height(true)
                            .search(IconPickerSearch::None)
                            .columns(10)
                            .show(ui);
                        picked = out.picked;
                        out.response
                    })
                    .inner;
                if let Some(symbol) = picked {
                    cx.request_action(symbol);
                }
                resp
            })
            .full_width(),
        ];
        ParamDialog::new("symbol", tl!("Symbol"), params)
            .layout(ParamLayout::Document)
            .caption_column(false)
            .close_unchanged(true)
            .values(Bind::bound(fields))
    })
    .modeless()
}

/// Completes the palette's Close action without editing text.
pub(crate) fn finish(_app: &mut SlideApp, _result: &ParamResult, _host: &mut DialogHost) -> Result<(), String> {
    Ok(())
}

/// Inserts a symbol requested by the palette at the text caret.
pub(crate) fn action(app: &mut SlideApp, id: &str) -> Result<(), String> {
    if app.session.active().is_some_and(|state| {
        state.selection.text.is_none() && state.selection.shapes.first().and_then(|id| state.shape(*id)).is_some_and(|shape| shape.text.is_some())
    }) {
        app.run("text.edit", json!({}))?;
    }
    app.run("insert.symbol", json!({"text": id})).map(|_| ())
}
