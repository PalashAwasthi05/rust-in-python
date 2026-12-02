use std::ffi::{OsStr, OsString};
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::os::unix::process::{CommandExt, ExitStatusExt};
use std::process::{Command, ExitStatus};
fn main() {
    let s = OsStr::new("héllo");
    println!("{:?}", s.as_bytes());
    let t = OsStr::from_bytes(b"abc");
    println!("{:?}", t);
    let o = OsString::from_vec(vec![104, 105]);
    println!("{:?} {:?}", o, o.clone().into_vec());
    let st = ExitStatus::from_raw(9);
    println!("{:?} {:?} {}", st.signal(), st.code(), st);
    let st = ExitStatus::from_raw(3 << 8);
    println!("{:?} {:?} {} {}", st.signal(), st.code(), st, st.into_raw());
    println!("{:?}", ExitStatus::from_raw(0x8b).core_dumped());
    let out = Command::new("sh").arg0("custom").arg("-c").arg("echo $0").output().unwrap();
    println!("{}", String::from_utf8_lossy(&out.stdout).trim());
    let st = Command::new("sh").arg("-c").arg("kill -TERM $$").status().unwrap();
    println!("{:?} {:?} {}", st.signal(), st.code(), st);
}
