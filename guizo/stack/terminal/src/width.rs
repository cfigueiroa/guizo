// SPDX-License-Identifier: Apache-2.0
//
// Part of `terminal`, which is adapted from vt100 (https://github.com/doy/vt100-rust), commit
// fb0f54ec7222f4805f33cd3ca530229e0a0fe6ad.
//
// From Open Rattle (https://github.com/openrattleorg/rattle), stack/ui-terminal/src/width.rs, commit
// beb7cf5e265cb7ea7d50334793cb2132139e0b5f, under Apache-2.0.
// Modified by the Guizo project: only the width of one character was kept.

//! How many cells a character takes in a terminal. Terminals disagree on some emoji.

mod table;

use std::cmp::Ordering;
use table::{WIDE, ZERO};

fn within(ranges: &[(u32, u32)], c: char) -> bool {
    let c = c as u32;
    ranges
        .binary_search_by(|&(first, last)| {
            if last < c {
                Ordering::Less
            } else if first > c {
                Ordering::Greater
            } else {
                Ordering::Equal
            }
        })
        .is_ok()
}

/// The cells `c` takes: 0 for a mark, 2 for a wide character, else 1. A control is for the caller to refuse.
pub fn char_width(c: char) -> u16 {
    if c.is_ascii() {
        1
    } else if within(ZERO, c) {
        0
    } else if within(WIDE, c) {
        2
    } else {
        1
    }
}
