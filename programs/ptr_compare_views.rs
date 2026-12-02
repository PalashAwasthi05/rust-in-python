fn main() {
    let a = [1u32, 2, 3, 4];
    let p = a.as_ptr();
    let q = unsafe { p.add(3) };
    println!("{} {}", p < q, unsafe { q.offset_from(p) });
    let b = p as *const u8;
    let c = unsafe { b.add(8) } as *const u32;
    println!("{} {}", c == unsafe { p.add(2) }, unsafe { *c });
    println!("{}", unsafe { (q as *const u8).offset_from(b) });
}
