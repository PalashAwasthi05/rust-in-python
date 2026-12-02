use std::collections::VecDeque;
use std::fmt::{self, Debug, Display};
use std::iter::FromIterator;
use std::marker::PhantomData;
use std::ops::{Add, Index, IndexMut, Mul};

#[derive(Debug, Default, Clone)]
struct Stack<T> {
    items: Vec<T>,
}

impl<T: Clone + Debug> Stack<T> {
    fn new() -> Self { Stack { items: Vec::new() } }
    fn push(&mut self, t: T) -> &mut Self { self.items.push(t); self }
    fn pop(&mut self) -> Option<T> { self.items.pop() }
    fn peek(&self) -> Option<&T> { self.items.last() }
    fn len(&self) -> usize { self.items.len() }
    fn is_empty(&self) -> bool { self.items.is_empty() }
}

impl<T> FromIterator<T> for Stack<T> {
    fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
        Stack { items: iter.into_iter().collect() }
    }
}

impl<T> Extend<T> for Stack<T> {
    fn extend<I: IntoIterator<Item = T>>(&mut self, iter: I) {
        for x in iter { self.items.push(x); }
    }
}

impl<T> IntoIterator for Stack<T> {
    type Item = T;
    type IntoIter = std::iter::Rev<std::vec::IntoIter<T>>;
    fn into_iter(self) -> Self::IntoIter { self.items.into_iter().rev() }
}

impl<'a, T> IntoIterator for &'a Stack<T> {
    type Item = &'a T;
    type IntoIter = std::iter::Rev<std::slice::Iter<'a, T>>;
    fn into_iter(self) -> Self::IntoIter { self.items.iter().rev() }
}

struct RingBuffer<T, const N: usize> {
    data: [Option<T>; N],
    head: usize,
    len: usize,
}

impl<T: Copy + Debug, const N: usize> RingBuffer<T, N> {
    fn new() -> Self { RingBuffer { data: [None; N], head: 0, len: 0 } }
    fn push(&mut self, v: T) -> Option<T> {
        let idx = (self.head + self.len) % N;
        if self.len == N {
            let old = self.data[self.head].replace(v);
            self.head = (self.head + 1) % N;
            old
        } else {
            self.data[idx] = Some(v);
            self.len += 1;
            None
        }
    }
    fn iter(&self) -> impl Iterator<Item = T> + '_ {
        (0..self.len).map(move |i| self.data[(self.head + i) % N].unwrap())
    }
}

#[derive(Clone, PartialEq)]
struct Matrix<T> {
    rows: usize,
    cols: usize,
    data: Vec<T>,
}

impl<T: Default + Clone> Matrix<T> {
    fn new(rows: usize, cols: usize) -> Self { Matrix { rows, cols, data: vec![T::default(); rows * cols] } }
}

impl<T> Index<(usize, usize)> for Matrix<T> {
    type Output = T;
    fn index(&self, (r, c): (usize, usize)) -> &T { &self.data[r * self.cols + c] }
}

impl<T> IndexMut<(usize, usize)> for Matrix<T> {
    fn index_mut(&mut self, (r, c): (usize, usize)) -> &mut T { &mut self.data[r * self.cols + c] }
}

impl<T> Mul for &Matrix<T>
where
    T: Default + Clone + Add<Output = T> + Mul<Output = T> + Copy,
{
    type Output = Matrix<T>;
    fn mul(self, rhs: &Matrix<T>) -> Matrix<T> {
        assert_eq!(self.cols, rhs.rows, "dimension mismatch");
        let mut out = Matrix::new(self.rows, rhs.cols);
        for i in 0..self.rows {
            for j in 0..rhs.cols {
                let mut acc = T::default();
                for k in 0..self.cols { acc = acc + self[(i, k)] * rhs[(k, j)]; }
                out[(i, j)] = acc;
            }
        }
        out
    }
}

