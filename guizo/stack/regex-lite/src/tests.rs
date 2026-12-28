// SPDX-License-Identifier: MIT OR Apache-2.0
//
// Copyright (c) 2014 The Rust Project Developers
// Copyright 2026 Caio Figueirôa
//
// The first two parts are regex-lite's tests/fuzz/mod.rs and how its tests/string.rs compares a case, of
// rust-lang/regex, commit 0c07fae444adf0802d84455e689f1143d2dd7790, under MIT or Apache-2.0.
// Modified by the Guizo project: they are a module of the library, without the crates of the origin, and the
// tests after them are new.

//! What the library gives, against the cases of `regex` and against cases of its own.

mod cases;

use crate::{Captures, NoExpand, Regex, RegexBuilder};

/// A case of `testdata/` of `regex`. `groups` says whether `matches` has the places of the groups, or only of
/// each whole match.
struct Case {
    name: &'static str,
    pattern: &'static str,
    hay: &'static str,
    fold: bool,
    limit: usize,
    groups: bool,
    matches: &'static [&'static [Option<(usize, usize)>]],
}

fn places(caps: &Captures<'_>) -> Vec<Option<(usize, usize)>> {
    caps.iter().map(|group| group.map(|m| (m.start(), m.end()))).collect()
}

fn check(cases: &[Case]) {
    for case in cases {
        let re = RegexBuilder::new(case.pattern).case_insensitive(case.fold).build().unwrap();
        let name = case.name;
        assert_eq!(re.is_match(case.hay), !case.matches.is_empty(), "is_match of {name}");

        let found: Vec<(usize, usize)> = re.find_iter(case.hay).take(case.limit).map(|m| (m.start(), m.end())).collect();
        let wanted: Vec<(usize, usize)> = case.matches.iter().map(|groups| groups[0].unwrap()).collect();
        assert_eq!(found, wanted, "find_iter of {name}");

        if case.groups {
            let found: Vec<Vec<Option<(usize, usize)>>> =
                re.captures_iter(case.hay).take(case.limit).map(|caps| places(&caps)).collect();
            let wanted: Vec<Vec<Option<(usize, usize)>>> = case.matches.iter().map(|groups| groups.to_vec()).collect();
            assert_eq!(found, wanted, "captures_iter of {name}");
        }
    }
}

// Two failures that fuzzing found upstream, on patterns that nest repetitions.
#[test]
fn many_zero_to_many_reps() {
    let pat = format!(".{}", "*".repeat(1 << 12));
    let Ok(re) = Regex::new(&pat) else { return };
    re.is_match("");
}

// The groups of the first match of each pattern, and `None` for one that took no part.
#[test]
fn a_table_of_patterns_and_groups() {
    let table: &[(&str, &str, &[Option<&str>])] = &[
        (r"(\d{4})-(\d{2})-(\d{2})", "on 2026-12-28.", &[Some("2026-12-28"), Some("2026"), Some("12"), Some("28")]),
        (r"(?<key>\w+)=(?P<value>\w*)", " a=1 b=", &[Some("a=1"), Some("a"), Some("1")]),
        (r"(?:ab)+(c)", "xababc", &[Some("ababc"), Some("c")]),
        (r"(a)|(b)", "b", &[Some("b"), None, Some("b")]),
        (r"(a+?)(a*)", "aaaa", &[Some("aaaa"), Some("a"), Some("aaa")]),
        (r"<(.*?)>", "<a><b>", &[Some("<a>"), Some("a")]),
        (r"<(.*)>", "<a><b>", &[Some("<a><b>"), Some("a><b")]),
        (r"(?i)(select) +(\w+)", "SeLeCt Name", &[Some("SeLeCt Name"), Some("SeLeCt"), Some("Name")]),
        (r"\b(cat)\b", "concat cat", &[Some("cat"), Some("cat")]),
        (r"^(\s*)(\S.*?)\s*$", "  two words  ", &[Some("  two words  "), Some("  "), Some("two words")]),
        (r"(?m)^(\w+)$", "a b\nword\n", &[Some("word"), Some("word")]),
        (r"((a)(b)?)+", "aba", &[Some("aba"), Some("a"), Some("a"), Some("b")]),
        (r"x{2,3}(y{2})?", "xxxxyy", &[Some("xxx"), None]),
        (r"(é+)([^é]*)", "cééa b", &[Some("ééa b"), Some("éé"), Some("a b")]),
    ];
    for (pattern, hay, wanted) in table {
        let re = Regex::new(pattern).unwrap();
        let caps = re.captures(hay).unwrap();
        let found: Vec<Option<&str>> = caps.iter().map(|group| group.map(|m| m.as_str())).collect();
        assert_eq!(found, wanted.to_vec(), "{pattern} on {hay:?}");
    }
}

