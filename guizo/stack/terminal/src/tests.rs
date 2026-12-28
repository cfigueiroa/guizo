// SPDX-License-Identifier: Apache-2.0
//
// Part of `terminal`, which is adapted from vt100 (https://github.com/doy/vt100-rust), commit
// fb0f54ec7222f4805f33cd3ca530229e0a0fe6ad.

//! Tests of `terminal`, written for the Guizo project. The recorded screens in `data` are from fleetmates
//! (commit 0eab1b70ca1fc8e9d12096385c194de19e5e354e), with `/home/` written as `/work/`, which has the same length.

use crate::{Color, MAX_COLS, MAX_HISTORY, MAX_ROWS, Terminal};

fn fed(rows: u16, cols: u16, history: usize, bytes: &[u8]) -> Terminal {
    let mut terminal = Terminal::new(rows, cols, history);
    terminal.feed(bytes);
    terminal
}

/// Everything that can be asked about a terminal is the same.
fn assert_same(a: &Terminal, b: &Terminal) {
    assert_eq!(a.size(), b.size());
    assert_eq!(a.cursor(), b.cursor());
    assert_eq!(a.cursor_hidden(), b.cursor_hidden());
    assert_eq!(a.alternate_screen(), b.alternate_screen());
    assert_eq!(a.history(), b.history());
    let (rows, cols) = a.size();
    for row in 0..rows {
        assert_eq!(a.row_wrapped(row), b.row_wrapped(row), "row {row}");
        for col in 0..cols {
            assert_eq!(a.cell(row, col), b.cell(row, col), "row {row}, column {col}");
        }
    }
}

const MIXED: &str = "one\r\n\x1b[1;32mtwo\x1b[0m\té e\u{301}\r\n\x1b]0;title\x07abcdefghij\u{85}\
    \x1bPq#1\x1b\\\x1b[44m\x1b[K\x1b[0m中文!\r\n\x1b[38:5:9mx\x1b[38;2;1;2;3my\x1b[2;3Hz\
    \x1b[?1049halt\x1b[?1049l\x1b[3;5r\n\n";

#[test]
fn text_and_cursor() {
    let terminal = fed(3, 10, 0, b"hi\r\nthere");
    assert_eq!(terminal.rows(), ["hi", "there", ""]);
    assert_eq!(terminal.cursor(), (1, 5));
}

#[test]
fn a_long_line_wraps() {
    let terminal = fed(3, 4, 0, b"abcdef");
    assert_eq!(terminal.rows(), ["abcd", "ef", ""]);
    assert!(terminal.row_wrapped(0));
    assert!(!terminal.row_wrapped(1));
    assert_eq!(terminal.cursor(), (1, 2));
}

#[test]
fn only_the_region_scrolls() {
    let terminal = fed(4, 5, 10, b"a\r\nb\r\nc\r\nd\x1b[2;3r\x1b[3;1H\n");
    assert_eq!(terminal.rows(), ["a", "c", "", "d"]);
    assert!(terminal.history().is_empty());
}

#[test]
fn the_history_has_a_limit() {
    let mut terminal = Terminal::new(2, 8, 3);
    for i in 0..10 {
        terminal.feed(format!("{i}\r\n").as_bytes());
    }
    assert_eq!(terminal.rows(), ["9", ""]);
    assert_eq!(terminal.history(), ["6", "7", "8"]);
    terminal.feed(b"\x1b[3J");
    assert!(terminal.history().is_empty());
}

#[test]
fn the_second_screen_leaves_the_first_as_it_was() {
    let mut terminal = fed(2, 8, 0, b"main\x1b[?1049halt");
    assert!(terminal.alternate_screen());
    assert_eq!(terminal.rows(), ["    alt", ""]);
    terminal.feed(b"\x1b[?1049l");
    assert!(!terminal.alternate_screen());
    assert_eq!(terminal.rows(), ["main", ""]);
    assert_eq!(terminal.cursor(), (0, 4));
}

