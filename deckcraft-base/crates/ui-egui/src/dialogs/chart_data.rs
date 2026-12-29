use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use craft::behavior::EditEvent;
use craft::i18n::Word;
use craft::table::ui::grid::{CellAt, CellGrid, CellRange, CellSelection, ColumnEdges, GridEdit, GridModel, GridState, LineIndex};
use craft::ui::contract::{Bind, PaintUi};
use craft::ui::dialog::DialogHost;
use craft::ui::patterns::form_dialogs::{DialogFields, FieldValue, HostedParamDialog, Param, ParamDialog, ParamKind, ParamLayout, ParamResult};
use craft::ui::primitives::TextRun;
use craft::ui::runtime::env::Env;
use craft::ui::style::TypeRole;
use serde_json::{Value, json};

use super::chart_sheet::{Block, Sheet, number};

fn grid_value(fields: &DialogFields) -> Result<Vec<Vec<String>>, String> {
    fields
        .get("grid")
        .and_then(|value| serde_json::to_value(value).ok())
        .and_then(|value| serde_json::from_value(value).ok())
        .ok_or_else(|| "Chart data must be rows of text cells".to_owned())
}

/// How wide the sheet shows, in points; the dialog is as wide as its rows.
const SHEET_WIDTH: f32 = 680.0;

/// What the sheet keeps while the dialog is open.
#[derive(Default)]
struct View {
    grid: GridState,
    /// Column widths the user dragged; the others fit their text.
    widths: BTreeMap<u32, f32>,
    /// Scroll to the last column on the next pass.
    show_end: bool,
    /// The last copied cells, with the text put on the system clipboard, so a paste keeps their shape.
    clip: Option<(String, Vec<Vec<String>>)>,
    /// For each row and column, the row and column it was in when the dialog opened; `None` for a new one.
    /// Deleting a row or series moves the rest, so the engine needs this to keep their formatting and points.
    rows_from: Vec<Option<usize>>,
    columns_from: Vec<Option<usize>>,
}

/// Keeps `origin` as long as `sheet` has rows or columns; new ones have no origin.
fn reconcile(origin: &mut Vec<Option<usize>>, len: usize) {
    origin.resize(len, None);
}

struct ChartGrid {
    sheet: Sheet,
    rows: LineIndex,
    columns: LineIndex,
    pad: f32,
}

impl ChartGrid {
    /// One empty row and column follow the data, to type new ones in.
    fn new(sheet: Sheet, widths: &BTreeMap<u32, f32>, ui: &egui::Ui) -> Self {
        let env = Env::of(ui);
        let pad = env.tokens.space.gap.inline;
        let narrow = env.tokens.size.length.number.sm;
        let font = egui::TextStyle::Body.resolve(ui.style());
        let mut columns = LineIndex::uniform(narrow, sheet.columns() as u32 + 1);
        for column in 0..sheet.columns() {
            let text = |row: &Vec<String>| ui.painter().layout_no_wrap(row[column].clone(), font.clone(), egui::Color32::BLACK).size().x;
            let fitted = sheet.0.iter().take(200).map(text).fold(0.0, f32::max) + 4.0 * pad;
            columns.set(column as u32, fitted.clamp(narrow, 3.0 * narrow));
        }
        for (column, width) in widths {
            columns.set(*column, *width);
        }
        Self { rows: LineIndex::uniform(env.tokens.typography.body.line_height + pad, sheet.rows() as u32 + 1), columns, sheet, pad }
    }
}

impl GridModel for ChartGrid {
    fn rows(&self) -> &LineIndex {
        &self.rows
    }

    fn columns(&self) -> &LineIndex {
        &self.columns
    }

    fn last_used(&self) -> CellAt<u32> {
        CellAt::new(self.sheet.rows().saturating_sub(1) as u32, self.sheet.columns().saturating_sub(1) as u32)
    }

