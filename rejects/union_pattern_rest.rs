// error: cannot be used in union patterns
union U { a: u32, b: f32 }
fn main() {
    let u = U { a: 1 };
    unsafe { let U { a, .. } = u; println!("{}", a); }
}
