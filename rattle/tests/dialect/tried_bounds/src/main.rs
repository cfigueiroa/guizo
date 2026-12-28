// Nothing decides the value of `?` but its bound, which rustc and Preview 3 accept. A later change to the
// default of that value must still accept these. The output is rustc's.
use std::fmt::Debug;
use std::hash::Hash;

fn fail<T>(code: u8) -> Result<T, u8> {
    Err(code)
}

fn debug<T: Debug>(code: u8) -> Result<T, u8> {
    fail(code)
}

fn equal<T: Eq>(code: u8) -> Result<T, u8> {
    fail(code)
}

fn hashed<T: Hash>(code: u8) -> Result<T, u8> {
    fail(code)
}

fn ordered<T: Ord>(code: u8) -> Result<T, u8> {
    fail(code)
}

fn compared<T: PartialEq + PartialOrd>(code: u8) -> Result<T, u8> {
    fail(code)
}

fn try_debug() -> Result<(), u8> {
    debug(1)?;
    Ok(())
}

fn try_equal() -> Result<(), u8> {
    equal(2)?;
    Ok(())
}

fn try_hashed() -> Result<(), u8> {
    hashed(3)?;
    Ok(())
}

fn try_ordered() -> Result<(), u8> {
    ordered(4)?;
    Ok(())
}

fn try_compared() -> Result<(), u8> {
    compared(5)?;
    Ok(())
}

fn main() {
    for result in [try_debug(), try_equal(), try_hashed(), try_ordered(), try_compared()] {
        match result {
            Ok(()) => println!("ok"),
            Err(it) => println!("{it}"),
        }
    }
}
