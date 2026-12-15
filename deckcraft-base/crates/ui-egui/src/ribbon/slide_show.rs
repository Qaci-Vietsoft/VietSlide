use super::{Icon, SlideApp, json};
use craft::keymap::CommandRef;
use craft::menu::ribbon::{RibbonGroup, RibbonRow};
use craft::ui::buttons::{Arrangement, Button, ToggleButton};
use craft::ui::choice::Checkbox;
use craft::ui::contract::{Bind, Props as _, Show as _, ShowContainer as _, TooltipSpec};
use craft::ui::layout_components::Stack;

/// Opens the slide show's start, setup, rehearsal and playback controls.
pub(crate) fn slide_show(app: &mut SlideApp, row: &mut RibbonRow<'_>) {
    row.group(RibbonGroup::new("vietslide.phone", tl!("Phone Control"), Icon::PresenterView.id().into()), |ui| {
        Button::command(CommandRef::with_params("app.phoneControl", json!({"on":true})))
            .label(tl!("Phone Control"))
            .icon(Icon::PresenterView.id())
            .arrangement(Arrangement::Stacked)
            .show(ui);
    });
    row.group(RibbonGroup::new("slideShow.start", tl!("Start"), Icon::PlayFromStart.id().into()), |ui| {
        Button::command("show.start")
            .icon(Icon::PlayFromStart.id())
            .label(crate::i18n::t_flat("Play from Start"))
            .arrangement(Arrangement::Stacked)
            .show(ui);
        Button::command("show.fromCurrent")
            .icon(Icon::PlayFromCurrent.id())
            .label(crate::i18n::t_flat("Play from Current Slide"))
            .arrangement(Arrangement::Stacked)
            .show(ui);
        ToggleButton::command("show.presenter")
            .icon(Icon::PresenterView.id())
            .label(tl!("Presenter View"))
            .arrangement(Arrangement::Stacked)
            .show(ui);
        Button::command(CommandRef::with_params("show.start", json!({"presenter": true})))
            .icon(Icon::PresenterView.id())
            .label(crate::i18n::t_flat("Mở dạng diễn giả"))
            .arrangement(Arrangement::Stacked)
            .show(ui);
        Button::command(CommandRef::with_params("app.dialog", json!({"id": "customShow"})))
            .icon(Icon::CustomShow.id())
            .label(crate::i18n::t_flat("Custom Show"))
            .arrangement(Arrangement::Stacked)
            .show(ui);
    });
    row.group(RibbonGroup::new("slideShow.setup", tl!("Set Up"), Icon::SetUpShow.id().into()), |ui| {
        Button::command(CommandRef::with_params("app.dialog", json!({"id": "setupShow"})))
            .icon(Icon::SetUpShow.id())
            .label(tl!("Set Up Slide Show"))
            .arrangement(Arrangement::Stacked)
            .show(ui);
        ToggleButton::command("slide.hide").icon(Icon::HideSlide.id()).label(tl!("Hide Slide")).arrangement(Arrangement::Stacked).show(ui);
    });
    row.group(RibbonGroup::new("slideShow.rehearse", tl!("Rehearse"), Icon::RehearseTimings.id().into()), |ui| {
        Button::command(CommandRef::with_params("show.start", json!({"rehearse": true})))
            .icon(Icon::RehearseTimings.id())
            .label(crate::i18n::t_flat("Rehearse Timings"))
            .arrangement(Arrangement::Stacked)
            .show(ui);
        if Button::new(crate::i18n::t_flat("Xuất Video MP4"))
            .enabled(false)
            .icon(Icon::Record.id())
            .arrangement(Arrangement::Stacked)
            .tooltip(TooltipSpec::new("Xuất MP4").disabled_text("Chưa có bộ xuất MP4 không dùng FFmpeg. Có thể xuất PDF hoặc ảnh slide."))
            .show(ui)
            .clicked()
        {
            export_video_quick(app);
        }
    });
    row.group(RibbonGroup::new("slideShow.options", tl!("Show Options"), Icon::SetUpShow.id().into()), |ui| {
        Stack::new().show(ui, |ui, _| {
            let timings = app.session.active().is_none_or(|d| d.doc.show.use_timings);
            let output = Checkbox::new(Bind::given(timings)).label(tl!("Use Timings")).show(ui);
            if let Some(value) = output.events.committed() {
                let _ = app.run("show.setup", json!({"useTimings": value}));
            }
            let narration = app.session.active().is_none_or(|d| !d.doc.show.without_narration);
            let output = Checkbox::new(Bind::given(narration)).label(tl!("Play Narrations")).show(ui);
            if let Some(value) = output.events.committed() {
                let _ = app.run("show.setup", json!({"noNarration": !value}));
            }
            let media = app.session.active().is_none_or(|d| d.doc.show.show_media_controls);
            let output = Checkbox::new(Bind::given(media)).label(tl!("Show Media Controls")).show(ui);
            if let Some(value) = output.events.committed() {
                let _ = app.run("show.setup", json!({"showMediaControls": value}));
            }
        });
    });
}

/// Opens rehearsal recording and its help link.
pub(crate) fn record(app: &mut SlideApp, row: &mut RibbonRow<'_>) {
    row.group(RibbonGroup::new("record.start", tl!("Start"), Icon::Record.id().into()), |ui| {
        Button::new(tl!("Cameo"))
            .icon(Icon::Cameo.id())
            .arrangement(Arrangement::Stacked)
            .enabled(false)
            .tooltip(TooltipSpec::new(tl!("Cameo")).disabled_text(tl!("Camera capture is not available yet")))
            .show(ui);
        Button::command(CommandRef::with_params("show.start", json!({"rehearse": true})))
            .icon(Icon::PlayFromStart.id())
            .label(crate::i18n::t_flat("From Beginning"))
            .arrangement(Arrangement::Stacked)
            .show(ui);
        let from = app.session.active().map_or(0, |d| d.selection.slide);
        Button::command(CommandRef::with_params("show.start", json!({"from": from, "rehearse": true})))
            .icon(Icon::PlayFromCurrent.id())
            .label(crate::i18n::t_flat("From Current Slide"))
            .arrangement(Arrangement::Stacked)
            .show(ui);
        if Button::new(crate::i18n::t_flat("Xuất Video MP4")).icon(Icon::Record.id()).arrangement(Arrangement::Stacked).show(ui).clicked() {
            export_video_quick(app);
        }
    });
    row.group(RibbonGroup::new("record.help", tl!("Learn More"), Icon::Help.id().into()), |ui| {
        if Button::new(crate::i18n::t_flat("Learn More")).icon(Icon::Help.id()).arrangement(Arrangement::Stacked).show(ui).clicked() {
            app.set_status(tl!("Recording currently supports rehearsal timings. Audio and camera recording are not available yet."));
        }
    });
}

fn export_video_quick(app: &mut SlideApp) {
    app.set_status("Xuất MP4 chưa được hỗ trợ trong bản này. Bạn có thể xuất PDF hoặc ảnh slide; ứng dụng không gọi FFmpeg.");
}
