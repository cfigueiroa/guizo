// SPDX-License-Identifier: MIT OR Apache-2.0
//
// Copyright (c) 2014 The Rust Project Developers
//
// From testdata/ of rust-lang/regex (https://github.com/rust-lang/regex), commit
// 0c07fae444adf0802d84455e689f1143d2dd7790, under MIT or Apache-2.0. The files testdata/fowler/ there are
// made from the tests of testregex by Glenn Fowler.
// Modified by the Guizo project: 325 of the cases, written as Rust by a script, with the rules by which
// regex-lite's own tests skip one. This note was added.

use super::{Case, check};

// testdata/crazy.toml
#[rustfmt::skip]
const CRAZY: &[Case] = &[
    Case { name: "ranges", pattern: "(?-u)\\b(?:[0-9]|[1-9][0-9]|1[0-9][0-9]|2[0-4][0-9]|25[0-5])\\b", hay: "num: 255", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((5, 8))]] },
    Case { name: "ranges-not", pattern: "(?-u)\\b(?:[0-9]|[1-9][0-9]|1[0-9][0-9]|2[0-4][0-9]|25[0-5])\\b", hay: "num: 256", fold: false, limit: usize::MAX, groups: false, matches: &[] },
    Case { name: "float1", pattern: "[-+]?[0-9]*\\.?[0-9]+", hay: "0.1", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 3))]] },
    Case { name: "float2", pattern: "[-+]?[0-9]*\\.?[0-9]+", hay: "0.1.2", fold: false, limit: 1, groups: false, matches: &[&[Some((0, 3))]] },
    Case { name: "float3", pattern: "[-+]?[0-9]*\\.?[0-9]+", hay: "a1.2", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((1, 4))]] },
    Case { name: "float4", pattern: "[-+]?[0-9]*\\.?[0-9]+", hay: "1.a", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 1))]] },
    Case { name: "float5", pattern: "^[-+]?[0-9]*\\.?[0-9]+$", hay: "1.a", fold: false, limit: usize::MAX, groups: false, matches: &[] },
    Case { name: "date1", pattern: "^(?:19|20)\\d\\d[- /.](?:0[1-9]|1[012])[- /.](?:0[1-9]|[12][0-9]|3[01])$", hay: "1900-01-01", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 10))]] },
    Case { name: "date2", pattern: "^(?:19|20)\\d\\d[- /.](?:0[1-9]|1[012])[- /.](?:0[1-9]|[12][0-9]|3[01])$", hay: "1900-00-01", fold: false, limit: usize::MAX, groups: false, matches: &[] },
    Case { name: "date3", pattern: "^(?:19|20)\\d\\d[- /.](?:0[1-9]|1[012])[- /.](?:0[1-9]|[12][0-9]|3[01])$", hay: "1900-13-01", fold: false, limit: usize::MAX, groups: false, matches: &[] },
    Case { name: "start-end-empty", pattern: "^$", hay: "", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 0))]] },
    Case { name: "start-end-empty-rev", pattern: "$^", hay: "", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 0))]] },
    Case { name: "start-end-empty-many-1", pattern: "^$^$^$", hay: "", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 0))]] },
    Case { name: "start-end-empty-many-2", pattern: "^^^$$$", hay: "", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 0))]] },
    Case { name: "start-end-empty-rep", pattern: "(?:^$)*", hay: "a\nb\nc", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 0))], &[Some((1, 1))], &[Some((2, 2))], &[Some((3, 3))], &[Some((4, 4))], &[Some((5, 5))]] },
    Case { name: "start-end-empty-rep-rev", pattern: "(?:$^)*", hay: "a\nb\nc", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 0))], &[Some((1, 1))], &[Some((2, 2))], &[Some((3, 3))], &[Some((4, 4))], &[Some((5, 5))]] },
    Case { name: "neg-class-letter", pattern: "[^ac]", hay: "acx", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((2, 3))]] },
    Case { name: "neg-class-letter-comma", pattern: "[^a,]", hay: "a,x", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((2, 3))]] },
    Case { name: "neg-class-letter-space", pattern: "[^a[:space:]]", hay: "a x", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((2, 3))]] },
    Case { name: "neg-class-comma", pattern: "[^,]", hay: ",,x", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((2, 3))]] },
    Case { name: "neg-class-space", pattern: "[^[:space:]]", hay: " a", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((1, 2))]] },
    Case { name: "neg-class-space-comma", pattern: "[^,[:space:]]", hay: ", a", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((2, 3))]] },
    Case { name: "neg-class-comma-space", pattern: "[^[:space:],]", hay: " ,a", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((2, 3))]] },
    Case { name: "neg-class-ascii", pattern: "[^[:alpha:]Z]", hay: "A1", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((1, 2))]] },
    Case { name: "lazy-many-many", pattern: "(?:(?:.*)*?)=", hay: "a=b", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 2))]] },
    Case { name: "lazy-many-optional", pattern: "(?:(?:.?)*?)=", hay: "a=b", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 2))]] },
    Case { name: "lazy-one-many-many", pattern: "(?:(?:.*)+?)=", hay: "a=b", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 2))]] },
    Case { name: "lazy-one-many-optional", pattern: "(?:(?:.?)+?)=", hay: "a=b", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 2))]] },
    Case { name: "lazy-range-min-many", pattern: "(?:(?:.*){1,}?)=", hay: "a=b", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 2))]] },
    Case { name: "lazy-range-many", pattern: "(?:(?:.*){1,2}?)=", hay: "a=b", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 2))]] },
    Case { name: "greedy-many-many", pattern: "(?:(?:.*)*)=", hay: "a=b", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 2))]] },
    Case { name: "greedy-many-optional", pattern: "(?:(?:.?)*)=", hay: "a=b", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 2))]] },
    Case { name: "greedy-one-many-many", pattern: "(?:(?:.*)+)=", hay: "a=b", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 2))]] },
    Case { name: "greedy-one-many-optional", pattern: "(?:(?:.?)+)=", hay: "a=b", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 2))]] },
    Case { name: "greedy-range-min-many", pattern: "(?:(?:.*){1,})=", hay: "a=b", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 2))]] },
    Case { name: "greedy-range-many", pattern: "(?:(?:.*){1,2})=", hay: "a=b", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 2))]] },
    Case { name: "empty1", pattern: "", hay: "", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 0))]] },
    Case { name: "empty2", pattern: "", hay: "abc", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 0))], &[Some((1, 1))], &[Some((2, 2))], &[Some((3, 3))]] },
    Case { name: "empty3", pattern: "(?:)", hay: "abc", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 0))], &[Some((1, 1))], &[Some((2, 2))], &[Some((3, 3))]] },
    Case { name: "empty4", pattern: "(?:)*", hay: "abc", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 0))], &[Some((1, 1))], &[Some((2, 2))], &[Some((3, 3))]] },
    Case { name: "empty5", pattern: "(?:)+", hay: "abc", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 0))], &[Some((1, 1))], &[Some((2, 2))], &[Some((3, 3))]] },
    Case { name: "empty6", pattern: "(?:)?", hay: "abc", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 0))], &[Some((1, 1))], &[Some((2, 2))], &[Some((3, 3))]] },
    Case { name: "empty7", pattern: "(?:)(?:)", hay: "abc", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 0))], &[Some((1, 1))], &[Some((2, 2))], &[Some((3, 3))]] },
    Case { name: "empty8", pattern: "(?:)+|z", hay: "abc", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 0))], &[Some((1, 1))], &[Some((2, 2))], &[Some((3, 3))]] },
    Case { name: "empty9", pattern: "z|(?:)+", hay: "abc", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 0))], &[Some((1, 1))], &[Some((2, 2))], &[Some((3, 3))]] },
    Case { name: "empty10", pattern: "(?:)+|b", hay: "abc", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 0))], &[Some((1, 1))], &[Some((2, 2))], &[Some((3, 3))]] },
    Case { name: "empty11", pattern: "b|(?:)+", hay: "abc", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 0))], &[Some((1, 2))], &[Some((3, 3))]] },
];

