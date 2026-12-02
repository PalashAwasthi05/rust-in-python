// error: cannot be unpinned
use std::marker::PhantomPinned;
use std::pin::Pin;

struct Pinned {
    value: i32,
    _pin: PhantomPinned,
}

fn main() {
    let mut p = Pinned { value: 1, _pin: PhantomPinned };
    let pinned = Pin::new(&mut p);
    println!("{}", pinned.value);
}