    fn paint_cell(&self, ui: &mut PaintUi<'_>, rect: egui::Rect, cell: CellAt<u32>, zoom: f32) {
        let text = self.cell_text(cell);
        let inner = rect.shrink2(egui::vec2(self.pad * zoom, 0.0));
        ui.draw().text(inner, &TextRun::new(text.as_str()).role(TypeRole::Body).elide());
    }

    fn cell_text(&self, cell: CellAt<u32>) -> String {
        self.sheet.text(cell.row as usize, cell.column as usize).to_owned()
    }
}

fn block(range: &CellRange<u32>) -> Block {
    let rows = range.first.min(range.last) as usize..range.first.max(range.last) as usize + 1;
    Block { rows, columns: range.columns.start as usize..range.columns.end as usize }
}

/// Carries out what the sheet asked for with `selected` selected; a dragged width goes to `widths`.
fn apply(
    sheet: &mut Sheet,
    edits: &[GridEdit],
    selected: &Block,
    widths: &mut BTreeMap<u32, f32>,
    clip: &mut Option<(String, Vec<Vec<String>>)>,
    ctx: &egui::Context,
) {
    for edit in edits {
        match edit {
            GridEdit::Clear => sheet.clear(selected),
            GridEdit::Copy => copy(sheet, selected, clip, ctx),
            GridEdit::Cut => {
                copy(sheet, selected, clip, ctx);
                sheet.clear(selected);
            }
            GridEdit::Paste(text) => {
                let (row, column) = (selected.rows.start, selected.columns.start);
                match clip.as_ref().filter(|(copied, _)| copied == text) {
                    Some((_, cells)) => {
                        sheet.paste(row, column, cells);
                    }
                    None => {
                        sheet.paste_text(row, column, text);
                    }
                }
            }
            GridEdit::MoveCells { to: EditEvent::Commit { after: to, .. }, .. } => {
                sheet.move_block(selected, to.row as usize, to.column as usize);
            }
            GridEdit::Fill { range: EditEvent::Commit { after: range, .. }, .. } => {
                sheet.fill(selected, &block(range));
            }
            GridEdit::ResizeColumn { column, width, .. } => {
                if let Some(width) = width.value() {
                    widths.insert(*column, width.max(24.0));
                }
            }
            GridEdit::AutoFitColumn { column, .. } => {
                widths.remove(column);
            }
            _ => {}
        }
    }
}

/// Puts the selection's text on the system clipboard and keeps its cells for a paste of that same text.
fn copy(sheet: &Sheet, selected: &Block, clip: &mut Option<(String, Vec<Vec<String>>)>, ctx: &egui::Context) {
    let text = sheet.to_text(selected);
    ctx.copy_text(text.clone());
    *clip = Some((text, sheet.copy(selected)));
}

/// A button as wide as its label, so Vietnamese is never cut short.
fn tool(ui: &mut egui::Ui, label: &str, enabled: bool) -> bool {
    ui.add_enabled(enabled, egui::Button::new(label).wrap_mode(egui::TextWrapMode::Extend)).clicked()
}

