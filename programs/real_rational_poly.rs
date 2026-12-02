use std::cmp::Ordering;
use std::fmt;
use std::ops::{Add, Div, Mul, Neg, Sub};

fn gcd(a: i64, b: i64) -> i64 { if b == 0 { a.abs() } else { gcd(b, a % b) } }

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct Ratio { n: i64, d: i64 }

impl Ratio {
    fn new(n: i64, d: i64) -> Ratio {
        assert!(d != 0, "zero denominator");
        let g = gcd(n, d).max(1);
        let s = if d < 0 { -1 } else { 1 };
        Ratio { n: s * n / g, d: s * d / g }
    }
    fn int(n: i64) -> Ratio { Ratio { n, d: 1 } }
    fn is_zero(self) -> bool { self.n == 0 }
    fn to_f64(self) -> f64 { self.n as f64 / self.d as f64 }
}
impl fmt::Display for Ratio {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let s = if self.d == 1 { format!("{}", self.n) } else { format!("{}/{}", self.n, self.d) };
        f.pad(&s)
    }
}
impl Add for Ratio { type Output = Ratio; fn add(self, o: Ratio) -> Ratio { Ratio::new(self.n * o.d + o.n * self.d, self.d * o.d) } }
impl Sub for Ratio { type Output = Ratio; fn sub(self, o: Ratio) -> Ratio { self + -o } }
impl Mul for Ratio { type Output = Ratio; fn mul(self, o: Ratio) -> Ratio { Ratio::new(self.n * o.n, self.d * o.d) } }
impl Div for Ratio { type Output = Ratio; fn div(self, o: Ratio) -> Ratio { Ratio::new(self.n * o.d, self.d * o.n) } }
impl Neg for Ratio { type Output = Ratio; fn neg(self) -> Ratio { Ratio { n: -self.n, d: self.d } } }
impl PartialOrd for Ratio { fn partial_cmp(&self, o: &Ratio) -> Option<Ordering> { Some(self.cmp(o)) } }
impl Ord for Ratio { fn cmp(&self, o: &Ratio) -> Ordering { (self.n * o.d).cmp(&(o.n * self.d)) } }
impl From<i64> for Ratio { fn from(n: i64) -> Ratio { Ratio::int(n) } }
impl std::iter::Sum for Ratio { fn sum<I: Iterator<Item = Ratio>>(it: I) -> Ratio { it.fold(Ratio::int(0), |a, b| a + b) } }

#[derive(Clone, Debug, PartialEq)]
struct Poly<T> { c: Vec<T> }

impl<T> Poly<T> where T: Copy + Add<Output = T> + Mul<Output = T> + Sub<Output = T> + PartialEq + From<i64> {
    fn new(mut c: Vec<T>) -> Self { while c.len() > 1 && *c.last().unwrap() == T::from(0) { c.pop(); } Poly { c } }
    fn eval(&self, x: T) -> T { self.c.iter().rev().fold(T::from(0), |acc, &k| acc * x + k) }
    fn derivative(&self) -> Self { Poly::new(self.c.iter().enumerate().skip(1).map(|(i, &k)| k * T::from(i as i64)).collect()) }
    fn mul(&self, o: &Self) -> Self {
        let mut out = vec![T::from(0); self.c.len() + o.c.len() - 1];
        for (i, &a) in self.c.iter().enumerate() { for (j, &b) in o.c.iter().enumerate() { out[i + j] = out[i + j] + a * b; } }
        Poly::new(out)
    }
}

impl<T: fmt::Display + PartialEq + From<i64> + Copy> fmt::Display for Poly<T> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let terms: Vec<String> = self.c.iter().enumerate().rev().filter(|(_, &k)| k != T::from(0)).map(|(i, k)| match i {
            0 => format!("{}", k),
            1 => format!("{}x", k),
            _ => format!("{}x^{}", k, i),
        }).collect();
        if terms.is_empty() { write!(f, "0") } else { write!(f, "{}", terms.join(" + ")) }
    }
}

fn harmonic(n: i64) -> Ratio { (1..=n).map(|k| Ratio::new(1, k)).sum() }

fn main() {
    let a = Ratio::new(6, -8);
    let b = Ratio::new(5, 12);
    println!("a={a} b={b} a+b={} a-b={} a*b={} a/b={}", a + b, a - b, a * b, a / b);
    println!("[{:>8}] [{:<8}] [{:^8}]", a, b, Ratio::int(7));
    println!("{:?} {} {:.5}", a.cmp(&b), a < b, (a / b).to_f64());
    let mut v = vec![Ratio::new(1, 3), Ratio::new(-2, 5), Ratio::new(3, 7), Ratio::int(0), Ratio::new(1, 3)];
    v.sort();
    v.dedup();
    println!("{}", v.iter().map(|r| r.to_string()).collect::<Vec<_>>().join(" < "));
    for n in [1, 2, 5, 10, 15] { let h = harmonic(n); println!("H({n}) = {h} ~ {:.6}", h.to_f64()); }
    let p: Poly<i64> = Poly::new(vec![-1, 0, 3, 2, 0]);
    let q = Poly::new(vec![1i64, 1]);
    println!("p = {} ; p' = {} ; p'' = {}", p, p.derivative(), p.derivative().derivative());
    println!("p(2)={} p(-1)={} q*p = {}", p.eval(2), p.eval(-1), q.mul(&p));
    let pr = Poly::new(vec![Ratio::new(1, 2), Ratio::int(0), Ratio::new(-1, 3)]);
    println!("pr = {} ; pr(3/2) = {} ; pr' = {}", pr, pr.eval(Ratio::new(3, 2)), pr.derivative());
    let mut x = Ratio::int(1);
    for _ in 0..4 { x = x - pr.eval(x) / pr.derivative().eval(x); }
    println!("newton root ~ {} = {:.10}", x, x.to_f64());
    println!("{}", Poly::<i64>::new(vec![0, 0]));
    println!("{:?}", Ratio::from(3) == Ratio::new(9, 3));
    let r = std::panic::catch_unwind(|| Ratio::new(1, 0));
    println!("panicked {}", r.is_err());
    println!("{}", Ratio::new(1, 4).is_zero() || Ratio::new(0, 5).is_zero());
}
