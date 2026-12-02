use std::future::Future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

fn block_on<F: Future>(fut: F) -> F::Output {
    let mut fut = pin!(fut);
    let mut cx = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(v) = fut.as_mut().poll(&mut cx) { return v; }
    }
}

trait Store {
    async fn get(&self, key: u32) -> Option<String>;
    async fn describe(&self, key: u32) -> String {
        match self.get(key).await {
            Some(v) => format!("{key} => {v}"),
            None => format!("{key} missing"),
        }
    }
}

struct Memory(Vec<&'static str>);
impl Store for Memory {
    async fn get(&self, key: u32) -> Option<String> {
        println!("memory lookup {key}");
        self.0.get(key as usize).map(|s| s.to_string())
    }
}

struct Doubler;
impl Store for Doubler {
    async fn get(&self, key: u32) -> Option<String> { Some((key * 2).to_string()) }
    async fn describe(&self, key: u32) -> String { format!("doubled {}", self.get(key).await.unwrap()) }
}

async fn report<S: Store>(store: &S, keys: &[u32]) -> Vec<String> {
    let mut out = Vec::new();
    for &k in keys {
        out.push(store.describe(k).await);
    }
    out
}

fn main() {
    let m = Memory(vec!["zero", "one"]);
    let pending = report(&m, &[0, 1, 5]);
    println!("built");
    for line in block_on(pending) { println!("{line}"); }
    for line in block_on(report(&Doubler, &[3, 4])) { println!("{line}"); }
}
