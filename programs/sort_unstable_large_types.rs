#[derive(Debug, Clone)]
struct Big { k: u8, id: usize, pad: [u64; 14] }
fn main() {
    let mut s = 999u64;
    let mut next = || { s ^= s << 13; s ^= s >> 7; s ^= s << 17; s };
    for &n in &[25usize, 50, 200] {
        let mut v: Vec<Big> = (0..n).map(|i| Big { k: (next() % 4) as u8, id: i, pad: [0; 14] }).collect();
        v.sort_unstable_by_key(|b| b.k);
        println!("{:?}", v.iter().map(|b| b.id).collect::<Vec<_>>());
        let mut v: Vec<(String, usize)> = (0..n).map(|i| (format!("{}", next() % 6), i)).collect();
        v.sort_unstable_by(|a, b| a.0.cmp(&b.0));
        println!("{:?}", v.iter().map(|b| b.1).collect::<Vec<_>>());
        let mut v: Vec<(i64, usize)> = (0..n).map(|i| ((next() % 9) as i64, i)).collect();
        v.sort_by_key(|p| p.0);
        println!("{:?}", v.iter().map(|b| b.1).collect::<Vec<_>>());
    }
}