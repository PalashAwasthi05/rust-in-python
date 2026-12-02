use std::collections::BinaryHeap;
fn main() {
    let mut h = BinaryHeap::from(vec![3, 1, 4, 1, 5, 9, 2, 6, 5, 3, 5]);
    println!("{:?}", h);
    h.push(7);
    println!("{:?}", h);
    h.pop();
    println!("{:?}", h);
    h.extend(vec![8, 0, 10]);
    println!("{:?}", h);
    h.retain(|x| x % 2 == 1);
    println!("{:?}", h);
    let mut o = BinaryHeap::from(vec![11, 12]);
    h.append(&mut o);
    println!("{:?} {:?}", h, o);
    let mut big: BinaryHeap<i32> = (0..40).map(|i| (i * 37) % 41).collect();
    println!("{:?}", big.as_slice());
    big.extend([100, 50]);
    println!("{:?}", big.iter().take(6).collect::<Vec<_>>());
    {
        let mut top = big.peek_mut().unwrap();
        *top = -5;
        println!("{:?}", top);
    }
    println!("{:?}", big.into_vec());
    let mut c: BinaryHeap<i32> = BinaryHeap::with_capacity(10);
}
