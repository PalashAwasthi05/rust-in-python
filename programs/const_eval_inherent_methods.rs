struct Point { x: i32, y: i32 }
impl Point {
    const fn new(x: i32, y: i32) -> Self { Self { x, y } }
    const fn sum(&self) -> i32 { self.x + self.y }
    const ORIGIN: Point = Point::new(0, 0);
}
const P: Point = Point::new(3, 4);
const S: i32 = P.sum();
const ARR: [u8; P.sum() as usize] = [0; P.sum() as usize];
fn main() {
    println!("{} {} {}", S, ARR.len(), Point::ORIGIN.sum());
}
