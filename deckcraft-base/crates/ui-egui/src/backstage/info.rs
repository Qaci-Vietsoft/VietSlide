// VietSlide fork: application identity and upstream-service isolation. Original licenses retained.
use super::{Backstage, Icon, Outcome, Page, SlideApp, Ui, Value, json};
use crate::app::files::SaveOutcome;
use craft::behavior::ColumnWidth;
use craft::theme::variant::Tone;
use craft::ui::buttons::{Arrangement, Button};
use craft::ui::contract::{
    Bind, BodyCx, Entry, FieldLayout, Gap, LabelGap, LabelScheme, Props as _, Show as _, ShowContainer as _, Sizing, WrapWidth,
};
use craft::ui::display::{Picture, Shade, Text};
use craft::ui::form::{Field, FieldGroup};
use craft::ui::layout::CellAlign;
use craft::ui::layout_components::{Grid, Row, Stack};
use craft::ui::pickers::Select;
use craft::ui::primitives::Span;
use craft::ui::runtime::commands::{ClipItem, ClipboardHandle};
use craft::ui::runtime::env::{Overrides, with_env};
use craft::ui::runtime::focus;
use craft::ui::style::TypeRole;
use craft::ui::text::TextField;

/// Save As and Change File Type: (id for [`SlideApp::export_as`], label, detail).
pub const SAVE_TYPES: [(&str, &str, &str); 10] = [
    ("pptx", "PowerPoint Presentation (*.pptx)", "Opens in PowerPoint and other presentation apps"),
    ("odp", "OpenDocument Presentation (*.odp)", "Editable text, shapes and pictures; charts and tables are kept as pictures"),
    ("deckcraft", "VietSlide Presentation", "Native presentation: keeps all supported document data"),
    ("pdf", "PDF (*.pdf)", "A fixed copy that keeps its layout on any device"),
    ("outline", "Outline (*.txt)", "The slide titles and bullet text as plain text"),
    ("rtf", "Outline/RTF (*.rtf)", "The slide titles and bullet text for word processors"),
    ("png", "PNG Picture (*.png)", "The current slide as a picture"),
    ("jpeg", "JPEG Picture (*.jpg)", "The current slide as a compressed picture"),
    ("pngAll", "PNG Pictures, all slides (*.png)", "Every slide as its own picture"),
    ("jpegAll", "JPEG Pictures, all slides (*.jpg)", "Every slide as its own compressed picture"),
];

/// Info page properties: (`file.properties` key, label, hint).
pub(super) const PROPERTIES: [(&str, &str, &str); 7] = [
    ("title", "Title", "Add a title"),
    ("subject", "Subject", "Specify the subject"),
    ("keywords", "Tags", "Add a tag"),
    ("category", "Categories", "Add a category"),
    ("company", "Company", "Specify the company"),
    ("comments", "Comments", "Add comments"),
    ("author", "Author", "Add an author"),
];

/// A task's action beside its heading and explanation, sized by the controls and content.
pub(super) fn task_row(ui: &mut Ui, icon: Icon, label: &'static str, title: &'static str, detail: &'static str, enabled: bool) -> bool {
    Row::new()
        .gap(Gap::Section)
        .show(ui, |ui, _| {
            let pressed = Button::new(tl!(label)).icon(icon.id()).arrangement(Arrangement::Stacked).enabled(enabled).show(ui).clicked();
            Stack::new().wrap_width(WrapWidth::Column).show(ui, |ui, _| {
                Text::new(tl!(title)).role(TypeRole::Heading).show(ui);
                Text::new(tl!(detail)).shade(Shade::Muted).show(ui);
            });
            pressed
        })
        .inner
        .unwrap_or(false)
}

/// A saved version's UTC timestamp (RFC 3339) as local date and time to the second; text that is
/// not a timestamp is shown as it is.
pub(super) fn local_time(saved: &str) -> String {
    chrono::DateTime::parse_from_rfc3339(saved)
        .map(|at| at.with_timezone(&chrono::Local).format("%d/%m/%Y %H:%M:%S").to_string())
        .unwrap_or_else(|_| saved.to_owned())
}