#[test]
fn colours_and_attributes() {
    let terminal = fed(1, 8, 0, b"\x1b[1;31;48;5;200mx\x1b[38:2:1:2:3my\x1b[0mz");
    let x = terminal.cell(0, 0).unwrap();
    assert_eq!((x.fgcolor(), x.bgcolor(), x.bold()), (Color::Idx(1), Color::Idx(200), true));
    let y = terminal.cell(0, 1).unwrap();
    assert_eq!((y.fgcolor(), y.bgcolor()), (Color::Rgb(1, 2, 3), Color::Idx(200)));
    let z = terminal.cell(0, 2).unwrap();
    assert_eq!((z.fgcolor(), z.bgcolor(), z.bold()), (Color::Default, Color::Default, false));
    let w = fed(1, 8, 0, b"\x1b[48:2::4:5:6mw");
    assert_eq!(w.cell(0, 0).unwrap().bgcolor(), Color::Rgb(4, 5, 6));
}

#[test]
fn a_wide_character_takes_two_cells() {
    let mut terminal = fed(2, 4, 0, "中a".as_bytes());
    assert_eq!(terminal.rows(), ["中a", ""]);
    assert_eq!(terminal.cursor(), (0, 3));
    assert!(terminal.cell(0, 0).unwrap().is_wide());
    assert!(terminal.cell(0, 1).unwrap().is_wide_continuation());
    terminal.feed(b"\x1b[1;2Hb");
    assert_eq!(terminal.rows(), [" ba", ""]);
}

#[test]
fn a_new_size_uses_the_history() {
    let mut terminal = fed(4, 10, 10, b"1\r\n2\r\n3\r\n4");
    terminal.set_size(2, 10);
    assert_eq!(terminal.rows(), ["3", "4"]);
    assert_eq!(terminal.history(), ["1", "2"]);
    assert_eq!(terminal.cursor(), (1, 1));
    terminal.set_size(3, 10);
    assert_eq!(terminal.rows(), ["2", "3", "4"]);
    assert_eq!(terminal.history(), ["1"]);
    assert_eq!(terminal.cursor(), (2, 1));
}

#[test]
fn bytes_cut_at_any_place_give_the_same_screen() {
    let mut bytes = MIXED.as_bytes().to_vec();
    // Bytes that are not UTF-8: a lone one, characters without their end, and a C1 control.
    bytes.extend_from_slice(b"\xff|\xe4\xb8|\xe4\x1b[1m|\xe0\x85|\x85|\xf0\x9f\x9a\x80");
    let whole = fed(5, 9, 4, &bytes);
    for at in 0..=bytes.len() {
        let mut terminal = fed(5, 9, 4, &bytes[..at]);
        terminal.feed(&bytes[at..]);
        assert_same(&terminal, &whole);
    }
    let mut terminal = Terminal::new(5, 9, 4);
    for byte in &bytes {
        terminal.feed(std::slice::from_ref(byte));
    }
    assert_same(&terminal, &whole);
}

#[test]
fn an_unknown_command_changes_nothing() {
    let before = fed(5, 9, 4, MIXED.as_bytes());
    let mut after = fed(5, 9, 4, MIXED.as_bytes());
    after.feed(b"\x1b[99z\x1b[>c\x1b[=5h\x1b[?9999h\x1b[5$p\x1b[ q\x1b(B\x1b#8\x1bZ\x07\x0e\x0f");
    after.feed(b"\x1b]52;c;aGk=\x07\x1bPq#0;1;2\x1b\\\x1b_hidden\x1b\\\x1b^hidden\x1b\\\x1bXhidden\x1b\\");
    // More parameters than a command may have.
    after.feed(format!("\x1b[{}H", "1;".repeat(40)).as_bytes());
    assert_same(&after, &before);
}

