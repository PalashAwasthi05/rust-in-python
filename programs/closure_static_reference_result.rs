const GREETING: &str = "hello";
static TABLE: [(&str, i32); 2] = [("a", 1), ("b", 2)];
static NAMES: [&str; 2] = ["x", "y"];
fn lookup(k: &str) -> &'static str { for (n, _) in TABLE.iter() { if *n == k { return n; } } GREETING }
fn main() {
    let mut keys = vec![String::from("b")];
    let f = |i: usize| lookup(&keys[i]);
    let r = f(0);
    keys.clear();
    let g = || TABLE[1].0;
    let s = g();
    let mut idx = vec![0usize, 1];
    let get = |i: usize| NAMES[idx[i]];
    let n = get(1);
    idx.clear();
    let mut text = String::from("hi");
    let size = || if text.len() > 1 { "long" } else { "short" };
    let z = size();
    text.push('!');
    println!("{} {} {} {:?} {:?} {} {}", r, s, n, keys, idx, z, text);
}