/// The presentation's location, inspection actions and editable document properties.
pub(super) fn info(app: &mut SlideApp, ui: &mut Ui, _cx: &mut BodyCx<'_>, bs: &mut Backstage) {
    let Ok(v) = app.session.execute("file.info", &json!({})) else {
        Text::new(tl!("No presentation is open.")).shade(Shade::Muted).show(ui);
        return;
    };
    let path = v.get("path").and_then(Value::as_str).map(str::to_string);
    let title = super::studio_home::clean_title(v.get("title").and_then(Value::as_str).unwrap_or(""));
    let dirty = v.get("dirty").and_then(Value::as_bool).unwrap_or(false);
    // List the saved versions when Info first shows this file: one engine call, not one per frame.
    // An unsaved copy of a file (another program's ODP, a PDF) shows that file's history.
    let source = v.get("source").and_then(Value::as_str).filter(|_| path.is_none()).map(str::to_string);
    let history = path.clone().or_else(|| source.clone());
    if bs.versions_for != history {
        bs.versions_for.clone_from(&history);
        bs.versions = if history.is_some() { app.session.execute("file.versions.list", &json!({})).ok() } else { None };
    }
    Text::new(title).role(TypeRole::Display).tone(Tone::Accent).show(ui);
    Text::new(path.as_deref().unwrap_or(tl!("Not saved yet")).to_string()).shade(Shade::Muted).show(ui);
    if let Some(source) = &source {
        let opened = crate::i18n::fmt(tl!("Opened from {file}. Save creates a new file."), &[("file", source)]);
        Text::new(opened).shade(Shade::Muted).show(ui);
    }
    if let Some(path) = &path {
        Row::new().wrap(true).show(ui, |ui, _| {
            // Plain egui buttons, as for the version history below: labels are never cut short.
            if ui.add(egui::Button::new(tl!("Copy path")).wrap_mode(egui::TextWrapMode::Extend)).clicked() {
                match ClipboardHandle::of(ui.ctx()).offer(&[ClipItem::Text(path.as_str().into())]) {
                    Ok(_) => app.set_status(tl!("Copied the path")),
                    Err(reason) => app.set_status(reason.to_string()),
                }
            }
            #[cfg(not(target_arch = "wasm32"))]
            if ui.add(egui::Button::new(tl!("Open file location")).wrap_mode(egui::TextWrapMode::Extend)).clicked() {
                app.reveal_file(std::path::PathBuf::from(path));
            }
        });
    }
    ui.add_space(12.0);
    Grid::new(&[ColumnWidth::Content, ColumnWidth::Content]).gap(Gap::Section).cells(CellAlign::Top).show(ui, |ui, _| {
        Stack::new().wrap_width(WrapWidth::Column).gap(Gap::Section).show(ui, |ui, _| {
            if task_row(
                ui,
                Icon::Accessibility,
                "Check for Issues",
                "Inspect Presentation",
                "Before you share it, check the presentation for things people with disabilities might find hard to read.",
                true,
            ) {
                let _ = app.run("app.dialog", json!({"id": "accessibility"}));
            }
            let (detail, enabled) = match (dirty, path.is_some()) {
                (false, _) => ("There are no unsaved changes.", false),
                (true, true) => ("This presentation has unsaved changes. Revert goes back to the saved file.", true),
                (true, false) => ("This presentation has never been saved.", false),
            };
            if task_row(ui, Icon::ResetSlide, "Revert", "Manage Presentation", detail, enabled) {
                let _ = app.run("file.revert", json!({}));
            }
            Text::new(tl!("Local Version History")).role(TypeRole::Heading).show(ui);
            Text::new(tl!("Save a version here before major changes. Opening a version creates a copy and keeps your current edits."))
                .shade(Shade::Muted)
                .show(ui);
            // Plain egui buttons: they measure and paint the label with one galley, so Vietnamese
            // labels are never cut short with an ellipsis.
            ui.horizontal_wrapped(|ui| {
                let save = ui
                    .add_enabled(history.is_some(), egui::Button::new(tl!("Save Local Version")).wrap_mode(egui::TextWrapMode::Extend))
                    .on_disabled_hover_text(tl!("Save the presentation to a file first."));
                if save.clicked() {
                    match app.session.execute("file.versions.snapshot", &json!({})) {
                        Ok(_) => {
                            bs.versions = app.session.execute("file.versions.list", &json!({})).ok();
                            app.set_status(tl!("Local version saved"));
                        }
                        Err(e) => app.set_status(e.to_string()),
                    }
                }
                if ui.add(egui::Button::new(tl!("Refresh Version History")).wrap_mode(egui::TextWrapMode::Extend)).clicked() {
                    match app.session.execute("file.versions.list", &json!({})) {
                        Ok(value) => bs.versions = Some(value),
                        Err(e) => app.set_status(e.to_string()),
                    }
                }
            });
            if history.is_none() {
                Text::new(tl!("Save the presentation to a file first.")).shade(Shade::Muted).show(ui);
            }
            let mut delete_id = None;
            if let Some(rows) = bs.versions.as_ref().and_then(|v| v["versions"].as_array()) {
                if rows.is_empty() {
                    Text::new(tl!("No local versions saved yet.")).shade(Shade::Muted).show(ui);
                }
                for row in rows {
                    let Some(id) = row["id"].as_str() else { continue };
                    let saved = row["saved"].as_str().unwrap_or("");
                    ui.push_id(id, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(local_time(saved));
                            if ui.add(egui::Button::new(tl!("Open Version as Copy")).wrap_mode(egui::TextWrapMode::Extend)).clicked() {
                                let _ = app.run("file.versions.open", json!({"id": id}));
                            }
                            if ui.add(egui::Button::new(tl!("Delete Local Version")).wrap_mode(egui::TextWrapMode::Extend)).clicked() {
                                delete_id = Some(id.to_string());
                            }
                        });
                    });
                }
            }
            if let Some(id) = delete_id {
                match app.session.execute("file.versions.delete", &json!({"id": id})) {
                    Ok(_) => bs.versions = app.session.execute("file.versions.list", &json!({})).ok(),
                    Err(e) => app.set_status(e.to_string()),
                }
            }
        });
        Stack::new().show(ui, |ui, _| {
            Text::new(tl!("Properties")).role(TypeRole::Heading).show(ui);
            let props = v.get("properties").cloned().unwrap_or_default();
            // The values stand in their own column, apart from the longest name ("Hidden slides").
            let wide = |overrides: &mut Overrides| {
                overrides.values.set(LabelGap::Section);
            };
            with_env(ui, wide, |ui| {
                FieldGroup::new(tl!("Properties")).labels(LabelScheme::Inspector).show(ui, |ui, _| {
                    let readout = |ui: &mut Ui, label: &'static str, value: String| {
                        let translated = tl!(label);
                        Field::new(translated).layout(FieldLayout::Beside).value(value.clone()).show(ui, |ui, _| {
                            Text::new(value.clone()).show(ui);
                        });
                    };
                    if let Some(size) = v.get("bytes").and_then(Value::as_u64).map(format_bytes) {
                        readout(ui, "Size", size);
                    }
                    readout(ui, "Slides", v.get("slides").and_then(Value::as_u64).unwrap_or(0).to_string());
                    readout(ui, "Hidden slides", v.get("hiddenSlides").and_then(Value::as_u64).unwrap_or(0).to_string());
                    for (i, (key, label, hint)) in PROPERTIES.iter().enumerate() {
                        let saved = props.get(*key).and_then(Value::as_str).unwrap_or("").to_string();
                        let Some(draft) = bs.props.get_mut(i) else { continue };
                        let tlabel = tl!(*label);
                        Field::new(tlabel).id_salt(*key).layout(FieldLayout::Beside).show(ui, |ui, _| {
                            let response = TextField::new(tlabel, Bind::bound(draft)).placeholder(tl!(*hint)).show(ui);
                            if (response.text_lost_focus || response.submitted) && *draft != saved {
                                // Losing focus can precede this field's body, so its draft must commit before it is refreshed.
                                let mut params = serde_json::Map::new();
                                params.insert((*key).to_string(), json!(draft.clone()));
                                let _ = app.run("file.properties", Value::Object(params));
                            } else if !focus::is_focused(ui.ctx(), response.response.id) && *draft != saved {
                                draft.clone_from(&saved);
                                ui.ctx().request_repaint();
                            }
                        });
                    }
                    readout(ui, "Location", path.clone().unwrap_or_else(|| tl!("Not saved yet").into()));
                })
            });
        });
    });
}

