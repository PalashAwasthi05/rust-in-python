use std::ptr;

struct Point {
    x: i32,
    y: i32,
}

fn main() {
    let mut x = 10;
    let p = &x as *const i32;
    let q = &mut x as *mut i32;
    unsafe {
        *q += 5;
        println!("{}", *p);
    }
    let r = ptr::addr_of!(x);
    let s = &raw const x;
    let t = &raw mut x;
    unsafe {
        *t = 42;
        println!("{} {}", *r, *s);
    }
    let arr = [1, 2, 3, 4, 5];
    let base = arr.as_ptr();
    unsafe {
        for i in 0..arr.len() {
            print!("{} ", *base.add(i));
        }
        println!();
        let end = base.add(4);
        println!("{} {}", *end.sub(1), *end.offset(-2));
        println!("{}", end.offset_from(base));
    }
    let mut v = vec![10, 20, 30];
    let mp = v.as_mut_ptr();
    unsafe {
        *mp.add(1) = 99;
        ptr::write(mp.add(2), 77);
        println!("{}", ptr::read(mp));
        ptr::swap(mp, mp.add(2));
    }
    println!("{:?}", v);
    let null: *const i32 = ptr::null();
    let null_mut: *mut i32 = ptr::null_mut();
    println!("{} {} {}", null.is_null(), null_mut.is_null(), p.is_null());
    let slice = unsafe { std::slice::from_raw_parts(base.add(1), 3) };
    println!("{:?}", slice);
    let mut dst = [0; 5];
    unsafe {
        ptr::copy_nonoverlapping(base, dst.as_mut_ptr(), 3);
        ptr::copy(dst.as_ptr(), dst.as_mut_ptr().add(2), 3);
    }
    println!("{:?}", dst);
    let b = Box::new(Point { x: 1, y: 2 });
    let raw = Box::into_raw(b);
    unsafe {
        (*raw).x += 10;
        println!("{} {}", (*raw).x, (*raw).y);
        let back = Box::from_raw(raw);
        println!("{}", back.x + back.y);
    }
    let shown = format!("{:p}", p);
    println!("{}", shown.starts_with("0x"));
    let debug = format!("{:?}", p);
    println!("{}", debug == shown);
    println!("{}", p == &x as *const i32);
    let m = &mut x as *mut i32 as *const i32;
    println!("{}", unsafe { *m });
    if let Some(value) = unsafe { p.as_ref() } {
        println!("as_ref {}", value);
    }
    println!("{}", unsafe { null.as_ref() }.is_none());
    let w = arr.as_ptr().wrapping_add(2);
    println!("{}", unsafe { w.read() });
    let addr_gap = (base.wrapping_add(3) as usize) - (base as usize);
    println!("{}", addr_gap);
}
