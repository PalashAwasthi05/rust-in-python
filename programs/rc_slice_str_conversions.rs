use std::rc::Rc;
use std::sync::Arc;
fn takes(s: Rc<str>) -> usize { s.len() }
fn main() {
    let s = String::from("abc");
    let r: Rc<str> = s.into();
    println!("{}", takes(r.clone()));
    let v: Rc<[String]> = vec!["a".to_string(), "b".to_string()].into();
    for x in v.iter() { print!("{} ", x); }
    println!();
    let a: Arc<[i32]> = (1..5).collect();
    println!("{:?} {}", a, a[2]);
    let b: Box<[i32]> = vec![4, 5].into_boxed_slice();
    let rb: Rc<[i32]> = Rc::from(b);
    println!("{:?} {}", rb, rb == Rc::from(vec![4, 5]));
    let arr: Rc<[u8]> = Rc::from([1u8, 2, 3]);
    println!("{:?} {}", arr, arr.contains(&2));
    let t: Arc<str> = Arc::from(format!("n{}", 1));
    println!("{} {}", t, t.to_uppercase());
    let m: std::collections::HashMap<Rc<str>, i32> = [(Rc::from("k"), 1)].into_iter().collect();
    println!("{:?}", m.get("k"));
}
