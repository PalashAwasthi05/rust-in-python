#[derive(Clone, Copy, Debug)]
#[repr(u8)]
enum Color { Red = 1, Green = 4, Blue }
const fn idx(c: Color) -> usize { c as usize }
const NAMES: [&str; 6] = ["?", "red", "?", "?", "green", "blue"];
const LAST: usize = idx(Color::Blue);
static LOOKUP: [Color; 3] = [Color::Red, Color::Green, Color::Blue];
fn main() {
    let a = [0u8; LAST];
    for c in LOOKUP { println!("{:?} {} {}", c, idx(c), NAMES[idx(c)]); }
    println!("{} {}", a.len(), NAMES[LAST].len());
}
