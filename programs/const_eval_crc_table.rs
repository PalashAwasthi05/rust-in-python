const fn make_table() -> [u32; 256] {
    let mut table = [0u32; 256];
    let mut i = 0;
    while i < 256 {
        let mut c = i as u32;
        let mut k = 0;
        while k < 8 {
            c = if c & 1 != 0 { 0xEDB88320 ^ (c >> 1) } else { c >> 1 };
            k += 1;
        }
        table[i] = c;
        i += 1;
    }
    table
}
static CRC_TABLE: [u32; 256] = make_table();
fn crc32(data: &[u8]) -> u32 {
    let mut crc = !0u32;
    for &b in data { crc = CRC_TABLE[((crc ^ b as u32) & 0xff) as usize] ^ (crc >> 8); }
    !crc
}
fn main() {
    println!("{:08x}", crc32(b"The quick brown fox jumps over the lazy dog"));
    println!("{:08x}", CRC_TABLE[255]);
}
