use std::marker::PhantomData;
use std::ops::Add;
use std::fmt::Debug;

#[derive(Debug, Clone, Copy)]
enum Inch {}
#[derive(Debug, Clone, Copy)]
enum Mm {}

#[derive(Debug, Clone, Copy)]
struct Length<Unit>(f64, PhantomData<Unit>);

impl<Unit> Add for Length<Unit> {
    type Output = Length<Unit>;
    fn add(self, rhs: Length<Unit>) -> Length<Unit> {
        Length(self.0 + rhs.0, PhantomData)
    }
}

#[derive(PartialEq, Debug)]
struct PhantomTuple<A, B>(A, PhantomData<B>);

struct Container(i32, i32);

trait Contains {
    type A;
    type B;
    fn contains(&self, _: &Self::A, _: &Self::B) -> bool;
    fn first(&self) -> i32;
    fn last(&self) -> i32;
}

impl Contains for Container {
    type A = i32;
    type B = i32;
    fn contains(&self, number_1: &i32, number_2: &i32) -> bool {
        (&self.0 == number_1) && (&self.1 == number_2)
    }
    fn first(&self) -> i32 {
        self.0
    }
    fn last(&self) -> i32 {
        self.1
    }
}

fn difference<C: Contains>(container: &C) -> i32 {
    container.last() - container.first()
}

struct Years(i64);
struct Days(i64);

impl Years {
    pub fn to_days(&self) -> Days {
        Days(self.0 * 365)
    }
}

impl Days {
    pub fn to_years(&self) -> Years {
        Years(self.0 / 365)
    }
}

fn is_adult(age: &Years) -> bool {
    age.0 >= 18
}

trait HasArea {
    fn area(&self) -> f64;
}

#[derive(Debug)]
struct Rectangle {
    length: f64,
    height: f64,
}

impl HasArea for Rectangle {
    fn area(&self) -> f64 {
        self.length * self.height
    }
}

fn print_debug<T: Debug>(t: &T) {
    println!("{:?}", t);
}

fn area<T: HasArea>(t: &T) -> f64 {
    t.area()
}

struct Cardinal;
struct BlueJay;
struct Turkey;

trait Red {}
trait Blue {}

impl Red for Cardinal {}
impl Blue for BlueJay {}

fn red<T: Red>(_: &T) -> &'static str {
    "red"
}
fn blue<T: Blue>(_: &T) -> &'static str {
    "blue"
}

trait PrintInOption {
    fn print_in_option(self);
}

impl<T> PrintInOption for T
where
    Option<T>: Debug,
{
    fn print_in_option(self) {
        println!("{:?}", Some(self));
    }
}

struct Stack<T, const N: usize> {
    items: [Option<T>; N],
    top: usize,
}

impl<T: Copy + Debug, const N: usize> Stack<T, N> {
    fn new() -> Self {
        Stack { items: [None; N], top: 0 }
    }
    fn push(&mut self, v: T) -> Result<(), T> {
        if self.top == N {
            return Err(v);
        }
        self.items[self.top] = Some(v);
        self.top += 1;
        Ok(())
    }
    fn capacity(&self) -> usize {
        N
    }
}

fn main() {
    let one_foot: Length<Inch> = Length(12.0, PhantomData);
    let one_meter: Length<Mm> = Length(1000.0, PhantomData);
    let two_feet = one_foot + one_foot;
    let two_meters = one_meter + one_meter;
    println!("one foot + one_foot = {:?} in", two_feet.0);
    println!("one meter + one_meter = {:?} mm", two_meters.0);
    let _tuple1: PhantomTuple<char, f32> = PhantomTuple('Q', PhantomData);
    println!("{:?}", PhantomTuple::<u8, String>(7, PhantomData) == PhantomTuple(7, PhantomData));
    let container = Container(3, 10);
    println!("Does container contain {} and {}: {}", 3, 10, container.contains(&3, &10));
    println!("First number: {}", container.first());
    println!("Last number: {}", container.last());
    println!("The difference is: {}", difference(&container));
    let age = Years(25);
    let age_days = age.to_days();
    println!("Old enough {}", is_adult(&age));
    println!("Old enough {}", is_adult(&age_days.to_years()));
    println!("days {}", age_days.0);
    let rectangle = Rectangle { length: 3.0, height: 4.0 };
    print_debug(&rectangle);
    println!("Area: {}", area(&rectangle));
    let cardinal = Cardinal;
    let blue_jay = BlueJay;
    let _turkey = Turkey;
    println!("A cardinal is {}", red(&cardinal));
    println!("A blue jay is {}", blue(&blue_jay));
    let vec = vec![1, 2, 3];
    vec.print_in_option();
    "str".print_in_option();
    let mut s: Stack<u8, 3> = Stack::new();
    for i in 0..5 {
        match s.push(i * 10) {
            Ok(()) => print!("pushed {} ", i * 10),
            Err(v) => print!("full, rejected {} ", v),
        }
    }
    println!("cap {} items {:?}", s.capacity(), s.items);
    println!("{}", std::mem::size_of::<Length<Inch>>());
}
