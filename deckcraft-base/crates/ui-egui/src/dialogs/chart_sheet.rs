//! The cells of the Chart Data dialog: the first row holds the series names, the first column the
//! categories, and the rest the values. What the sheet's gestures and buttons do to them.
use std::ops::Range;

const MAX_ROWS: usize = 10_001;
const MAX_COLUMNS: usize = 65;

/// Rows of equal length.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Sheet(pub Vec<Vec<String>>);

/// A rectangle of cells.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Block {
    pub rows: Range<usize>,
    pub columns: Range<usize>,
}

impl Sheet {
    pub fn new(mut cells: Vec<Vec<String>>) -> Self {
        let columns = cells.iter().map(Vec::len).max().unwrap_or(0).max(1);
        if cells.is_empty() {
            cells.push(Vec::new());
        }
        for row in &mut cells {
            row.resize(columns, String::new());
        }
        Self(cells)
    }

    pub fn rows(&self) -> usize {
        self.0.len()
    }

    pub fn columns(&self) -> usize {
        self.0.first().map_or(0, Vec::len)
    }

    pub fn text(&self, row: usize, column: usize) -> &str {
        self.0.get(row).and_then(|cells| cells.get(column)).map_or("", String::as_str)
    }

    /// Adds a named category under the others.
    pub fn add_row(&mut self) {
        if self.rows() >= MAX_ROWS {
            return;
        }
        let mut row = vec![String::new(); self.columns()];
        if let Some(name) = row.first_mut() {
            *name = crate::i18n::fmt(tl!("Category {n}"), &[("n", &self.rows().to_string())]);
        }
        self.0.push(row);
    }

    /// Adds a named series after the others.
    pub fn add_column(&mut self) {
        let at = self.columns();
        if at >= MAX_COLUMNS {
            return;
        }
        for (row, cells) in self.0.iter_mut().enumerate() {
            cells.push(if row == 0 { crate::i18n::fmt(tl!("Series {n}"), &[("n", &at.to_string())]) } else { String::new() });
        }
    }

    /// Writes a cell; one past the last row or column adds what is missing up to it.
    pub fn set(&mut self, row: usize, column: usize, text: String) {
        if row >= MAX_ROWS || column >= MAX_COLUMNS || (text.is_empty() && (row >= self.rows() || column >= self.columns())) {
            return;
        }
        while self.rows() <= row {
            self.add_row();
        }
        while self.columns() <= column {
            self.add_column();
        }
        self.0[row][column] = text;
    }

    /// The cells of `block`, in shape, empty ones included.
    pub fn copy(&self, block: &Block) -> Vec<Vec<String>> {
        block.rows.clone().map(|row| block.columns.clone().map(|column| self.text(row, column).to_owned()).collect()).collect()
    }

    /// Writes `cells` from `row`, `column` on; false, and nothing written, when they don't fit the sheet's limits.
    pub fn paste(&mut self, row: usize, column: usize, cells: &[Vec<String>]) -> bool {
        let width = cells.iter().map(Vec::len).max().unwrap_or(0);
        if !fits(row, cells.len(), column, width) {
            return false;
        }
        for (r, line) in cells.iter().enumerate() {
            for (c, text) in line.iter().enumerate() {
                self.set(row + r, column + c, text.clone());
            }
        }
        true
    }

    pub fn clear(&mut self, block: &Block) {
        for row in self.0.iter_mut().take(block.rows.end).skip(block.rows.start) {
            for cell in row.iter_mut().take(block.columns.end).skip(block.columns.start) {
                cell.clear();
            }
        }
    }

    /// Moves cells, as dragging a selection by its border does. Nothing moves unless all of it fits.
    pub fn move_block(&mut self, block: &Block, row: usize, column: usize) -> bool {
        let cells = self.copy(block);
        if !fits(row, cells.len(), column, cells.first().map_or(0, Vec::len)) {
            return false;
        }
        self.clear(block);
        self.paste(row, column, &cells)
    }

