use crate::{
    cell::{Cell, cells},
    style::Style,
};

/// A rectangle of cells: what a [`Screen`](crate::Screen) is composed from.
///
/// Rows and columns count from 0. A wide cell always has both its halves:
/// writing over one blanks the other.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Surface {
    width: u16,
    height: u16,
    cells: Vec<Cell>,
}

impl Surface {
    /// A surface of spaces.
    pub fn new(width: u16, height: u16) -> Self {
        Self::filled(width, height, Cell::blank(Style::default()))
    }

    /// A surface of holes, for a layer that should only cover what is
    /// written on it.
    pub fn unpainted(width: u16, height: u16) -> Self {
        Self::filled(width, height, Cell::unpainted())
    }

    fn filled(width: u16, height: u16, cell: Cell) -> Self {
        Self {
            width,
            height,
            cells: vec![cell; usize::from(width) * usize::from(height)],
        }
    }

    /// Columns.
    pub fn width(&self) -> u16 {
        self.width
    }

    /// Rows.
    pub fn height(&self) -> u16 {
        self.height
    }

    /// The cell at `row`, `col`, if that's on the surface.
    pub fn get(&self, row: u16, col: u16) -> Option<&Cell> {
        self.index(row.into(), col.into()).map(|i| &self.cells[i])
    }

    /// The rows, top to bottom.
    pub fn rows(&self) -> impl Iterator<Item = &[Cell]> {
        // A chunk size of 0 panics, and with no columns there are no cells.
        self.cells.chunks(usize::from(self.width).max(1))
    }

    /// Makes every cell a space in `style`.
    pub fn clear(&mut self, style: Style) {
        self.cells.fill(Cell::blank(style));
    }

    /// Makes every cell a hole.
    pub fn erase(&mut self) {
        self.cells.fill(Cell::unpainted());
    }

    /// Writes `text` with its first column at `row`, `col`.
    ///
    /// What falls outside the surface is left out, and a wide character is
    /// written whole or not at all. Nothing wraps.
    pub fn write(&mut self, row: i32, col: i32, text: &str, style: Style) {
        if row < 0 || row >= self.height.into() {
            return;
        }
        let mut pen = i64::from(col);
        for cell in cells(text, style) {
            // Off the left edge, or the second half of a wide character whose
            // first half was.
            if pen < 0 || (pen == 0 && cell.is_continuation()) {
                pen += 1;
                continue;
            }
            if !self.put(row.into(), pen, cell) {
                return;
            }
            pen += 1;
        }
    }

    fn index(&self, row: i64, col: i64) -> Option<usize> {
        let inside =
            (0..self.height.into()).contains(&row) && (0..self.width.into()).contains(&col);
        inside.then(|| row as usize * usize::from(self.width) + col as usize)
    }

    pub(crate) fn at(&self, row: i64, col: i64) -> Option<&Cell> {
        self.index(row, col).map(|i| &self.cells[i])
    }

    pub(crate) fn style_mut(&mut self, row: i64, col: i64) -> Option<&mut Style> {
        self.index(row, col).map(|i| &mut self.cells[i].style)
    }

    /// Places a cell, first blanking whatever wide cell it lands on. Returns
    /// false, having done nothing, if it doesn't fit.
    pub(crate) fn put(&mut self, row: i64, col: i64, cell: Cell) -> bool {
        let Some(i) = self.index(row, col) else {
            return false;
        };
        if cell.width() == 2 && self.index(row, col + 1).is_none() {
            return false;
        }
        let other = match self.cells[i].width() {
            0 => self.index(row, col - 1),
            2 => self.index(row, col + 1),
            _ => None,
        };
        if let Some(other) = other {
            self.cells[other] = Cell::blank(self.cells[other].style);
        }
        self.cells[i] = cell;
        true
    }
}