/// Opens the selected chart's categories and series as an editable sheet.
pub(crate) fn open(app: &crate::SlideApp, ctx: &egui::Context, _params: &Value) -> HostedParamDialog {
    let selected = app.session.active().and_then(|doc| {
        doc.selected_shapes().into_iter().find_map(|shape| match &shape.kind {
            deckcraft_model::ShapeKind::Chart(chart) => Some((chart.as_ref(), shape.id)),
            _ => None,
        })
    });
    let Some((chart, id)) = selected else {
        return HostedParamDialog::new(ctx, "chartData", DialogFields::new(), |fields| {
            let note = Param::read_only_text("note", "", Word::plain(tl!("Select a chart first."))).full_width();
            ParamDialog::new("chartData", Word::plain(tl!("Chart Data")), vec![note])
                .values(Bind::bound(fields))
                .layout(ParamLayout::Document)
                .caption_column(true)
                .close_unchanged(true)
        });
    };
    let mut cells: Vec<Vec<String>> = vec![std::iter::once(String::new()).chain(chart.series.iter().map(|series| series.name.clone())).collect()];
    // Some charts (histograms) keep their values without category names: every value gets a row.
    let count = chart.series.iter().map(|series| series.values.len()).max().unwrap_or(0).max(chart.categories.len());
    for at in 0..count {
        let category = chart.categories.get(at).cloned().unwrap_or_default();
        let values = chart.series.iter().map(|series| series.values.get(at).copied().flatten().map(|value| value.to_string()).unwrap_or_default());
        cells.push(std::iter::once(category).chain(values).collect());
    }
    let rows_from: Vec<Option<usize>> = (0..cells.len()).map(Some).collect();
    let columns_from: Vec<Option<usize>> = (0..cells[0].len()).map(Some).collect();
    let origin = json!([rows_from, columns_from]);
    let fields = DialogFields::from_pairs([
        ("id", FieldValue::Int(i64::from(id.0))),
        ("grid", FieldValue::Json(json!(cells))),
        ("origin", FieldValue::Json(origin)),
    ]);
    let state = Arc::new(Mutex::new(View { rows_from, columns_from, ..View::default() }));
    let grid = Param::custom("grid", Word::plain("Chart data"), move |ui, fields, custom| {
        // Not a `Stack`: it keeps its first width until its height changes, and hid an added series.
        ui.vertical(|ui| {
            let Ok(cells) = grid_value(fields) else {
                custom.unparsed(true);
                return;
            };
            let mut view = state.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            let View { grid, widths, show_end, clip, rows_from, columns_from } = &mut *view;
            let mut sheet = Sheet::new(cells);
            let before = sheet.clone();
            let model = ChartGrid::new(sheet.clone(), widths, ui);
            // A move or a fill starts from what was selected before the grid follows it.
            let selected = grid.selection.current().map_or(Block { rows: 0..1, columns: 0..1 }, block);
            // Every row shows, as the dialog's other rows do; the dialog's body scrolls a long sheet.
            // More columns than fit scroll sideways, and an added one is brought into view.
            let room = ui.available_width().min(SHEET_WIDTH);
            let scroll = egui::ScrollArea::horizontal().id_salt("chart data").max_width(room).auto_shrink([false, true]).show(ui, |ui| {
                ui.set_width(model.columns.total() as f32);
                let out = CellGrid::new(Word::plain("Chart data"), &model, grid)
                    .headings(false)
                    .column_edges(ColumnEdges::Cells)
                    .natural_height(true)
                    .show_sheet(ui);
                if std::mem::take(show_end) {
                    let end = ui.min_rect().right_top();
                    ui.scroll_to_rect(egui::Rect::from_min_size(end, egui::Vec2::ZERO), None);
                }
                out
            });
            let out = scroll.inner;
            if let Some(edit) = &out.committed {
                sheet.set(edit.cell.row as usize, edit.cell.column as usize, edit.text.clone());
            }
            apply(&mut sheet, &out.edits, &selected, widths, clip, ui.ctx());
            // A cell typed past the edge adds rows or series with no origin.
            reconcile(rows_from, sheet.rows());
            reconcile(columns_from, sheet.columns());
            let selected = grid.selection.current().map_or(selected, block);
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                if tool(ui, tl!("+ Row"), true) {
                    sheet.add_row();
                    grid.selection = CellSelection::cell(CellAt::new(sheet.rows() as u32 - 1, 0));
                }
                if tool(ui, tl!("+ Series"), true) {
                    sheet.add_column();
                    *show_end = true;
                    grid.selection = CellSelection::cell(CellAt::new(0, sheet.columns() as u32 - 1));
                }
                if tool(ui, tl!("Delete Rows"), !sheet.removable_rows(&selected).is_empty()) {
                    let gone = sheet.removable_rows(&selected);
                    sheet.remove_rows(&selected);
                    rows_from.drain(gone);
                    grid.selection = CellSelection::cell(CellAt::new(selected.rows.start.min(sheet.rows() - 1) as u32, 0));
                }
                if tool(ui, tl!("Delete Columns"), !sheet.removable_columns(&selected).is_empty()) {
                    let gone = sheet.removable_columns(&selected);
                    sheet.remove_columns(&selected);
                    columns_from.drain(gone);
                    widths.clear();
                    grid.selection = CellSelection::cell(CellAt::new(0, selected.columns.start.min(sheet.columns() - 1) as u32));
                }
            });
            reconcile(rows_from, sheet.rows());
            reconcile(columns_from, sheet.columns());
            if sheet != before {
                fields.set("grid", FieldValue::Json(json!(sheet.0)));
                fields.set("origin", FieldValue::Json(json!([rows_from, columns_from])));
                ui.ctx().request_repaint();
            }
        })
        .response
    })
    .full_width();
    // The rows are built on each pass, so their translated labels follow a language switch.
    HostedParamDialog::new(ctx, "chartData", fields, move |fields| {
        let rows = vec![
            Param::new("id", "", ParamKind::int(None, None, i64::from(id.0))).shown(false),
            Param::read_only_text("hint", "", Word::plain(tl!("Edit the data: first row = series names, first column = categories."))).full_width(),
            grid.clone(),
            Param::read_only_text(
                "tips",
                "",
                Word::plain(tl!(
                    "Type in the empty row or column to add one. Drag a selection by its border to move it, or a column's edge to resize it."
                )),
            )
            .full_width(),
        ];
        ParamDialog::new("chartData", Word::plain(tl!("Chart Data")), rows)
            .values(Bind::bound(fields))
            .layout(ParamLayout::Document)
            .caption_column(true)
            .shaped(|dialog| dialog.resizable(true))
    })
}

