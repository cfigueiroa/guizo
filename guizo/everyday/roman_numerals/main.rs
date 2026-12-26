//! Reads numbers, writes each one in Roman numerals, and reads it back.
// By cfigueiroa.

use std::io::{self, BufRead};

const SYMBOLS: [(u32, &str); 13] = [
    (1000, "M"),
    (900, "CM"),
    (500, "D"),
    (400, "CD"),
    (100, "C"),
    (90, "XC"),
    (50, "L"),
    (40, "XL"),
    (10, "X"),
    (9, "IX"),
    (5, "V"),
    (4, "IV"),
    (1, "I"),
];

fn to_roman(mut number: u32) -> Option<String> {
    if number == 0 || number > 3999 {
        return None;
    }
    let mut text = String::new();
    for (value, symbol) in SYMBOLS {
        while number >= value {
            text.push_str(symbol);
            number -= value;
        }
    }
    Some(text)
}

fn from_roman(text: &str) -> Option<u32> {
    let mut rest = text;
    let mut total = 0;
    for (value, symbol) in SYMBOLS {
        while let Some(after) = rest.strip_prefix(symbol) {
            total += value;
            rest = after;
        }
    }
    // Only the usual way to write a number is taken: IIII is not IV.
    (rest.is_empty() && to_roman(total).as_deref() == Some(text)).then_some(total)
}

fn main() {
    for line in io::stdin().lock().lines() {
        let line = line.expect("the input is text");
        let word = line.trim();
        match word.parse::<u32>() {
            Ok(number) => match to_roman(number) {
                Some(text) => println!("{number:>5} = {text}, and back {:?}", from_roman(&text)),
                None => println!("{number:>5} has no Roman numeral"),
            },
            Err(_) => println!("{word:>5} = {:?}", from_roman(word)),
        }
    }
}
