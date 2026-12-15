// VietSlide fork: application identity and upstream-service isolation. Original licenses retained.
use std::borrow::Cow;

use craft::behavior::{Selection, keyed};
use craft::ui::buttons::ControlPlace;
use craft::ui::contract::{
    ActivateOn, Bind, BodyCx, CollectionEvent, LeastWidth, Props as _, SelectMode, Show as _, ShowCollection as _, ShowContainer as _, Sizing,
};
use craft::ui::display::{Divider, Shade, Text};
use craft::ui::layout_components::{Row, Stack};
use craft::ui::list::{List, ListRow, ThumbAspect};
use craft::ui::runtime::env::with_env;

use craft::ui::shell::{RecentFile, RecentList, RecentRemove, StartAction};
use craft::ui::style::TypeRole;
use craft::ui::text::TextField;
use craft::ui::tile_grid::{CaptionPlace, CaptionType, GridZoom, Tile, TileGrid};

use super::{Backstage, Icon, SlideApp, Ui, Value, json};

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum NewChoice {
    Blank,
    Theme(String),
    Sample,
    Template(String),
}

struct NewTile {
    key: NewChoice,
    label: String,
    detail: String,
    theme: Option<deckcraft_model::Theme>,
}

impl NewTile {
    fn blank() -> Self {
        Self { key: NewChoice::Blank, label: tl!("Blank Presentation").into(), detail: String::new(), theme: None }
    }
}

fn theme_tiles(query: &str, limit: usize, blank: bool) -> Vec<NewTile> {
    let query = query.trim().to_lowercase();
    let mut tiles = Vec::new();
    if blank {
        tiles.push(NewTile::blank());
    }
    let themes = deckcraft_model::theme::builtin_themes();
    tiles.extend(
        themes
            .iter()
            .filter(|theme| {
                query.is_empty()
                    || theme.name.to_lowercase().contains(&query)
                    || crate::flavor::display_theme_name(&theme.name).to_lowercase().contains(&query)
            })
            .take(limit)
            .map(|theme| NewTile {
                key: NewChoice::Theme(theme.name.clone()),
                label: crate::flavor::display_theme_name(&theme.name).into_owned(),
                detail: String::new(),
                theme: Some(theme.clone()),
            }),
    );
    if (query.is_empty() || "sample deck northern lights".contains(&query)) && tiles.len() - usize::from(blank) < limit {
        tiles.push(NewTile {
            key: NewChoice::Sample,
            label: tl!("Sample deck: Northern Lights").into(),
            detail: String::new(),
            theme: themes.into_iter().find(|theme| theme.name == "DeckCraft"),
        });
    }
    tiles
}

fn template_tiles(query: &str, limit: usize) -> Vec<NewTile> {
    let themes = deckcraft_model::theme::builtin_themes();
    deckcraft_engine::templates::matching(query)
        .into_iter()
        .take(limit)
        .map(|starter| NewTile {
            key: NewChoice::Template(starter.name.to_owned()),
            label: crate::i18n::t(starter.name).to_owned(),
            detail: starter.summary.to_owned(),
            theme: themes.iter().find(|theme| theme.name == starter.theme).cloned(),
        })
        .collect()
}

/// Production's New and Home pages show a theme's picture 160 wide, against the card thumbnail's 128.
const THEME_ZOOM: f64 = 1.25;

/// The blank presentation's picture against the card thumbnail: production's New page shows it 200 wide.
const BLANK_ZOOM: f64 = 1.5625;