#[test]
fn cases_of_crazy() {
    check(CRAZY);
}

// testdata/empty.toml
#[rustfmt::skip]
const EMPTY: &[Case] = &[
    Case { name: "100", pattern: "|b", hay: "abc", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 0))], &[Some((1, 1))], &[Some((2, 2))], &[Some((3, 3))]] },
    Case { name: "110", pattern: "b|", hay: "abc", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 0))], &[Some((1, 2))], &[Some((3, 3))]] },
    Case { name: "120", pattern: "|z", hay: "abc", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 0))], &[Some((1, 1))], &[Some((2, 2))], &[Some((3, 3))]] },
    Case { name: "130", pattern: "z|", hay: "abc", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 0))], &[Some((1, 1))], &[Some((2, 2))], &[Some((3, 3))]] },
    Case { name: "200", pattern: "|", hay: "abc", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 0))], &[Some((1, 1))], &[Some((2, 2))], &[Some((3, 3))]] },
    Case { name: "210", pattern: "||", hay: "abc", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 0))], &[Some((1, 1))], &[Some((2, 2))], &[Some((3, 3))]] },
    Case { name: "220", pattern: "||b", hay: "abc", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 0))], &[Some((1, 1))], &[Some((2, 2))], &[Some((3, 3))]] },
    Case { name: "230", pattern: "b||", hay: "abc", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 0))], &[Some((1, 2))], &[Some((3, 3))]] },
    Case { name: "240", pattern: "||z", hay: "abc", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 0))], &[Some((1, 1))], &[Some((2, 2))], &[Some((3, 3))]] },
    Case { name: "300", pattern: "(?:)|b", hay: "abc", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 0))], &[Some((1, 1))], &[Some((2, 2))], &[Some((3, 3))]] },
    Case { name: "310", pattern: "b|(?:)", hay: "abc", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 0))], &[Some((1, 2))], &[Some((3, 3))]] },
    Case { name: "320", pattern: "(?:|)", hay: "abc", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 0))], &[Some((1, 1))], &[Some((2, 2))], &[Some((3, 3))]] },
    Case { name: "330", pattern: "(?:|)|z", hay: "abc", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 0))], &[Some((1, 1))], &[Some((2, 2))], &[Some((3, 3))]] },
    Case { name: "400", pattern: "a(?:)|b", hay: "abc", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 1))], &[Some((1, 2))]] },
    Case { name: "500", pattern: "", hay: "", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 0))]] },
    Case { name: "510", pattern: "", hay: "a", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 0))], &[Some((1, 1))]] },
    Case { name: "520", pattern: "", hay: "abc", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 0))], &[Some((1, 1))], &[Some((2, 2))], &[Some((3, 3))]] },
    Case { name: "600", pattern: "(?:|a)*", hay: "aaa", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 0))], &[Some((1, 1))], &[Some((2, 2))], &[Some((3, 3))]] },
    Case { name: "610", pattern: "(?:|a)+", hay: "aaa", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 0))], &[Some((1, 1))], &[Some((2, 2))], &[Some((3, 3))]] },
];

#[test]
fn cases_of_empty() {
    check(EMPTY);
}

// testdata/flags.toml
#[rustfmt::skip]
const FLAGS: &[Case] = &[
    Case { name: "1", pattern: "(?i)abc", hay: "ABC", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 3))]] },
    Case { name: "2", pattern: "(?i)a(?-i)bc", hay: "Abc", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 3))]] },
    Case { name: "3", pattern: "(?i)a(?-i)bc", hay: "ABC", fold: false, limit: usize::MAX, groups: false, matches: &[] },
    Case { name: "4", pattern: "(?is)a.", hay: "A\n", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 2))]] },
    Case { name: "5", pattern: "(?is)a.(?-is)a.", hay: "A\nab", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 4))]] },
    Case { name: "6", pattern: "(?is)a.(?-is)a.", hay: "A\na\n", fold: false, limit: usize::MAX, groups: false, matches: &[] },
    Case { name: "7", pattern: "(?is)a.(?-is:a.)?", hay: "A\na\n", fold: false, limit: 1, groups: false, matches: &[&[Some((0, 2))]] },
    Case { name: "8", pattern: "(?U)a+", hay: "aa", fold: false, limit: 1, groups: false, matches: &[&[Some((0, 1))]] },
    Case { name: "9", pattern: "(?U)a+?", hay: "aa", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 2))]] },
    Case { name: "10", pattern: "(?U)(?-U)a+", hay: "aa", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 2))]] },
    Case { name: "11", pattern: "(?m)(?:^\\d+$\\n?)+", hay: "123\n456\n789", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 11))]] },
];

#[test]
fn cases_of_flags() {
    check(FLAGS);
}

// testdata/iter.toml
#[rustfmt::skip]
const ITER: &[Case] = &[
    Case { name: "1", pattern: "a", hay: "aaa", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 1))], &[Some((1, 2))], &[Some((2, 3))]] },
    Case { name: "2", pattern: "a", hay: "aba", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 1))], &[Some((2, 3))]] },
    Case { name: "empty1", pattern: "", hay: "", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 0))]] },
    Case { name: "empty2", pattern: "", hay: "abc", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 0))], &[Some((1, 1))], &[Some((2, 2))], &[Some((3, 3))]] },
    Case { name: "empty3", pattern: "(?:)", hay: "abc", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 0))], &[Some((1, 1))], &[Some((2, 2))], &[Some((3, 3))]] },
    Case { name: "empty4", pattern: "(?:)*", hay: "abc", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 0))], &[Some((1, 1))], &[Some((2, 2))], &[Some((3, 3))]] },
    Case { name: "empty5", pattern: "(?:)+", hay: "abc", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 0))], &[Some((1, 1))], &[Some((2, 2))], &[Some((3, 3))]] },
    Case { name: "empty6", pattern: "(?:)?", hay: "abc", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 0))], &[Some((1, 1))], &[Some((2, 2))], &[Some((3, 3))]] },
    Case { name: "empty7", pattern: "(?:)(?:)", hay: "abc", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 0))], &[Some((1, 1))], &[Some((2, 2))], &[Some((3, 3))]] },
    Case { name: "empty8", pattern: "(?:)+|z", hay: "abc", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 0))], &[Some((1, 1))], &[Some((2, 2))], &[Some((3, 3))]] },
    Case { name: "empty9", pattern: "z|(?:)+", hay: "abc", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 0))], &[Some((1, 1))], &[Some((2, 2))], &[Some((3, 3))]] },
    Case { name: "empty10", pattern: "(?:)+|b", hay: "abc", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 0))], &[Some((1, 1))], &[Some((2, 2))], &[Some((3, 3))]] },
    Case { name: "empty11", pattern: "b|(?:)+", hay: "abc", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 0))], &[Some((1, 2))], &[Some((3, 3))]] },
    Case { name: "start1", pattern: "^a", hay: "a", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 1))]] },
    Case { name: "start2", pattern: "^a", hay: "aa", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 1))]] },
    Case { name: "nonempty-followedby-empty", pattern: "abc|.*?", hay: "abczzz", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 3))], &[Some((4, 4))], &[Some((5, 5))], &[Some((6, 6))]] },
    Case { name: "nonempty-followedby-oneempty", pattern: "abc|.*?", hay: "abcz", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 3))], &[Some((4, 4))]] },
    Case { name: "nonempty-followedby-onemixed", pattern: "abc|.*?", hay: "abczabc", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 3))], &[Some((4, 7))]] },
    Case { name: "nonempty-followedby-twomixed", pattern: "abc|.*?", hay: "abczzabc", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 3))], &[Some((4, 4))], &[Some((5, 8))]] },
];