#[test]
fn huge_numbers_stay_within_the_limits() {
    for action in "@ABCDEFGHJKLMPSTXbdfhlmrsu`".chars() {
        let mut terminal = Terminal::new(3, 5, 2);
        for prefix in ["", "?"] {
            let text = format!("abc\r\n\r\n\r\nx\x1b[{prefix}999999999999;999999999999{action}y");
            terminal.feed(text.as_bytes());
        }
        let (row, col) = terminal.cursor();
        assert_eq!(terminal.size(), (3, 5));
        assert!(row < 3 && col <= 5, "{action}");
        assert!(terminal.history().len() <= 2);
    }
    assert_eq!(Terminal::new(0, 0, 0).size(), (1, 1));
    assert_eq!(Terminal::new(u16::MAX, 1, usize::MAX).size(), (MAX_ROWS, 1));
    let mut terminal = Terminal::new(1, u16::MAX, usize::MAX);
    assert_eq!(terminal.size(), (1, MAX_COLS));
    for _ in 0..MAX_HISTORY + 5 {
        terminal.feed(b"\n");
    }
    assert_eq!(terminal.history().len(), MAX_HISTORY);
}

#[test]
fn formatted_draws_the_same_again() {
    let inputs: [&str; 5] = [
        MIXED,
        "one\r\n\x1b[32mtwo\x1b[0m\r\nabcdefghijklmnopqrst\r\n\x1b[44m\x1b[K\x1b[0m中文!\r\n\x1b[2;4Hz\x1b[3;4r\x1b[?25l",
        "a\r\nb\r\nc\r\nd\r\ne\r\nf\r\n\x1b[7mabcdef",
        "first\r\n\x1b[?1049h\x1b[35msecond screen\x1b[2;2H",
        "",
    ];
    for input in inputs {
        let terminal = fed(4, 6, 5, input.as_bytes());
        let copy = fed(4, 6, 5, terminal.formatted().as_bytes());
        assert_same(&copy, &terminal);
    }
}

#[test]
fn random_bytes_do_not_panic() {
    // Half of the bytes are from commands, so that many of them are complete.
    const COMMON: &[u8] =
        b"\x1b\x1b\x1b[[[;:?0123456789@ABCDEFGHJKLMPSTXbdfhlmrsu`cDE78 \r\n\t\x08\x18\x7f]P\\\xe4\xb8\xad\xcc\x81\xff";
    let mut state: u64 = 0x9e37_79b9_7f4a_7c15;
    let mut next = move || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    for (rows, cols) in [(1, 1), (1, 2), (2, 1), (5, 7), (24, 80)] {
        let mut terminal = Terminal::new(rows, cols, 8);
        for round in 0..400 {
            let mut piece = Vec::new();
            for _ in 0..next() % 64 {
                let value = next();
                if value % 2 == 0 {
                    piece.push(COMMON[(value >> 8) as usize % COMMON.len()]);
                } else {
                    piece.push((value >> 8) as u8);
                }
            }
            terminal.feed(&piece);
            if round % 17 == 0 {
                terminal.set_size((next() % 9) as u16, (next() % 9) as u16);
            }
            if round % 50 == 0 {
                terminal.feed(b"\x1b[?1049h\x1b[?6h\x1b[2;4r");
            }
            let (row, col) = terminal.cursor();
            let (height, width) = terminal.size();
            assert!(row < height && col <= width);
            assert!(terminal.rows().len() == usize::from(height) && terminal.history().len() <= 8);
        }
        let _ = terminal.formatted();
    }
}

/// A screen that was recorded at 40 rows and 120 columns shows each of these in one of its rows.
fn assert_shows(recorded: &str, wanted: &[&str]) {
    let rows = fed(40, 120, 1000, recorded.as_bytes()).rows();
    for text in wanted {
        assert!(rows.iter().any(|row| row.contains(text)), "no row has {text:?}: {rows:#?}");
    }
}

#[test]
fn recorded_screens_show_what_fleetmates_reads_from_them() {
    assert_shows(
        include_str!("../data/trust-folder.ansi"),
        &["Accessing workspace:", "/work/you/fixture-repo", "No, exit", "Yes, I trust this folder"],
    );
    assert_shows(
        include_str!("../data/permission.ansi"),
        &["Bash command", "node --test capture.test.mjs", "Run capture test suite", "Do you want to proceed?", "1. Yes", "2. No"],
    );
    assert_shows(include_str!("../data/question-text.ansi"), &["Should I paginate or truncate?", "Cogitated for 2s"]);
}
