// error: cannot be unpinned
use std::future::Future;
use std::pin::Pin;

fn poll_it<F: Future>(future: &mut F) {
    let _pinned = Pin::new(future);
}

fn main() {
    poll_it(&mut std::future::ready(1));
}
