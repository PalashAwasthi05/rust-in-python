const fn upper_table() -> [u8; 256] {
    let mut t = [0u8; 256]; let mut i = 0;
    while i < 256 { let b = i as u8; t[i] = b.to_ascii_uppercase(); i += 1; }
    t
}
static UPPER: [u8; 256] = upper_table();
fn shout(s: &str) -> String { s.bytes().map(|b| UPPER[b as usize] as char).collect() }
fn main() { println!("{}", shout("hello, const world 42")); }
