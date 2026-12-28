// SPDX-License-Identifier: MIT
//
// From vt100 0.18.1 (https://github.com/doy/vt100-rust), src/screen.rs and src/perform.rs, commit
// fb0f54ec7222f4805f33cd3ca530229e0a0fe6ad, Copyright (c) 2016 Jesse Luehrs, under MIT (LICENSE-VT100).
// Modified by the Guizo project: the input modes, the callbacks and the differences between two screens were
// left out. `IND`, `NEL`, `SCOSC`, `SCORC` and the modes 1047 and 1048 were added. A command marked as
// ignored does nothing, `REP` is limited to one screen, U+FFFD is drawn, and the second screen starts with
// the cursor where it was.

//! What each command does to the screen.

use std::fmt::Write as _;

use crate::cell::{Attrs, BOLD, Color, DIM, INVERSE, ITALIC, UNDERLINE};
use crate::grid::Grid;
use crate::parser::{Params, Perform};
use crate::row::Row;
use crate::width::char_width;

#[derive(Clone, Debug)]
pub(crate) struct Screen {
    grid: Grid,
    alternate: Grid,
    pub(crate) in_alternate: bool,
    pub(crate) hide_cursor: bool,
    attrs: Attrs,
    saved_attrs: Attrs,
    last_char: Option<char>,
}

impl Screen {
    /// `height` and `width` are at least 1.
    pub(crate) fn new(height: u16, width: u16, history: usize) -> Screen {
        let mut grid = Grid::new(height, width, history);
        grid.allocate();
        Screen {
            grid,
            alternate: Grid::new(height, width, 0),
            in_alternate: false,
            hide_cursor: false,
            attrs: Attrs::new(),
            saved_attrs: Attrs::new(),
            last_char: None,
        }
    }

    pub(crate) fn set_size(&mut self, height: u16, width: u16) {
        self.grid.set_size(height, width);
        self.alternate.set_size(height, width);
    }

    /// The screen that is shown.
    pub(crate) fn grid(&self) -> &Grid {
        if self.in_alternate { &self.alternate } else { &self.grid }
    }

    /// The first screen, which has the history.
    pub(crate) fn primary(&self) -> &Grid {
        &self.grid
    }

    fn grid_mut(&mut self) -> &mut Grid {
        if self.in_alternate { &mut self.alternate } else { &mut self.grid }
    }

    /// The cursor stays where it was, as in xterm.
    fn enter_alternate(&mut self) {
        if !self.in_alternate {
            self.alternate.pos = self.grid.pos;
        }
        self.in_alternate = true;
        self.alternate.allocate();
    }

    fn leave_alternate(&mut self) {
        if self.in_alternate {
            self.grid.pos = self.alternate.pos;
        }
        self.in_alternate = false;
    }

    fn save_cursor(&mut self) {
        self.grid_mut().save_cursor();
        self.saved_attrs = self.attrs;
    }

    fn restore_cursor(&mut self) {
        self.grid_mut().restore_cursor();
        self.attrs = self.saved_attrs;
    }

    /// The commands that draw this screen, its history and its cursor on a new screen of the same size.
    pub(crate) fn formatted(&self) -> String {
        let mut out = String::from("\x1bc");
        let mut pen = Attrs::new();
        write_grid(&mut out, &self.grid, &mut pen);
        if self.in_alternate {
            // 1049 saves the pen: a plain one is what leaving the second screen gives back.
            pen = Attrs::new();
            out.push_str("\x1b[0m\x1b[?1049h\x1b[H");
            write_grid(&mut out, &self.alternate, &mut pen);
        }
        self.attrs.write_sgr(&mut out);
        if self.hide_cursor {
            out.push_str("\x1b[?25l");
        }
        out
    }

    fn text(&mut self, c: char) {
        if c.is_control() {
            return;
        }
        let width = char_width(c);
        let attrs = self.attrs;
        let grid = self.grid_mut();
        let cols = grid.width;
        if width == 0 {
            // A mark goes on the character before the cursor.
            let Some(mut col) = grid.pos.col.checked_sub(1) else { return };
            let Some(row) = grid.current_row_mut() else { return };
            if row.get(col).is_some_and(|cell| cell.is_wide_continuation()) {
                col = col.saturating_sub(1);
            }
            if let Some(cell) = row.get_mut(col) {
                cell.append(c);
            }
            return;
        }
        if width > cols {
            return;
        }
        let mut wrap = false;
        if grid.pos.col + width > cols {
            let row = grid.pos.row;
            wrap = grid
                .rows
                .get(usize::from(row))
                .and_then(|row| row.get(cols - 1))
                .is_some_and(|cell| cell.has_contents() || cell.is_wide_continuation());
        }
        grid.col_wrap(width, wrap);
        let col = grid.pos.col;
        grid.pos.col = col.saturating_add(width);
        if let Some(row) = grid.current_row_mut() {
            put(row, col, c, width, attrs, cols);
        }
        self.last_char = Some(c);
    }

