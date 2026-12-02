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
use std::rc::Rc;
use std::sync::{Arc, Mutex};

fn spawn<F: Future + Send + 'static>(f: F) -> std::thread::JoinHandle<F::Output>
where
    F::Output: Send + 'static,
{
    std::thread::spawn(move || block_on(f))
}

async fn scoped_guard(m: Arc<Mutex<i32>>) -> i32 {
    {
        let mut g = m.lock().unwrap();
        *g += 2;
    }
    yield_now().await;
    let g = m.lock().unwrap();
    *g
}

async fn temporary_guard(m: &Mutex<i32>) -> i32 {
    let v = *m.lock().unwrap();
    yield_now().await;
    v * 10
}

async fn after_await() -> i32 {
    yield_now().await;
    let r = Rc::new(5);
    *r
}

fn main() {
    let m = Arc::new(Mutex::new(1));
    println!("scoped guard: {}", spawn(scoped_guard(m.clone())).join().unwrap());
    let shared = Mutex::new(4);
    println!("temporary guard: {}", block_on(require_send(temporary_guard(&shared))));
    println!("rc after await: {}", spawn(after_await()).join().unwrap());
    let block = async {
        let v = {
            let r = Rc::new(6);
            *r
        };
        yield_now().await;
        v * 2
    };
    println!("rc in inner block: {}", spawn(block).join().unwrap());
    let looped = async {
        let mut total = 0;
        for i in 0..3 {
            {
                let r = Rc::new(i);
                total += *r;
            }
            yield_now().await;
        }
        total
    };
    println!("loop: {}", spawn(looped).join().unwrap());
    let nested = async {
        let inner = async {
            let r = Rc::new(5);
            *r
        };
        let x = inner.await;
        yield_now().await;
        x + 1
    };
    println!("nested: {}", spawn(nested).join().unwrap());
    let local = async {
        let r = Rc::new(7);
        yield_now().await;
        *r
    };
    println!("not sent: {}", block_on(local));
}
