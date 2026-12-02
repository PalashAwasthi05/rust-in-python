const fn alphabet() -> [char; 26] {
    let mut a = ['a'; 26]; let mut i = 0;
    while i < 26 { a[i] = (b'a' + i as u8) as char; i += 1; }
    a
}
const A: [char; 26] = alphabet();
const fn caesar(c: char, k: u8) -> char { (((c as u8 - b'a' + k) % 26) + b'a') as char }
const Z: char = caesar('x', 5);
fn main() { println!("{:?} {} {}", &A[..5], Z, A.iter().collect::<String>()); }
