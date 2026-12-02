use std::future::Future;
use std::pin::Pin;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::task::{Context, Poll, RawWaker, RawWakerVTable, Waker};

static WAKES: AtomicUsize = AtomicUsize::new(0);
static CLONES: AtomicUsize = AtomicUsize::new(0);
static DROPS: AtomicUsize = AtomicUsize::new(0);

fn raw() -> RawWaker {
    fn clone(_: *const ()) -> RawWaker {
        CLONES.fetch_add(1, Ordering::SeqCst);
        raw()
    }
    fn wake(_: *const ()) { WAKES.fetch_add(1, Ordering::SeqCst); }
    fn wake_by_ref(_: *const ()) { WAKES.fetch_add(1, Ordering::SeqCst); }
    fn drop(_: *const ()) { DROPS.fetch_add(1, Ordering::SeqCst); }
    RawWaker::new(std::ptr::null(), &RawWakerVTable::new(clone, wake, wake_by_ref, drop))
}

struct Countdown(u32);

impl Future for Countdown {
    type Output = &'static str;
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<&'static str> {
        if self.0 == 0 {
            return Poll::Ready("liftoff");
        }
        self.0 -= 1;
        cx.waker().clone().wake();
        Poll::Pending
    }
}

fn block_on<F: Future>(future: F) -> F::Output {
    let waker = unsafe { Waker::from_raw(raw()) };
    let mut cx = Context::from_waker(&waker);
    let mut future = Box::pin(future);
    let mut polls = 0;
    loop {
        polls += 1;
        if let Poll::Ready(value) = future.as_mut().poll(&mut cx) {
            println!("ready after {polls} polls");
            return value;
        }
    }
}

async fn launch() -> String {
    let word = Countdown(3).await;
    format!("{word}!")
}

fn main() {
    println!("{}", block_on(launch()));
    println!("wakes {} clones {} drops {}", WAKES.load(Ordering::SeqCst), CLONES.load(Ordering::SeqCst), DROPS.load(Ordering::SeqCst));
}
