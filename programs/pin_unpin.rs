// Pin::new accepts pointers to Unpin types, Box::pin and pin! pin anything, and generic code can rely on
// an Unpin bound to poll a future through Pin::new.
use std::future::Future;
use std::marker::PhantomPinned;
use std::pin::{pin, Pin};
use std::task::{Context, Poll, Waker};

struct Ready(u8);

impl Future for Ready {
    type Output = u8;
    fn poll(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<u8> {
        Poll::Ready(self.0)
    }
}

struct Pinned {
    value: i32,
    _pin: PhantomPinned,
}

fn poll_unpin<F: Future + Unpin>(future: &mut F) -> Poll<F::Output> {
    let mut cx = Context::from_waker(Waker::noop());
    Pin::new(future).poll(&mut cx)
}

fn main() {
    let mut x = 5;
    let mut p = Pin::new(&mut x);
    *p += 1;
    println!("{x}");

    let mut ready = Ready(4);
    println!("{:?}", poll_unpin(&mut ready));
    println!("{:?}", poll_unpin(&mut std::future::ready("done")));

    let mut boxed = Box::pin(async { 7 });
    println!("{:?}", poll_unpin(&mut boxed));

    let mut stacked = pin!(async { 8 });
    let mut cx = Context::from_waker(Waker::noop());
    println!("{:?}", stacked.as_mut().poll(&mut cx));

    let pinned = Box::pin(Pinned { value: 3, _pin: PhantomPinned });
    println!("{}", pinned.value);
}
