fn main() {
    let mut s = 12345u64;
    let mut next = || { s ^= s << 13; s ^= s >> 7; s ^= s << 17; s };
    for &n in &[5usize, 21, 33, 40, 70, 100, 300, 1000] {
        let mut v: Vec<(u32, u32)> = (0..n).map(|i| ((next() % 7) as u32, i as u32)).collect();
        let mut w = v.clone();
        v.sort_unstable_by_key(|p| p.0);
        println!("{:?}", v.iter().map(|p| p.1).collect::<Vec<_>>());
        w.sort_unstable_by(|a, b| a.0.cmp(&b.0));
        println!("{}", v == w);
        let mut x: Vec<u8> = (0..n).map(|_| (next() % 5) as u8).collect();
        let mut y: Vec<(u8, u16)> = x.iter().enumerate().map(|(i, &b)| (b, i as u16)).collect();
        x.sort_unstable();
        y.sort_unstable_by_key(|p| p.0);
        println!("{:?}", y.iter().map(|p| p.1).collect::<Vec<_>>());
    }
}