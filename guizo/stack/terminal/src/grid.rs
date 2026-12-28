// SPDX-License-Identifier: MIT
//
// From vt100 0.18.1 (https://github.com/doy/vt100-rust), src/grid.rs, commit
// fb0f54ec7222f4805f33cd3ca530229e0a0fe6ad, Copyright (c) 2016 Jesse Luehrs, under MIT (LICENSE-VT100).
// Modified by the Guizo project: the view that scrolls into the history, the writers of commands and the
// callbacks were left out. A reverse index above the region no longer scrolls it.

//! The rows of one screen, its cursor, its region that scrolls and its history.

use std::collections::VecDeque;

use crate::row::Row;

#[derive(Copy, Clone, Debug)]
pub(crate) struct Pos {
    pub(crate) row: u16,
    pub(crate) col: u16,
}

#[derive(Clone, Debug)]
pub(crate) struct Grid {
    pub(crate) height: u16,
    pub(crate) width: u16,
    pub(crate) pos: Pos,
    saved_pos: Pos,
    /// Empty until `allocate`, then `height` rows of `width` cells.
    pub(crate) rows: Vec<Row>,
    pub(crate) scroll_top: u16,
    pub(crate) scroll_bottom: u16,
    pub(crate) origin_mode: bool,
    saved_origin_mode: bool,
    /// The rows that left by the top, the oldest first. At most `capacity`.
    pub(crate) history: VecDeque<Row>,
    pub(crate) capacity: usize,
}

impl Grid {
    pub(crate) fn new(height: u16, width: u16, capacity: usize) -> Grid {
        Grid {
            height,
            width,
            pos: Pos { row: 0, col: 0 },
            saved_pos: Pos { row: 0, col: 0 },
            rows: Vec::new(),
            scroll_top: 0,
            scroll_bottom: height - 1,
            origin_mode: false,
            saved_origin_mode: false,
            history: VecDeque::new(),
            capacity,
        }
    }

    pub(crate) fn allocate(&mut self) {
        while self.rows.len() < usize::from(self.height) {
            self.rows.push(Row::new(self.width));
        }
    }

    pub(crate) fn clear(&mut self) {
        self.pos = Pos { row: 0, col: 0 };
        self.saved_pos = self.pos;
        for row in &mut self.rows {
            row.reset();
        }
        self.scroll_top = 0;
        self.scroll_bottom = self.height - 1;
        self.origin_mode = false;
        self.saved_origin_mode = false;
    }

    /// A new size. Rows are cut or filled, and lines are not wrapped again. A lower screen sends rows of the top
    /// to the history, and a higher one takes them back.
    pub(crate) fn set_size(&mut self, height: u16, width: u16) {
        if height == self.height && width == self.width {
            return;
        }
        self.scroll_top = 0;
        self.scroll_bottom = self.height - 1;
        let was_empty = self.rows.is_empty();
        let (mut up, mut down) = (0, 0);
        if !was_empty && height < self.height {
            let below = self.height - self.pos.row - 1;
            up = (self.height - height).saturating_sub(below);
            self.scroll_up(up);
            self.rows.truncate(usize::from(height));
        } else if !was_empty {
            while down < height - self.height {
                let Some(row) = self.history.pop_back() else { break };
                self.rows.insert(0, row);
                down += 1;
            }
        }
        if !was_empty {
            while self.rows.len() < usize::from(height) {
                self.rows.push(Row::new(width));
            }
        }
        if let Some(row) = self.rows.last_mut() {
            row.wrap(false);
        }
        for row in &mut self.rows {
            row.resize(width);
        }
        self.height = height;
        self.width = width;
        self.scroll_bottom = height - 1;
        self.pos.row = (self.pos.row.saturating_sub(up) + down).min(height - 1);
        self.saved_pos.row = (self.saved_pos.row.saturating_sub(up).saturating_add(down)).min(height - 1);
        self.pos.col = self.pos.col.min(width - 1);
        self.saved_pos.col = self.saved_pos.col.min(width - 1);
    }

    /// Puts the cursor, counted from the region in origin mode.
    pub(crate) fn set_pos(&mut self, row: u16, col: u16) {
        if self.origin_mode {
            self.pos.row = row.saturating_add(self.scroll_top).min(self.scroll_bottom);
        } else {
            self.pos.row = row.min(self.height - 1);
        }
        self.pos.col = col.min(self.width - 1);
    }

    pub(crate) fn save_cursor(&mut self) {
        self.saved_pos = self.pos;
        self.saved_origin_mode = self.origin_mode;
    }

    pub(crate) fn restore_cursor(&mut self) {
        self.pos = self.saved_pos;
        self.origin_mode = self.saved_origin_mode;
    }

    pub(crate) fn row_mut(&mut self, row: u16) -> Option<&mut Row> {
        self.rows.get_mut(usize::from(row))
    }