#[test]
fn cases_of_iter() {
    check(ITER);
}

// testdata/misc.toml
#[rustfmt::skip]
const MISC: &[Case] = &[
    Case { name: "ascii-literal", pattern: "a", hay: "a", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 1))]] },
    Case { name: "ascii-literal-not", pattern: "a", hay: "z", fold: false, limit: usize::MAX, groups: false, matches: &[] },
    Case { name: "anchor-start-end-line", pattern: "(?m)^bar$", hay: "foo\nbar\nbaz", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((4, 7))]] },
    Case { name: "prefix-literal-match", pattern: "^abc", hay: "abc", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 3))]] },
    Case { name: "prefix-literal-no-match", pattern: "^abc", hay: "zabc", fold: false, limit: usize::MAX, groups: false, matches: &[] },
    Case { name: "one-literal-edge", pattern: "abc", hay: "xxxxxab", fold: false, limit: usize::MAX, groups: false, matches: &[] },
    Case { name: "terminates", pattern: "a$", hay: "a", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 1))]] },
    Case { name: "suffix-100", pattern: ".*abcd", hay: "abcd", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 4))]] },
    Case { name: "suffix-200", pattern: ".*(?:abcd)+", hay: "abcd", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 4))]] },
    Case { name: "suffix-300", pattern: ".*(?:abcd)+", hay: "abcdabcd", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 8))]] },
    Case { name: "suffix-400", pattern: ".*(?:abcd)+", hay: "abcdxabcd", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 9))]] },
    Case { name: "suffix-500", pattern: ".*x(?:abcd)+", hay: "abcdxabcd", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 9))]] },
    Case { name: "suffix-600", pattern: "[^abcd]*x(?:abcd)+", hay: "abcdxabcd", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((4, 9))]] },
];

#[test]
fn cases_of_misc() {
    check(MISC);
}

// testdata/regex-lite.toml
#[rustfmt::skip]
const REGEX_LITE: &[Case] = &[
    Case { name: "perl-class-decimal", pattern: "\\d", hay: "\u{1815}", fold: false, limit: usize::MAX, groups: false, matches: &[] },
    Case { name: "perl-class-space", pattern: "\\s", hay: "\u{2000}", fold: false, limit: usize::MAX, groups: false, matches: &[] },
    Case { name: "perl-class-word", pattern: "\\w", hay: "\u{3b4}", fold: false, limit: usize::MAX, groups: false, matches: &[] },
    Case { name: "word-boundary", pattern: "\\b", hay: "\u{3b4}", fold: false, limit: usize::MAX, groups: false, matches: &[] },
    Case { name: "word-boundary-negated", pattern: "\\B", hay: "\u{3b4}", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 0))], &[Some((2, 2))]] },
    Case { name: "empty-no-split-codepoint", pattern: "", hay: "\u{1f4a9}", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 0))], &[Some((4, 4))]] },
    Case { name: "dot-always-matches-codepoint", pattern: ".", hay: "\u{1f4a9}", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 4))]] },
    Case { name: "negated-class-always-matches-codepoint", pattern: "[^a]", hay: "\u{1f4a9}", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 4))]] },
    Case { name: "case-insensitive-is-ascii-only", pattern: "s", hay: "\u{17f}", fold: true, limit: usize::MAX, groups: false, matches: &[] },
];

#[test]
fn cases_of_regex_lite() {
    check(REGEX_LITE);
}

