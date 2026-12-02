use std::collections::BinaryHeap;
use std::collections::binary_heap::PeekMut;
fn main() {
    let mut h = BinaryHeap::from(vec![5, 1, 8, 3, 9]);
    if let Some(mut top) = h.peek_mut() { *top = 2; }
    println!("{:?}", h.peek());
    {
        let top = h.peek_mut().unwrap();
        let v = PeekMut::pop(top);
        println!("{}", v);
    }
    println!("{:?}", h.into_sorted_vec());
    let mut e: BinaryHeap<i32> = BinaryHeap::new();
    println!("{}", e.peek_mut().is_none());
}
