// SPDX-License-Identifier: Apache-2.0 OR MIT
//
// Part of `terminal`, which is adapted from vt100 (https://github.com/doy/vt100-rust), commit
// fb0f54ec7222f4805f33cd3ca530229e0a0fe6ad.
//
// From vte 0.15.0 (https://github.com/alacritty/vte), src/lib.rs and src/params.rs, commit
// 3b3da71c34cc1256c7e20981cf03f8eb95e08ffc, by Joe Wilm, Christian Duerr and others, under Apache-2.0 or MIT.
// Modified by the Guizo project: the text of an operating system command and of a device control string is
// read and thrown away, so the parser holds a fixed amount of memory and has no unsafe code. `memchr` is a
// search by hand. A C1 control that is cut between two pieces is executed, as when it comes whole.

//! The state machine of Paul Williams for ANSI commands (https://vt100.net/emu/dec_ansi_parser), with UTF-8.
//! It says what arrived, and gives no meaning to it.

use std::str;

const MAX_INTERMEDIATES: usize = 2;
/// How many parameters and subparameters a command may have. One with more is marked as ignored.
pub const MAX_PARAMS: usize = 32;

/// The parameters of a command, each with its subparameters. A value stops at 65535.
pub struct Params {
    subparams: [u8; MAX_PARAMS],
    params: [u16; MAX_PARAMS],
    current_subparams: u8,
    len: usize,
}

impl Params {
    fn new() -> Params {
        Params { subparams: [0; MAX_PARAMS], params: [0; MAX_PARAMS], current_subparams: 0, len: 0 }
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn iter(&self) -> ParamsIter<'_> {
        ParamsIter { params: self, index: 0 }
    }

    fn is_full(&self) -> bool {
        self.len == MAX_PARAMS
    }

    fn clear(&mut self) {
        self.current_subparams = 0;
        self.len = 0;
    }

    /// Adds a parameter. The caller has seen that there is room.
    fn push(&mut self, item: u16) {
        self.subparams[self.len - self.current_subparams as usize] = self.current_subparams + 1;
        self.params[self.len] = item;
        self.current_subparams = 0;
        self.len += 1;
    }

    /// Adds a subparameter. The caller has seen that there is room.
    fn extend(&mut self, item: u16) {
        self.subparams[self.len - self.current_subparams as usize] = self.current_subparams + 1;
        self.params[self.len] = item;
        self.current_subparams += 1;
        self.len += 1;
    }
}

/// Each parameter as a slice of its subparameters.
pub struct ParamsIter<'a> {
    params: &'a Params,
    index: usize,
}

impl<'a> Iterator for ParamsIter<'a> {
    type Item = &'a [u16];

    fn next(&mut self) -> Option<&'a [u16]> {
        let params: &'a Params = self.params;
        if self.index >= params.len {
            return None;
        }
        let count = usize::from(params.subparams[self.index]).max(1);
        let end = (self.index + count).min(params.len);
        let found = &params.params[self.index..end];
        self.index = end;
        Some(found)
    }
}

/// What the parser found.
pub trait Perform {
    fn print(&mut self, c: char);
    /// A C0 or C1 control.
    fn execute(&mut self, byte: u8);
    fn csi_dispatch(&mut self, params: &Params, intermediates: &[u8], ignore: bool, action: char);
    fn esc_dispatch(&mut self, intermediates: &[u8], byte: u8);
}

#[derive(PartialEq, Eq, Copy, Clone)]
enum State {
    CsiEntry,
    CsiIgnore,
    CsiIntermediate,
    CsiParam,
    DcsEntry,
    DcsIgnore,
    DcsIntermediate,
    DcsParam,
    DcsPassthrough,
    Escape,
    EscapeIntermediate,
    OscString,
    SosPmApcString,
    Ground,
}

/// Reads commands and text from bytes that come in pieces of any size.
pub struct Parser {
    state: State,
    intermediates: [u8; MAX_INTERMEDIATES],
    intermediate_idx: usize,
    params: Params,
    param: u16,
    ignoring: bool,
    partial_utf8: [u8; 4],
    partial_utf8_len: usize,
}

