use std::os::unix::process::CommandExt;
use std::process::{Command, Stdio};
use std::io;
fn main() {
    let out = unsafe {
        Command::new("sh").arg("-c").arg("echo child; cat pre_exec_marker.txt")
            .pre_exec(|| { std::fs::write("pre_exec_marker.txt", "written in child
")?; Ok(()) })
            .output().unwrap()
    };
    print!("{}", String::from_utf8_lossy(&out.stdout));
    let err = unsafe {
        Command::new("true").pre_exec(|| Err(io::Error::from_raw_os_error(13))).spawn()
    };
    match err { Ok(_) => println!("spawned"), Err(e) => println!("err {:?} {:?}", e.kind(), e.raw_os_error()) }
    let err2 = unsafe {
        Command::new("true").stdout(Stdio::null()).pre_exec(|| Err(io::Error::new(io::ErrorKind::Other, "nope"))).status()
    };
    println!("{:?}", err2.map_err(|e| e.raw_os_error()));
    let mut count = 0;
    let st = unsafe { Command::new("true").pre_exec(move || { count += 1; Ok(()) }).status().unwrap() };
    println!("{}", st.success());
    std::fs::remove_file("pre_exec_marker.txt").unwrap();
}
