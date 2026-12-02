use std::rc::Rc;
use std::sync::Arc;
fn main() {
    let a: Rc<str> = Rc::from("hello");
    let b: Rc<str> = Rc::from(String::from("world"));
    let c: Rc<[i32]> = Rc::from(vec![1, 2, 3]);
    let d: Arc<str> = Arc::from("x");
    let e: Arc<[u8]> = Arc::from(&[1u8, 2][..]);
    let f: Rc<str> = "abc".into();
    let g: Rc<str> = Rc::from(Box::<str>::from("boxed"));
    let h: Rc<i32> = Rc::from(Box::new(5));
    println!("{} {} {:?} {} {:?} {} {} {}", a, b, c, d, e, f, g, h);
    println!("{} {}", a.len(), c.len());
    let a2 = a.clone();
    println!("{}", Rc::strong_count(&a2));
    let v: Vec<i32> = c.iter().map(|x| x * 2).collect();
    println!("{:?} {}", v, &a[..]);
}
