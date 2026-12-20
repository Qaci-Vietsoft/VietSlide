use std::sync::Arc;

use craft::font_manager::picker::{FontPicker, HostFontGroup};
use craft::ui::buttons::Button;
use craft::ui::contract::{Bind, Entry, Props as _, Show as _};
use craft::ui::dialog::DialogHost;
use craft::ui::display::Text;
use craft::ui::fonts::FontRef;
use craft::ui::patterns::form_dialogs::{DialogFields, FieldValue, HostedParamDialog, Param, ParamDialog, ParamKind, ParamLayout, ParamResult};
use craft::ui::primitives::DocRun;
use craft::ui::runtime::env::UnitKind;
use craft::ui::style::DataColor;
use craft::ui::text::{NumberField, NumberPick};
use serde_json::{Value, json};

use crate::SlideApp;

/// The colour box's text for the engine's colour value: a scheme, preset or system name, or an RGB string.
fn color_label(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        Value::Object(object) => {
            ["scheme", "rgb", "preset", "last"].iter().find_map(|key| object.get(*key)).and_then(Value::as_str).unwrap_or("").to_owned()
        }
        _ => String::new(),
    }
}

/// The sizes the sample shows at: small enough to fit the form, large enough to read.
const SAMPLE_PT: std::ops::RangeInclusive<f32> = 12.0..=28.0;

/// Opens the font form over the engine's resolved selection formatting.
pub(crate) fn open(app: &SlideApp, ctx: &egui::Context, params: &Value) -> HostedParamDialog {
    let mut fields = DialogFields::new();
    fields.set("family", params["family"].as_str().unwrap_or(""));
    fields.set("size", params["size"].as_f64().unwrap_or(18.0));
    fields.set("spacing", params["spacing"].as_f64().unwrap_or(0.0));
    for key in ["bold", "italic"] {
        fields.set(key, params[key].as_bool().unwrap_or(false));
    }
    for key in ["underline", "strike", "baseline", "caps"] {
        fields.set(key, params[key].as_str().unwrap_or("none"));
    }
    let color = params.get("color").cloned().unwrap_or(Value::Null);
    fields.set("color", color_label(&color));
    fields.set("colorWas", FieldValue::Json(color));
    let theme_rows = Arc::new(crate::ribbon::fonts::theme_font_rows(app));
    HostedParamDialog::new(ctx, "font", fields, move |fields| {
        let theme_rows = Arc::clone(&theme_rows);
        let mut rows = vec![
            Param::custom("addFonts", "", |ui, _, custom| {
                let output = Button::new(tl!("Add Fonts…"))
                    .enabled(cfg!(not(target_arch = "wasm32")) && craft::host::Host::of(ui).files().can_pick())
                    .show(ui);
                if craft::ui::contract::clicked(&output) {
                    custom.request_action("addFonts");
                }
                output.response
            }),
            Param::custom("family", tl!("Font"), move |ui, fields, custom| {
                let mut family = fields.text("family").unwrap_or_default().to_owned();
                let groups = [HostFontGroup::new(None, theme_rows.as_slice())];
                let output = FontPicker::new("Font", Bind::bound(&mut family), crate::ribbon::fonts::catalog()).host(&groups).show(ui);
                if let Some(picked) = output.host_picked {
                    family = picked;
                }
                custom.gesture(&output.edit.events);
                custom.unparsed(output.edit.unparsed);
                if fields.text("family") != Some(family.as_str()) {
                    fields.set("family", family);
                }
                output.edit.response
            }),
            Param::number("size", tl!("Size"), 18.0, 1.0, 2).unit(UnitKind::Points),
            Param::new("bold", tl!("Bold"), ParamKind::bool(false)),
            Param::new("italic", tl!("Italic"), ParamKind::bool(false)),
        ];
        for (key, label, options) in [
            (
                "underline",
                "Underline",
                &[
                    ("none", "None"),
                    ("sng", "Single"),
                    ("dbl", "Double"),
                    ("heavy", "Heavy"),
                    ("dotted", "Dotted"),
                    ("dash", "Dash"),
                    ("wavy", "Wavy"),
                ][..],
            ),
            ("strike", "Strikethrough", &[("none", "None"), ("sng", "Single"), ("dbl", "Double")][..]),
            ("baseline", "Baseline", &[("none", "None"), ("super", "Superscript"), ("sub", "Subscript")][..]),
            ("caps", "Caps", &[("none", "None"), ("small", "Small caps"), ("all", "All caps")][..]),
        ] {
            rows.push(Param::new(
                key,
                crate::i18n::t(label),
                ParamKind::choice(options.iter().map(|(id, name)| ((*id).into(), crate::i18n::t(name).into())).collect(), Some("none".into())),
            ));
        }
        rows.push(Param::new("color", tl!("Color"), ParamKind::text("")));
        rows.push(Param::custom("spacing", tl!("Spacing"), |ui, fields, custom| {
            let presets = [
                Entry::new(NumberPick::Number(-3.0), "Very tight"),
                Entry::new(NumberPick::Number(-1.5), "Tight"),
                Entry::new(NumberPick::Number(0.0), "Normal"),
                Entry::new(NumberPick::Number(3.0), "Loose"),
                Entry::new(NumberPick::Number(6.0), "Very loose"),
            ];
            let mut spacing = fields.number("spacing");
            let output = NumberField::new("Spacing", Bind::bound(&mut spacing)).unit_kind(UnitKind::Points).presets(&presets).show(ui);
            custom.gesture(&output.edit.events);
            custom.unparsed(output.edit.unparsed || spacing.is_none());
            if spacing != fields.number("spacing") {
                if let Some(spacing) = spacing {
                    fields.set("spacing", spacing);
                } else {
                    fields.remove("spacing");
                }
            }
            output.edit.response
        }));
        // PLAN: plan error: no hidden Json row kind in Param; the hidden custom row needs a response without a raw egui allocation
        rows.push(Param::custom("colorWas", "", |ui, _, _| ui.allocate_response(egui::Vec2::ZERO, egui::Sense::hover())).shown(false));
        let ready = !fields.text("family").unwrap_or_default().trim().is_empty();
        ParamDialog::new("font", tl!("Font"), rows)
            .layout(ParamLayout::Document)
            .caption_column(true)
            .ok_enabled(ready)
            .ok_reason("Choose a font".into())
            .below(|ui, fields| {
                let size = fields.number("size").unwrap_or(18.0).clamp(*SAMPLE_PT.start() as f64, *SAMPLE_PT.end() as f64) as f32;
                // PLAN: plan error: DocRun takes a data colour and the framework offers no text ink for a document-size run
                let mut sample = DocRun::new(tl!("AaBbCcDd"), FontRef::proportional(), size, DataColor::new(ui.visuals().text_color()));
                if fields.bool("bold").unwrap_or(false) {
                    sample = sample.bold();
                }
                if fields.bool("italic").unwrap_or(false) {
                    sample = sample.italic();
                }
                if fields.text("underline").unwrap_or("none") != "none" {
                    sample = sample.underline();
                }
                if fields.text("strike").unwrap_or("none") != "none" {
                    sample = sample.strikethrough();
                }
                Text::spans(&[sample]).show(ui);
            })
            .values(Bind::bound(fields))
    })
}

