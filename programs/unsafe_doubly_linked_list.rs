use std::ptr;
struct Node { val: i32, prev: *mut Node, next: *mut Node }
struct List { head: *mut Node, tail: *mut Node, len: usize }
impl List {
    fn new() -> Self { List { head: ptr::null_mut(), tail: ptr::null_mut(), len: 0 } }
    fn push_back(&mut self, val: i32) {
        let n = Box::into_raw(Box::new(Node { val, prev: self.tail, next: ptr::null_mut() }));
        unsafe {
            if self.tail.is_null() { self.head = n; } else { (*self.tail).next = n; }
        }
        self.tail = n; self.len += 1;
    }
    fn push_front(&mut self, val: i32) {
        let n = Box::into_raw(Box::new(Node { val, prev: ptr::null_mut(), next: self.head }));
        unsafe { if self.head.is_null() { self.tail = n; } else { (*self.head).prev = n; } }
        self.head = n; self.len += 1;
    }
    fn pop_back(&mut self) -> Option<i32> {
        if self.tail.is_null() { return None; }
        unsafe {
            let b = Box::from_raw(self.tail);
            self.tail = b.prev;
            if self.tail.is_null() { self.head = ptr::null_mut(); } else { (*self.tail).next = ptr::null_mut(); }
            self.len -= 1;
            Some(b.val)
        }
    }
    fn to_vec_rev(&self) -> Vec<i32> {
        let mut out = vec![]; let mut c = self.tail;
        while !c.is_null() { unsafe { out.push((*c).val); c = (*c).prev; } }
        out
    }
}
impl Drop for List { fn drop(&mut self) { while self.pop_back().is_some() {} println!("list dropped"); } }
fn main() {
    let mut l = List::new();
    l.push_back(2); l.push_back(3); l.push_front(1);
    println!("{:?} {}", l.to_vec_rev(), l.len);
    println!("{:?}", l.pop_back());
    println!("{:?}", l.to_vec_rev());
}
