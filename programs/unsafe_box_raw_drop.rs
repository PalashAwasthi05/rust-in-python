struct Loud(&'static str);
impl Drop for Loud { fn drop(&mut self) { println!("drop {}", self.0); } }
fn main() {
    let raw = Box::into_raw(Box::new(Loud("a")));
    let raw2 = Box::into_raw(Box::new(Loud("b")));
    unsafe {
        println!("{}", (*raw).0);
        std::ptr::drop_in_place(raw2);
        drop(Box::from_raw(raw));
    }
    println!("end");
}
