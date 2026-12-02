use std::fs::File;
use std::process::{Command, Stdio};
use std::io::{Read, Write};
fn main() {
    let mut child = Command::new("cat").stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
    let f = File::open("/etc/hostname").unwrap();
    println!("{}", format!("{:?}", f).split(',').next().unwrap());
    child.stdin.take().unwrap().write_all(b"abc").unwrap();
    let mut s = String::new();
    child.stdout.take().unwrap().read_to_string(&mut s).unwrap();
    child.wait().unwrap();
    println!("{}", s);
    let g = File::open("/etc/hostname").unwrap();
    println!("{}", format!("{:?}", g).split(',').next().unwrap());
    let out = Command::new("echo").arg("x").output().unwrap();
    let h = File::open("/etc/hostname").unwrap();
    println!("{} {}", format!("{:?}", h).split(',').next().unwrap(), out.status);
}
