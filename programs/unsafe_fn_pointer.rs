unsafe fn get(p: *const i32, i: usize) -> i32 { unsafe { *p.add(i) } }
fn apply(f: unsafe fn(*const i32, usize) -> i32, xs: &[i32]) -> i32 {
    let mut s = 0;
    for i in 0..xs.len() { s += unsafe { f(xs.as_ptr(), i) }; }
    s
}
fn main() { println!("{}", apply(get, &[4, 5, 6])); }
