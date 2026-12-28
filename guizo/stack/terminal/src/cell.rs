// SPDX-License-Identifier: MIT
//
// From vt100 0.18.1 (https://github.com/doy/vt100-rust), src/cell.rs and src/attrs.rs, commit
// fb0f54ec7222f4805f33cd3ca530229e0a0fe6ad, Copyright (c) 2016 Jesse Luehrs, under MIT (LICENSE-VT100).
// Modified by the Guizo project: the width comes from `width`, and U+FE0F no longer widens a cell. The colours
// and attributes are written as a whole `SGR` command.

//! One cell of the grid: its text, its colours and its attributes.

use std::fmt::Write as _;

use crate::width::char_width;

/// The colour of the text or of what is behind it.
#[derive(Eq, PartialEq, Debug, Copy, Clone)]
pub enum Color {
    Default,
    /// One of the 256 colours of the palette.
    Idx(u8),
    Rgb(u8, u8, u8),
}

pub(crate) const BOLD: u8 = 0b0000_0001;
pub(crate) const DIM: u8 = 0b0000_0010;
pub(crate) const ITALIC: u8 = 0b0000_0100;
pub(crate) const UNDERLINE: u8 = 0b0000_1000;
pub(crate) const INVERSE: u8 = 0b0001_0000;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Attrs {
    pub(crate) fgcolor: Color,
    pub(crate) bgcolor: Color,
    pub(crate) mode: u8,
}

fn write_color(out: &mut String, color: Color, base: u8) {
    let _ = match color {
        Color::Default => Ok(()),
        Color::Idx(i) => write!(out, ";{base};5;{i}"),
        Color::Rgb(r, g, b) => write!(out, ";{base};2;{r};{g};{b}"),
    };
}

impl Attrs {
    pub(crate) const fn new() -> Attrs {
        Attrs { fgcolor: Color::Default, bgcolor: Color::Default, mode: 0 }
    }

    /// Appends the command that sets these attributes, whatever was set before.
    pub(crate) fn write_sgr(&self, out: &mut String) {
        out.push_str("\x1b[0");
        for (bit, code) in [(BOLD, ";1"), (DIM, ";2"), (ITALIC, ";3"), (UNDERLINE, ";4"), (INVERSE, ";7")] {
            if self.mode & bit != 0 {
                out.push_str(code);
            }
        }
        write_color(out, self.fgcolor, 38);
        write_color(out, self.bgcolor, 48);
        out.push('m');
    }
}

/// The bytes of text that one cell holds: a character and the marks on it. Marks that do not fit are dropped.
const CONTENT_BYTES: usize = 22;

const IS_WIDE: u8 = 0b1000_0000;
const IS_WIDE_CONTINUATION: u8 = 0b0100_0000;
const LEN_BITS: u8 = 0b0001_1111;

/// One cell of the grid.
#[derive(Clone, Debug)]
pub struct Cell {
    contents: [u8; CONTENT_BYTES],
    len: u8,
    attrs: Attrs,
}

impl PartialEq for Cell {
    fn eq(&self, other: &Cell) -> bool {
        self.len == other.len && self.attrs == other.attrs && self.contents[..self.len()] == other.contents[..other.len()]
    }
}

impl Cell {
    pub(crate) fn new() -> Cell {
        Cell { contents: [0; CONTENT_BYTES], len: 0, attrs: Attrs::new() }
    }

    fn len(&self) -> usize {
        usize::from(self.len & LEN_BITS)
    }

    pub(crate) fn set(&mut self, c: char, attrs: Attrs) {
        self.len = 0;
        self.append_char(0, c);
        if char_width(c) > 1 {
            self.len |= IS_WIDE;
        }
        self.attrs = attrs;
    }

    pub(crate) fn append(&mut self, c: char) {
        let len = self.len();
        if len >= CONTENT_BYTES - 4 {
            return;
        }
        if len == 0 {
            self.contents[0] = b' ';
            self.len += 1;
        }
        let start = self.len();
        self.append_char(start, c);
    }

    fn append_char(&mut self, start: usize, c: char) {
        c.encode_utf8(&mut self.contents[start..]);
        self.len += c.len_utf8() as u8;
    }

    pub(crate) fn clear(&mut self, attrs: Attrs) {
        self.len = 0;
        self.attrs = attrs;
    }

    pub(crate) fn set_wide_continuation(&mut self, wide: bool) {
        if wide {
            self.len |= IS_WIDE_CONTINUATION;
        } else {
            self.len &= !IS_WIDE_CONTINUATION;
        }
    }

    pub(crate) fn attrs(&self) -> Attrs {
        self.attrs
    }

    /// Nothing was written or erased with a colour here.
    pub(crate) fn is_blank(&self) -> bool {
        self.len == 0 && self.attrs == Attrs::new()
    }

    /// The text of the cell, empty if nothing is there.
    pub fn contents(&self) -> &str {
        std::str::from_utf8(&self.contents[..self.len()]).unwrap_or("")
    }

    pub fn has_contents(&self) -> bool {
        self.len() > 0
    }

    /// The character takes this cell and the next one.
    pub fn is_wide(&self) -> bool {
        self.len & IS_WIDE != 0
    }

    pub fn is_wide_continuation(&self) -> bool {
        self.len & IS_WIDE_CONTINUATION != 0
    }

    pub fn fgcolor(&self) -> Color {
        self.attrs.fgcolor
    }

    pub fn bgcolor(&self) -> Color {
        self.attrs.bgcolor
    }

    pub fn bold(&self) -> bool {
        self.attrs.mode & BOLD != 0
    }

    pub fn dim(&self) -> bool {
        self.attrs.mode & DIM != 0
    }

    pub fn italic(&self) -> bool {
        self.attrs.mode & ITALIC != 0
    }

    pub fn underline(&self) -> bool {
        self.attrs.mode & UNDERLINE != 0
    }

    pub fn inverse(&self) -> bool {
        self.attrs.mode & INVERSE != 0
    }
}
