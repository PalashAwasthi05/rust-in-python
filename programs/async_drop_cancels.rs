use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll, Waker};

struct Noisy(&'static str);
impl Drop for Noisy {
    fn drop(&mut self) { println!("drop {}", self.0); }
}

struct Later(bool);
impl Future for Later {
    type Output = ();
    fn poll(mut self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<()> {
        if self.0 { Poll::Ready(()) } else { self.0 = true; Poll::Pending }
    }
}

async fn step(name: &'static str) {
    let _guard = Noisy(name);
    println!("enter {name}");
    Later(false).await;
    println!("leave {name}");
}

fn main() {
    let mut cx = Context::from_waker(Waker::noop());
    let outer = Noisy("captured");
    let mut fut = Box::pin(async move {
        let _a = Noisy("first local");
        step("inner").await;
        let _b = Noisy("second local");
        Later(false).await;
        println!("finished with {}", outer.0);
    });
    println!("{:?}", fut.as_mut().poll(&mut cx));
    println!("{:?}", fut.as_mut().poll(&mut cx));
    println!("dropping");
    drop(fut);
    println!("after drop");
    let mut done = Box::pin(step("complete"));
    while done.as_mut().poll(&mut cx).is_pending() {}
    drop(done);
    println!("end");
}