/// The picker remains asynchronous; cancelling it keeps the current formatting draft intact.
pub(crate) fn each_pass(app: &mut SlideApp, _: &egui::Context, dialog: &mut HostedParamDialog) {
    use craft::host::{PickRequest, Picked};
    use craft::ui::runtime::env::Label;
    for action in dialog.take_actions() {
        if action == "addFonts" && app.dialogs.font_pick.is_none() {
            app.dialogs.font_pick = Some(app.host.files().pick(PickRequest::open_many("font").filter("Fonts", &["ttf", "otf"])));
        }
    }
    let Some(answer) = app.dialogs.font_pick.and_then(|id| app.host.files().take_answer(id)) else { return };
    app.dialogs.font_pick = None;
    let mut notes = Vec::new();
    match answer {
        Picked::Paths(paths) => {
            if paths.len() > 128 {
                notes.push(Label::from(tl!("Only the first 128 font files were processed")));
            }
            for path in paths.into_iter().take(128) {
                match app.run("font.import", json!({"path": path.to_string_lossy()})) {
                    Ok(result) => {
                        if let Some(family) = result["family"].as_str() {
                            dialog.set_field("family", FieldValue::Text(family.into()));
                            let message = if result["addedFaces"].as_u64() == Some(0) {
                                tl!("Font already available; saved for future sessions")
                            } else {
                                tl!("Font added")
                            };
                            notes.push(Label::from(format!("{message}: {family}")));
                        }
                    }
                    Err(error) => notes.push(Label::from(error)),
                }
            }
        }
        Picked::Cancelled => return,
        Picked::Failed(error) | Picked::Unavailable(error) => notes.push(Label::from(error)),
        _ => notes.push(Label::from(tl!("Choose local TTF or OTF files"))),
    }
    dialog.set_notes(notes);
}

/// Applies every font field as one formatting command, preserving an unchanged colour's source.
pub(crate) fn finish(app: &mut SlideApp, result: &ParamResult, _host: &mut DialogHost) -> Result<(), String> {
    let fields = &result.fields;
    let mut params = json!({
        "family": fields.text("family").unwrap_or_default().trim(),
        "size": fields.number("size"),
        "bold": fields.bool("bold").unwrap_or(false),
        "italic": fields.bool("italic").unwrap_or(false),
        "underline": fields.text("underline").unwrap_or("none"),
        "strike": fields.text("strike").unwrap_or("none"),
        "baseline": fields.text("baseline").unwrap_or("none"),
        "caps": fields.text("caps").unwrap_or("none"),
        "spacing": fields.number("spacing"),
    });
    let color = fields.text("color").unwrap_or_default();
    let original = match fields.get("colorWas") {
        Some(FieldValue::Json(value)) => value,
        _ => &Value::Null,
    };
    // An untouched Color field sends no `color`, so the text keeps its color reference as stored.
    if color != color_label(original) && !color.trim().is_empty() {
        params["color"] = json!(color.trim());
    }
    app.run("format.fontDialog", params).map(|_| ())
}
