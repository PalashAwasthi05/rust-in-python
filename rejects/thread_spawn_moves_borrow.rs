// error: reference does not live for 'static
fn main() {
    let local = String::from("x");
    let r = &local;
    let h = std::thread::spawn(move || println!("{r}"));
    h.join().unwrap();
}