/// Commits what the Info page's property fields hold and the presentation does not: a side-menu
/// action such as Save runs before the field that is being left is drawn again (#422).
pub(super) fn commit_props(app: &mut SlideApp, bs: &Backstage) {
    if bs.page != Page::Info {
        return;
    }
    let Ok(v) = app.session.execute("file.info", &json!({})) else { return };
    let mut p = serde_json::Map::new();
    for ((key, _, _), draft) in PROPERTIES.iter().zip(&bs.props) {
        if v["properties"].get(*key).and_then(Value::as_str).unwrap_or("") != *draft {
            p.insert((*key).to_string(), json!(draft));
        }
    }
    if !p.is_empty() {
        let _ = app.run("file.properties", Value::Object(p));
    }
}

/// `1234567` → `1.2 MB`.
pub fn format_bytes(b: u64) -> String {
    match b {
        0..1024 => format!("{b} bytes"),
        1024..1_048_576 => format!("{:.1} KB", b as f64 / 1024.0),
        _ => format!("{:.1} MB", b as f64 / 1_048_576.0),
    }
}

/// The chosen file type enters the file coordinator with this File view's completion intent.
pub(super) fn save_as(app: &mut SlideApp, ui: &mut Ui, _cx: &mut BodyCx<'_>, bs: &mut Backstage, out: &mut Outcome) {
    let (raw_title, path) = app.session.active().map(|doc| (doc.title(), doc.path.clone())).unwrap_or_default();
    let title = super::studio_home::clean_title(&raw_title);
    Text::new(title).role(TypeRole::Heading).show(ui);
    Text::new(path.as_deref().unwrap_or(tl!("Not saved yet")).to_string()).shade(Shade::Muted).show(ui);
    ui.add_space(10.0);
    let entries: Vec<_> = SAVE_TYPES.iter().map(|(id, label, _)| Entry::new(*id, tl!(*label))).collect();
    Field::new(tl!("Save as type")).show(ui, |ui, _| {
        Select::new(tl!("Save as type"), Bind::bound(&mut bs.file_type), &entries).show(ui);
    });
    let files = app.host.files();
    let download = files.browser_saves() && !files.saves_to_page();
    let hint = if files.saves_to_page() {
        tl!("Save to the page")
    } else if download {
        tl!("Download the file")
    } else {
        tl!("Choose where to save")
    };
    ui.add_space(10.0);
    let t = crate::theme::Tokens::get(ui);
    let btn_label = if download { tl!("Download") } else { tl!("Save") };
    let save_btn = ui
        .allocate_ui_with_layout(egui::vec2(132.0, 34.0), egui::Layout::centered_and_justified(egui::Direction::LeftToRight), |ui| {
            ui.add(
                egui::Button::new(egui::RichText::new(btn_label).color(t.accent_text).strong())
                    .fill(t.accent)
                    .corner_radius(egui::CornerRadius::same(7)),
            )
        })
        .inner
        .on_hover_text(hint);
    if save_btn.clicked() {
        let format = bs.file_type;
        let result = if matches!(format, "pptx" | "deckcraft" | "odp") {
            app.backstage_save_as(format, bs.instance.clone())
        } else {
            app.backstage_export_as(format, json!({}), bs.instance.clone())
        };
        match result {
            SaveOutcome::Saved | SaveOutcome::Downloaded => out.close = true,
            SaveOutcome::Failed(reason) => app.set_status(reason),
            SaveOutcome::Cancelled | SaveOutcome::Pending => {}
        }
    }
    ui.add_space(6.0);
    if let Some((_, _, detail)) = SAVE_TYPES.iter().find(|entry| entry.0 == bs.file_type) {
        Text::new(tl!(*detail)).shade(Shade::Muted).show(ui);
    }
}