#[test]
fn groups_are_found_by_their_names() {
    let re = Regex::new(r"(?<year>\d{4})-(?<month>\d{2})").unwrap();
    let names: Vec<Option<&str>> = re.capture_names().collect();
    assert_eq!(names, vec![None, Some("year"), Some("month")]);
    assert_eq!(re.captures_len(), 3);
    let caps = re.captures("born 1984-07").unwrap();
    assert_eq!(caps.name("month").unwrap().as_str(), "07");
    assert!(caps.name("day").is_none());
    let (whole, parts) = caps.extract::<2>();
    assert_eq!((whole, parts), ("1984-07", ["1984", "07"]));
    let mut said = String::new();
    caps.expand("${month}/$year $$ $9.", &mut said);
    assert_eq!(said, "07/1984 $ .");
}

#[test]
fn matches_are_replaced_with_a_function_or_a_template() {
    let re = Regex::new(r"(\w+)@(\w+)").unwrap();
    let hay = "ann@one, bob@two";
    let masked = re.replace_all(hay, |caps: &Captures<'_>| format!("{}@***", caps.get(1).unwrap().as_str()));
    assert_eq!(&*masked, "ann@***, bob@***"); // leakscan:allow email
    assert_eq!(&*re.replace_all(hay, "$2 at $1"), "one at ann, two at bob");
    assert_eq!(&*re.replace(hay, "x"), "x, bob@two"); // leakscan:allow email
    assert_eq!(&*re.replacen(hay, 2, NoExpand("$1")), "$1, $1");
    assert_eq!(&*re.replace_all("nothing", "x"), "nothing");
}

#[test]
fn a_text_is_split_at_its_matches() {
    let re = Regex::new(r"\s*,\s*").unwrap();
    assert_eq!(re.split("a , b,c").collect::<Vec<&str>>(), vec!["a", "b", "c"]);
    assert_eq!(re.splitn("a , b,c", 2).collect::<Vec<&str>>(), vec!["a", "b,c"]);
}

#[test]
fn a_pattern_with_something_unknown_is_refused() {
    let patterns = [
        "(", ")", "[a", "a{2,1}", "*", r"\1", r"(a)\1", "(?=a)", "(?!a)", "(?<=a)", "(?<!a)", r"\p{L}", r"\q", "(?k)",
        "(?<n>a)(?<n>b)", "(?<>a)",
    ];
    for pattern in patterns {
        assert!(Regex::new(pattern).is_err(), "{pattern} was taken");
    }
    assert!(Regex::new("a{1000}{1000}").is_err(), "the size limit");
}

#[test]
fn a_special_character_that_was_escaped_is_itself() {
    let text = r"a.b*c(d)[e]{f}^g$h|i\j?k+";
    let re = Regex::new(&crate::escape(text)).unwrap();
    assert_eq!(re.find(text).unwrap().as_str(), text);
}

// An engine that goes back and tries again takes time that doubles with each `a` here, and never ends. This one
// keeps at most one thread for each state, so its time grows with the pattern times the text. The sizes leave
// room for a compiler that does not optimize.
#[test]
fn a_pattern_that_explodes_with_backtracking_ends() {
    let text = "a".repeat(20_000);
    for pattern in ["(a*)*b", "(a+)+b", "(a|a)*b", "(a|aa)+b"] {
        let re = Regex::new(pattern).unwrap();
        assert!(!re.is_match(&text), "{pattern}");
        assert!(re.captures(&text).is_none(), "{pattern}");
    }
    let re = Regex::new("^(a*)*$").unwrap();
    assert_eq!(re.find(&text).unwrap().end(), 20_000);
}
