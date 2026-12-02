use std::collections::*;
fn main() {
    let mut m: HashMap<i32, i32> = (0..8).map(|i| (i, i * i)).collect();
    let mut ev: Vec<(i32, i32)> = m.extract_if(|k, v| { *v += 1; k % 2 == 0 }).collect();
    ev.sort();
    let mut rest: Vec<_> = m.into_iter().collect(); rest.sort();
    println!("{:?} {:?}", ev, rest);
    let mut s: HashSet<i32> = (0..6).collect();
    let mut e: Vec<i32> = s.extract_if(|x| *x > 3).collect(); e.sort();
    let mut r: Vec<_> = s.into_iter().collect(); r.sort();
    println!("{:?} {:?}", e, r);
    let mut b: BTreeMap<i32, String> = (0..6).map(|i| (i, i.to_string())).collect();
    for (k, v) in b.range_mut(2..4) { v.push('!'); let _ = k; }
    println!("{:?}", b);
    let x: Vec<_> = b.extract_if(.., |k, _| *k % 2 == 1).collect();
    println!("{:?} {:?}", x, b);
    let mut bs: BTreeSet<i32> = (0..10).collect();
    let y: Vec<_> = bs.extract_if(3..8, |v| v % 3 == 0).collect();
    println!("{:?} {:?}", y, bs);
}
