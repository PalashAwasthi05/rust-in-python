const fn is_vowel(c: char) -> bool { matches!(c, 'a' | 'e' | 'i' | 'o' | 'u') }
const fn vowels(s: &str) -> usize {
    let b = s.as_bytes(); let mut i = 0; let mut n = 0;
    while i < b.len() { if is_vowel(b[i] as char) { n += 1; } i += 1; }
    n
}
const V: usize = vowels("programming in rust");
const UP: char = 'q'.to_ascii_uppercase();
const D: u32 = match '7'.to_digit(10) { Some(d) => d, None => 0 };
fn main() { let a = [UP; V]; println!("{} {:?} {}", V, a, D); }