/// Shows `tiles` as pictures with their names under them in body text, on two lines before a long name is cut; `zoom`
/// scales the card thumbnail.
fn show_tiles(app: &mut SlideApp, ui: &mut Ui, label: &'static str, tiles: &[NewTile], zoom: f64) {
    let source = keyed(tiles, |tile: &NewTile| tile.key.clone()).with_text(|tile| Cow::Borrowed(tile.label.as_str()));
    let grid = TileGrid::<NewChoice>::new(tl!(label))
        .select(SelectMode::Single)
        .activate(ActivateOn::Click)
        .caption(CaptionPlace::BelowWrapped)
        .caption_type(CaptionType::Body)
        .zoom(GridZoom::Fixed(zoom))
        .aspect(16.0 / 9.0)
        .sizing(Sizing::FillWidth)
        .natural_height(true);
    let out = grid.show_items(ui, &source, &mut |key, _| {
        let Some(tile) = tiles.iter().find(|tile| &tile.key == key) else {
            return Tile::new("");
        };
        let theme = tile.theme.as_ref();
        let face = Tile::new(tile.label.clone()).thumb(ThumbAspect::new(16, 9), {
            let key = tile.key.clone();
            move |cx, rect| match (&key, theme) {
                (NewChoice::Template(name), Some(theme)) => paint_template_tile(cx, rect, name, theme),
                (_, Some(theme)) => crate::ribbon::paint_theme_tile(cx, rect, theme),
                (_, None) => {
                    // The thumbnail depicts document paper, independently of the interface theme.
                    cx.data_shapes([
                        egui::Shape::rect_filled(rect, 0.0, egui::Color32::WHITE),
                        egui::Shape::rect_stroke(rect, 0.0, egui::Stroke::new(1.0, egui::Color32::from_gray(200)), egui::StrokeKind::Inside),
                    ]);
                }
            }
        });
        if matches!(&tile.key, NewChoice::Template(_)) { face.tooltip(tile.detail.clone()) } else { face }
    });
    for event in out.response.events {
        if let CollectionEvent::Activate(choice) = event {
            match choice {
                NewChoice::Blank => {
                    let _ = app.run("file.new", json!({}));
                }
                NewChoice::Theme(name) => {
                    let _ = app.run("file.new", json!({"theme": name}));
                }
                NewChoice::Template(name) => {
                    let _ = app.run("file.new", json!({"template": name}));
                }
                NewChoice::Sample => {
                    if let Err(error) = deckcraft_engine::sample::open_sample(&mut app.session) {
                        app.set_status(error.to_string());
                    }
                }
            }
        }
    }
}

/// File name and folder of a recent path, split as text without reading the file.
pub fn split_path(path: &str) -> (String, String) {
    let p = std::path::Path::new(path);
    let name = p.file_name().and_then(std::ffi::OsStr::to_str).unwrap_or(path).to_string();
    let folder = p.parent().and_then(std::path::Path::to_str).unwrap_or("").to_string();
    (name, folder)
}

fn recent_files(app: &mut SlideApp, query: &str) -> Vec<RecentFile> {
    let query = query.trim().to_lowercase();
    // Filtering precedes RecentList's limit: alpha, beta, alpha2 with query alpha and limit two keeps both matches.
    let paths: Vec<String> =
        app.ui.recent.iter().filter(|path| query.is_empty() || split_path(path).0.to_lowercase().contains(&query)).cloned().collect();
    paths
        .into_iter()
        .map(|path| {
            let file = RecentFile::new(&path, split_path(&path).0);
            if app.recent_exists(&path) { file } else { file.note(tl!("(missing)")) }
        })
        .collect()
}

fn recent_empty(query: &str) -> String {
    if query.trim().is_empty() {
        tl!("Presentations you open show up here. Use Open to browse for one.").into()
    } else {
        crate::i18n::fmt(tl!("No recent presentations match “{query}”."), &[("query", query.trim())])
    }
}

fn recent_actions(app: &mut SlideApp, actions: Vec<StartAction>) {
    for action in actions {
        match action {
            StartAction::OpenRecent(path) => app.open_path_in_background(&path.to_string_lossy()),
            StartAction::RemoveRecent(path) => {
                let _ = app.run("app.forgetRecent", json!({"path": path.to_string_lossy()}));
            }
            StartAction::ClearRecent => app.ui.recent.clear(),
            #[cfg(not(target_arch = "wasm32"))]
            StartAction::RevealRecent(path) if craft::platform::open::CAN_REVEAL => {
                // PLAN: assumed SlideApp::reveal_file(&mut self, path: std::path::PathBuf) (shell-w11)
                app.reveal_file(path);
            }
            _ => {}
        }
    }
}