impl<T: Display> Display for Matrix<T> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        for r in 0..self.rows {
            let row: Vec<String> = (0..self.cols).map(|c| format!("{:>6}", self[(r, c)].to_string())).collect();
            writeln!(f, "[{}]", row.join(""))?;
        }
        Ok(())
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, PartialOrd)]
struct Meters;
#[derive(Debug, Default, Clone, Copy, PartialEq, PartialOrd)]
struct Feet;

#[derive(Debug, Default, Clone, Copy, PartialEq, PartialOrd)]
struct Length<U> { value: f64, unit: PhantomData<U> }

impl<U> Add for Length<U> {
    type Output = Length<U>;
    fn add(self, o: Self) -> Self { Length { value: self.value + o.value, unit: PhantomData } }
}

impl Length<Feet> {
    fn to_meters(self) -> Length<Meters> { Length { value: self.value * 0.3048, unit: PhantomData } }
}

struct Queue<T> { inner: VecDeque<T>, max: usize }

impl<T: Debug> Queue<T> {
    fn with_capacity(max: usize) -> Self { Queue { inner: VecDeque::with_capacity(max), max } }
    fn offer(&mut self, t: T) -> Result<(), T> {
        if self.inner.len() >= self.max { return Err(t); }
        self.inner.push_back(t);
        Ok(())
    }
    fn poll(&mut self) -> Option<T> { self.inner.pop_front() }
}

fn largest<T: PartialOrd + Copy>(xs: &[T]) -> Option<T> {
    let mut it = xs.iter();
    let mut best = *it.next()?;
    for &x in it { if x > best { best = x; } }
    Some(best)
}

fn main() {
    let mut s: Stack<i32> = Stack::new();
    s.push(1).push(2).push(3);
    println!("{:?} peek={:?} len={}", s, s.peek(), s.len());
    s.extend(vec![10, 20]);
    let borrowed: Vec<&i32> = (&s).into_iter().collect();
    println!("borrowed rev {:?}", borrowed);
    for x in &s { print!("{x} "); }
    println!();
    println!("pop {:?}", s.pop());
    let collected: Stack<String> = ["a", "b", "c"].iter().map(|x| x.to_uppercase()).collect();
    let owned: Vec<String> = collected.clone().into_iter().collect();
    println!("{:?} -> {:?} empty={}", collected, owned, Stack::<u8>::default().is_empty());

    let mut ring: RingBuffer<u32, 4> = RingBuffer::new();
    let evicted: Vec<Option<u32>> = (1..=7).map(|i| ring.push(i * i)).collect();
    println!("evicted {:?}", evicted);
    println!("ring {:?}", ring.iter().collect::<Vec<_>>());

    let mut a: Matrix<i64> = Matrix::new(2, 3);
    let mut b: Matrix<i64> = Matrix::new(3, 2);
    for i in 0..2 { for j in 0..3 { a[(i, j)] = (i * 3 + j) as i64 - 2; b[(j, i)] = (j as i64 + 1) * if i == 0 { 1 } else { -3 }; } }
    let c = &a * &b;
    print!("{}", a);
    print!("{}", c);
    println!("c == c.clone(): {}", c == c.clone());
    let mut id: Matrix<f64> = Matrix::new(2, 2);
    id[(0, 0)] = 1.5; id[(1, 1)] = 0.25;
    print!("{}", &id * &id);

    let total = Length::<Feet> { value: 10.0, unit: PhantomData } + Length { value: 2.5, unit: PhantomData };
    println!("{:?} -> {:.4} m", total, total.to_meters().value);
    println!("default {:?}", Length::<Meters>::default());

    let mut q = Queue::with_capacity(2);
    for w in ["x", "y", "z"] {
        match q.offer(w) { Ok(()) => println!("queued {w}"), Err(rej) => println!("rejected {rej:?}") }
    }
    while let Some(w) = q.poll() { print!("{w}"); }
    println!();
    println!("{:?} {:?} {:?}", largest(&[3, 9, 2]), largest(&[1.5, -0.5]), largest::<char>(&[]));
}
