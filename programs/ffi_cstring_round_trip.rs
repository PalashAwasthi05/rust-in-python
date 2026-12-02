use std::ffi::{CStr, CString, OsStr, OsString};

fn main() {
    let owned = CString::new("round trip").unwrap();
    println!("{:?}", owned);
    println!("{:?}", owned.as_bytes());
    println!("{}", owned.as_bytes_with_nul().len());
    let borrowed: &CStr = owned.as_c_str();
    println!("{}", borrowed.to_str().unwrap());
    let raw = owned.into_raw();
    let back = unsafe { CString::from_raw(raw) };
    println!("{}", back.into_string().unwrap());
    let err = CString::new("bad\0byte").unwrap_err();
    println!("{}", err.nul_position());
    println!("{}", err);
    let literal = c"literal";
    println!("{:?} {}", literal, literal.to_bytes().len());
    let from = CStr::from_bytes_with_nul(b"bytes\0").unwrap();
    println!("{}", from.to_string_lossy());
    println!("{}", CStr::from_bytes_with_nul(b"no nul").is_err());
    let ptr = literal.as_ptr();
    let again = unsafe { CStr::from_ptr(ptr) };
    println!("{}", again.to_str().unwrap());
    let os = OsString::from("os text");
    let os_ref: &OsStr = os.as_os_str();
    println!("{:?} {:?}", os, os_ref.to_str());
    println!("{} {}", os_ref.len(), os.to_string_lossy());
    let x: std::ffi::c_int = -3;
    let y: std::os::raw::c_char = 65;
    let z: core::ffi::c_long = 9;
    println!("{} {} {}", x, y, z);
}