// testdata/fowler/basic.toml
#[rustfmt::skip]
const FOWLER_BASIC: &[Case] = &[
    Case { name: "basic3", pattern: "abracadabra$", hay: "abracadabracadabra", fold: false, limit: 1, groups: false, matches: &[&[Some((7, 18))]] },
    Case { name: "basic6", pattern: "\\)", hay: "()", fold: false, limit: 1, groups: false, matches: &[&[Some((1, 2))]] },
    Case { name: "basic10", pattern: "\\]", hay: "]", fold: false, limit: 1, groups: false, matches: &[&[Some((0, 1))]] },
    Case { name: "basic16", pattern: "\\^a", hay: "a^a", fold: false, limit: 1, groups: false, matches: &[&[Some((1, 3))]] },
    Case { name: "basic19", pattern: "a\\$", hay: "a$", fold: false, limit: 1, groups: false, matches: &[&[Some((0, 2))]] },
    Case { name: "basic22", pattern: "a($)", hay: "aa", fold: false, limit: 1, groups: true, matches: &[&[Some((1, 2)), Some((2, 2))]] },
    Case { name: "basic25", pattern: "(..)*(...)*", hay: "abcd", fold: false, limit: 1, groups: true, matches: &[&[Some((0, 4)), Some((2, 4)), None]] },
    Case { name: "basic28", pattern: "a{0}b", hay: "ab", fold: false, limit: 1, groups: false, matches: &[&[Some((1, 2))]] },
    Case { name: "basic32", pattern: "((a|a)|a)", hay: "a", fold: false, limit: 1, groups: true, matches: &[&[Some((0, 1)), Some((0, 1)), Some((0, 1))]] },
    Case { name: "basic35", pattern: "a(b)|c(d)|a(e)f", hay: "aef", fold: false, limit: 1, groups: true, matches: &[&[Some((0, 3)), None, None, Some((1, 2))]] },
    Case { name: "basic38", pattern: "(a|b)c|a(b|c)", hay: "ab", fold: false, limit: 1, groups: true, matches: &[&[Some((0, 2)), None, Some((1, 2))]] },
    Case { name: "basic41", pattern: "(.a|.b).*|.*(.a|.b)", hay: "xa", fold: false, limit: 1, groups: true, matches: &[&[Some((0, 2)), Some((0, 2)), None]] },
    Case { name: "basic44", pattern: "ab|abab", hay: "abbabab", fold: false, limit: 1, groups: false, matches: &[&[Some((0, 2))]] },
    Case { name: "basic47", pattern: "(aa|aaa)*|(a|aaaaa)", hay: "aa", fold: false, limit: 1, groups: true, matches: &[&[Some((0, 2)), Some((0, 2)), None]] },
    Case { name: "basic50", pattern: "ab|a", hay: "xxabc", fold: false, limit: 1, groups: false, matches: &[&[Some((2, 4))]] },
    Case { name: "basic53", pattern: "[a-]*", hay: "--a", fold: false, limit: 1, groups: false, matches: &[&[Some((0, 3))]] },
    Case { name: "basic56", pattern: ":::1:::0:|:::1:1:1:", hay: ":::0:::1:::1:::0:", fold: false, limit: 1, groups: false, matches: &[&[Some((8, 17))]] },
    Case { name: "basic59", pattern: "[[:upper:]]+", hay: "@AZ[", fold: false, limit: 1, groups: false, matches: &[&[Some((1, 3))]] },
    Case { name: "basic67", pattern: "[^a]", hay: "\n", fold: false, limit: 1, groups: false, matches: &[&[Some((0, 1))]] },
    Case { name: "basic70", pattern: "xxx", hay: "xxx", fold: false, limit: 1, groups: false, matches: &[&[Some((0, 3))]] },
    Case { name: "basic76", pattern: "(?:^|[ (,;])(?:(?:(?:[Ff]eb[^ ]* *|0*2/|\\* */?)0*[6-7]))(?:[^0-9]|$)", hay: "feb 1,Feb 6", fold: false, limit: 1, groups: false, matches: &[&[Some((5, 11))]] },
    Case { name: "basic81", pattern: "a?(ab|ba)*", hay: "ababababababababababababababababababababababababababababababababababababababababa", fold: false, limit: 1, groups: true, matches: &[&[Some((0, 81)), Some((79, 81))]] },
    Case { name: "basic84", pattern: "aaac|aabc|abac|abbc|baac|babc|bbac|bbbc", hay: "baaabbbabac", fold: false, limit: 1, groups: false, matches: &[&[Some((7, 11))]] },
    Case { name: "basic89", pattern: "a*a*a*a*a*b", hay: "aaaaaaaaab", fold: false, limit: 1, groups: false, matches: &[&[Some((0, 10))]] },
    Case { name: "basic92", pattern: "^$", hay: "", fold: false, limit: 1, groups: false, matches: &[&[Some((0, 0))]] },
    Case { name: "basic95", pattern: "abc", hay: "xabcy", fold: false, limit: 1, groups: false, matches: &[&[Some((1, 4))]] },
    Case { name: "basic98", pattern: "ab*bc", hay: "abc", fold: false, limit: 1, groups: false, matches: &[&[Some((0, 3))]] },
    Case { name: "basic101", pattern: "ab+bc", hay: "abbc", fold: false, limit: 1, groups: false, matches: &[&[Some((0, 4))]] },
    Case { name: "basic104", pattern: "ab?bc", hay: "abc", fold: false, limit: 1, groups: false, matches: &[&[Some((0, 3))]] },
    Case { name: "basic107", pattern: "^abc", hay: "abcc", fold: false, limit: 1, groups: false, matches: &[&[Some((0, 3))]] },
    Case { name: "basic110", pattern: "$", hay: "abc", fold: false, limit: 1, groups: false, matches: &[&[Some((3, 3))]] },
    Case { name: "basic113", pattern: "a.*c", hay: "axyzc", fold: false, limit: 1, groups: false, matches: &[&[Some((0, 5))]] },
    Case { name: "basic116", pattern: "a[b-d]", hay: "aac", fold: false, limit: 1, groups: false, matches: &[&[Some((1, 3))]] },
    Case { name: "basic119", pattern: "a]", hay: "a]", fold: false, limit: 1, groups: false, matches: &[&[Some((0, 2))]] },
    Case { name: "basic122", pattern: "a[^-b]c", hay: "adc", fold: false, limit: 1, groups: false, matches: &[&[Some((0, 3))]] },
    Case { name: "basic125", pattern: "ab|cd", hay: "abcd", fold: false, limit: 1, groups: false, matches: &[&[Some((0, 2))]] },
    Case { name: "basic128", pattern: "a\\(*b", hay: "a((b", fold: false, limit: 1, groups: false, matches: &[&[Some((0, 4))]] },
    Case { name: "basic131", pattern: "a+b+c", hay: "aabbabc", fold: false, limit: 1, groups: false, matches: &[&[Some((4, 7))]] },
    Case { name: "basic134", pattern: "(a*)+", hay: "-", fold: false, limit: 1, groups: true, matches: &[&[Some((0, 0)), Some((0, 0))]] },
    Case { name: "basic137", pattern: "(a+|b)+", hay: "ab", fold: false, limit: 1, groups: true, matches: &[&[Some((0, 2)), Some((1, 2))]] },
    Case { name: "basic140", pattern: "(^)*", hay: "-", fold: false, limit: 1, groups: true, matches: &[&[Some((0, 0)), Some((0, 0))]] },
    Case { name: "basic143", pattern: "([abc])*bcd", hay: "abcd", fold: false, limit: 1, groups: true, matches: &[&[Some((0, 4)), Some((0, 1))]] },
    Case { name: "basic146", pattern: "((a*|b))*", hay: "-", fold: false, limit: 1, groups: true, matches: &[&[Some((0, 0)), Some((0, 0)), Some((0, 0))]] },
    Case { name: "basic149", pattern: "ab*", hay: "xayabbbz", fold: false, limit: 1, groups: false, matches: &[&[Some((1, 2))]] },
    Case { name: "basic152", pattern: "(a|b)c*d", hay: "abcd", fold: false, limit: 1, groups: true, matches: &[&[Some((1, 4)), Some((1, 2))]] },
    Case { name: "basic155", pattern: "a([bc]*)(c*d)", hay: "abcd", fold: false, limit: 1, groups: true, matches: &[&[Some((0, 4)), Some((1, 3)), Some((3, 4))]] },
    Case { name: "basic158", pattern: "a[bcd]*dcdcde", hay: "adcdcde", fold: false, limit: 1, groups: false, matches: &[&[Some((0, 7))]] },
    Case { name: "basic161", pattern: "[A-Za-z_][A-Za-z0-9_]*", hay: "alpha", fold: false, limit: 1, groups: false, matches: &[&[Some((0, 5))]] },
    Case { name: "basic164", pattern: "(bc+d$|ef*g.|h?i(j|k))", hay: "ij", fold: false, limit: 1, groups: true, matches: &[&[Some((0, 2)), Some((0, 2)), Some((1, 2))]] },
    Case { name: "basic167", pattern: "multiple words", hay: "multiple words yeah", fold: false, limit: 1, groups: false, matches: &[&[Some((0, 14))]] },
    Case { name: "basic170", pattern: "a(bc)d", hay: "abcd", fold: false, limit: 1, groups: true, matches: &[&[Some((0, 4)), Some((1, 3))]] },
    Case { name: "basic173", pattern: "M[ou]'?am+[ae]r .*([AEae]l[- ])?[GKQ]h?[aeu]+([dtz][dhz]?)+af[iy]", hay: "Mo'ammar Gadhafi", fold: false, limit: 1, groups: true, matches: &[&[Some((0, 16)), None, Some((11, 13))]] },
    Case { name: "basic176", pattern: "M[ou]'?am+[ae]r .*([AEae]l[- ])?[GKQ]h?[aeu]+([dtz][dhz]?)+af[iy]", hay: "Muammar Gadafi", fold: false, limit: 1, groups: true, matches: &[&[Some((0, 14)), None, Some((10, 11))]] },
    Case { name: "basic179", pattern: "M[ou]'?am+[ae]r .*([AEae]l[- ])?[GKQ]h?[aeu]+([dtz][dhz]?)+af[iy]", hay: "Mu'ammar Qadhdhafi", fold: false, limit: 1, groups: true, matches: &[&[Some((0, 18)), None, Some((13, 15))]] },
    Case { name: "basic182", pattern: "M[ou]'?am+[ae]r .*([AEae]l[- ])?[GKQ]h?[aeu]+([dtz][dhz]?)+af[iy]", hay: "Muammar Ghadafi", fold: false, limit: 1, groups: true, matches: &[&[Some((0, 15)), None, Some((11, 12))]] },
    Case { name: "basic185", pattern: "M[ou]'?am+[ae]r .*([AEae]l[- ])?[GKQ]h?[aeu]+([dtz][dhz]?)+af[iy]", hay: "Muammar Quathafi", fold: false, limit: 1, groups: true, matches: &[&[Some((0, 16)), None, Some((11, 13))]] },
    Case { name: "basic188", pattern: "M[ou]'?am+[ae]r .*([AEae]l[- ])?[GKQ]h?[aeu]+([dtz][dhz]?)+af[iy]", hay: "Moammar Qudhafi", fold: false, limit: 1, groups: true, matches: &[&[Some((0, 15)), None, Some((10, 12))]] },
    Case { name: "basic191", pattern: "^(.+)$", hay: "vivi", fold: false, limit: 1, groups: true, matches: &[&[Some((0, 4)), Some((0, 4))]] },
    Case { name: "basic194", pattern: "^([^!]+!)?([^!]+)$", hay: "bar!bas", fold: false, limit: 1, groups: true, matches: &[&[Some((0, 7)), Some((0, 4)), Some((4, 7))]] },
    Case { name: "basic197", pattern: "((foo)|(bar))!bas", hay: "bar!bas", fold: false, limit: 1, groups: true, matches: &[&[Some((0, 7)), Some((0, 3)), None, Some((0, 3))]] },
    Case { name: "basic200", pattern: "((foo)|bar)!bas", hay: "bar!bas", fold: false, limit: 1, groups: true, matches: &[&[Some((0, 7)), Some((0, 3)), None]] },
    Case { name: "basic203", pattern: "(foo|(bar))!bas", hay: "bar!bas", fold: false, limit: 1, groups: true, matches: &[&[Some((0, 7)), Some((0, 3)), Some((0, 3))]] },
    Case { name: "basic206", pattern: "(foo|bar)!bas", hay: "bar!bas", fold: false, limit: 1, groups: true, matches: &[&[Some((0, 7)), Some((0, 3))]] },
    Case { name: "basic209", pattern: "^(([^!]+!)?([^!]+)|.+!([^!]+!)([^!]+))$", hay: "foo!bar!bas", fold: false, limit: 1, groups: true, matches: &[&[Some((0, 11)), Some((0, 11)), None, None, Some((4, 8)), Some((8, 11))]] },
    Case { name: "basic212", pattern: "^([^!]+!)?([^!]+)$|^.+!([^!]+!)([^!]+)$", hay: "foo!bar!bas", fold: false, limit: 1, groups: true, matches: &[&[Some((0, 11)), None, None, Some((4, 8)), Some((8, 11))]] },
    Case { name: "basic215", pattern: "^(([^!]+!)?([^!]+)|.+!([^!]+!)([^!]+))$", hay: "bar!bas", fold: false, limit: 1, groups: true, matches: &[&[Some((0, 7)), Some((0, 7)), Some((0, 4)), Some((4, 7)), None, None]] },
    Case { name: "basic218", pattern: ".*(/XXX).*", hay: "/XXX", fold: false, limit: 1, groups: true, matches: &[&[Some((0, 4)), Some((0, 4))]] },
    Case { name: "basic221", pattern: ".*(/000).*", hay: "/000", fold: false, limit: 1, groups: true, matches: &[&[Some((0, 4)), Some((0, 4))]] },
];