    pub(crate) fn current_row_mut(&mut self) -> Option<&mut Row> {
        self.row_mut(self.pos.row)
    }

    pub(crate) fn insert_lines(&mut self, count: u16) {
        if self.pos.row < self.scroll_top || self.pos.row > self.scroll_bottom {
            return;
        }
        let between = &mut self.rows[usize::from(self.pos.row)..=usize::from(self.scroll_bottom)];
        let count = usize::from(count).min(between.len());
        between.rotate_right(count);
        for row in &mut between[..count] {
            row.reset();
        }
        self.rows[usize::from(self.scroll_bottom)].wrap(false);
    }

    pub(crate) fn delete_lines(&mut self, count: u16) {
        if self.pos.row < self.scroll_top || self.pos.row > self.scroll_bottom {
            return;
        }
        let between = &mut self.rows[usize::from(self.pos.row)..=usize::from(self.scroll_bottom)];
        let count = usize::from(count).min(between.len());
        for row in &mut between[..count] {
            row.reset();
        }
        between.rotate_left(count);
    }

    /// Scrolls the region up. A row that leaves the top of the screen goes to the history.
    pub(crate) fn scroll_up(&mut self, count: u16) {
        let top = usize::from(self.scroll_top);
        let count = usize::from(count).min(usize::from(self.scroll_bottom - self.scroll_top) + 1);
        for at in 0..count {
            let row = &mut self.rows[top + at];
            if top == 0 && self.capacity > 0 {
                let mut kept = std::mem::replace(row, Row::new(self.width));
                kept.trim();
                if self.history.len() >= self.capacity {
                    self.history.pop_front();
                }
                self.history.push_back(kept);
            } else {
                row.reset();
            }
        }
        self.rows[top..=usize::from(self.scroll_bottom)].rotate_left(count);
    }

    pub(crate) fn scroll_down(&mut self, count: u16) {
        let between = &mut self.rows[usize::from(self.scroll_top)..=usize::from(self.scroll_bottom)];
        let count = usize::from(count).min(between.len());
        between.rotate_right(count);
        for row in &mut between[..count] {
            row.reset();
        }
        self.rows[usize::from(self.scroll_bottom)].wrap(false);
    }

    pub(crate) fn set_scroll_region(&mut self, top: u16, bottom: u16) {
        let bottom = bottom.min(self.height - 1);
        if top < bottom {
            self.scroll_top = top;
            self.scroll_bottom = bottom;
        } else {
            self.scroll_top = 0;
            self.scroll_bottom = self.height - 1;
        }
        self.pos = Pos { row: if self.origin_mode { self.scroll_top } else { 0 }, col: 0 };
    }

    fn in_region(&self) -> bool {
        self.pos.row >= self.scroll_top && self.pos.row <= self.scroll_bottom
    }

    pub(crate) fn set_origin_mode(&mut self, mode: bool) {
        self.origin_mode = mode;
        self.set_pos(0, 0);
    }

    /// Down, stopping at the end of the region, or of the screen if the cursor is outside of it.
    pub(crate) fn down(&mut self, count: u16) {
        let last = if self.in_region() { self.scroll_bottom } else { self.height - 1 };
        self.pos.row = self.pos.row.saturating_add(count).min(last);
    }

    pub(crate) fn up(&mut self, count: u16) {
        let first = if self.in_region() { self.scroll_top } else { 0 };
        self.pos.row = self.pos.row.saturating_sub(count).max(first);
    }

    /// One row down, scrolling at the end of the region. Says whether it scrolled.
    pub(crate) fn line_feed(&mut self) -> bool {
        if self.pos.row == self.scroll_bottom {
            self.scroll_up(1);
            true
        } else {
            self.pos.row = (self.pos.row + 1).min(self.height - 1);
            false
        }
    }

    pub(crate) fn reverse_line_feed(&mut self) {
        if self.pos.row == self.scroll_top {
            self.scroll_down(1);
        } else {
            self.pos.row = self.pos.row.saturating_sub(1);
        }
    }

    /// Before a character of `width` cells that does not fit: goes to the next row. `wrap` says that the row
    /// continues there. `width` is at most the width of the screen.
    pub(crate) fn col_wrap(&mut self, width: u16, wrap: bool) {
        if self.pos.col <= self.width - width {
            return;
        }
        let before = self.pos.row;
        self.pos.col = 0;
        let scrolled = self.line_feed();
        // The row that was left is one up if the screen scrolled, and gone if it was the only one of the region.
        let left = if scrolled { before.checked_sub(1) } else { Some(before) };
        let now = self.pos.row;
        if let Some(left) = left {
            if let Some(row) = self.row_mut(left) {
                row.wrap(wrap && left + 1 == now);
            }
        }
    }
}