    fn line_feed(&mut self) {
        self.grid_mut().line_feed();
    }

    fn carriage_return(&mut self) {
        self.grid_mut().pos.col = 0;
    }

    fn set_col(&mut self, col: u16) {
        let grid = self.grid_mut();
        grid.pos.col = col.min(grid.width - 1);
    }

    fn erase_display(&mut self, mode: u16) {
        let attrs = self.attrs;
        let grid = self.grid_mut();
        let at = usize::from(grid.pos.row);
        match mode {
            0 => {
                for row in grid.rows.iter_mut().skip(at + 1) {
                    row.clear(attrs);
                }
                self.erase_line(0);
            }
            1 => {
                for row in grid.rows.iter_mut().take(at) {
                    row.clear(attrs);
                }
                self.erase_line(1);
            }
            2 => {
                for row in &mut grid.rows {
                    row.clear(attrs);
                }
            }
            3 => grid.history.clear(),
            _ => {}
        }
    }

    fn erase_line(&mut self, mode: u16) {
        let attrs = self.attrs;
        let grid = self.grid_mut();
        let col = grid.pos.col;
        let cols = grid.width;
        let Some(row) = grid.current_row_mut() else { return };
        match mode {
            0 => erase(row, col, cols, attrs),
            1 => erase(row, 0, col.saturating_add(1).min(cols), attrs),
            2 => row.clear(attrs),
            _ => {}
        }
    }

    fn mode(&mut self, mode: u16, on: bool) {
        match mode {
            6 => self.grid_mut().set_origin_mode(on),
            25 => self.hide_cursor = !on,
            47 | 1047 => {
                if on {
                    self.enter_alternate();
                } else {
                    self.leave_alternate();
                }
            }
            1048 => {
                if on {
                    self.save_cursor();
                } else {
                    self.restore_cursor();
                }
            }
            1049 => {
                if on {
                    self.save_cursor();
                    self.alternate.clear();
                    self.enter_alternate();
                } else {
                    self.leave_alternate();
                    self.restore_cursor();
                }
            }
            _ => {}
        }
    }

    fn sgr(&mut self, params: &Params) {
        if params.is_empty() {
            self.attrs = Attrs::new();
            return;
        }
        let mut iter = params.iter();
        while let Some(param) = iter.next() {
            let attrs = &mut self.attrs;
            match param {
                [0] => *attrs = Attrs::new(),
                [1] => attrs.mode = attrs.mode & !DIM | BOLD,
                [2] => attrs.mode = attrs.mode & !BOLD | DIM,
                [3] => attrs.mode |= ITALIC,
                [4] => attrs.mode |= UNDERLINE,
                [7] => attrs.mode |= INVERSE,
                [22] => attrs.mode &= !(BOLD | DIM),
                [23] => attrs.mode &= !ITALIC,
                [24] => attrs.mode &= !UNDERLINE,
                [27] => attrs.mode &= !INVERSE,
                [n @ 30..=37] => attrs.fgcolor = Color::Idx((*n - 30) as u8),
                [39] => attrs.fgcolor = Color::Default,
                [n @ 40..=47] => attrs.bgcolor = Color::Idx((*n - 40) as u8),
                [49] => attrs.bgcolor = Color::Default,
                [n @ 90..=97] => attrs.fgcolor = Color::Idx((*n - 82) as u8),
                [n @ 100..=107] => attrs.bgcolor = Color::Idx((*n - 92) as u8),
                [which @ (38 | 48), rest @ ..] => {
                    let color = match rest {
                        // The second form has the colour space of ITU T.416 before the colour.
                        [2, r, g, b] | [2, _, r, g, b] => rgb(*r, *g, *b),
                        [5, i] => index(*i),
                        // With `;` in place of `:`, the rest comes as further parameters.
                        [] => match iter.next() {
                            Some([2]) => {
                                let r = single(iter.next());
                                let g = single(iter.next());
                                let b = single(iter.next());
                                match (r, g, b) {
                                    (Some(r), Some(g), Some(b)) => rgb(r, g, b),
                                    _ => None,
                                }
                            }
                            Some([5]) => single(iter.next()).and_then(index),
                            _ => None,
                        },
                        _ => None,
                    };
                    let Some(color) = color else { return };
                    if *which == 38 {
                        attrs.fgcolor = color;
                    } else {
                        attrs.bgcolor = color;
                    }
                }
                _ => {}
            }
        }
    }
}

