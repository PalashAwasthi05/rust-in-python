#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Level { Low = 1, Mid = 5, High = 10 }
impl Level {
    const fn weight(self) -> u32 { self as u32 * 2 }
    const fn next(self) -> Option<Level> {
        match self { Level::Low => Some(Level::Mid), Level::Mid => Some(Level::High), Level::High => None }
    }
}
const W: [u32; 3] = [Level::Low.weight(), Level::Mid.weight(), Level::High.weight()];
const N: Option<Level> = Level::Low.next();
const LEN: usize = match Level::Mid.next() { Some(l) => l.weight() as usize, None => 0 };
fn main() {
    let a = [0u8; LEN];
    println!("{:?} {:?} {}", W, N, a.len());
}