#[test]
fn cases_of_fowler_basic() {
    check(FOWLER_BASIC);
}

// testdata/fowler/nullsubexpr.toml
#[rustfmt::skip]
const FOWLER_NULLSUBEXPR: &[Case] = &[
    Case { name: "nullsubexpr3", pattern: "(a*)*", hay: "a", fold: false, limit: 1, groups: true, matches: &[&[Some((0, 1)), Some((0, 1))]] },
    Case { name: "nullsubexpr5", pattern: "(a*)*", hay: "aaaaaa", fold: false, limit: 1, groups: true, matches: &[&[Some((0, 6)), Some((0, 6))]] },
    Case { name: "nullsubexpr7", pattern: "(a*)+", hay: "a", fold: false, limit: 1, groups: true, matches: &[&[Some((0, 1)), Some((0, 1))]] },
    Case { name: "nullsubexpr9", pattern: "(a*)+", hay: "aaaaaa", fold: false, limit: 1, groups: true, matches: &[&[Some((0, 6)), Some((0, 6))]] },
    Case { name: "nullsubexpr11", pattern: "(a+)*", hay: "a", fold: false, limit: 1, groups: true, matches: &[&[Some((0, 1)), Some((0, 1))]] },
    Case { name: "nullsubexpr13", pattern: "(a+)*", hay: "aaaaaa", fold: false, limit: 1, groups: true, matches: &[&[Some((0, 6)), Some((0, 6))]] },
    Case { name: "nullsubexpr15", pattern: "(a+)+", hay: "a", fold: false, limit: 1, groups: true, matches: &[&[Some((0, 1)), Some((0, 1))]] },
    Case { name: "nullsubexpr17", pattern: "(a+)+", hay: "aaaaaa", fold: false, limit: 1, groups: true, matches: &[&[Some((0, 6)), Some((0, 6))]] },
    Case { name: "nullsubexpr20", pattern: "([a]*)*", hay: "a", fold: false, limit: 1, groups: true, matches: &[&[Some((0, 1)), Some((0, 1))]] },
    Case { name: "nullsubexpr22", pattern: "([a]*)*", hay: "aaaaaa", fold: false, limit: 1, groups: true, matches: &[&[Some((0, 6)), Some((0, 6))]] },
    Case { name: "nullsubexpr24", pattern: "([a]*)+", hay: "a", fold: false, limit: 1, groups: true, matches: &[&[Some((0, 1)), Some((0, 1))]] },
    Case { name: "nullsubexpr26", pattern: "([a]*)+", hay: "aaaaaa", fold: false, limit: 1, groups: true, matches: &[&[Some((0, 6)), Some((0, 6))]] },
    Case { name: "nullsubexpr28", pattern: "([^b]*)*", hay: "a", fold: false, limit: 1, groups: true, matches: &[&[Some((0, 1)), Some((0, 1))]] },
    Case { name: "nullsubexpr30", pattern: "([^b]*)*", hay: "aaaaaa", fold: false, limit: 1, groups: true, matches: &[&[Some((0, 6)), Some((0, 6))]] },
    Case { name: "nullsubexpr32", pattern: "([ab]*)*", hay: "a", fold: false, limit: 1, groups: true, matches: &[&[Some((0, 1)), Some((0, 1))]] },
    Case { name: "nullsubexpr34", pattern: "([ab]*)*", hay: "ababab", fold: false, limit: 1, groups: true, matches: &[&[Some((0, 6)), Some((0, 6))]] },
    Case { name: "nullsubexpr36", pattern: "([ab]*)*", hay: "b", fold: false, limit: 1, groups: true, matches: &[&[Some((0, 1)), Some((0, 1))]] },
    Case { name: "nullsubexpr38", pattern: "([ab]*)*", hay: "aaaabcde", fold: false, limit: 1, groups: true, matches: &[&[Some((0, 5)), Some((0, 5))]] },
    Case { name: "nullsubexpr40", pattern: "([^a]*)*", hay: "bbbbbb", fold: false, limit: 1, groups: true, matches: &[&[Some((0, 6)), Some((0, 6))]] },
    Case { name: "nullsubexpr42", pattern: "([^ab]*)*", hay: "ccccxx", fold: false, limit: 1, groups: true, matches: &[&[Some((0, 6)), Some((0, 6))]] },
    Case { name: "nullsubexpr46", pattern: "((z)+|a)*", hay: "zabcde", fold: false, limit: 1, groups: true, matches: &[&[Some((0, 2)), Some((1, 2)), Some((0, 1))]] },
    Case { name: "nullsubexpr65", pattern: "(a*)*(x)", hay: "ax", fold: false, limit: 1, groups: true, matches: &[&[Some((0, 2)), Some((0, 1)), Some((1, 2))]] },
    Case { name: "nullsubexpr68", pattern: "(a*)+(x)", hay: "x", fold: false, limit: 1, groups: true, matches: &[&[Some((0, 1)), Some((0, 0)), Some((0, 1))]] },
    Case { name: "nullsubexpr70", pattern: "(a*)+(x)", hay: "axa", fold: false, limit: 1, groups: true, matches: &[&[Some((0, 2)), Some((0, 1)), Some((1, 2))]] },
    Case { name: "nullsubexpr73", pattern: "(a*){2}(x)", hay: "ax", fold: false, limit: 1, groups: true, matches: &[&[Some((0, 2)), Some((1, 1)), Some((1, 2))]] },
];

