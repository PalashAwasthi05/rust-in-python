// error: future cannot be sent between threads safely
use std::future::Future;
use std::task::{Context, Poll, RawWaker, RawWakerVTable, Waker};
fn noop_raw() -> RawWaker {
    fn clone(_: *const ()) -> RawWaker { noop_raw() }
    fn noop(_: *const ()) {}
    static VT: RawWakerVTable = RawWakerVTable::new(clone, noop, noop, noop);
    RawWaker::new(std::ptr::null(), &VT)
}
fn block_on<F: Future>(fut: F) -> F::Output {
    let waker = unsafe { Waker::from_raw(noop_raw()) };
    let mut cx = Context::from_waker(&waker);
    let mut fut = Box::pin(fut);
    loop { if let Poll::Ready(v) = fut.as_mut().poll(&mut cx) { return v; } }
}
fn require_send<F: Future + Send>(f: F) -> F { f }
async fn yield_now() {}
use std::sync::Arc;
use std::cell::RefCell;
async fn bump(c: Arc<i32>) -> i32 {
    let cell = RefCell::new(*c);
    let mut g = cell.borrow_mut();
    *g += 1;
    yield_now().await;
    *g
}
fn main() { println!("{}", block_on(require_send(bump(Arc::new(1))))); }
