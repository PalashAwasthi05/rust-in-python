// error: reference does not live for 'static
fn main() {
    let v = vec![1, 2, 3];
    let first = &v[0];
    let h = std::thread::Builder::new().spawn(move || *first + 1).unwrap();
    println!("{}", h.join().unwrap());
}
