struct Grid;
impl Grid {
    const W: usize = 4;
    const H: usize = 3;
    const fn cells() -> usize { Self::W * Self::H }
}
fn zeros<const N: usize>() -> [i32; N] { [0; N] }
fn main() {
    let z = zeros::<{ Grid::cells() }>();
    let t: [u8; Grid::cells()] = [1; Grid::cells()];
    println!("{} {}", z.len(), t.iter().map(|&x| x as usize).sum::<usize>());
}
