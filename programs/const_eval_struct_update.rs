#[derive(Debug, Clone, Copy)]
struct Cfg { width: usize, height: usize, depth: u8 }
const BASE: Cfg = Cfg { width: 4, height: 3, depth: 8 };
const WIDE: Cfg = Cfg { width: 10, ..BASE };
impl Cfg { const fn area(&self) -> usize { self.width * self.height } }
fn main() { let grid = [[0u8; WIDE.width]; BASE.height]; println!("{:?} {} {}", WIDE, grid.len() * grid[0].len(), WIDE.area()); }
