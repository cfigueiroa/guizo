//! `function as fn(_) -> _` is a pointer at one choice of the function's lifetimes, as in rustc, so a type
//! that holds it is the same as one that names a lifetime. The output is that of rustc.

struct Pairs<'a> {
    text: &'a str,
    left: usize,
}

impl<'a> Iterator for Pairs<'a> {
    type Item = (usize, &'a str);

    fn next(&mut self) -> Option<(usize, &'a str)> {
        if self.left == 0 {
            return None;
        }
        self.left -= 1;
        Some((self.left, self.text))
    }
}

type Words<'a> = core::iter::Filter<
    core::iter::Map<Pairs<'a>, fn((usize, &'a str)) -> &'a str>,
    fn(&&'a str) -> bool,
>;

fn strip((_, word): (usize, &str)) -> &str {
    word
}

fn is_long(word: &&str) -> bool {
    word.len() > 1
}

fn pairs(text: &str) -> Pairs<'_> {
    Pairs { text, left: 2 }
}

fn words<'a>(text: &'a str) -> Words<'a> {
    pairs(text).map(strip as fn(_) -> _).filter(is_long)
}

fn bound<'a>(text: &'a str) -> Words<'a> {
    let held = strip as fn(_) -> _;
    let mapped = pairs(text).map(held);
    mapped.filter(is_long)
}

fn longer<'a>(one: &'a str, two: &'a str) -> &'a str {
    if one.len() < two.len() { two } else { one }
}

fn pick<'a>(one: &'a str, two: &'a str) -> &'a str {
    let held: fn(_, _) -> _ = longer;
    held(one, two)
}

fn main() {
    let text = String::from("word");
    for word in words(&text) {
        println!("{word}");
    }
    for word in bound("yz") {
        println!("{word}");
    }
    println!("{}", pick(&text, "lengthy"));
}
