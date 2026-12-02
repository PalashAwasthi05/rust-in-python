#[repr(C)]
struct Header { magic: u32, version: u16, flags: u16 }
fn main() {
    let h = Header { magic: 0xCAFEBABE, version: 3, flags: 0x8001 };
    let p = &h as *const Header as *const u8;
    let bytes = unsafe { std::slice::from_raw_parts(p, std::mem::size_of::<Header>()) };
    println!("{:02x?}", bytes);
    let ver = unsafe { *(p.add(4) as *const u16) };
    println!("{} {}", ver, std::mem::offset_of!(Header, flags));
}
