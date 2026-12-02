// error: cannot be unpinned
use std::pin::Pin;

fn main() {
    let mut future = async { 1 };
    let pinned = Pin::new(&mut future);
    let _ = pinned;
}
