fn main() {
    let mut s = 4242u64;
    let mut next = || { s ^= s << 13; s ^= s >> 7; s ^= s << 17; s };
    for &n in &[10usize, 17, 40, 100, 500] {
        for &k in &[0usize, 3, 9] {
            let mut v: Vec<(u32, usize)> = (0..n).map(|i| ((next() % 10) as u32, i)).collect();
            let idx = k.min(n - 1);
            let (_, m, _) = v.select_nth_unstable_by_key(idx, |p| p.0);
            let m = *m;
            println!("{:?} {:?}", m, v.iter().map(|p| p.1).collect::<Vec<_>>());
            let mut w: Vec<u32> = (0..n).map(|_| (next() % 50) as u32).collect();
            let last = n - 1;
            w.select_nth_unstable(n / 2);
            println!("{:?}", w);
            w.select_nth_unstable(last);
            let mut z = w.clone();
            z.select_nth_unstable_by(1, |a, b| b.cmp(a));
            println!("{:?}", z);
        }
    }
}