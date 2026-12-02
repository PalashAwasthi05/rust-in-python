use std::env::consts;
fn main() {
    println!("{} {} {} [{}] {} {} [{}]", consts::OS, consts::ARCH == std::env::consts::ARCH, consts::FAMILY, consts::EXE_SUFFIX, consts::DLL_EXTENSION, consts::DLL_PREFIX, consts::EXE_EXTENSION);
    println!("{}", consts::DLL_SUFFIX);
    println!("{}", cfg!(unix));
    println!("{}", cfg!(target_os = "linux"));
}