/// Product information, project links, credits and appearance preferences.
pub(super) fn about(app: &mut SlideApp, ui: &mut Ui, _cx: &mut BodyCx<'_>) {
    Row::new().gap(Gap::Section).wrap(true).show(ui, |ui, _| {
        Stack::new().wrap_width(WrapWidth::Column).show(ui, |ui, _| {
            Text::new(tl!("Product Information")).role(TypeRole::Heading).show(ui);
            Row::new().show(ui, |ui, _| {
                Picture::svg(tl!("VietSlide"), include_bytes!("../../../../assets/app-icon/vietslide-mark.svg")).show(ui);
                Text::styled(vec![Span::new(tl!("VietSlide")).strong()]).role(TypeRole::Display).show(ui);
            });
            Text::new(crate::dialogs::version_line()).shade(Shade::Muted).show(ui);
            Text::new(tl!("Open source under MIT OR Apache-2.0. Not affiliated with Microsoft.")).shade(Shade::Muted).show(ui);
            if task_row(ui, Icon::Help, "Credits", "Credits", "Open-source contributors and acknowledgements.", true) {
                let _ = app.run("app.about", json!({"tab": "contributors"}));
            }
        });
        Stack::new().sizing(Sizing::Content).show(ui, |ui, _| {
            Text::new(tl!("Appearance")).role(TypeRole::Heading).show(ui);
            let dark = app.ui.brightness == crate::state::Brightness::Dark;
            let entries = [Entry::new(false, tl!("Light")), Entry::new(true, tl!("Dark"))];
            if let Some(on) = Select::new(tl!("Appearance"), Bind::given(dark), &entries).show(ui).value() {
                let _ = app.run("view.dark", json!({"on": on}));
            }
        });
    });
}
