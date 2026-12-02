fn main() {
    let a: [u32; 3] = [1, 256, 0xdeadbeef];
    let bytes: &[u8] = unsafe { std::slice::from_raw_parts(a.as_ptr() as *const u8, a.len() * 4) };
    println!("{:?}", bytes);
    let sum: u32 = bytes.iter().map(|&b| b as u32).sum();
    println!("{}", sum);
}
