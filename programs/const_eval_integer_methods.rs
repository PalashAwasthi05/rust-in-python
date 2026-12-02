const fn checksum(data: &[u8]) -> u32 {
    let mut h: u32 = 0x811c9dc5; let mut i = 0;
    while i < data.len() { h ^= data[i] as u32; h = h.wrapping_mul(16777619); i += 1; }
    h.rotate_left(5)
}
const H: u32 = checksum(b"hello");
const W: u32 = u32::from_le_bytes([1, 2, 3, 4]);
const C: Option<u8> = 250u8.checked_add(10);
const M: u64 = u64::MAX.count_ones() as u64;
const S: i32 = (-17i32).rem_euclid(5) + i32::abs(-3) + 3i32.pow(2);
fn main() { println!("{:#x} {:#x} {:?} {} {}", H, W, C, M, S); }
