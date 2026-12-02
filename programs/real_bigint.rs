use std::cmp::Ordering;
use std::fmt;
use std::ops::{Add, Mul, Sub};
use std::str::FromStr;

const BASE: u64 = 1_000_000_000;

#[derive(Clone, PartialEq, Eq, Debug)]
struct BigUint { limbs: Vec<u32> }

impl BigUint {
    fn from_u64(mut n: u64) -> Self {
        let mut limbs = vec![];
        while n > 0 { limbs.push((n % BASE) as u32); n /= BASE; }
        BigUint { limbs }
    }
    fn is_zero(&self) -> bool { self.limbs.is_empty() }
    fn trim(mut self) -> Self { while self.limbs.last() == Some(&0) { self.limbs.pop(); } self }
    fn mul_small(&self, m: u32) -> Self {
        let mut carry = 0u64;
        let mut out = Vec::with_capacity(self.limbs.len() + 1);
        for &l in &self.limbs {
            let v = l as u64 * m as u64 + carry;
            out.push((v % BASE) as u32);
            carry = v / BASE;
        }
        if carry > 0 { out.push(carry as u32); }
        BigUint { limbs: out }.trim()
    }
    fn digit_sum(&self) -> u32 { self.to_string().bytes().map(|b| (b - b'0') as u32).sum() }
}

impl<'a> Add<&'a BigUint> for &'a BigUint {
    type Output = BigUint;
    fn add(self, o: &BigUint) -> BigUint {
        let mut out = Vec::new();
        let mut carry = 0;
        for i in 0..self.limbs.len().max(o.limbs.len()) {
            let s = *self.limbs.get(i).unwrap_or(&0) as u64 + *o.limbs.get(i).unwrap_or(&0) as u64 + carry;
            out.push((s % BASE) as u32);
            carry = s / BASE;
        }
        if carry != 0 { out.push(carry as u32); }
        BigUint { limbs: out }
    }
}

impl Sub for &BigUint {
    type Output = BigUint;
    fn sub(self, o: &BigUint) -> BigUint {
        assert!(*self >= *o, "attempt to subtract with overflow");
        let mut out = Vec::new();
        let mut borrow = 0i64;
        for i in 0..self.limbs.len() {
            let mut d = self.limbs[i] as i64 - borrow - o.limbs.get(i).copied().unwrap_or(0) as i64;
            borrow = if d < 0 { d += BASE as i64; 1 } else { 0 };
            out.push(d as u32);
        }
        BigUint { limbs: out }.trim()
    }
}

impl Mul for &BigUint {
    type Output = BigUint;
    fn mul(self, o: &BigUint) -> BigUint {
        let mut acc = vec![0u64; self.limbs.len() + o.limbs.len() + 1];
        for (i, &a) in self.limbs.iter().enumerate() {
            let mut carry = 0u64;
            for (j, &b) in o.limbs.iter().enumerate() {
                let cur = acc[i + j] + a as u64 * b as u64 + carry;
                acc[i + j] = cur % BASE;
                carry = cur / BASE;
            }
            let mut k = i + o.limbs.len();
            while carry > 0 { let cur = acc[k] + carry; acc[k] = cur % BASE; carry = cur / BASE; k += 1; }
        }
        BigUint { limbs: acc.into_iter().map(|x| x as u32).collect() }.trim()
    }
}

impl PartialOrd for BigUint { fn partial_cmp(&self, o: &Self) -> Option<Ordering> { Some(self.cmp(o)) } }
impl Ord for BigUint {
    fn cmp(&self, o: &Self) -> Ordering {
        self.limbs.len().cmp(&o.limbs.len()).then_with(|| self.limbs.iter().rev().cmp(o.limbs.iter().rev()))
    }
}

impl fmt::Display for BigUint {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let Some((last, rest)) = self.limbs.split_last() else { return f.pad("0") };
        let mut s = last.to_string();
        for l in rest.iter().rev() { s += &format!("{:09}", l); }
        f.pad(&s)
    }
}

impl FromStr for BigUint {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, String> {
        if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()) { return Err(format!("invalid digits: {s:?}")); }
        let bytes = s.as_bytes();
        let mut limbs = Vec::new();
        let mut end = bytes.len();
        while end > 0 {
            let start = end.saturating_sub(9);
            limbs.push(std::str::from_utf8(&bytes[start..end]).unwrap().parse::<u32>().unwrap());
            end = start;
        }
        Ok(BigUint { limbs }.trim())
    }
}

fn main() {
    let mut fact = BigUint::from_u64(1);
    for i in 1..=50 { fact = fact.mul_small(i); }
    println!("50! = {}", fact);
    println!("digits {} digit sum {} limbs {}", fact.to_string().len(), fact.digit_sum(), fact.limbs.len());
    let (mut a, mut b) = (BigUint::from_u64(0), BigUint::from_u64(1));
    for _ in 0..200 { let c = &a + &b; a = b; b = c; }
    println!("fib(200) = {}", a);
    let x: BigUint = "123456789012345678901234567890".parse().unwrap();
    let y: BigUint = "987654321098765432109876543210".parse().unwrap();
    println!("x*y = {}", &x * &y);
    println!("y-x = {}", &y - &x);
    println!("x+y = {:>40}|", &x + &y);
    println!("cmp {:?} {:?} {}", x.cmp(&y), y.partial_cmp(&x), x == x.clone());
    let mut p = BigUint::from_u64(1);
    let two = BigUint::from_u64(2);
    for _ in 0..128 { p = &p * &two; }
    println!("2^128 = {} (u128 max+1 = {})", p, u128::MAX as f64);
    println!("{}", u128::MAX);
    println!("zero {} {:?} {:?}", BigUint::from_u64(0), BigUint::from_u64(0).is_zero(), "12a".parse::<BigUint>());
    println!("{:?}", BigUint::from_u64(1_000_000_007));
    let r = std::panic::catch_unwind(|| &x - &y);
    println!("sub underflow caught: {}", r.is_err());
}