/// Builds crisp vector shapes for a bespoke miniature slide layout preview of a starter template.
pub(super) fn template_preview_shapes(r: egui::Rect, name: &str, th: &deckcraft_model::Theme) -> Vec<egui::Shape> {
    let bg = crate::theme::to_color32(th.colors.get(deckcraft_color::SchemeSlot::Lt1));
    let ink = crate::theme::to_color32(th.colors.get(deckcraft_color::SchemeSlot::Dk1));
    let acc1 = crate::theme::to_color32(th.colors.get(deckcraft_color::SchemeSlot::Accent1));
    let acc2 = crate::theme::to_color32(th.colors.get(deckcraft_color::SchemeSlot::Accent2));
    let acc3 = crate::theme::to_color32(th.colors.get(deckcraft_color::SchemeSlot::Accent3));
    let muted = ink.gamma_multiply(0.24);
    let soft = ink.gamma_multiply(0.08);
    let card_fill = if bg.r() < 60 { egui::Color32::from_rgba_unmultiplied(255, 255, 255, 22) } else { soft };

    let w = r.width();
    let h = r.height();
    let at = |x: f32, y: f32, bw: f32, bh: f32| {
        egui::Rect::from_min_size(egui::pos2(r.left() + x * w, r.top() + y * h), egui::vec2(bw * w, bh * h))
    };
    let mut shapes = vec![egui::Shape::rect_filled(r, 4.0, bg)];

    match name {
        "Bảo vệ đồ án" => {
            shapes.push(egui::Shape::rect_filled(at(0.0, 0.0, 1.0, 0.07), 0.0, acc1));
            shapes.push(egui::Shape::rect_filled(at(0.07, 0.16, 0.24, 0.08), 3.0, acc1.gamma_multiply(0.22)));
            shapes.push(egui::Shape::rect_filled(at(0.07, 0.30, 0.56, 0.10), 2.0, ink.gamma_multiply(0.85)));
            shapes.push(egui::Shape::rect_filled(at(0.07, 0.44, 0.38, 0.05), 1.5, muted));
            shapes.push(egui::Shape::rect_filled(at(0.07, 0.58, 0.41, 0.30), 4.0, card_fill));
            shapes.push(egui::Shape::rect_filled(at(0.52, 0.58, 0.41, 0.30), 4.0, card_fill));
            shapes.push(egui::Shape::rect_filled(at(0.10, 0.64, 0.16, 0.04), 1.5, acc1));
            shapes.push(egui::Shape::rect_filled(at(0.55, 0.64, 0.16, 0.04), 1.5, acc2));
        }
        "Thuyết trình môn học" | "Lesson" => {
            shapes.push(egui::Shape::rect_filled(at(0.0, 0.0, 1.0, 0.24), 0.0, acc1.gamma_multiply(0.14)));
            shapes.push(egui::Shape::rect_filled(at(0.07, 0.09, 0.48, 0.08), 2.0, ink.gamma_multiply(0.85)));
            shapes.push(egui::Shape::rect_filled(at(0.07, 0.33, 0.86, 0.07), 2.0, acc1));
            shapes.push(egui::Shape::rect_filled(at(0.07, 0.46, 0.72, 0.05), 1.5, muted));
            shapes.push(egui::Shape::rect_filled(at(0.07, 0.56, 0.64, 0.05), 1.5, muted));
            shapes.push(egui::Shape::rect_filled(at(0.07, 0.66, 0.54, 0.05), 1.5, muted));
            shapes.push(egui::Shape::rect_filled(at(0.74, 0.82, 0.19, 0.08), 3.0, acc2.gamma_multiply(0.85)));
        }
        "Báo cáo tuần" | "Briefing" => {
            shapes.push(egui::Shape::rect_filled(at(0.07, 0.10, 0.36, 0.08), 2.0, ink.gamma_multiply(0.85)));
            shapes.push(egui::Shape::rect_filled(at(0.76, 0.10, 0.17, 0.07), 3.0, acc1.gamma_multiply(0.25)));
            for idx in 0..3 {
                let x = 0.07 + idx as f32 * 0.30;
                let accent = [acc1, acc2, acc3][idx];
                shapes.push(egui::Shape::rect_filled(at(x, 0.28, 0.26, 0.56), 4.0, card_fill));
                shapes.push(egui::Shape::rect_filled(at(x, 0.28, 0.26, 0.07), 2.0, accent));
                shapes.push(egui::Shape::rect_filled(at(x + 0.03, 0.44, 0.16, 0.05), 1.5, muted));
                shapes.push(egui::Shape::rect_filled(at(x + 0.03, 0.55, 0.19, 0.05), 1.5, muted));
            }
        }
        "Pitch" => {
            shapes.push(egui::Shape::rect_filled(at(0.07, 0.14, 0.025, 0.34), 1.5, acc1));
            shapes.push(egui::Shape::rect_filled(at(0.12, 0.16, 0.52, 0.11), 2.0, ink.gamma_multiply(0.9)));
            shapes.push(egui::Shape::rect_filled(at(0.12, 0.33, 0.40, 0.06), 1.5, muted));
            for idx in 0..3 {
                let x = 0.07 + idx as f32 * 0.30;
                shapes.push(egui::Shape::rect_filled(at(x, 0.58, 0.26, 0.30), 4.0, card_fill));
                shapes.push(egui::Shape::rect_filled(at(x + 0.04, 0.65, 0.12, 0.08), 2.0, [acc1, acc2, acc3][idx]));
                shapes.push(egui::Shape::rect_filled(at(x + 0.04, 0.78, 0.18, 0.04), 1.0, muted));
            }
        }
        "Field Notes" => {
            shapes.push(egui::Shape::rect_filled(at(0.07, 0.12, 0.44, 0.76), 5.0, acc1.gamma_multiply(0.24)));
            shapes.push(egui::Shape::circle_filled(egui::pos2(r.left() + 0.29 * w, r.top() + 0.44 * h), h * 0.14, acc2.gamma_multiply(0.7)));
            shapes.push(egui::Shape::rect_filled(at(0.56, 0.16, 0.35, 0.09), 2.0, ink.gamma_multiply(0.85)));
            shapes.push(egui::Shape::rect_filled(at(0.56, 0.32, 0.32, 0.05), 1.5, muted));
            shapes.push(egui::Shape::rect_filled(at(0.56, 0.43, 0.35, 0.05), 1.5, muted));
            shapes.push(egui::Shape::rect_filled(at(0.56, 0.54, 0.26, 0.05), 1.5, muted));
            shapes.push(egui::Shape::rect_filled(at(0.56, 0.72, 0.20, 0.07), 3.0, acc1));
        }
        "Quarterly" => {
            shapes.push(egui::Shape::rect_filled(at(0.07, 0.10, 0.42, 0.08), 2.0, ink.gamma_multiply(0.85)));
            shapes.push(egui::Shape::rect_filled(at(0.07, 0.26, 0.50, 0.62), 4.0, card_fill));
            for (idx, bh) in [0.22_f32, 0.34, 0.28, 0.44].into_iter().enumerate() {
                let x = 0.12 + idx as f32 * 0.105;
                shapes.push(egui::Shape::rect_filled(at(x, 0.80 - bh, 0.065, bh), 2.0, if idx == 3 { acc1 } else { acc2.gamma_multiply(0.8) }));
            }
            shapes.push(egui::Shape::rect_filled(at(0.62, 0.26, 0.31, 0.28), 4.0, card_fill));
            shapes.push(egui::Shape::rect_filled(at(0.62, 0.60, 0.31, 0.28), 4.0, card_fill));
            shapes.push(egui::Shape::rect_filled(at(0.66, 0.34, 0.14, 0.08), 2.0, acc1));
            shapes.push(egui::Shape::rect_filled(at(0.66, 0.68, 0.14, 0.08), 2.0, acc3));
        }
        "Evening Talk" => {
            shapes.push(egui::Shape::rect_filled(at(0.40, 0.22, 0.20, 0.045), 2.0, acc1));
            shapes.push(egui::Shape::rect_filled(at(0.16, 0.35, 0.68, 0.12), 2.0, ink.gamma_multiply(0.92)));
            shapes.push(egui::Shape::rect_filled(at(0.28, 0.54, 0.44, 0.06), 1.5, muted));
            shapes.push(egui::Shape::rect_filled(at(0.36, 0.70, 0.28, 0.11), 5.0, acc2));
        }
        _ => {
            shapes.push(egui::Shape::rect_filled(at(0.07, 0.14, 0.50, 0.10), 2.0, ink.gamma_multiply(0.85)));
            shapes.push(egui::Shape::rect_filled(at(0.07, 0.32, 0.86, 0.50), 4.0, card_fill));
            shapes.push(egui::Shape::rect_filled(at(0.07, 0.88, 0.32, 0.04), 1.5, acc1));
        }
    }

    shapes.push(egui::Shape::rect_stroke(r, 4.0, egui::Stroke::new(1.0, ink.gamma_multiply(0.18)), egui::StrokeKind::Inside));
    shapes
}