fn single(param: Option<&[u16]>) -> Option<u16> {
    match param {
        Some([value]) => Some(*value),
        _ => None,
    }
}

fn index(i: u16) -> Option<Color> {
    u8::try_from(i).ok().map(Color::Idx)
}

fn rgb(r: u16, g: u16, b: u16) -> Option<Color> {
    match (u8::try_from(r), u8::try_from(g), u8::try_from(b)) {
        (Ok(r), Ok(g), Ok(b)) => Some(Color::Rgb(r, g, b)),
        _ => None,
    }
}

fn erase(row: &mut Row, start: u16, end: u16, attrs: Attrs) {
    for col in start..end {
        row.erase(col, attrs);
    }
}

/// Writes a character at `col`, where its `width` cells fit, and mends the wide characters that it cuts.
fn put(row: &mut Row, col: u16, c: char, width: u16, attrs: Attrs, cols: u16) {
    // The first half of a wide character whose second half is written over.
    if col > 0 {
        if let Some(before) = row.get_mut(col - 1) {
            if before.is_wide() {
                let kept = before.attrs();
                before.clear(kept);
            }
        }
    }
    let was_wide = row.get(col).is_some_and(|cell| cell.is_wide());
    if let Some(cell) = row.get_mut(col) {
        cell.set(c, attrs);
    }
    if width == 1 {
        if was_wide {
            if let Some(next) = row.get_mut(col.saturating_add(1)) {
                next.set(' ', attrs);
            }
        }
        return;
    }
    let mut next_was_wide = false;
    if let Some(next) = row.get_mut(col.saturating_add(1)) {
        next_was_wide = next.is_wide();
        next.clear(Attrs::new());
        next.set_wide_continuation(true);
    }
    if next_was_wide {
        if let Some(after) = row.get_mut(col.saturating_add(2)) {
            after.clear(attrs);
        }
        if col.saturating_add(3) == cols {
            row.wrap(false);
        }
    }
}

/// Appends the history and the rows of a grid, then its region and its cursor, to commands that start on a
/// blank screen with the cursor at the top.
fn write_grid(out: &mut String, grid: &Grid, pen: &mut Attrs) {
    let cols = grid.width;
    // Whether the row before is wrapped and was written up to the last column, so that text continues by itself.
    let mut joined = false;
    let mut first = true;
    let mut rows = grid.history.iter().chain(&grid.rows).peekable();
    while let Some(row) = rows.next() {
        if !first && !joined {
            out.push_str("\r\n");
        }
        first = false;
        let end = row.write_formatted(out, cols, pen);
        joined = false;
        if row.wrapped() && end == cols {
            if let Some(next) = rows.peek() {
                joined = true;
                if !next.starts_with_text() {
                    // Wrap with a space, then erase it, without colours.
                    *pen = Attrs::new();
                    out.push_str("\x1b[0m \r\x1b[K");
                }
            }
        }
        // A row that scrolls in takes no colour from the pen: only commands that erase do.
    }
    let (top, bottom) = (grid.scroll_top, grid.scroll_bottom);
    if top != 0 || bottom != grid.height - 1 {
        let _ = write!(out, "\x1b[{};{}r", top + 1, bottom + 1);
    }
    if grid.origin_mode {
        out.push_str("\x1b[?6h");
    }
    let base = if grid.origin_mode { top } else { 0 };
    let line = grid.pos.row.saturating_sub(base) + 1;
    if grid.pos.col < cols {
        let _ = write!(out, "\x1b[{};{}H", line, grid.pos.col + 1);
        return;
    }
    // The cursor waits past the last column: only writing the last character again puts it there.
    let mut col = cols - 1;
    let Some(row) = grid.rows.get(usize::from(grid.pos.row)) else { return };
    if col > 0 && row.get(col).is_some_and(|cell| cell.is_wide_continuation()) {
        col -= 1;
    }
    let _ = write!(out, "\x1b[{};{}H", line, col + 1);
    if let Some(cell) = row.get(col) {
        if cell.has_contents() {
            *pen = cell.attrs();
            pen.write_sgr(out);
            out.push_str(cell.contents());
        }
    }
}

