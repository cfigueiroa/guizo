// SPDX-License-Identifier: MIT
//
// From vt100 0.18.1 (https://github.com/doy/vt100-rust), src/row.rs, commit
// fb0f54ec7222f4805f33cd3ca530229e0a0fe6ad, Copyright (c) 2016 Jesse Luehrs, under MIT (LICENSE-VT100).
// Modified by the Guizo project: a place that could panic on half of a wide character no longer can, the text
// of a row is new, and one writer of commands is in place of the three of the origin.

//! One row of cells.

use std::fmt::Write as _;

use crate::cell::{Attrs, Cell};

#[derive(Clone, Debug)]
pub(crate) struct Row {
    cells: Vec<Cell>,
    wrapped: bool,
}

impl Row {
    pub(crate) fn new(cols: u16) -> Row {
        Row { cells: vec![Cell::new(); usize::from(cols)], wrapped: false }
    }

    pub(crate) fn reset(&mut self) {
        for cell in &mut self.cells {
            *cell = Cell::new();
        }
        self.wrapped = false;
    }

    pub(crate) fn clear(&mut self, attrs: Attrs) {
        for cell in &mut self.cells {
            cell.clear(attrs);
        }
        self.wrapped = false;
    }

    pub(crate) fn get(&self, col: u16) -> Option<&Cell> {
        self.cells.get(usize::from(col))
    }

    pub(crate) fn get_mut(&mut self, col: u16) -> Option<&mut Cell> {
        self.cells.get_mut(usize::from(col))
    }

    pub(crate) fn insert(&mut self, at: u16, count: u16) {
        let at = usize::from(at).min(self.cells.len());
        let count = usize::from(count).min(self.cells.len() - at);
        if count == 0 {
            self.wrapped = false;
            return;
        }
        let was_continuation = self.cells[at].is_wide_continuation();
        self.cells[at].set_wide_continuation(false);
        let slice = &mut self.cells[at..];
        slice.rotate_right(count);
        for cell in &mut slice[..count] {
            *cell = Cell::new();
        }
        if was_continuation {
            self.cells[at].set_wide_continuation(true);
        }
        self.set_truncated();
    }

    pub(crate) fn remove(&mut self, start: u16, end: u16) {
        self.wrapped = false;
        let end = usize::from(end).min(self.cells.len());
        let start = usize::from(start);
        if start >= end {
            return;
        }
        self.clear_wide(start);
        if end - 1 != start {
            self.clear_wide(end - 1);
        }
        let count = end - start;
        let slice = &mut self.cells[start..];
        for cell in &mut slice[..count] {
            *cell = Cell::new();
        }
        slice.rotate_left(count);
    }

    pub(crate) fn erase(&mut self, col: u16, attrs: Attrs) {
        let at = usize::from(col);
        if at >= self.cells.len() {
            return;
        }
        let taken = if self.cells[at].is_wide() { 2 } else { 1 };
        self.clear_wide(at);
        self.cells[at].clear(attrs);
        if at == self.cells.len().saturating_sub(taken) {
            self.wrapped = false;
        }
    }

    fn set_truncated(&mut self) {
        self.wrapped = false;
        if let Some(last) = self.cells.last_mut() {
            if last.is_wide() {
                let attrs = last.attrs();
                last.clear(attrs);
            }
        }
    }

    /// Makes the row at least `len` cells long.
    pub(crate) fn grow(&mut self, len: u16) {
        if self.cells.len() < usize::from(len) {
            self.cells.resize(usize::from(len), Cell::new());
            self.wrapped = false;
        }
    }

    pub(crate) fn resize(&mut self, len: u16) {
        if usize::from(len) < self.cells.len() {
            self.cells.truncate(usize::from(len));
            self.set_truncated();
        } else {
            self.grow(len);
        }
    }

    /// Frees the blank cells at the end, of a row that goes to the history.
    pub(crate) fn trim(&mut self) {
        let excess = self.cells.iter().rev().take_while(|cell| cell.is_blank()).count();
        self.cells.truncate(self.cells.len() - excess);
        self.cells.shrink_to_fit();
    }

    pub(crate) fn wrap(&mut self, wrap: bool) {
        self.wrapped = wrap;
    }

    pub(crate) fn wrapped(&self) -> bool {
        self.wrapped
    }

    /// Clears the other half of a wide character that has one half at `at`.
    fn clear_wide(&mut self, at: usize) {
        let other = match self.cells.get(at) {
            Some(cell) if cell.is_wide() => {
                if at + 1 >= self.cells.len() {
                    let attrs = self.cells[at].attrs();
                    self.cells[at].clear(attrs);
                    return;
                }
                at + 1
            }
            Some(cell) if cell.is_wide_continuation() && at > 0 => at - 1,
            _ => return,
        };
        let attrs = self.cells[other].attrs();
        self.cells[other].clear(attrs);
    }

    /// The text of the first `cols` cells, with a space for each empty cell between two characters.
    pub(crate) fn text(&self, cols: u16) -> String {
        let mut out = String::new();
        let mut blank = 0usize;
        for cell in self.cells.iter().take(usize::from(cols)) {
            if cell.is_wide_continuation() {
                continue;
            }
            if cell.has_contents() {
                for _ in 0..blank {
                    out.push(' ');
                }
                blank = 0;
                out.push_str(cell.contents());
            } else {
                blank += 1;
            }
        }
        out
    }

    /// Whether writing this row would begin with a character in its first cell.
    pub(crate) fn starts_with_text(&self) -> bool {
        self.cells.first().is_some_and(Cell::has_contents)
    }

    /// Appends the commands that draw this row from its first cell, on a row that is blank. `pen` is what the
    /// last command set. Says where the cursor column is at the end.
    pub(crate) fn write_formatted(&self, out: &mut String, cols: u16, pen: &mut Attrs) -> u16 {
        let cols = usize::from(cols).min(self.cells.len());
        let mut at = 0;
        let mut cursor = 0;
        while at < cols {
            let cell = &self.cells[at];
            if cell.is_blank() || cell.is_wide_continuation() || (cell.is_wide() && at + 2 > cols) {
                at += 1;
                continue;
            }
            if at > cursor {
                let _ = write!(out, "\x1b[{}C", at - cursor);
                cursor = at;
            }
            if *pen != cell.attrs() {
                *pen = cell.attrs();
                pen.write_sgr(out);
            }
            if cell.has_contents() {
                out.push_str(cell.contents());
                at += if cell.is_wide() { 2 } else { 1 };
                cursor = at;
            } else {
                // Erased with a colour: erase again, so that the cells stay empty.
                let mut end = at + 1;
                while end < cols && self.cells[end] == *cell {
                    end += 1;
                }
                let _ = write!(out, "\x1b[{}X", end - at);
                at = end;
            }
        }
        cursor as u16
    }
}
