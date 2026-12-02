// error: no method 'as_raw_fd'
fn main() {
    let f = std::fs::File::open("/etc/hostname").unwrap();
    println!("{}", f.as_raw_fd());
}
