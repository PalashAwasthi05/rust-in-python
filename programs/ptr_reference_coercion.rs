struct W(*mut i32);
struct R { p: *const i32 }
fn take(p: *const i32) -> i32 { unsafe { *p } }
fn main() {
    let mut x = 5;
    let a: *mut i32 = &mut x;
    let w = W(&mut x);
    let r = R { p: &x };
    unsafe { *a += 1; *w.0 += 1; }
    println!("{} {}", take(&x), unsafe { *r.p });
    let v = [1, 2, 3];
    let q: *const [i32; 3] = &v;
    println!("{}", unsafe { (*q)[1] });
}
