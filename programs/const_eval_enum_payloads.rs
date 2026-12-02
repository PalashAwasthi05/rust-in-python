#[derive(Debug, Clone, Copy)]
enum Shape { Circle(u32), Rect { w: u32, h: u32 }, Empty }
const fn area(s: Shape) -> u32 {
    match s {
        Shape::Circle(r) => 3 * r * r,
        Shape::Rect { w, h } => w * h,
        Shape::Empty => 0,
    }
}
const SHAPES: [Shape; 3] = [Shape::Circle(2), Shape::Rect { w: 3, h: 4 }, Shape::Empty];
const fn total() -> u32 {
    let mut i = 0;
    let mut t = 0;
    while i < SHAPES.len() { t += area(SHAPES[i]); i += 1; }
    t
}
const T: usize = total() as usize;
static BUF: [u8; T] = [7; T];
fn main() { println!("{} {}", T, BUF.len()); }
