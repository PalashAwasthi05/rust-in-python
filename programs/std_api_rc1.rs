fn main() {
use std::rc::{Rc, Weak};
use std::sync::{Arc, Mutex, RwLock};
use std::cell::{Cell, RefCell, OnceCell};
let a = Rc::new(5);
let b = Rc::clone(&a);
println!("{} {} {}", Rc::strong_count(&a), Rc::ptr_eq(&a, &b), Rc::weak_count(&a));
println!("{:?}", Rc::try_unwrap(a));
println!("{:?}", Rc::try_unwrap(b));
let mut c = Rc::new(String::from("x"));
Rc::get_mut(&mut c).unwrap().push('y');
let c2 = c.clone();
println!("{:?} {}", Rc::get_mut(&mut c), c2);
Rc::make_mut(&mut c).push('z');
println!("{} {}", c, c2);
println!("{}", Rc::unwrap_or_clone(c2));
println!("{:?}", Rc::into_inner(c));
let wn: Weak<i32> = Weak::new();
println!("{:?} {}", wn.upgrade(), wn.strong_count());
let ar = Arc::new(Mutex::new(1));
*ar.lock().unwrap() += 1;
println!("{:?}", ar);
let m = Arc::try_unwrap(ar).unwrap().into_inner().unwrap();
println!("{m}");
let mut mx = Mutex::new(vec![1]);
mx.get_mut().unwrap().push(2);
println!("{:?} {:?}", mx.try_lock().map(|g| g.len()).ok(), mx);
let rw = RwLock::new(3);
{ let r1 = rw.read().unwrap(); let r2 = rw.read().unwrap(); println!("{}", *r1 + *r2); }
*rw.write().unwrap() = 9;
println!("{:?}", rw); println!("{}", rw.into_inner().unwrap());
let cell = Cell::new(5);
println!("{} {} {}", cell.replace(6), cell.get(), cell.take());
let c2 = Cell::new(1);
cell.swap(&c2);
println!("{} {} {:?}", cell.get(), c2.into_inner(), cell);
cell.set(10); cell.update(|x| x * 2);
println!("{}", cell.get());
let rc = RefCell::new(vec![1, 2, 3]);
{
    let b1 = rc.borrow();
    println!("{:?} {:?}", rc.try_borrow_mut().is_err(), rc.try_borrow().is_ok());
    let first = std::cell::Ref::map(b1, |v| &v[0]);
    println!("{}", *first);
}
{
    let bm = rc.borrow_mut();
    let mut tail = std::cell::RefMut::map(bm, |v| &mut v[1..]);
    tail[0] = 20;
}
println!("{:?}", rc);
let fm = std::cell::Ref::filter_map(rc.borrow(), |v| v.get(5));
println!("{:?}", fm.is_err());
drop(fm);
{ let _g = rc.borrow_mut(); println!("{:?}", rc); }
println!("{:?} {:?}", rc.replace(vec![0]), rc.take());
rc.replace_with(|v| { v.push(4); v.clone() });
println!("{:?}", rc.into_inner());
let oc: OnceCell<String> = OnceCell::new();
println!("{:?}", oc.get());
println!("{}", oc.get_or_init(|| "init".into()));
println!("{:?} {:?}", oc.set("again".into()), oc);
let mut oc2 = OnceCell::new();
oc2.set(1).unwrap();
*oc2.get_mut().unwrap() += 1;
println!("{:?} {:?}", oc2.take(), oc2.into_inner());
let lazy = std::cell::LazyCell::new(|| { println!("computing"); 42 });
println!("{} {}", *lazy, *lazy);
let ol = std::sync::OnceLock::new();
ol.set(3).unwrap();
println!("{:?}", ol.get());
let sl = std::sync::LazyLock::new(|| 5);
println!("{}", *sl);
}
