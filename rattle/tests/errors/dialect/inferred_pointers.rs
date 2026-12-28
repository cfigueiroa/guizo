//! A pointer whose type has a written `_` takes one lifetime, so what it returns still borrows from what it
//! was given.

fn same(text: &str) -> &str {
    text
}

fn main() {
    let held = same as fn(_) -> _;
    let kept;
    {
        let text = String::from("short");
        kept = held(&text[..]);
    }
    println!("{kept}");
}