/// The first number of a command, or `default` if it is absent or 0.
fn first_or(params: &Params, default: u16) -> u16 {
    let first = params.iter().next().and_then(|param| param.first().copied()).unwrap_or(0);
    if first == 0 { default } else { first }
}

fn second_or(params: &Params, default: u16) -> u16 {
    let second = params.iter().nth(1).and_then(|param| param.first().copied()).unwrap_or(0);
    if second == 0 { default } else { second }
}

impl Perform for Screen {
    fn print(&mut self, c: char) {
        self.text(c);
    }

    fn execute(&mut self, byte: u8) {
        match byte {
            8 => {
                let grid = self.grid_mut();
                grid.pos.col = grid.pos.col.saturating_sub(1);
            }
            9 => {
                let grid = self.grid_mut();
                let next = (grid.pos.col - grid.pos.col % 8).saturating_add(8);
                grid.pos.col = next.min(grid.width - 1);
            }
            10..=12 => self.line_feed(),
            13 => self.carriage_return(),
            _ => {}
        }
    }

    fn esc_dispatch(&mut self, intermediates: &[u8], byte: u8) {
        if !intermediates.is_empty() {
            return;
        }
        match byte {
            b'7' => self.save_cursor(),
            b'8' => self.restore_cursor(),
            b'D' => self.line_feed(),
            b'E' => {
                self.carriage_return();
                self.line_feed();
            }
            b'M' => self.grid_mut().reverse_line_feed(),
            b'c' => *self = Screen::new(self.grid.height, self.grid.width, self.grid.capacity),
            _ => {}
        }
    }

    fn csi_dispatch(&mut self, params: &Params, intermediates: &[u8], ignore: bool, action: char) {
        if ignore {
            return;
        }
        if intermediates == b"?" {
            match action {
                'h' | 'l' => {
                    for param in params.iter() {
                        if let [mode] = param {
                            self.mode(*mode, action == 'h');
                        }
                    }
                }
                'J' => self.erase_display(first_or(params, 0)),
                'K' => self.erase_line(first_or(params, 0)),
                _ => {}
            }
            return;
        }
        if !intermediates.is_empty() {
            return;
        }
        let count = first_or(params, 1);
        let attrs = self.attrs;
        match action {
            '@' => {
                let grid = self.grid_mut();
                let col = grid.pos.col;
                if let Some(row) = grid.current_row_mut() {
                    row.insert(col, count);
                }
            }
            'A' => self.grid_mut().up(count),
            'B' => self.grid_mut().down(count),
            'C' => {
                let col = self.grid().pos.col.saturating_add(count);
                self.set_col(col);
            }
            'D' => {
                let grid = self.grid_mut();
                grid.pos.col = grid.pos.col.saturating_sub(count);
            }
            'E' => {
                self.carriage_return();
                self.grid_mut().down(count);
            }
            'F' => {
                self.carriage_return();
                self.grid_mut().up(count);
            }
            'G' | '`' => self.set_col(count - 1),
            'H' | 'f' => self.grid_mut().set_pos(count - 1, second_or(params, 1) - 1),
            'J' => self.erase_display(first_or(params, 0)),
            'K' => self.erase_line(first_or(params, 0)),
            'L' => self.grid_mut().insert_lines(count),
            'M' => self.grid_mut().delete_lines(count),
            'P' => {
                let grid = self.grid_mut();
                let col = grid.pos.col;
                if let Some(row) = grid.current_row_mut() {
                    row.remove(col, col.saturating_add(count));
                }
            }
            'S' => self.grid_mut().scroll_up(count),
            'T' => self.grid_mut().scroll_down(count),
            'X' => {
                let grid = self.grid_mut();
                let col = grid.pos.col;
                let end = col.saturating_add(count).min(grid.width);
                if let Some(row) = grid.current_row_mut() {
                    erase(row, col, end, attrs);
                }
            }
            'b' => {
                if let Some(c) = self.last_char {
                    let grid = self.grid();
                    let most = u32::from(grid.height) * u32::from(grid.width);
                    for _ in 0..u32::from(count).min(most) {
                        self.text(c);
                    }
                }
            }
            'd' => {
                let grid = self.grid_mut();
                grid.pos.row = (count - 1).min(grid.height - 1);
            }
            'm' => self.sgr(params),
            'r' => {
                let grid = self.grid_mut();
                let bottom = second_or(params, grid.height);
                grid.set_scroll_region(count - 1, bottom - 1);
            }
            's' => self.save_cursor(),
            'u' => self.restore_cursor(),
            _ => {}
        }
    }
}
