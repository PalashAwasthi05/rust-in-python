fn main() {
    let mut v: Vec<i32> = Vec::new();
    let mut caps = vec![];
    for i in 0..40 { v.push(i); caps.push(v.capacity()); }
    println!("{:?}", caps);
    let mut b: Vec<u8> = Vec::new();
    b.push(1); println!("{}", b.capacity());
    for i in 0..20 { b.push(i); } println!("{}", b.capacity());
    let mut w = Vec::<u64>::with_capacity(10);
    println!("{} {}", w.len(), w.capacity());
    for i in 0..11 { w.push(i); }
    println!("{}", w.capacity());
    w.shrink_to_fit(); println!("{}", w.capacity());
    w.reserve(3); println!("{}", w.capacity());
    w.reserve_exact(30); println!("{}", w.capacity());
    w.shrink_to(15); println!("{}", w.capacity());
    w.truncate(2); println!("{} {}", w.len(), w.capacity());
    w.clear(); println!("{}", w.capacity());
    let x = vec![1, 2, 3]; println!("{}", x.capacity());
    let mut y = x.clone(); y.push(4); println!("{} {}", x.capacity(), y.capacity());
    let z = y.clone(); println!("{}", z.capacity());
    let r = vec![0u16; 7]; println!("{}", r.capacity());
    let c: Vec<i32> = (0..13).collect(); println!("{}", c.capacity());
    let m: Vec<i32> = c.iter().map(|x| x * 2).collect(); println!("{}", m.capacity());
    let mut e: Vec<i32> = Vec::new(); e.extend(0..3); println!("{}", e.capacity());
    e.extend_from_slice(&[1, 2, 3]); println!("{}", e.capacity());
    let u: Vec<()> = Vec::new(); println!("{}", u.capacity() == usize::MAX);
    let mut big: Vec<[u8; 2000]> = Vec::new(); big.push([0; 2000]); println!("{}", big.capacity());
    big.push([0; 2000]); println!("{}", big.capacity());
    let mut p: Vec<i32> = Vec::with_capacity(0); p.insert(0, 5); println!("{}", p.capacity());
    let mut q = vec![1, 2]; q.pop(); println!("{}", q.capacity());
    q.resize(9, 0); println!("{}", q.capacity());
    let mut s = vec![String::new(); 3]; s.push(String::from("a")); println!("{}", s.capacity());
    println!("{:?}", q.try_reserve(5));
    println!("{:?}", q.try_reserve(usize::MAX).is_err());
    let mut d = std::collections::VecDeque::with_capacity(5);
    for i in 0..6 { d.push_back(i); }
    println!("{}", d.capacity() >= 6);
    struct S { v: Vec<i32> }
    let mut st = S { v: Vec::with_capacity(3) };
    st.v.push(1); st.v.push(2); st.v.push(3); st.v.push(4);
    println!("{}", st.v.capacity());
    let mut nested = vec![Vec::<i32>::with_capacity(5)];
    nested[0].push(1);
    println!("{}", nested[0].capacity());
    let mut a = Vec::with_capacity(2); a.push(1i64); let mut bb = vec![9i64; 9];
    std::mem::swap(&mut a, &mut bb); println!("{} {}", a.capacity(), bb.capacity());
    let t = std::mem::take(&mut a); println!("{} {}", t.capacity(), a.capacity());
    let mut f = vec![1, 2, 3, 4, 5]; f.retain(|x| x % 2 == 1); println!("{}", f.capacity());
    f.append(&mut vec![1, 2, 3, 4, 5, 6]); println!("{}", f.capacity());
}