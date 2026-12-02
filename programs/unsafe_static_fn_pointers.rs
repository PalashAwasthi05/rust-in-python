fn double(x: i32) -> i32 { x * 2 }
fn neg(x: i32) -> i32 { -x }
static OPS: [fn(i32) -> i32; 2] = [double, neg];
extern "C" fn add_c(a: i32, b: i32) -> i32 { a + b }
fn main() {
    println!("{:?}", OPS.iter().map(|f| f(5)).collect::<Vec<_>>());
    let f: extern "C" fn(i32, i32) -> i32 = add_c;
    println!("{}", f(2, 3));
}
