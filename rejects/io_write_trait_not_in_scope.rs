// error: write_fmt
use std::fs::File;
fn main() {
    let mut f = File::create("/tmp/x_rip").unwrap();
    writeln!(f, "hi").unwrap();
}
