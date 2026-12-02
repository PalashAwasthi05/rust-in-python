fn sum_words(bytes: &[u8]) -> u32 {
    let words = unsafe { std::slice::from_raw_parts(bytes.as_ptr() as *const u16, bytes.len() / 2) };
    words.iter().map(|&w| w as u32).sum()
}
fn main() {
    let data = [1u8, 0, 2, 0, 0, 1, 255, 255];
    println!("{}", sum_words(&data));
    let v: Vec<u8> = vec![0x78, 0x56, 0x34, 0x12];
    let w = unsafe { *(v.as_ptr() as *const u32) };
    println!("{:#x}", w);
}
