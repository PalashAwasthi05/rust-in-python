use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll, Waker};

struct Countdown { left: u32 }
impl Future for Countdown {
    type Output = &'static str;
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<&'static str> {
        if self.left == 0 {
            Poll::Ready("liftoff")
        } else {
            println!("{} left", self.left);
            self.left -= 1;
            cx.waker().wake_by_ref();
            Poll::Pending
        }
    }
}

fn block_on<F: Future>(fut: F) -> F::Output {
    let mut fut = Box::pin(fut);
    let mut cx = Context::from_waker(Waker::noop());
    let mut polls = 0;
    loop {
        polls += 1;
        if let Poll::Ready(v) = fut.as_mut().poll(&mut cx) {
            println!("polled {polls} times");
            return v;
        }
    }
}

fn main() {
    println!("{}", block_on(Countdown { left: 3 }));
    let mut c = Countdown { left: 1 };
    let mut cx = Context::from_waker(Waker::noop());
    let p = Pin::new(&mut c).poll(&mut cx);
    println!("{:?} {}", p, p.is_ready());
    println!("{:?}", Pin::new(&mut c).poll(&mut cx).map(|s| s.len()));
    println!("{}", block_on(std::future::ready(5)));
}
