// SPDX-License-Identifier: MIT OR Apache-2.0
//
// Copyright (c) 2014 The Rust Project Developers
//
// From regex-lite 0.1.9 (https://github.com/rust-lang/regex), regex-lite/src/error.rs, commit
// 0c07fae444adf0802d84455e689f1143d2dd7790, under MIT or Apache-2.0.
// Modified by the Guizo project: the `Error` of `std` is implemented without a feature. `core` and `alloc` are written `std`.

/// An error that occurred during parsing or compiling a regular expression.
///
/// A parse error occurs when the syntax of the regex pattern is not
/// valid. Otherwise, a regex can still fail to build if it would
/// result in a machine that exceeds the configured size limit, via
/// [`RegexBuilder::size_limit`](crate::RegexBuilder::size_limit).
///
/// This error type provides no introspection capabilities. The only thing you
/// can do with it is convert it to a string as a human readable error message.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Error {
    msg: &'static str,
}

impl Error {
    pub(crate) fn new(msg: &'static str) -> Error {
        Error { msg }
    }
}

impl std::error::Error for Error {}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", self.msg)
    }
}
