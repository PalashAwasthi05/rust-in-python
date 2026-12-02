use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll, Waker};

async fn add(a: i32, b: i32) -> i32 {
    println!("adding {a} and {b}");
    a + b
}

async fn twice(x: i32) -> i32 {
    let first = add(x, x).await;
    let second = add(first, 1).await;
    second * 2
}

fn block_on<F: Future>(fut: F) -> F::Output {
    let mut fut = std::pin::pin!(fut);
    let mut cx = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(v) = fut.as_mut().poll(&mut cx) {
            return v;
        }
    }
}

fn main() {
    let f = twice(5);
    println!("created");
    println!("{}", block_on(f));
    let name = String::from("block");
    let b = async move { format!("{} done", name) };
    println!("{}", block_on(b));
}
