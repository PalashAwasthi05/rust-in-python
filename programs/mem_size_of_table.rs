use std::mem::{align_of, size_of, size_of_val};

#[allow(dead_code)]
struct Reordered {
    a: u8,
    b: u32,
    c: u16,
}

#[allow(dead_code)]
#[repr(C)]
struct Declared {
    a: u8,
    b: u32,
    c: u16,
}

#[allow(dead_code)]
#[repr(C)]
struct TwoBytes {
    a: u8,
    b: u8,
}

#[allow(dead_code)]
enum Unit {
    X,
    Y,
    Z,
}

#[allow(dead_code)]
#[repr(u8)]
enum Small {
    A = 1,
    B = 2,
}

#[allow(dead_code)]
#[repr(i32)]
enum Wide {
    A,
    B,
}

#[allow(dead_code)]
#[repr(u16)]
enum Tagged {
    A(u8),
    B(u32),
}

#[allow(dead_code)]
enum Payload {
    A(u32),
    B(u8),
}

struct Empty;

#[allow(dead_code)]
struct Pair(u8, u64);

fn main() {
    println!("u8 {} {}", size_of::<u8>(), align_of::<u8>());
    println!("i16 {} {}", size_of::<i16>(), align_of::<i16>());
    println!("u32 {} {}", size_of::<u32>(), align_of::<u32>());
    println!("i64 {} {}", size_of::<i64>(), align_of::<i64>());
    println!("u128 {} {}", size_of::<u128>(), align_of::<u128>());
    println!("usize {} isize {}", size_of::<usize>(), size_of::<isize>());
    println!("f32 {} f64 {}", size_of::<f32>(), size_of::<f64>());
    println!("bool {} char {} unit {}", size_of::<bool>(), size_of::<char>(), size_of::<()>());
    println!("arrays {} {}", size_of::<[u16; 5]>(), align_of::<[u64; 2]>());
    println!("tuples {} {}", size_of::<(u8, u32, u8)>(), size_of::<(u8, u8)>());
    println!("structs {} {} {}", size_of::<Reordered>(), size_of::<Declared>(), size_of::<TwoBytes>());
    println!("enums {} {} {} {} {}", size_of::<Unit>(), size_of::<Small>(), size_of::<Wide>(), size_of::<Tagged>(), size_of::<Payload>());
    println!("pointers {} {} {} {}", size_of::<&u8>(), size_of::<Box<u64>>(), size_of::<&str>(), size_of::<&[u8]>());
    println!("options {} {} {}", size_of::<Option<&u8>>(), size_of::<Option<Box<u8>>>(), size_of::<Option<u32>>());
    println!("niches {} {}", size_of::<Option<bool>>(), size_of::<Option<char>>());
    println!("raw {} {}", size_of::<*const u8>(), size_of::<*mut [u8]>());
    println!("other {} {} {}", size_of::<Empty>(), size_of::<Pair>(), align_of::<Pair>());
    println!("owned {} {}", size_of::<String>(), size_of::<Vec<u8>>());
    let arr = [1u32; 7];
    println!("values {} {}", size_of_val(&arr), size_of_val(&arr[..3]));
    println!("discriminants {} {}", Small::B as u8, Wide::B as i32);
}