#[test]
fn cases_of_fowler_nullsubexpr() {
    check(FOWLER_NULLSUBEXPR);
}

// testdata/fowler/repetition.toml
#[rustfmt::skip]
const FOWLER_REPETITION: &[Case] = &[
    Case { name: "repetition10", pattern: "((..)|(.))", hay: "", fold: false, limit: 1, groups: false, matches: &[] },
    Case { name: "repetition14", pattern: "((..)|(.)){1}", hay: "", fold: false, limit: 1, groups: false, matches: &[] },
    Case { name: "repetition18", pattern: "((..)|(.))*", hay: "", fold: false, limit: 1, groups: true, matches: &[&[Some((0, 0)), None, None, None]] },
    Case { name: "repetition22", pattern: "((..)|(.))((..)|(.))((..)|(.))", hay: "a", fold: false, limit: 1, groups: false, matches: &[] },
    Case { name: "repetition26", pattern: "((..)|(.)){3}", hay: "a", fold: false, limit: 1, groups: false, matches: &[] },
    Case { name: "repetition31", pattern: "((..)|(.))((..)|(.))", hay: "aa", fold: false, limit: 1, groups: true, matches: &[&[Some((0, 2)), Some((0, 1)), None, Some((0, 1)), Some((1, 2)), None, Some((1, 2))]] },
    Case { name: "repetition35", pattern: "((..)|(.)){2}", hay: "aa", fold: false, limit: 1, groups: true, matches: &[&[Some((0, 2)), Some((1, 2)), None, Some((1, 2))]] },
    Case { name: "repetition40", pattern: "((..)|(.))", hay: "aaa", fold: false, limit: 1, groups: true, matches: &[&[Some((0, 2)), Some((0, 2)), Some((0, 2)), None]] },
    Case { name: "repetition44", pattern: "((..)|(.)){1}", hay: "aaa", fold: false, limit: 1, groups: true, matches: &[&[Some((0, 2)), Some((0, 2)), Some((0, 2)), None]] },
    Case { name: "repetition50", pattern: "((..)|(.))*", hay: "aaa", fold: false, limit: 1, groups: true, matches: &[&[Some((0, 3)), Some((2, 3)), Some((0, 2)), Some((2, 3))]] },
    Case { name: "repetition54", pattern: "((..)|(.))((..)|(.))((..)|(.))", hay: "aaaa", fold: false, limit: 1, groups: true, matches: &[&[Some((0, 4)), Some((0, 2)), Some((0, 2)), None, Some((2, 3)), None, Some((2, 3)), Some((3, 4)), None, Some((3, 4))]] },
    Case { name: "repetition59", pattern: "((..)|(.)){3}", hay: "aaaa", fold: false, limit: 1, groups: true, matches: &[&[Some((0, 4)), Some((3, 4)), Some((0, 2)), Some((3, 4))]] },
    Case { name: "repetition64", pattern: "((..)|(.))((..)|(.))", hay: "aaaaa", fold: false, limit: 1, groups: true, matches: &[&[Some((0, 4)), Some((0, 2)), Some((0, 2)), None, Some((2, 4)), Some((2, 4)), None]] },
    Case { name: "repetition68", pattern: "((..)|(.)){2}", hay: "aaaaa", fold: false, limit: 1, groups: true, matches: &[&[Some((0, 4)), Some((2, 4)), Some((2, 4)), None]] },
    Case { name: "repetition75", pattern: "((..)|(.))", hay: "aaaaaa", fold: false, limit: 1, groups: true, matches: &[&[Some((0, 2)), Some((0, 2)), Some((0, 2)), None]] },
    Case { name: "repetition79", pattern: "((..)|(.)){1}", hay: "aaaaaa", fold: false, limit: 1, groups: true, matches: &[&[Some((0, 2)), Some((0, 2)), Some((0, 2)), None]] },
    Case { name: "repetition83", pattern: "((..)|(.))*", hay: "aaaaaa", fold: false, limit: 1, groups: true, matches: &[&[Some((0, 6)), Some((4, 6)), Some((4, 6)), None]] },
    Case { name: "repetition-expensive92", pattern: "X(.?){2,}Y", hay: "X1234567Y", fold: false, limit: 1, groups: true, matches: &[&[Some((0, 9)), Some((7, 8))]] },
    Case { name: "repetition-expensive95", pattern: "X(.?){5,}Y", hay: "X1234567Y", fold: false, limit: 1, groups: true, matches: &[&[Some((0, 9)), Some((7, 8))]] },
    Case { name: "repetition-expensive98", pattern: "X(.?){8,}Y", hay: "X1234567Y", fold: false, limit: 1, groups: true, matches: &[&[Some((0, 9)), Some((8, 8))]] },
    Case { name: "repetition-expensive104", pattern: "X(.?){2,8}Y", hay: "X1234567Y", fold: false, limit: 1, groups: true, matches: &[&[Some((0, 9)), Some((8, 8))]] },
    Case { name: "repetition-expensive110", pattern: "X(.?){5,8}Y", hay: "X1234567Y", fold: false, limit: 1, groups: true, matches: &[&[Some((0, 9)), Some((8, 8))]] },
    Case { name: "repetition-expensive115", pattern: "X(.?){8,8}Y", hay: "X1234567Y", fold: false, limit: 1, groups: true, matches: &[&[Some((0, 9)), Some((8, 8))]] },
    Case { name: "repetition-expensive130", pattern: "(a|ab|c|bcd){2,}(d*)", hay: "ababcd", fold: false, limit: 1, groups: true, matches: &[&[Some((0, 6)), Some((3, 6)), Some((6, 6))]] },
    Case { name: "repetition-expensive134", pattern: "(a|ab|c|bcd){0,10}(d*)", hay: "ababcd", fold: false, limit: 1, groups: true, matches: &[&[Some((0, 1)), Some((0, 1)), Some((1, 1))]] },
    Case { name: "repetition-expensive138", pattern: "(a|ab|c|bcd){3,10}(d*)", hay: "ababcd", fold: false, limit: 1, groups: true, matches: &[&[Some((0, 6)), Some((3, 6)), Some((6, 6))]] },
    Case { name: "repetition-expensive143", pattern: "(a|ab|c|bcd)+(d*)", hay: "ababcd", fold: false, limit: 1, groups: true, matches: &[&[Some((0, 1)), Some((0, 1)), Some((1, 1))]] },
    Case { name: "repetition-expensive153", pattern: "(ab|a|c|bcd){2,}(d*)", hay: "ababcd", fold: false, limit: 1, groups: true, matches: &[&[Some((0, 6)), Some((4, 5)), Some((5, 6))]] },
    Case { name: "repetition-expensive158", pattern: "(ab|a|c|bcd){0,10}(d*)", hay: "ababcd", fold: false, limit: 1, groups: true, matches: &[&[Some((0, 6)), Some((4, 5)), Some((5, 6))]] },
    Case { name: "repetition-expensive164", pattern: "(ab|a|c|bcd){3,10}(d*)", hay: "ababcd", fold: false, limit: 1, groups: true, matches: &[&[Some((0, 6)), Some((4, 5)), Some((5, 6))]] },
    Case { name: "repetition-expensive169", pattern: "(ab|a|c|bcd)+(d*)", hay: "ababcd", fold: false, limit: 1, groups: true, matches: &[&[Some((0, 6)), Some((4, 5)), Some((5, 6))]] },
];

#[test]
fn cases_of_fowler_repetition() {
    check(FOWLER_REPETITION);
}