impl Parser {
    pub fn new() -> Parser {
        Parser {
            state: State::Ground,
            intermediates: [0; MAX_INTERMEDIATES],
            intermediate_idx: 0,
            params: Params::new(),
            param: 0,
            ignoring: false,
            partial_utf8: [0; 4],
            partial_utf8_len: 0,
        }
    }

    pub fn advance<P: Perform>(&mut self, performer: &mut P, bytes: &[u8]) {
        let mut i = 0;
        if self.partial_utf8_len != 0 {
            i += self.advance_partial_utf8(performer, bytes);
        }
        while i < bytes.len() {
            if self.state == State::Ground {
                i += self.advance_ground(performer, &bytes[i..]);
            } else {
                self.change_state(performer, bytes[i]);
                i += 1;
            }
        }
    }

    fn change_state<P: Perform>(&mut self, performer: &mut P, byte: u8) {
        match self.state {
            State::CsiEntry => self.advance_csi_entry(performer, byte),
            State::CsiIgnore => self.advance_csi_ignore(performer, byte),
            State::CsiIntermediate => self.advance_csi_intermediate(performer, byte),
            State::CsiParam => self.advance_csi_param(performer, byte),
            State::DcsEntry => self.advance_dcs_entry(performer, byte),
            State::DcsIntermediate => self.advance_dcs_intermediate(performer, byte),
            State::DcsParam => self.advance_dcs_param(performer, byte),
            State::DcsPassthrough => self.advance_dcs_passthrough(performer, byte),
            State::Escape => self.advance_esc(performer, byte),
            State::EscapeIntermediate => self.advance_esc_intermediate(performer, byte),
            State::OscString => self.advance_osc_string(performer, byte),
            State::DcsIgnore | State::SosPmApcString => self.anywhere(performer, byte),
            State::Ground => {}
        }
    }

    fn advance_csi_entry<P: Perform>(&mut self, performer: &mut P, byte: u8) {
        match byte {
            0x00..=0x17 | 0x19 | 0x1C..=0x1F => performer.execute(byte),
            0x20..=0x2F => {
                self.action_collect(byte);
                self.state = State::CsiIntermediate;
            }
            0x30..=0x39 => {
                self.action_paramnext(byte);
                self.state = State::CsiParam;
            }
            0x3A => {
                self.action_subparam();
                self.state = State::CsiParam;
            }
            0x3B => {
                self.action_param();
                self.state = State::CsiParam;
            }
            0x3C..=0x3F => {
                self.action_collect(byte);
                self.state = State::CsiParam;
            }
            0x40..=0x7E => self.action_csi_dispatch(performer, byte),
            _ => self.anywhere(performer, byte),
        }
    }

    fn advance_csi_ignore<P: Perform>(&mut self, performer: &mut P, byte: u8) {
        match byte {
            0x00..=0x17 | 0x19 | 0x1C..=0x1F => performer.execute(byte),
            0x20..=0x3F | 0x7F => {}
            0x40..=0x7E => self.state = State::Ground,
            _ => self.anywhere(performer, byte),
        }
    }

    fn advance_csi_intermediate<P: Perform>(&mut self, performer: &mut P, byte: u8) {
        match byte {
            0x00..=0x17 | 0x19 | 0x1C..=0x1F => performer.execute(byte),
            0x20..=0x2F => self.action_collect(byte),
            0x30..=0x3F => self.state = State::CsiIgnore,
            0x40..=0x7E => self.action_csi_dispatch(performer, byte),
            _ => self.anywhere(performer, byte),
        }
    }

    fn advance_csi_param<P: Perform>(&mut self, performer: &mut P, byte: u8) {
        match byte {
            0x00..=0x17 | 0x19 | 0x1C..=0x1F => performer.execute(byte),
            0x20..=0x2F => {
                self.action_collect(byte);
                self.state = State::CsiIntermediate;
            }
            0x30..=0x39 => self.action_paramnext(byte),
            0x3A => self.action_subparam(),
            0x3B => self.action_param(),
            0x3C..=0x3F => self.state = State::CsiIgnore,
            0x40..=0x7E => self.action_csi_dispatch(performer, byte),
            0x7F => {}
            _ => self.anywhere(performer, byte),
        }
    }

