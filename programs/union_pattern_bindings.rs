#[derive(Clone, Copy)]
#[repr(C)]
union IntOrFloat { i: i32, f: f32 }
fn main() {
    let mut v = IntOrFloat { i: 7 };
    unsafe {
        match v {
            IntOrFloat { i: 7 } => println!("seven"),
            IntOrFloat { f } => println!("float {}", f),
        }
        let IntOrFloat { i: ref mut r } = v;
        *r += 1;
        println!("{}", v.i);
        match &v { IntOrFloat { i } => println!("ref {}", i) }
    }
}
