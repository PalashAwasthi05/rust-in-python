fn main() {
    let b: Box<[i32]> = vec![1, 2, 3].into_boxed_slice();
    println!("{} {} {:?}", b[0], b.len(), b);
    let mut m: Box<[u8]> = vec![0u8; 4].into_boxed_slice();
    m[2] = 9;
    let p = m.as_mut_ptr();
    unsafe { *p.add(1) = 7; }
    println!("{:?} {}", m, m.iter().sum::<u8>());
    let v: Vec<u8> = m.into_vec();
    println!("{:?}", v);
}
