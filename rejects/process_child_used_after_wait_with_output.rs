// error: moved
use std::process::Command;
fn main() {
    let child = Command::new("true").spawn().unwrap();
    let out = child.wait_with_output().unwrap();
    let again = child.wait();
}
