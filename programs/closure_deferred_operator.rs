fn main() {
    let f = |a, b| a + b;
    let s = f(String::from("ab"), "cd");
    println!("{} {}", s, s.len());
    let g = |a, b| a * b;
    println!("{}", g(2.5, 2.0));
    let h = |x, y| x - y;
    let n: u8 = h(9u8, 4);
    println!("{}", n);
    let k = |a, b| a + b;
    println!("{}", k(1, 2) * 3);
    let join = |a, b| a + b;
    let mut acc = String::new();
    for w in ["x", "y", "z"] { acc = join(acc, w); }
    println!("{}", acc);
    let m = |a, b| a % b;
    let r: u64 = m(10u64, 3);
    println!("{}", r);
    let neg = |a, b| a - b;
    println!("{:.1}", neg(1.5f32, 0.25));
}
