use std::rc::Rc;

trait Describe { fn describe(&self) -> String; }
impl Describe for i32 { fn describe(&self) -> String { format!("i32 {}", self) } }
impl Describe for &i32 { fn describe(&self) -> String { format!("&i32 {}", self) } }

trait Convert<T> { fn convert(&self) -> T; }
struct Number(i32);
impl Convert<String> for Number { fn convert(&self) -> String { format!("n{}", self.0) } }
impl Convert<f64> for Number { fn convert(&self) -> f64 { self.0 as f64 / 2.0 } }
impl Convert<bool> for Number { fn convert(&self) -> bool { self.0 != 0 } }

#[derive(Debug, Clone, Copy, PartialEq)]
enum Dir { North, East(u8), South { steps: u8 } }
impl Dir {
    const ALL: [Dir; 2] = [Self::North, Self::East(1)];
    const FIRST: Dir = Self::North;
    fn turn(self) -> Self {
        match self {
            Self::North => Self::East(1),
            Self::East(n) => Self::South { steps: n + 1 },
            Self::South { .. } => Self::North,
        }
    }
}

trait Base { fn id(&self) -> u32; }
trait Derived: Base { fn twice(&self) -> u32 { self.id() * 2 } }
struct Thing;
impl Base for Thing { fn id(&self) -> u32 { 7 } }
impl Derived for Thing {}

struct Grid<const W: usize, const H: usize>;
impl<const W: usize, const H: usize> Grid<W, H> { const CELLS: usize = W * H; }

struct Buffer<T = u8, const N: usize = 3>([T; N]);

fn first_word(f: &dyn for<'a> Fn(&'a str) -> Option<&'a str>) -> String { f("hello world").unwrap_or("").to_string() }

fn main() {
    let x = 5;
    let r = &x;
    let rr = &r;
    println!("{} | {} | {}", x.describe(), r.describe(), rr.describe());

    let n = Number(3);
    let s: String = n.convert();
    let f: f64 = n.convert();
    println!("{} {} {} {}", s, f, Convert::<bool>::convert(&n), <Number as Convert<String>>::convert(&n));
    println!("{:?} {} {}", Some(1u8).map(<u8 as Into<u32>>::into), <u8 as Into<u64>>::into(4), <i64 as From<i32>>::from(9));
    println!("{} {} {}", <str>::len("abc"), <str>::to_uppercase("ab"), <[i32]>::len(&[1, 2]));

    println!("{:?} {:?} {:?}", Dir::ALL, Dir::FIRST, Dir::FIRST.turn().turn());

    let derived: Box<dyn Derived> = Box::new(Thing);
    println!("{}", derived.twice());
    let base: Box<dyn Base> = derived;
    let shared: Rc<dyn Derived> = Rc::new(Thing);
    let shared_base: Rc<dyn Base> = shared;
    println!("{} {}", base.id(), shared_base.id());

    let mut range = 1..10;
    let by_ref: &mut dyn Iterator<Item = i32> = &mut range;
    let head: i32 = by_ref.take(2).sum();
    println!("{head} {:?}", range.next());
    let mut chars = "abcdef".chars();
    let start: String = (&mut chars).take(3).collect();
    let rest_ref = &mut chars;
    let rest: String = rest_ref.collect();
    println!("{start} {rest}");

    let cells = [0u8; Grid::<2, 2>::CELLS];
    let typed: [u8; Grid::<1, 3>::CELLS] = [1; 3];
    println!("{} {:?}", cells.len(), typed);
    let small: Buffer = Buffer([1, 2, 3]);
    let wide: Buffer<char, 2> = Buffer(['a', 'b']);
    println!("{:?} {:?}", small.0, wide.0);

    println!("{}", first_word(&|s| s.split(' ').next()));
}
