use std::ptr;
#[derive(Debug)] struct S { a: String, b: String }
fn main() {
    let mut s = S { a: "left".into(), b: "right".into() };
    unsafe {
        ptr::swap(&mut s.a, &mut s.b);
        let old = ptr::replace(&mut s.a as *mut String, "new".to_string());
        println!("{} {:?}", old, s);
        let mut x = [1, 2, 3, 4];
        let p = x.as_mut_ptr();
        ptr::swap_nonoverlapping(p, p.add(2), 2);
        println!("{:?}", x);
        let v = ptr::read(&s.b);
        std::mem::forget(v);
    }
}
