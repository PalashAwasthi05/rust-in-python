use std::rc::{Rc, Weak};
use std::sync::Arc;
struct Node { me: Weak<Node>, v: i32 }
fn main() {
    let n = Rc::new_cyclic(|w| Node { me: w.clone(), v: 3 });
    println!("{} {}", n.v, n.me.upgrade().unwrap().v);
    println!("{} {}", Rc::strong_count(&n), Rc::weak_count(&n));
    let a = Arc::new_cyclic(|w: &std::sync::Weak<i32>| { println!("{}", w.upgrade().is_none()); 7 });
    println!("{}", a);
}