/// Paints a crisp bespoke miniature slide layout preview for each starter template.
fn paint_template_tile(cx: &craft::ui::primitives::ContentPainterCx<'_>, r: egui::Rect, name: &str, th: &deckcraft_model::Theme) {
    cx.data_shapes(template_preview_shapes(r, name, th));
}

/// A blank presentation, every matching theme and the starter templates.
pub(super) fn new_page(app: &mut SlideApp, ui: &mut Ui, _cx: &mut BodyCx<'_>, bs: &mut Backstage) {
    show_tiles(app, ui, "Blank presentation", &[NewTile::blank()], BLANK_ZOOM);
    let _ = Divider::horizontal().show(ui);
    let _ = TextField::search(tl!("Search for themes and templates"), Bind::bound(&mut bs.query))
        .placeholder(tl!("Search for themes and templates"))
        .show(ui);
    let themes = theme_tiles(&bs.query, usize::MAX, false);
    let templates = template_tiles(&bs.query, usize::MAX);
    show_tiles(app, ui, "Themes", &themes, THEME_ZOOM);
    if bs.query.trim().is_empty() || !templates.is_empty() {
        let _ = Text::new(tl!("Templates")).role(TypeRole::Heading).show(ui);
        show_tiles(app, ui, "Starter templates", &templates, THEME_ZOOM);
    }
    if themes.is_empty() && templates.is_empty() {
        let _ =
            Text::new(crate::i18n::fmt(tl!("No themes or templates match “{query}”."), &[("query", bs.query.trim())])).shade(Shade::Muted).show(ui);
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Place {
    Recent,
    Browse,
}

/// Shows `add` as a page's own list of places beside its content (Open's places, Export's tasks): its rows take the
/// side menu's large place rows.
pub(super) fn in_places<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    with_env(
        ui,
        |overrides| {
            overrides.values.set(ControlPlace::SideMenu);
        },
        add,
    )
}

/// The places to open from and the full list of matching recent presentations.
pub(super) fn open_page(app: &mut SlideApp, ui: &mut Ui, _cx: &mut BodyCx<'_>, bs: &mut Backstage) {
    Row::new().fill_width().show(ui, |ui, _| {
        Stack::new().least_width(LeastWidth::SideMenu).show(ui, |ui, _| {
            let places = [Place::Recent, Place::Browse];
            let source = keyed(&places, |place: &Place| *place);
            let shown = in_places(ui, |ui| {
                List::new(tl!("Open from"))
                    .select(SelectMode::Single)
                    .selection(Bind::given(Selection::single(Place::Recent)))
                    .activate(ActivateOn::Click)
                    .sizing(Sizing::FillWidth)
                    .natural_height(true)
                    .show_items(ui, &source, &mut |place, _| match place {
                        Place::Recent => ListRow::new(tl!("Recent")).icon(Icon::Recent.id().into()),
                        Place::Browse => ListRow::new(tl!("Browse")).icon(Icon::OpenFolder.id().into()),
                    })
            });
            for event in shown.events {
                if matches!(event, CollectionEvent::Activate(Place::Browse)) {
                    let _ = app.run("app.openDialog", json!({}));
                }
            }
            if app.session.recovery_dir.is_some()
                && ui
                    .add(
                        egui::Button::new(tl!("Recover Unsaved Presentations"))
                            .corner_radius(egui::CornerRadius::same(7))
                            .min_size(egui::vec2(246.0, 32.0)),
                    )
                    .clicked()
            {
                match app.run("file.recovery.open", json!({})) {
                    Ok(value) if value.get("opened").and_then(Value::as_array).is_some_and(|opened| opened.is_empty()) => {
                        app.set_status(tl!("There are no unsaved presentations to recover"));
                    }
                    _ => {}
                }
            }
        });
        let _ = Divider::vertical().show(ui);
        Stack::new().fill_width().show(ui, |ui, _| {
            // A search box keeps one width while its query changes, as production's does, not its text's.
            Row::new().show(ui, |ui, _| {
                Stack::new().least_width(LeastWidth::Palette).show(ui, |ui, _| {
                    let _ = TextField::search(tl!("Search for a file"), Bind::bound(&mut bs.query))
                        .placeholder(tl!("Search for a file"))
                        .sizing(Sizing::FillWidth)
                        .show(ui);
                });
            });
            let files = recent_files(app, &bs.query);
            let shown = RecentList::new(&files)
                .remove(RecentRemove::Always)
                .heading(tl!("Presentations"))
                .heading_sections()
                .empty(recent_empty(&bs.query))
                .show(ui);
            recent_actions(app, shown.actions);
        });
    });
}
