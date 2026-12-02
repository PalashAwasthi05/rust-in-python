// error: reference does not live for 'static
fn main() {
    let x = String::from("a");
    let h = std::thread::spawn(|| println!("{x}"));
    h.join().unwrap();
}