    /// Repeats `source` over `target`, as dragging the fill handle does. Nothing is filled unless `target` fits.
    pub fn fill(&mut self, source: &Block, target: &Block) -> bool {
        let cells = self.copy(source);
        let (rows, columns) = (source.rows.len(), source.columns.len());
        if rows == 0 || columns == 0 || !fits(target.rows.start, target.rows.len(), target.columns.start, target.columns.len()) {
            return false;
        }
        for row in target.rows.clone() {
            for column in target.columns.clone() {
                // Counted from the source, so filling up or left keeps the pattern in step. The source's start is
                // reduced modulo the pattern first, so the subtraction never goes below zero.
                let r = (row + rows - source.rows.start % rows) % rows;
                let c = (column + columns - source.columns.start % columns) % columns;
                self.set(row, column, cells[r][c].clone());
            }
        }
        true
    }

    /// Tab-separated text, as spreadsheets exchange cells.
    pub fn to_text(&self, block: &Block) -> String {
        self.copy(block).iter().map(|row| row.join("\t")).collect::<Vec<_>>().join("\n")
    }

    pub fn paste_text(&mut self, row: usize, column: usize, text: &str) -> bool {
        let lines: Vec<Vec<String>> =
            text.trim_end_matches(['\r', '\n']).lines().map(|line| line.split('\t').map(|cell| cell.trim().to_owned()).collect()).collect();
        self.paste(row, column, &lines)
    }

    /// The categories of `block` that can go; the names' row and one category always stay.
    pub fn removable_rows(&self, block: &Block) -> Range<usize> {
        removable(&block.rows, self.rows())
    }

    /// The series of `block` that can go; the categories' column and one series always stay.
    pub fn removable_columns(&self, block: &Block) -> Range<usize> {
        removable(&block.columns, self.columns())
    }

    pub fn remove_rows(&mut self, block: &Block) {
        self.0.drain(self.removable_rows(block));
    }

    pub fn remove_columns(&mut self, block: &Block) {
        let gone = self.removable_columns(block);
        for row in &mut self.0 {
            row.drain(gone.clone());
        }
    }

    /// The first value that isn't a number.
    pub fn bad_value(&self) -> Option<&str> {
        self.0.iter().skip(1).flat_map(|row| row.iter().skip(1)).map(|cell| cell.trim()).find(|cell| !cell.is_empty() && number(cell).is_none())
    }
}

/// Whether `rows` by `columns` cells from `row`, `column` stay within the sheet's limits.
fn fits(row: usize, rows: usize, column: usize, columns: usize) -> bool {
    row.saturating_add(rows) <= MAX_ROWS && column.saturating_add(columns) <= MAX_COLUMNS
}

fn removable(selected: &Range<usize>, count: usize) -> Range<usize> {
    let range = selected.start.max(1)..selected.end.min(count);
    if range.is_empty() || range.len() >= count.saturating_sub(1) { 1..1 } else { range }
}

