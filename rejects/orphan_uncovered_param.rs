// error: type parameter `T` must be used as an argument to some local type
use std::fmt;

impl<T> fmt::Display for T {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "x")
    }
}

fn main() {}
