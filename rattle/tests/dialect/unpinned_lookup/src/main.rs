// Lookup pins no value that dereferences to another, so a `Box<F>` runs `F`'s own `poll`, as in Rust.
// After a program of TwinRattle (Apache-2.0).
use std::future::Future;
use std::pin::{Pin, pin};
use std::task::{Context, Poll, Waker};

struct F;

impl F {
    fn poll(&mut self, _: &mut Context<'_>) -> Poll<u8> {
        Poll::Ready(1)
    }
}

impl Future for F {
    type Output = u8;
    fn poll(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<u8> {
        Poll::Ready(2)
    }
}

fn show(poll: Poll<u8>) {
    match poll {
        Poll::Ready(it) => println!("{it}"),
        Poll::Pending => println!("pending"),
    }
}

fn main() {
    let mut cx = Context::from_waker(Waker::noop());
    let mut boxed = Box::new(F);
    show(boxed.poll(&mut cx));
    let mut plain = F;
    show(plain.poll(&mut cx));
    let by_reference = &mut plain;
    show(by_reference.poll(&mut cx));
    let mut pinned = pin!(F);
    show(pinned.as_mut().poll(&mut cx));
    show(Pin::new(&mut plain).poll(&mut cx));
}
