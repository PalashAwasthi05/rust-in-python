#![allow(overflowing_literals)]
use std::convert::TryFrom;
use std::fmt;
use std::str::FromStr;

#[derive(Debug, PartialEq)]
struct EvenNumber(i32);

impl TryFrom<i32> for EvenNumber {
    type Error = String;
    fn try_from(value: i32) -> Result<Self, Self::Error> {
        if value % 2 == 0 { Ok(EvenNumber(value)) } else { Err(format!("{value} is odd")) }
    }
}

#[derive(Debug)]
struct Number {
    value: i32,
}

impl From<i32> for Number {
    fn from(item: i32) -> Self {
        Number { value: item }
    }
}

#[derive(Debug, PartialEq)]
struct Rgb(u8, u8, u8);

#[derive(Debug, PartialEq)]
enum RgbError {
    BadLength(usize),
    BadHex(String),
}

impl fmt::Display for RgbError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RgbError::BadLength(n) => write!(f, "expected 7 chars, got {n}"),
            RgbError::BadHex(s) => write!(f, "bad hex {s:?}"),
        }
    }
}

impl FromStr for Rgb {
    type Err = RgbError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s.len() != 7 || !s.starts_with('#') {
            return Err(RgbError::BadLength(s.len()));
        }
        let part = |i: usize| u8::from_str_radix(&s[i..i + 2], 16).map_err(|_| RgbError::BadHex(s[i..i + 2].to_string()));
        Ok(Rgb(part(1)?, part(3)?, part(5)?))
    }
}

impl fmt::Display for Rgb {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "#{:02x}{:02x}{:02x}", self.0, self.1, self.2)
    }
}

fn main() {
    let logical: bool = true;
    let a_float: f64 = 1.0;
    let an_integer = 5i32;
    let default_float = 3.0;
    let default_integer = 7;
    let mut inferred_type = 12;
    inferred_type = 4294967296i64 + inferred_type;
    println!("{logical} {a_float} {an_integer} {default_float} {default_integer} {inferred_type}");
    println!("1 + 2 = {}", 1u32 + 2);
    println!("1 - 2 = {}", 1i32 - 2);
    println!("1e4 is {}, -2.5e-3 is {}", 1e4, -2.5e-3);
    println!("true AND false is {}", true && false);
    println!("NOT true is {}", !true);
    println!("0011 AND 0101 is {:04b}", 0b0011u32 & 0b0101);
    println!("0011 XOR 0101 is {:04b}", 0b0011u32 ^ 0b0101);
    println!("1 << 5 is {}", 1u32 << 5);
    println!("0x80 >> 2 is 0x{:x}", 0x80u32 >> 2);
    println!("One million is written as {}", 1_000_000u32);
    let decimal = 65.4321_f32;
    let integer = decimal as u8;
    let character = integer as char;
    println!("Casting: {} -> {} -> {}", decimal, integer, character);
    println!("1000 as a u16 is: {}", 1000 as u16);
    println!("1000 as u8 is : {}", 1000 as u8);
    println!("  -1 as a u8 is : {}", (-1i8) as u8);
    println!("1000 mod 256 is : {}", 1000 % 256);
    println!(" 128 as a i16 is: {}", 128 as i16);
    println!(" 128 as a i8 is : {}", 128 as i8);
    println!("1000 as a u8 is : {}", 1000 as u8);
    println!(" 232 as a i8 is : {}", 232 as i8);
    println!(" 300.0 as u8 is : {}", 300.0_f32 as u8);
    println!("-100.0 as u8 is : {}", -100.0_f32 as u8);
    println!("   nan as u8 is : {}", f32::NAN as u8);
    println!("{} {} {}", 2.9f64 as i32, -2.9f64 as i32, u64::MAX as f32);
    println!("{} {}", i32::MAX.wrapping_add(1), (-128i8).wrapping_neg());
    println!("{:?} {:?} {:?}", 200u8.checked_mul(2), 5u8.checked_sub(6), 100i8.overflowing_add(100));
    println!("{} {} {}", 250u8.saturating_add(10), (-100i8).saturating_sub(100), 7i32.pow(3));
    println!("{} {} {}", (-7i32).rem_euclid(3), (-7i32) % 3, (-7i32).div_euclid(3));
    println!("{} {} {} {}", 0b1011_0000u8.count_ones(), 1u32.leading_zeros(), 8u16.trailing_zeros(), 0x12345678u32.swap_bytes());
    println!("{:?} {:?}", 1u16.to_be_bytes(), u32::from_le_bytes([1, 2, 3, 4]));
    let tuple = (1u8, 2u16, 2u32, 4u64, -1i8, -2i16, 0.1f32, 'a', true);
    println!("{:?}", tuple);
    let xs: [i32; 5] = [1, 2, 3, 4, 5];
    let ys: [i32; 500] = [0; 500];
    println!("{} {} {}", xs.len(), ys.len(), std::mem::size_of_val(&xs));
    println!("{:?} {:?}", &xs[1..4], xs.get(99));
    println!("{:?} {:?}", EvenNumber::try_from(8), EvenNumber::try_from(5));
    let result: Result<EvenNumber, _> = 8i32.try_into();
    println!("{:?}", result);
    let num = Number::from(30);
    let into_num: Number = 5.into();
    println!("{:?} {}", num, into_num.value);
    let parsed: i32 = "5".parse().unwrap();
    let turbo = "10".parse::<i32>().unwrap();
    println!("Sum: {:?}", parsed + turbo);
    for s in ["#ff8000", "#FFF", "#12zz34", "#0a0B0c"] {
        match s.parse::<Rgb>() {
            Ok(c) => println!("{s} -> {c:?} -> {c}"),
            Err(e) => println!("{s} -> error: {e} ({e:?})"),
        }
    }
    let big: i64 = 300;
    println!("{:?} {:?} {:?}", u8::try_from(big), i16::try_from(big), u8::try_from(-1i32).is_err());
    println!("{:?}", u8::try_from(big).unwrap_err().to_string());
    let c = char::from(65u8);
    let d = char::from_u32(0x1F600).map(|c| c.len_utf8());
    let e = char::from_digit(7, 10);
    println!("{c} {d:?} {e:?} {:?} {}", 'z'.to_digit(36), 'ß'.is_alphabetic());
    let s = String::from_utf8(vec![240, 159, 146, 150]).unwrap();
    println!("{s} {} {:?}", s.len(), String::from_utf8(vec![0xff, 0x41]).is_err());
    println!("{}", String::from_utf8_lossy(&[72, 105, 0xF0, 0x28]));
    println!("{}", i64::from(7u32) + i64::from(true) + i64::from(b'a'));
    println!("{:?}", "3.5e2".parse::<f64>().map(|f| f as u32));
    println!("{:?}", "-0".parse::<i8>());
    println!("{:?} {:?}", "+12".parse::<u32>(), "".parse::<f32>().is_err());
}