    fn advance_dcs_entry<P: Perform>(&mut self, performer: &mut P, byte: u8) {
        match byte {
            0x00..=0x17 | 0x19 | 0x1C..=0x1F | 0x7F => {}
            0x20..=0x2F => self.state = State::DcsIntermediate,
            0x30..=0x3F => self.state = State::DcsParam,
            0x40..=0x7E => self.state = State::DcsPassthrough,
            _ => self.anywhere(performer, byte),
        }
    }

    fn advance_dcs_intermediate<P: Perform>(&mut self, performer: &mut P, byte: u8) {
        match byte {
            0x00..=0x17 | 0x19 | 0x1C..=0x2F | 0x7F => {}
            0x30..=0x3F => self.state = State::DcsIgnore,
            0x40..=0x7E => self.state = State::DcsPassthrough,
            _ => self.anywhere(performer, byte),
        }
    }

    fn advance_dcs_param<P: Perform>(&mut self, performer: &mut P, byte: u8) {
        match byte {
            0x00..=0x17 | 0x19 | 0x1C..=0x1F | 0x30..=0x3B | 0x7F => {}
            0x20..=0x2F => self.state = State::DcsIntermediate,
            0x3C..=0x3F => self.state = State::DcsIgnore,
            0x40..=0x7E => self.state = State::DcsPassthrough,
            _ => self.anywhere(performer, byte),
        }
    }

    fn advance_dcs_passthrough<P: Perform>(&mut self, performer: &mut P, byte: u8) {
        match byte {
            0x18 | 0x1A => {
                performer.execute(byte);
                self.state = State::Ground;
            }
            0x1B => {
                self.reset_params();
                self.state = State::Escape;
            }
            0x9C => self.state = State::Ground,
            _ => {}
        }
    }

    fn advance_esc<P: Perform>(&mut self, performer: &mut P, byte: u8) {
        match byte {
            0x00..=0x17 | 0x19 | 0x1C..=0x1F => performer.execute(byte),
            0x20..=0x2F => {
                self.action_collect(byte);
                self.state = State::EscapeIntermediate;
            }
            0x50 => {
                self.reset_params();
                self.state = State::DcsEntry;
            }
            0x58 | 0x5E..=0x5F => self.state = State::SosPmApcString,
            0x5B => {
                self.reset_params();
                self.state = State::CsiEntry;
            }
            0x5D => self.state = State::OscString,
            0x30..=0x4F | 0x51..=0x57 | 0x59..=0x5A | 0x5C | 0x60..=0x7E => {
                performer.esc_dispatch(&self.intermediates[..self.intermediate_idx], byte);
                self.state = State::Ground;
            }
            0x18 | 0x1A => {
                performer.execute(byte);
                self.state = State::Ground;
            }
            _ => {}
        }
    }

    fn advance_esc_intermediate<P: Perform>(&mut self, performer: &mut P, byte: u8) {
        match byte {
            0x00..=0x17 | 0x19 | 0x1C..=0x1F => performer.execute(byte),
            0x20..=0x2F => self.action_collect(byte),
            0x30..=0x7E => {
                performer.esc_dispatch(&self.intermediates[..self.intermediate_idx], byte);
                self.state = State::Ground;
            }
            0x7F => {}
            _ => self.anywhere(performer, byte),
        }
    }

    fn advance_osc_string<P: Perform>(&mut self, performer: &mut P, byte: u8) {
        match byte {
            0x07 => self.state = State::Ground,
            0x18 | 0x1A => {
                performer.execute(byte);
                self.state = State::Ground;
            }
            0x1B => {
                self.reset_params();
                self.state = State::Escape;
            }
            _ => {}
        }
    }

    fn anywhere<P: Perform>(&mut self, performer: &mut P, byte: u8) {
        match byte {
            0x18 | 0x1A => {
                performer.execute(byte);
                self.state = State::Ground;
            }
            0x1B => {
                self.reset_params();
                self.state = State::Escape;
            }
            _ => {}
        }
    }

    fn action_csi_dispatch<P: Perform>(&mut self, performer: &mut P, byte: u8) {
        if self.params.is_full() {
            self.ignoring = true;
        } else {
            self.params.push(self.param);
        }
        let intermediates = &self.intermediates[..self.intermediate_idx];
        performer.csi_dispatch(&self.params, intermediates, self.ignoring, char::from(byte));
        self.state = State::Ground;
    }

