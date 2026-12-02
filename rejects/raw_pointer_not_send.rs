// error: cannot be sent between threads safely|Send
fn main() {
    let mut x = 5;
    let p = &mut x as *mut i32;
    let handle = std::thread::spawn(move || unsafe { *p += 1 });
    handle.join().unwrap();
}
