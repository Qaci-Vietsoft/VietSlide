use crate::SlideApp;
use craft::ui::{
    contract::Bind,
    dialog::DialogHost,
    patterns::form_dialogs::{DialogFields, HostedParamDialog, Param, ParamDialog, ParamKind, ParamLayout, ParamResult},
};
use egui::Context;
use serde_json::{Value, json};

pub(crate) fn fonts(_: &SlideApp, ctx: &Context, _: &Value) -> HostedParamDialog {
    HostedParamDialog::new(ctx, "embedFonts", DialogFields::new(), move |fields| {
        let notice = Param::custom("notice", "", |ui, _, _| {
            ui.set_max_width(420.0);
            ui.add(
                egui::Label::new(tl!(
                    "Package the fonts used by this presentation. Only installed standalone TTF/OTF faces allowing editable or installable embedding are included. Restricted, preview-only and unknown rights are skipped and reported. Save as PPTX or native format afterward."
                ))
                .wrap(),
            )
        })
        .full_width();
        ParamDialog::new("embedFonts", tl!("Embed Editable Fonts"), vec![notice])
            .values(Bind::bound(fields))
            .layout(ParamLayout::Document)
            .caption_column(false)
    })
}
pub(crate) fn embed(app: &mut SlideApp, _: &ParamResult, _: &mut DialogHost) -> Result<(), String> {
    let result = app.run("font.embed", json!({}))?;
    app.open_dialog("fontEmbeddingResult", result);
    Ok(())
}
pub(crate) fn font_result(_: &SlideApp, ctx: &Context, p: &Value) -> HostedParamDialog {
    let fields = DialogFields::from_pairs([("result", serde_json::to_string_pretty(p).unwrap_or_default())]);
    HostedParamDialog::new(ctx, "fontEmbeddingResult", fields, move |fields| {
        ParamDialog::new(
            "fontEmbeddingResult",
            tl!("Font embedding report"),
            vec![Param::new("result", tl!("Result"), ParamKind::text("")).multiline(12).full_width()],
        )
        .values(Bind::bound(fields))
        .layout(ParamLayout::Document)
    })
}
pub(crate) fn dictation(_: &SlideApp, ctx: &Context, _: &Value) -> HostedParamDialog {
    HostedParamDialog::new(ctx, "dictationHelp", DialogFields::new(), move |fields| {
        let help = Param::custom("help", "", |ui, _, _| {
            ui.set_max_width(420.0);
            ui.add(
                egui::Label::new(tl!(
                    "Close this dialog, double-click a text box or click the speaker notes editor, then press Windows + H to use Windows voice typing. Choose Vietnamese in Windows language settings if supported. The operating system manages the microphone and recognition service. On macOS use the configured Dictation shortcut. VietSlide does not record or transcribe audio itself."
                ))
                .wrap(),
            )
        })
        .full_width();
        ParamDialog::new("dictationHelp", tl!("System Dictation"), vec![help])
            .values(Bind::bound(fields))
            .layout(ParamLayout::Document)
            .caption_column(false)
    })
}
pub(crate) fn close(_: &mut SlideApp, _: &ParamResult, _: &mut DialogHost) -> Result<(), String> {
    Ok(())
}
