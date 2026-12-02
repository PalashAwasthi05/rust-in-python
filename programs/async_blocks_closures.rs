use std::future::{self, Future, IntoFuture};
use std::pin::{pin, Pin};
use std::task::{Context, Poll, Waker};
use std::cell::Cell;

fn block_on<F: Future>(fut: F) -> F::Output {
    let mut fut = pin!(fut);
    let mut cx = Context::from_waker(Waker::noop());
    let mut spins = 0;
    loop {
        match fut.as_mut().poll(&mut cx) {
            Poll::Ready(v) => {
                println!("[ready after {spins} pending polls]");
                return v;
            }
            Poll::Pending => spins += 1,
        }
    }
}

struct Noisy(&'static str);
impl Drop for Noisy {
    fn drop(&mut self) { println!("drop {}", self.0); }
}

struct Ticket(u32);
impl IntoFuture for Ticket {
    type Output = u32;
    type IntoFuture = future::Ready<u32>;
    fn into_future(self) -> Self::IntoFuture { future::ready(self.0 * 10) }
}

async fn label(n: u32) -> String {
    format!("#{n}")
}

fn main() {
    let calls = Cell::new(0);
    let lazy = async {
        calls.set(calls.get() + 1);
        println!("body ran");
        7
    };
    println!("before poll: {}", calls.get());
    let v = block_on(lazy);
    println!("after poll: {} -> {}", calls.get(), v);

    let unused = async {
        println!("never printed");
    };
    drop(unused);

    let noisy = Noisy("captured");
    let never = async move {
        println!("{}", noisy.0);
    };
    println!("dropping unpolled future");
    drop(never);

    let add = async |a: u32, b: u32| a + b;
    println!("closure: {}", block_on(add(2, 3)));
    let base = 100;
    let offset = async move |x: u32| -> u32 { x + base };
    println!("move closure: {}", block_on(offset(5)));

    println!("{}", block_on(async { Ticket(4).await + 1 }));
    println!("{}", block_on(async {
        let mut count = 0;
        let value = future::poll_fn(|cx: &mut Context<'_>| {
            count += 1;
            if count < 3 {
                cx.waker().wake_by_ref();
                Poll::Pending
            } else {
                Poll::Ready(count)
            }
        }).await;
        value * 2
    }));

    let labels = block_on(async {
        let mut out = Vec::new();
        for i in 1..=3 {
            out.push(label(i).await);
        }
        out
    });
    println!("{:?}", labels);

    let nested = block_on(async {
        let inner = async { async { 1 }.await + 1 };
        inner.await + 1
    });
    println!("nested {nested}");

    let mut cx = Context::from_waker(Waker::noop());
    let mut p = pin!(future::pending::<u8>());
    println!("{:?}", p.as_mut().poll(&mut cx));
    let mut r = future::ready("ok");
    println!("{:?}", Pin::new(&mut r).poll(&mut cx));
    let mut boxed: Pin<Box<dyn Future<Output = i32>>> = Box::pin(async { 40 + 2 });
    println!("{:?}", boxed.as_mut().poll(&mut cx));
    println!("{:?}", Poll::Ready(3).map(|x: i32| x + 1));
    println!("{}", Poll::<i32>::Pending.is_pending());
}
