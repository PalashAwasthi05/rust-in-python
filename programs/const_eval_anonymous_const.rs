const SIZE: usize = 4;
const _: () = assert!(SIZE > 2, "too small");
struct Ring<const N: usize>;
impl<const N: usize> Ring<N> { const OK: () = assert!(N.is_power_of_two()); fn new() -> Self { let _ = Self::OK; Ring } }
fn main() { let _r = Ring::<SIZE>::new(); println!("ok"); }
