const fn count_byte(s: &str, b: u8) -> usize {
    let bytes = s.as_bytes();
    let mut i = 0; let mut n = 0;
    while i < bytes.len() { if bytes[i] == b { n += 1; } i += 1; }
    n
}
const COMMAS: usize = count_byte("a,b,c,d", b',');
const LEN: usize = "hello".len();
const fn first_last(xs: &[u8]) -> (u8, u8) {
    match xs {
        [a, .., b] => (*a, *b),
        [a] => (*a, *a),
        [] => (0, 0),
    }
}
const FL: (u8, u8) = first_last(b"xyz");
fn main() {
    let arr = [1u8; COMMAS];
    println!("{} {} {:?} {}", COMMAS, LEN, FL, arr.len());
}
