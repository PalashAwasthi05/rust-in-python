use std::fs::{self, File};
use std::io::Write;
use std::os::unix::io::AsRawFd;
fn main() {
    let dir = std::env::temp_dir().join("probe_file_debug");
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let p = dir.join("x.txt");
    let mut f = File::create(&p).unwrap();
    f.write_all(b"hi").unwrap();
    let dbg = format!("{:?}", f);
    println!("{}", dbg.replace(dir.to_str().unwrap(), "DIR"));
    let g = File::open(&p).unwrap();
    println!("{}", format!("{:?}", g).replace(dir.to_str().unwrap(), "DIR"));
    println!("{} {}", f.as_raw_fd(), g.as_raw_fd());
    drop(f);
    let h = File::open(&p).unwrap();
    println!("{}", h.as_raw_fd());
    let c = h.try_clone().unwrap();
    println!("{}", c.as_raw_fd());
    fs::remove_dir_all(&dir).unwrap();
}
