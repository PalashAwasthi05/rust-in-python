fn main() {
    let mut v: Vec<u32> = Vec::with_capacity(4);
    let p = v.as_mut_ptr();
    unsafe {
        for i in 0..4 { p.add(i).write(i as u32 * 10); }
        v.set_len(4);
    }
    println!("{:?} {}", v, v.capacity() >= 4);
    let mut w = vec![1, 2, 3];
    unsafe { w.set_len(2); }
    println!("{:?}", w);
}
