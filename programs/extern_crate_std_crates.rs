extern crate core;
extern crate alloc;
use core::cmp::max;
mod m { extern crate std; pub fn f() -> usize { std::mem::size_of::<u32>() } }
fn main() { let v: alloc::vec::Vec<i32> = alloc::vec![1]; println!("{} {} {:?}", max(3, 9), m::f(), v); }
