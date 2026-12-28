// Where nothing decides the value of `?`, it is `!` in Rust 2024, and not `()`.
// After a program of TwinRattle (Apache-2.0).
trait Fun {
    type R;
}

impl<R> Fun for fn() -> R {
    type R = R;
}

type Never = <fn() -> ! as Fun>::R;

trait Name {
    fn name() -> u8;
}

impl Name for () {
    fn name() -> u8 {
        1
    }
}

impl Name for Never {
    fn name() -> u8 {
        2
    }
}

fn fail<T: Name>() -> Result<T, u8> {
    Err(T::name())
}

fn run() -> Result<(), u8> {
    fail()?;
    Ok(())
}

fn main() {
    match run() {
        Ok(()) => println!("ok"),
        Err(it) => println!("{it}"),
    }
}
