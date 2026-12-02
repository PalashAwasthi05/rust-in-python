// error: which would overflow
struct Grid<const W: usize, const H: usize>;
impl<const W: usize, const H: usize> Grid<W, H> { const fn cells() -> usize { W * H - 10 } }
fn make<const N: usize>() -> [u8; N] { [0; N] }
fn main() { let a = make::<{ Grid::<2, 3>::cells() }>(); println!("{}", a.len()); }