// testdata/multiline.toml
#[rustfmt::skip]
const MULTILINE: &[Case] = &[
    Case { name: "basic1", pattern: "(?m)^[a-z]+$", hay: "abc\ndef\nxyz", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 3))], &[Some((4, 7))], &[Some((8, 11))]] },
    Case { name: "basic2-crlf", pattern: "(?Rm)^$", hay: "abc\ndef\nxyz", fold: false, limit: usize::MAX, groups: false, matches: &[] },
    Case { name: "basic3-crlf-cr", pattern: "(?Rm)^", hay: "abc\rdef\rxyz", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 0))], &[Some((4, 4))], &[Some((8, 8))]] },
    Case { name: "basic5", pattern: "(?m)^[a-z]", hay: "abc\ndef\nxyz", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 1))], &[Some((4, 5))], &[Some((8, 9))]] },
    Case { name: "basic6-crlf", pattern: "(?Rm)[a-z]^", hay: "abc\ndef\nxyz", fold: false, limit: usize::MAX, groups: false, matches: &[] },
    Case { name: "basic7-crlf-cr", pattern: "(?Rm)[a-z]$", hay: "abc\rdef\rxyz", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((2, 3))], &[Some((6, 7))], &[Some((10, 11))]] },
    Case { name: "basic9", pattern: "(?m)^$", hay: "", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 0))]] },
    Case { name: "repeat1-crlf-cr", pattern: "(?Rm)(?:^$)*", hay: "a\rb\rc", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 0))], &[Some((1, 1))], &[Some((2, 2))], &[Some((3, 3))], &[Some((4, 4))], &[Some((5, 5))]] },
    Case { name: "repeat2", pattern: "(?m)(?:^|a)+", hay: "a\naaa\n", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 0))], &[Some((2, 2))], &[Some((3, 5))], &[Some((6, 6))]] },
    Case { name: "repeat2-no-multi-crlf", pattern: "(?R)(?:^|a)+", hay: "a\naaa\n", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 0))], &[Some((2, 5))]] },
    Case { name: "repeat3-crlf-cr", pattern: "(?Rm)(?:^|a)*", hay: "a\raaa\r", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 0))], &[Some((1, 1))], &[Some((2, 2))], &[Some((3, 5))], &[Some((6, 6))]] },
    Case { name: "repeat4", pattern: "(?m)(?:^|a+)", hay: "a\naaa\n", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 0))], &[Some((2, 2))], &[Some((3, 5))], &[Some((6, 6))]] },
    Case { name: "repeat4-no-multi-crlf", pattern: "(?R)(?:^|a+)", hay: "a\naaa\n", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 0))], &[Some((2, 5))]] },
    Case { name: "repeat5-crlf-cr", pattern: "(?Rm)(?:^|a*)", hay: "a\raaa\r", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 0))], &[Some((1, 1))], &[Some((2, 2))], &[Some((3, 5))], &[Some((6, 6))]] },
    Case { name: "repeat6", pattern: "(?m)(?:^[a-z])+", hay: "abc\ndef\nxyz", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 1))], &[Some((4, 5))], &[Some((8, 9))]] },
    Case { name: "repeat6-no-multi-crlf", pattern: "(?R)(?:^[a-z])+", hay: "abc\ndef\nxyz", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 1))]] },
    Case { name: "repeat7-crlf-cr", pattern: "(?Rm)(?:^[a-z]{3}\\r?)+", hay: "abc\rdef\rxyz", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 11))]] },
    Case { name: "repeat8", pattern: "(?m)(?:^[a-z]{3}\\n?)*", hay: "abc\ndef\nxyz", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 11))]] },
    Case { name: "repeat8-no-multi-crlf", pattern: "(?R)(?:^[a-z]{3}\\n?)*", hay: "abc\ndef\nxyz", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 4))], &[Some((5, 5))], &[Some((6, 6))], &[Some((7, 7))], &[Some((8, 8))], &[Some((9, 9))], &[Some((10, 10))], &[Some((11, 11))]] },
    Case { name: "repeat9-crlf-cr", pattern: "(?Rm)(?:\\r?[a-z]{3}$)+", hay: "abc\rdef\rxyz", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 11))]] },
    Case { name: "repeat10", pattern: "(?m)(?:\\n?[a-z]{3}$)*", hay: "abc\ndef\nxyz", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 11))]] },
    Case { name: "repeat10-no-multi-crlf", pattern: "(?R)(?:\\n?[a-z]{3}$)*", hay: "abc\ndef\nxyz", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 0))], &[Some((1, 1))], &[Some((2, 2))], &[Some((3, 3))], &[Some((4, 4))], &[Some((5, 5))], &[Some((6, 6))], &[Some((7, 11))]] },
    Case { name: "repeat11-crlf-cr", pattern: "(?Rm)^*", hay: "\raa\r", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 0))], &[Some((1, 1))], &[Some((2, 2))], &[Some((3, 3))], &[Some((4, 4))]] },
    Case { name: "repeat12", pattern: "(?m)^+", hay: "\naa\n", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 0))], &[Some((1, 1))], &[Some((4, 4))]] },
    Case { name: "repeat12-no-multi-crlf", pattern: "(?R)^+", hay: "\naa\n", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 0))]] },
    Case { name: "repeat13-crlf-cr", pattern: "(?Rm)$*", hay: "\raa\r", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 0))], &[Some((1, 1))], &[Some((2, 2))], &[Some((3, 3))], &[Some((4, 4))]] },
    Case { name: "repeat14", pattern: "(?m)$+", hay: "\naa\n", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 0))], &[Some((3, 3))], &[Some((4, 4))]] },
    Case { name: "repeat14-no-multi-crlf", pattern: "(?R)$+", hay: "\naa\n", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((4, 4))]] },
    Case { name: "repeat15-crlf-cr", pattern: "(?Rm)(?:$\\r)+", hay: "\r\raaa\r\r", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 2))], &[Some((5, 7))]] },
    Case { name: "repeat16", pattern: "(?m)(?:$\\n)*", hay: "\n\naaa\n\n", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 2))], &[Some((3, 3))], &[Some((4, 4))], &[Some((5, 7))]] },
    Case { name: "repeat16-no-multi-crlf", pattern: "(?R)(?:$\\n)*", hay: "\n\naaa\n\n", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 0))], &[Some((1, 1))], &[Some((2, 2))], &[Some((3, 3))], &[Some((4, 4))], &[Some((5, 5))], &[Some((6, 6))], &[Some((7, 7))]] },
    Case { name: "repeat17-crlf-cr", pattern: "(?Rm)(?:$\\r^)+", hay: "\r\raaa\r\r", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 2))], &[Some((5, 7))]] },
    Case { name: "repeat18", pattern: "(?m)(?:^|$)+", hay: "\n\naaa\n\n", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 0))], &[Some((1, 1))], &[Some((2, 2))], &[Some((5, 5))], &[Some((6, 6))], &[Some((7, 7))]] },
    Case { name: "repeat18-no-multi-crlf", pattern: "(?R)(?:^|$)+", hay: "\n\naaa\n\n", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 0))], &[Some((7, 7))]] },
    Case { name: "match-line-100-crlf-cr", pattern: "(?Rm)^.+$", hay: "aa\raaaaaaaaaaaaaaaaaaa\r", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 2))], &[Some((3, 22))]] },
];

#[test]
fn cases_of_multiline() {
    check(MULTILINE);
}

