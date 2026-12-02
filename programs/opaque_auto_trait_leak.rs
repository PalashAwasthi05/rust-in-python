use std::future::Future;
fn ready_future() -> impl Future<Output = i32> { std::future::ready(5) }
fn async_future() -> impl Future<Output = i32> { async { 5 } }
async fn async_fn() -> i32 { 3 }
fn is_unpin<T: Unpin>(_: &T) {}
fn is_send<T: Send>(_: &T) {}
fn is_sync<T: Sync>(_: &T) {}
fn counter() -> impl Fn() -> i32 { let x = 3; move || x }
fn items() -> impl Iterator<Item = i32> { vec![1, 2].into_iter() }
fn plain() -> impl Sized { 5u8 }
fn main() {
    is_unpin(&ready_future());
    is_send(&ready_future());
    is_send(&async_future());
    is_send(&async_fn());
    is_sync(&counter());
    is_send(&items());
    is_unpin(&items());
    is_unpin(&plain());
    is_sync(&plain());
    let handle = std::thread::spawn(move || items().sum::<i32>());
    println!("{} {}", handle.join().unwrap(), counter()());
}
