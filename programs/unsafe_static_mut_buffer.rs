use std::ptr::{addr_of, addr_of_mut};
static mut BUF: [u8; 8] = [0; 8];
static mut LEN: usize = 0;
fn push(b: u8) { unsafe { let p = addr_of_mut!(BUF) as *mut u8; *p.add(LEN) = b; LEN += 1; } }
fn main() {
    for b in b"hey" { push(*b); }
    unsafe {
        let s = std::slice::from_raw_parts(addr_of!(BUF) as *const u8, LEN);
        println!("{:?} {}", s, std::str::from_utf8(s).unwrap());
    }
}