/// The number typed in a cell; a single comma is a decimal comma, as Vietnamese writes it.
pub(super) fn number(cell: &str) -> Option<f64> {
    let cell = cell.trim();
    let decimal_comma = cell.matches(',').count() == 1 && !cell.contains('.');
    let value = if decimal_comma { cell.replace(',', ".").parse::<f64>() } else { cell.parse::<f64>() };
    value.ok().filter(|value| value.is_finite())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sheet() -> Sheet {
        let rows = [["", "A", "B"], ["Q1", "1", "2"], ["Q2", "3", "4"]];
        Sheet::new(rows.iter().map(|row| row.iter().map(|cell| (*cell).to_owned()).collect()).collect())
    }

    fn block(rows: Range<usize>, columns: Range<usize>) -> Block {
        Block { rows, columns }
    }

    #[test]
    fn a_cell_takes_a_decimal_comma() {
        assert_eq!(number(" 4,5 "), Some(4.5));
        assert_eq!(number("4.5"), Some(4.5));
        assert_eq!(number("-12"), Some(-12.0));
        for other in ["", "abc", "1,2,3", "1.234,5", "inf"] {
            assert_eq!(number(other), None, "{other}");
        }
        let mut s = sheet();
        assert_eq!(s.bad_value(), None);
        s.set(2, 2, "abc".into());
        assert_eq!(s.bad_value(), Some("abc"));
    }

    #[test]
    fn new_rows_and_columns_have_names() {
        let mut s = sheet();
        s.add_row();
        s.add_column();
        assert!(s.text(3, 0).contains('3') && s.text(0, 3).contains('3'), "{s:?}");
        // Typing past the edge adds what is missing; leaving an empty cell there doesn't.
        s.set(4, 4, "9".into());
        assert_eq!((s.rows(), s.columns(), s.text(4, 4)), (5, 5, "9"));
        s.set(5, 5, String::new());
        assert_eq!((s.rows(), s.columns()), (5, 5));
        assert!(s.0.iter().all(|row| row.len() == 5));
    }

    #[test]
    fn rows_and_columns_go_but_the_names_and_the_last_stay() {
        let mut s = sheet();
        s.remove_rows(&block(0..2, 0..1));
        assert_eq!((s.rows(), s.text(0, 1), s.text(1, 0)), (2, "A", "Q2"));
        s.remove_rows(&block(1..2, 0..1));
        assert_eq!(s.rows(), 2, "the last category stays");
        s.remove_columns(&block(0..1, 1..2));
        assert_eq!((s.columns(), s.text(0, 1), s.text(1, 1)), (2, "B", "4"));
        s.remove_columns(&block(0..1, 0..9));
        assert_eq!(s.columns(), 2, "the last series stays");
    }

    #[test]
    fn cells_move_fill_and_paste() {
        let mut s = sheet();
        s.move_block(&block(1..2, 1..3), 2, 1);
        assert_eq!((s.text(1, 1), s.text(2, 1), s.text(2, 2)), ("", "1", "2"));
        s.fill(&block(2..3, 1..2), &block(1..4, 1..2));
        assert_eq!((s.text(1, 1), s.text(3, 1), s.rows()), ("1", "1", 4));
        s.paste_text(1, 1, "7\t8\r\n9\t10\r\n");
        assert_eq!(s.to_text(&block(1..3, 1..3)), "7\t8\n9\t10");
        s.clear(&block(1..3, 1..3));
        assert_eq!(s.to_text(&block(1..3, 1..3)), "\t\n\t");
    }

    #[test]
    fn nothing_moves_or_pastes_past_the_limits() {
        // A cell at the last series and a sheet at the last series: moving or pasting past it does nothing,
        // so the source is not cleared first.
        let mut s = sheet();
        let last = MAX_COLUMNS - 1;
        s.set(1, last, "9".into());
        let before = s.clone();
        assert!(!s.move_block(&block(1..2, last..last + 1), 1, last + 1));
        assert_eq!(s, before, "a refused move keeps its source");
        assert!(!s.paste(1, last, &[vec!["1".into(), "2".into()]]));
        assert_eq!(s, before, "a refused paste writes nothing");
        assert!(!s.fill(&block(1..2, 0..1), &block(1..2, last..last + 2)));
        assert_eq!(s, before);
    }

    #[test]
    fn filling_left_from_a_later_column_does_not_underflow() {
        // The sheet can be wider than the limit (a chart's own series), so a fill to the left starts past the
        // source; the pattern must still be taken from the right cell.
        let mut s = Sheet::new(vec![vec!["".into(); 70], vec!["q".into(); 70]]);
        assert!(s.fill(&block(1..2, 67..68), &block(1..2, 1..64)));
        assert_eq!(s.text(1, 1), "q");
        // A target past the limits is refused, not wrapped around.
        assert!(!s.fill(&block(1..2, 67..68), &block(1..2, 1..67)));
    }
}
