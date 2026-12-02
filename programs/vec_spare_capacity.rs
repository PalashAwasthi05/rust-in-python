use std::mem::MaybeUninit;
fn main() {
    let mut v: Vec<u32> = Vec::with_capacity(6);
    v.push(7);
    let spare = v.spare_capacity_mut();
    println!("{}", spare.len());
    spare[0].write(10);
    spare[1] = MaybeUninit::new(11);
    for (i, slot) in spare.iter_mut().enumerate().skip(2) { slot.write(20 + i as u32); }
    unsafe { v.set_len(5); }
    println!("{:?} {}", v, v.capacity());
    let mut s: Vec<String> = Vec::with_capacity(2);
    s.spare_capacity_mut()[0].write(String::from("hi"));
    unsafe { s.set_len(1); }
    println!("{:?}", s);
    let mut b: Vec<u8> = Vec::with_capacity(4);
    let n = { let sp = b.spare_capacity_mut(); for (i, x) in sp.iter_mut().enumerate() { x.write(i as u8 * 3); } sp.len() };
    unsafe { b.set_len(n) };
    println!("{:?}", b);
    let mut it: Vec<u8> = b"abc".iter().filter(|c| **c != b'b').cloned().collect();
    it.push(1);
    println!("{} {}", it.len(), it.capacity() >= it.len());
    let mut bytes = String::from("hey").into_bytes();
    bytes.push(b'!');
    println!("{}", bytes.capacity());
}