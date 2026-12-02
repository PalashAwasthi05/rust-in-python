use std::ptr::NonNull;
struct Node { v: i32, next: Option<NonNull<Node>> }
fn main() {
    let mut nodes: Vec<NonNull<Node>> = Vec::new();
    let mut head: Option<NonNull<Node>> = None;
    for v in 1..=4 {
        let n = Box::new(Node { v, next: head });
        let p = NonNull::new(Box::into_raw(n)).unwrap();
        head = Some(p);
        nodes.push(p);
    }
    let mut cur = head;
    while let Some(p) = cur {
        unsafe { print!("{} ", p.as_ref().v); cur = (*p.as_ptr()).next; }
    }
    println!();
    for p in nodes { unsafe { drop(Box::from_raw(p.as_ptr())); } }
    let d: NonNull<u64> = NonNull::dangling();
    println!("{}", d.as_ptr() as usize % 8 == 0);
}
