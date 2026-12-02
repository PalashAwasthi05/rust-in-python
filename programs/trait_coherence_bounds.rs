use std::fmt;
use std::num::ParseIntError;

trait Describe {
    fn describe(&self) -> &'static str;
}
impl Describe for i32 {
    fn describe(&self) -> &'static str {
        "i32"
    }
}
impl<X: Describe> Describe for Vec<X> {
    fn describe(&self) -> &'static str {
        "vec of describable"
    }
}
impl Describe for Vec<u8> {
    fn describe(&self) -> &'static str {
        "bytes"
    }
}
impl Describe for Vec<String> {
    fn describe(&self) -> &'static str {
        "strings"
    }
}

#[derive(Debug)]
struct Wrapped(ParseIntError);

impl From<ParseIntError> for Wrapped {
    fn from(e: ParseIntError) -> Self {
        Wrapped(e)
    }
}

impl fmt::Display for Wrapped {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "wrapped: {}", self.0)
    }
}

fn parse_byte<E: From<ParseIntError>>(s: &str) -> Result<u8, E> {
    Ok(s.trim().parse::<u8>()?)
}

fn parse_pair<E>(a: &str, b: &str) -> Result<(u8, u8), E>
where
    E: From<ParseIntError>,
{
    Ok((parse_byte(a)?, parse_byte(b)?))
}

fn main() {
    println!("{} {} {} {}", 1.describe(), vec![1].describe(), vec![1u8].describe(), vec![String::new()].describe());
    let ok: Result<u8, Wrapped> = parse_byte(" 42 ");
    let bad: Result<u8, Wrapped> = parse_byte("300");
    println!("{:?}", ok);
    match bad {
        Err(e) => println!("{}", e),
        Ok(v) => println!("{}", v),
    }
    let pair: Result<(u8, u8), Wrapped> = parse_pair("1", "x");
    println!("{}", pair.unwrap_err());
    let boxed: Result<(u8, u8), Box<dyn std::error::Error>> = parse_pair("7", "8");
    println!("{:?}", boxed.unwrap());
}
