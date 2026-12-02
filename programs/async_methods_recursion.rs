use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll, Waker};
use std::fmt::Display;

fn block_on<F: Future>(fut: F) -> F::Output {
    let mut fut = Box::pin(fut);
    let mut cx = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(v) = fut.as_mut().poll(&mut cx) { return v; }
    }
}

struct Account { balance: i64, history: Vec<i64> }

impl Account {
    async fn deposit(&mut self, amount: i64) -> i64 {
        self.balance += amount;
        self.history.push(amount);
        self.balance
    }
    async fn total(&self) -> i64 { self.history.iter().sum() }
}

async fn describe<T: Display>(item: T) -> String { format!("<{item}>") }

async fn longest<'a>(a: &'a str, b: &'a str) -> &'a str { if a.len() >= b.len() { a } else { b } }

fn fib(n: u32) -> Pin<Box<dyn Future<Output = u64>>> {
    Box::pin(async move {
        if n < 2 { n as u64 } else { fib(n - 1).await + fib(n - 2).await }
    })
}

async fn run() -> i64 {
    let mut acct = Account { balance: 0, history: vec![] };
    acct.deposit(5).await;
    let after = acct.deposit(7).await;
    println!("after {after}, total {}", acct.total().await);
    println!("{} {}", describe(3).await, describe("x").await);
    let s = String::from("hello");
    println!("{}", longest(&s, "hi").await);
    println!("fib {}", fib(10).await);
    acct.balance
}

fn main() {
    let fut = run();
    println!("start");
    println!("end {}", block_on(fut));
}