    fn action_collect(&mut self, byte: u8) {
        if self.intermediate_idx == MAX_INTERMEDIATES {
            self.ignoring = true;
        } else {
            self.intermediates[self.intermediate_idx] = byte;
            self.intermediate_idx += 1;
        }
    }

    fn action_subparam(&mut self) {
        if self.params.is_full() {
            self.ignoring = true;
        } else {
            self.params.extend(self.param);
            self.param = 0;
        }
    }

    fn action_param(&mut self) {
        if self.params.is_full() {
            self.ignoring = true;
        } else {
            self.params.push(self.param);
            self.param = 0;
        }
    }

    fn action_paramnext(&mut self, byte: u8) {
        if self.params.is_full() {
            self.ignoring = true;
        } else {
            self.param = self.param.saturating_mul(10).saturating_add(u16::from(byte - b'0'));
        }
    }

    fn reset_params(&mut self) {
        self.intermediate_idx = 0;
        self.ignoring = false;
        self.param = 0;
        self.params.clear();
    }

    /// The text up to the next escape. Says how many bytes it used, at least one.
    fn advance_ground<P: Perform>(&mut self, performer: &mut P, bytes: &[u8]) -> usize {
        let num_bytes = bytes.len();
        let plain = bytes.iter().position(|&byte| byte == 0x1B).unwrap_or(num_bytes);
        if plain == 0 {
            self.state = State::Escape;
            self.reset_params();
            return 1;
        }
        match str::from_utf8(&bytes[..plain]) {
            Ok(parsed) => {
                ground_dispatch(performer, parsed);
                if plain < num_bytes {
                    self.state = State::Escape;
                    self.reset_params();
                    return plain + 1;
                }
                plain
            }
            Err(error) => {
                let valid = error.valid_up_to();
                ground_dispatch(performer, str::from_utf8(&bytes[..valid]).unwrap_or(""));
                match error.error_len() {
                    Some(len) => {
                        if len == 1 && bytes[valid] <= 0x9F {
                            performer.execute(bytes[valid]);
                        } else {
                            performer.print('\u{fffd}');
                        }
                        valid + len
                    }
                    None => {
                        if plain < num_bytes {
                            performer.print('\u{fffd}');
                            self.state = State::Escape;
                            self.reset_params();
                            plain + 1
                        } else {
                            // At most 3 bytes of a character whose end has not come.
                            let extra = num_bytes - valid;
                            self.partial_utf8[..extra].copy_from_slice(&bytes[valid..]);
                            self.partial_utf8_len = extra;
                            num_bytes
                        }
                    }
                }
            }
        }
    }

    /// The rest of a character that was cut. Says how many of `bytes` it used.
    fn advance_partial_utf8<P: Perform>(&mut self, performer: &mut P, bytes: &[u8]) -> usize {
        let old = self.partial_utf8_len;
        let to_copy = bytes.len().min(4 - old);
        self.partial_utf8[old..old + to_copy].copy_from_slice(&bytes[..to_copy]);
        self.partial_utf8_len += to_copy;
        let held = self.partial_utf8;
        let (valid, invalid) = match str::from_utf8(&held[..self.partial_utf8_len]) {
            Ok(parsed) => (parsed.len(), None),
            Err(error) => (error.valid_up_to(), error.error_len()),
        };
        if valid > 0 {
            // Only the first character: what follows it is read again from `bytes`.
            if let Some(c) = str::from_utf8(&held[..valid]).unwrap_or("").chars().next() {
                dispatch(performer, c);
                self.partial_utf8_len = 0;
                return c.len_utf8().saturating_sub(old);
            }
        }
        match invalid {
            Some(len) => {
                performer.print('\u{fffd}');
                self.partial_utf8_len = 0;
                len.saturating_sub(old)
            }
            None => to_copy,
        }
    }
}

fn dispatch<P: Perform>(performer: &mut P, c: char) {
    match c {
        '\x00'..='\x1f' | '\u{80}'..='\u{9f}' => performer.execute(c as u8),
        _ => performer.print(c),
    }
}

fn ground_dispatch<P: Perform>(performer: &mut P, text: &str) {
    for c in text.chars() {
        dispatch(performer, c);
    }
}
