use std::fmt::Display;
use std::future::{Future, IntoFuture};
use std::net::{SocketAddr, ToSocketAddrs};
use std::pin::Pin;
use std::task::{Context, Poll, Waker};

trait Source {
    type Iter: Iterator<Item = u32> + Clone;
    fn items(&self) -> Self::Iter;
}

struct Numbers;

impl Source for Numbers {
    type Iter = std::vec::IntoIter<u32>;
    fn items(&self) -> Self::Iter { vec![4, 5, 6].into_iter() }
}

fn total<T: Source>(source: &T) -> u32 { source.items().map(|x| x * 2).sum() }

fn summary<T: Source>(source: &T) -> (Option<<T::Iter as Iterator>::Item>, usize) {
    let items = source.items();
    let count = items.clone().count();
    (items.max(), count)
}

fn last<T: Source>(source: &T) -> Option<<<T as Source>::Iter as Iterator>::Item> { source.items().last() }

trait Stack {
    type Elem: Default + Clone + Display;
    fn items(&self) -> Vec<Self::Elem>;
    fn top_or_default(&self) -> Self::Elem { self.items().last().cloned().unwrap_or_else(Self::Elem::default) }
    fn blank() -> Self::Elem { <Self::Elem as Default>::default() }
}

struct Words(Vec<String>);
impl Stack for Words {
    type Elem = String;
    fn items(&self) -> Vec<String> { self.0.clone() }
}

struct Empty;
impl Stack for Empty {
    type Elem = i64;
    fn items(&self) -> Vec<i64> { vec![] }
}

fn describe<S: Stack>(stack: &S) -> String { format!("[{}] [{}]", stack.top_or_default(), S::Elem::default()) }

trait Unit { const SYMBOL: &'static str; }
struct Kg;
impl Unit for Kg { const SYMBOL: &'static str = "kg"; }

trait Measure {
    type U: Unit;
    fn value(&self) -> f64;
    fn show(&self) -> String { format!("{}{}", self.value(), Self::U::SYMBOL) }
}
struct Weight(f64);
impl Measure for Weight {
    type U = Kg;
    fn value(&self) -> f64 { self.0 }
}
fn symbol<M: Measure>() -> &'static str { M::U::SYMBOL }

trait Repo {
    type Key: Ord;
    type Val where Self::Key: Ord;
    fn get(&self) -> Option<Self::Val>;
}
struct Store;
impl Repo for Store {
    type Key = u8;
    type Val = String;
    fn get(&self) -> Option<String> { Some("stored".into()) }
}

struct Request(u8);
struct Response(u8);
impl Future for Response {
    type Output = String;
    fn poll(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<String> { Poll::Ready(format!("response {}", self.0)) }
}
impl IntoFuture for Request {
    type Output = String;
    type IntoFuture = Response;
    fn into_future(self) -> Response { Response(self.0) }
}

fn block<F: Future>(future: F) -> F::Output {
    let mut future = std::pin::pin!(future);
    let mut cx = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(value) = future.as_mut().poll(&mut cx) {
            return value;
        }
    }
}

async fn fetch() -> usize { Request(3).await.len() }

fn resolve<I: IntoFuture>(value: I) -> <I::IntoFuture as Future>::Output { block(value.into_future()) }

fn first<A: ToSocketAddrs>(address: A) -> SocketAddr { address.to_socket_addrs().unwrap().next().unwrap() }

fn main() {
    println!("{} {:?} {:?}", total(&Numbers), summary(&Numbers), last(&Numbers));
    println!("{:?} {:?}", Words(vec!["a".into(), "b".into()]).top_or_default(), Empty.top_or_default());
    println!("{:?} {:?} {}", Words::blank(), Empty::blank(), describe(&Empty));
    println!("{} {}", Weight(2.5).show(), symbol::<Weight>());
    println!("{:?}", Store.get());
    println!("{} {}", block(fetch()), resolve(Request(9)));
    let addresses: <&str as ToSocketAddrs>::Iter = "127.0.0.1:80".to_socket_addrs().unwrap();
    for address in addresses {
        println!("{address}");
    }
    println!("{}", first(("127.0.0.1", 8080)));
    let parsed: SocketAddr = "10.0.0.1:1".parse().unwrap();
    println!("{:?}", parsed.to_socket_addrs().unwrap().next());
}
