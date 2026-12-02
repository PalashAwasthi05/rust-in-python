use std::collections::{BTreeMap, HashMap};
use std::num::{NonZero, NonZeroI16, NonZeroI32, NonZeroU32, NonZeroU64, NonZeroU8, NonZeroUsize};

struct Wrapper<T> { value: T }
impl<T: Default> Wrapper<T> {
    const TAG: &'static str = "w";
    fn new() -> Self { Wrapper { value: T::default() } }
}
impl Wrapper<i32> {
    const SEVEN: i32 = 7;
    fn seven() -> Self { Wrapper { value: 7 } }
}
type IntWrapper = Wrapper<i32>;
type TextWrapper = Wrapper<String>;

#[derive(Debug)]
enum Shape<T> { Circle(T), Square { side: T }, Empty }
impl<T: Copy> Shape<T> {
    const NONE: Option<T> = None;
    fn side(&self) -> Option<T> { match self { Shape::Square { side } => Some(*side), _ => None } }
}
type FloatShape = Shape<f32>;

type Parsed<T> = Result<T, std::num::ParseIntError>;
fn parse(text: &str) -> Parsed<u8> { text.parse::<u8>() }

type Grid<T> = Vec<Vec<T>>;
type Counter<K> = HashMap<K, usize>;
type Inventory = BTreeMap<String, u32>;
type Bytes = Vec<u8>;

struct Point<T> { x: T }
impl<T: std::fmt::Display> Point<T> {
    fn new(x: T) -> Self { Point { x } }
    fn show(&self) -> String { format!("({})", self.x) }
}
type BytePoint = Point<u8>;
type AnyPoint<T> = Point<T>;

trait Total { fn total(&self) -> u32; }
impl Total for Inventory {
    fn total(&self) -> u32 { self.values().sum() }
}

fn main() {
    let a = IntWrapper::new();
    let b = TextWrapper::new();
    let c = IntWrapper::seven();
    println!("{} {:?} {} {} {}", a.value, b.value, c.value, IntWrapper::SEVEN, IntWrapper::TAG);
    println!("{}", IntWrapper { value: 3 }.value);

    let shapes = [FloatShape::Circle(1.5), FloatShape::Square { side: 2.0 }, FloatShape::Empty];
    println!("{:?} {:?} {:?}", shapes, shapes[1].side(), FloatShape::NONE);
    if let FloatShape::Square { side } = shapes[1] {
        println!("{side}");
    }
    println!("{:?} {:?} {}", parse("7"), parse("x").is_err(), Parsed::<i8>::Ok(1).is_ok());

    let mut grid: Grid<char> = Grid::new();
    grid.push(vec!['a']);
    let mut counter = Counter::<&str>::new();
    *counter.entry("k").or_insert(0) += 2;
    println!("{:?} {:?} {}", grid, counter, Grid::<u8>::with_capacity(2).len());
    println!("{} {} {}", BytePoint::new(3).show(), AnyPoint::new("s").show(), AnyPoint::<i64>::new(-1).show());
    let mut inventory = Inventory::new();
    inventory.insert("a".into(), 3);
    inventory.insert("b".into(), 4);
    println!("{} {:?} {}", inventory.total(), inventory, Inventory::default().is_empty());
    println!("{:?}", Bytes::from([1, 2, 3]));

    println!("{} {}", NonZeroU8::MAX, NonZeroU8::MIN);
    println!("{} {}", NonZeroU32::MAX, NonZeroU32::BITS);
    println!("{} {} {} {}", NonZeroI16::MIN, NonZeroI32::MIN, NonZeroI32::MAX, NonZeroI32::BITS);
    println!("{} {}", NonZero::<u16>::MAX, NonZero::<u8>::MIN.get() + 1);
    println!("{} {:?}", NonZeroUsize::MIN, NonZeroU64::MAX.checked_add(1));
    let negative: NonZero<i8> = NonZero::new(-3).unwrap();
    println!("{}", negative.abs());
}
