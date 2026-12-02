fn split_mut<T>(s: &mut [T], mid: usize) -> (&mut [T], &mut [T]) {
    let len = s.len(); let p = s.as_mut_ptr();
    assert!(mid <= len);
    unsafe { (std::slice::from_raw_parts_mut(p, mid), std::slice::from_raw_parts_mut(p.add(mid), len - mid)) }
}
#[derive(Debug)] struct Cell2 { v: String }
fn main() {
    let mut xs: Vec<Cell2> = ["a", "b", "c"].iter().map(|s| Cell2 { v: s.to_string() }).collect();
    let (l, r) = split_mut(&mut xs, 1);
    l[0].v.push('!'); r[1].v = "z".into();
    std::mem::swap(&mut l[0], &mut r[0]);
    println!("{:?}", xs);
}
