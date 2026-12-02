use std::ptr;
struct Node { val: i32, next: *mut Node }
struct Queue { head: *mut Node, tail: *mut Node }
impl Queue {
    fn new() -> Self { Queue { head: ptr::null_mut(), tail: ptr::null_mut() } }
    fn push(&mut self, val: i32) {
        let node = Box::into_raw(Box::new(Node { val, next: ptr::null_mut() }));
        if self.tail.is_null() { self.head = node; } else { unsafe { (*self.tail).next = node; } }
        self.tail = node;
    }
    fn pop(&mut self) -> Option<i32> {
        if self.head.is_null() { return None; }
        let b = unsafe { Box::from_raw(self.head) };
        self.head = b.next;
        if self.head.is_null() { self.tail = ptr::null_mut(); }
        Some(b.val)
    }
}
impl Drop for Queue { fn drop(&mut self) { while self.pop().is_some() {} } }
fn main() {
    let mut q = Queue::new();
    q.push(1); q.push(2); q.push(3);
    println!("{:?} {:?}", q.pop(), q.pop());
    q.push(4);
    println!("{:?} {:?} {:?}", q.pop(), q.pop(), q.pop());
}