/// Applies the confirmed sheet to its chart, returning any command refusal to the held form.
pub(crate) fn finish(app: &mut crate::SlideApp, result: &ParamResult, _host: &mut DialogHost) -> Result<(), String> {
    let Some(id) = result.fields.int("id") else { return Ok(()) };
    let sheet = Sheet::new(grid_value(&result.fields)?);
    if let Some(value) = sheet.bad_value() {
        return Err(crate::i18n::fmt(tl!("“{value}” isn't a number."), &[("value", value)]));
    }
    let cells = sheet.0;
    let categories: Vec<_> = cells.iter().skip(1).map(|row| row.first().cloned().unwrap_or_default()).collect();
    let series: Vec<_> = cells
        .first()
        .into_iter()
        .flatten()
        .skip(1)
        .enumerate()
        .map(|(at, name)| {
            let values: Vec<_> = cells.iter().skip(1).map(|row| row.get(at + 1).and_then(|cell| number(cell))).collect();
            json!({"name": name, "values": values})
        })
        .collect();
    // For each category and series now, the one it was when the dialog opened (its row less the names' row).
    let origin = origin_of(&result.fields);
    let categories_from: Option<Vec<Option<usize>>> =
        origin.as_ref().map(|(rows, _)| rows.iter().skip(1).map(|r| r.and_then(|r| r.checked_sub(1))).collect());
    let series_from: Option<Vec<Option<usize>>> =
        origin.as_ref().map(|(_, columns)| columns.iter().skip(1).map(|c| c.and_then(|c| c.checked_sub(1))).collect());
    app.run(
        "chart.data",
        json!({"id": id, "categories": categories, "series": series, "categories_from": categories_from, "series_from": series_from}),
    )
    .map(|_| ())
}

/// The origin of each row and column of the sheet, as the dialog kept them: `(rows, columns)`.
fn origin_of(fields: &DialogFields) -> Option<(Vec<Option<usize>>, Vec<Option<usize>>)> {
    let value: Vec<Vec<Option<usize>>> =
        fields.get("origin").and_then(|value| serde_json::to_value(value).ok()).and_then(|value| serde_json::from_value(value).ok())?;
    let mut lists = value.into_iter();
    Some((lists.next()?, lists.next()?))
}