// testdata/regression.toml
#[rustfmt::skip]
const REGRESSION: &[Case] = &[
    Case { name: "ascii-word-underscore", pattern: "[[:word:]]", hay: "_", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 1))]] },
    Case { name: "alt-in-alt-200", pattern: "^(?:.*?)(?:\\n|\\r\\n?|$)", hay: "ab\rcd", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 3))]] },
    Case { name: "word-boundary-alone-100", pattern: "\\b", hay: "Should this (work?)", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 0))], &[Some((6, 6))], &[Some((7, 7))], &[Some((11, 11))], &[Some((13, 13))], &[Some((17, 17))]] },
    Case { name: "zero-or-end", pattern: "(?i-u:\\x00)|$", hay: "\u{e682f}", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((4, 4))]] },
    Case { name: "word-boundary-ascii-start-x", pattern: "(?-u:\\b)^(?-u:X)", hay: "X", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 1))]] },
    Case { name: "partial-anchor-alternate-end", pattern: "a$|z", hay: "ayyyyy", fold: false, limit: usize::MAX, groups: false, matches: &[] },
    Case { name: "captures-after-dfa-premature-end-100", pattern: "a(b*(X|$))?", hay: "abcbX", fold: false, limit: usize::MAX, groups: true, matches: &[&[Some((0, 1)), None, None]] },
    Case { name: "captures-after-dfa-premature-end-400", pattern: "(a)\\d*\\.?\\d+\\b", hay: "a0.0c", fold: false, limit: usize::MAX, groups: true, matches: &[&[Some((0, 2)), Some((0, 1))]] },
    Case { name: "word-boundary-weird", pattern: "\\b..\\b", hay: "I have 12, he has 2!", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 2))], &[Some((7, 9))], &[Some((9, 11))], &[Some((11, 13))], &[Some((17, 19))]] },
    Case { name: "reverse-suffix-100", pattern: "[0-4][0-4][0-4]000", hay: "153.230000", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((4, 10))]] },
    Case { name: "adjacent-line-boundary-200", pattern: "(?m)^(?:[^ ]+?)$", hay: "A\nB", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 1))], &[Some((2, 3))]] },
    Case { name: "anchored-prefix-300", pattern: "^-[a-z]", hay: "r-f", fold: false, limit: usize::MAX, groups: false, matches: &[] },
    Case { name: "impossible-branch", pattern: ".*[^\\s\\S]A|B", hay: "B", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 1))]] },
    Case { name: "missed-match", pattern: "e..+e.ee>", hay: "Zeee.eZZZZZZZZeee>eeeeeee>", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((1, 26))]] },
    Case { name: "reverse-inner-short", pattern: "(?:([0-9][0-9][0-9]):)?([0-9][0-9]):([0-9][0-9])", hay: "102:12:39", fold: false, limit: usize::MAX, groups: true, matches: &[&[Some((0, 9)), Some((0, 3)), Some((4, 6)), Some((7, 9))]] },
    Case { name: "hir-optimization-out-of-order-class", pattern: "^[[:alnum:]./-]+$", hay: "a-b", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 3))]] },
];

#[test]
fn cases_of_regression() {
    check(REGRESSION);
}

// testdata/unicode.toml
#[rustfmt::skip]
const UNICODE: &[Case] = &[
    Case { name: "literal1", pattern: "\u{2603}", hay: "\u{2603}", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 3))]] },
    Case { name: "class1", pattern: "[\u{2603}\u{2160}]+", hay: "\u{2603}", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 3))]] },
];

#[test]
fn cases_of_unicode() {
    check(UNICODE);
}

// testdata/word-boundary.toml
#[rustfmt::skip]
const WORD_BOUNDARY: &[Case] = &[
    Case { name: "wb1", pattern: "\\b", hay: "", fold: false, limit: usize::MAX, groups: false, matches: &[] },
    Case { name: "wb4", pattern: "^\\b", hay: "ab", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 0))]] },
    Case { name: "wb7", pattern: "\\bbar\\b", hay: "nobar bar foo bar", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((6, 9))], &[Some((14, 17))]] },
    Case { name: "wb10", pattern: "\\bbar", hay: "foo\nbar x", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((4, 7))]] },
    Case { name: "wb13", pattern: "(?:foo|bar|[A-Z])\\b", hay: "foo", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 3))]] },
    Case { name: "wb16", pattern: "\\b(?:foo|bar|[A-Z])\\b", hay: "X", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 1))]] },
    Case { name: "wb19", pattern: "\\b(?:foo|bar|[A-Z])\\b", hay: "foo", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 3))]] },
    Case { name: "wb22", pattern: "\\b(?:fo|foo)\\b", hay: "fo", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 2))]] },
    Case { name: "wb25", pattern: "\\b\\b", hay: "a", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 0))], &[Some((1, 1))]] },
    Case { name: "wb28", pattern: "\\b$", hay: "y x", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((3, 3))]] },
    Case { name: "wb31", pattern: "^\\b(?:fo|foo)\\b", hay: "foo", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 3))]] },
    Case { name: "wb34", pattern: "^(?-u:\\b).$", hay: "x", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 1))]] },
    Case { name: "wb37", pattern: "^^^^^(?-u:\\b).$$$$$", hay: "x", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 1))]] },
    Case { name: "wb40", pattern: "(?-u:\\b).+(?-u:\\b)", hay: "$$abc$$", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((2, 5))]] },
    Case { name: "wb43", pattern: "\\b^", hay: "ab", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 0))]] },
    Case { name: "unicode6", pattern: "\\b[0-9]+\\b", hay: "foo 123 bar 456 quux 789", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((4, 7))], &[Some((12, 15))], &[Some((21, 24))]] },
];

#[test]
fn cases_of_word_boundary() {
    check(WORD_BOUNDARY);
}

// testdata/word-boundary-special.toml
#[rustfmt::skip]
const WORD_BOUNDARY_SPECIAL: &[Case] = &[
    Case { name: "word-start-ascii-010", pattern: "\\b{start}", hay: "a", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 0))]] },
    Case { name: "word-start-ascii-040", pattern: "\\b{start}", hay: "", fold: false, limit: usize::MAX, groups: false, matches: &[] },
    Case { name: "word-end-ascii-020", pattern: "\\b{end}", hay: "a ", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((1, 1))]] },
    Case { name: "word-end-ascii-050", pattern: "\\b{end}", hay: "ab", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((2, 2))]] },
    Case { name: "word-start-unicode-030", pattern: "\\b{start}", hay: " a ", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((1, 1))]] },
    Case { name: "word-end-unicode-010", pattern: "\\b{end}", hay: "a", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((1, 1))]] },
    Case { name: "word-end-unicode-040", pattern: "\\b{end}", hay: "", fold: false, limit: usize::MAX, groups: false, matches: &[] },
    Case { name: "word-start-half-ascii-020", pattern: "\\b{start-half}", hay: "a ", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 0))], &[Some((2, 2))]] },
    Case { name: "word-start-half-ascii-050", pattern: "\\b{start-half}", hay: "ab", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 0))]] },
    Case { name: "word-end-half-ascii-020", pattern: "\\b{end-half}", hay: "a ", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((1, 1))], &[Some((2, 2))]] },
    Case { name: "word-end-half-ascii-050", pattern: "\\b{end-half}", hay: "ab", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((2, 2))]] },
    Case { name: "word-start-half-unicode-030", pattern: "\\b{start-half}", hay: " a ", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 0))], &[Some((1, 1))], &[Some((3, 3))]] },
    Case { name: "word-end-half-unicode-010", pattern: "\\b{end-half}", hay: "a", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((1, 1))]] },
    Case { name: "word-end-half-unicode-040", pattern: "\\b{end-half}", hay: "", fold: false, limit: usize::MAX, groups: false, matches: &[&[Some((0, 0))]] },
];

#[test]
fn cases_of_word_boundary_special() {
    check(WORD_BOUNDARY_SPECIAL);
}
