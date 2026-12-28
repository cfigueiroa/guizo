// SPDX-License-Identifier: MIT
//
// From vt100 0.18.1 (https://github.com/doy/vt100-rust), src/parser.rs and src/lib.rs, commit
// fb0f54ec7222f4805f33cd3ca530229e0a0fe6ad, Copyright (c) 2016 Jesse Luehrs, under MIT (LICENSE-VT100).
// Modified by the Guizo project: a smaller interface, with limits on the size and on the history.

//! `terminal`: what a terminal shows after a program wrote to it.
//!
//! `Terminal` takes bytes in pieces of any size and does no IO. It keeps the grid of cells with colours and
//! attributes, the cursor, lines that wrap, the region that scrolls, the second screen and a limited history.
//! `rows` gives the rows that are visible as text, and `formatted` gives commands that draw it all again.
//!
//! Limits: at most `MAX_ROWS` rows, `MAX_COLS` columns and `MAX_HISTORY` rows of history. A cell takes 32
//! bytes, so a screen and a history at all the limits take about 400 MB: choose the history for the use. What
//! the parser holds does not grow. A command that it does not know changes nothing. A new size cuts or fills the rows, and does not wrap lines again, which
//! xterm does. There are no line drawing character sets, no way to turn wrapping off, no tab stops other than
//! every 8 columns, and no insert mode. A wide character is decided by its first code point. Titles, the
//! mouse and the keys are not kept. `formatted` does not keep a cursor that was saved.
//!
//! Tested, not proved.

mod cell;
mod grid;
mod parser;
mod row;
mod screen;
mod width;

#[cfg(test)]
mod tests;

pub use cell::{Cell, Color};

/// The most rows of a screen.
pub const MAX_ROWS: u16 = 1000;
/// The most columns of a screen.
pub const MAX_COLS: u16 = 1000;
/// The most rows of history.
pub const MAX_HISTORY: usize = 10_000;

/// A screen that is fed with what a program wrote.
pub struct Terminal {
    parser: parser::Parser,
    screen: screen::Screen,
}

fn bounded(value: u16, most: u16) -> u16 {
    value.max(1).min(most)
}

impl Terminal {
    /// A blank screen. A size of 0 counts as 1, and a number above its limit as the limit.
    pub fn new(rows: u16, cols: u16, history: usize) -> Terminal {
        Terminal {
            parser: parser::Parser::new(),
            screen: screen::Screen::new(bounded(rows, MAX_ROWS), bounded(cols, MAX_COLS), history.min(MAX_HISTORY)),
        }
    }

    /// Takes the next bytes of the program. A command or a character may be cut between two calls.
    pub fn feed(&mut self, bytes: &[u8]) {
        self.parser.advance(&mut self.screen, bytes);
    }

    /// A new size, within the limits of `new`. The region that scrolls becomes the whole screen.
    pub fn set_size(&mut self, rows: u16, cols: u16) {
        self.screen.set_size(bounded(rows, MAX_ROWS), bounded(cols, MAX_COLS));
    }

    /// The number of rows and of columns.
    pub fn size(&self) -> (u16, u16) {
        let grid = self.screen.grid();
        (grid.height, grid.width)
    }

    /// The row and the column of the cursor, from 0. After a character in the last column, the column is the
    /// number of columns, until something moves the cursor or wraps.
    pub fn cursor(&self) -> (u16, u16) {
        let pos = self.screen.grid().pos;
        (pos.row, pos.col)
    }

    pub fn cursor_hidden(&self) -> bool {
        self.screen.hide_cursor
    }

    /// Whether the second screen is shown.
    pub fn alternate_screen(&self) -> bool {
        self.screen.in_alternate
    }

    pub fn cell(&self, row: u16, col: u16) -> Option<&Cell> {
        self.screen.grid().rows.get(usize::from(row))?.get(col)
    }

    /// Whether the text of this visible row continues in the next one.
    pub fn row_wrapped(&self, row: u16) -> bool {
        self.screen.grid().rows.get(usize::from(row)).is_some_and(row::Row::wrapped)
    }

    /// The visible rows as text, without the blanks at the end of each.
    pub fn rows(&self) -> Vec<String> {
        let grid = self.screen.grid();
        grid.rows.iter().map(|row| row.text(grid.width)).collect()
    }

    /// The history of the first screen as text, the oldest row first.
    pub fn history(&self) -> Vec<String> {
        let grid = self.screen.primary();
        grid.history.iter().map(|row| row.text(grid.width)).collect()
    }

    /// Text with commands that, fed to a new `Terminal` of the same size and history, draws the history, the
    /// screens and the cursor again.
    pub fn formatted(&self) -> String {
        self.screen.formatted()
    }
}
