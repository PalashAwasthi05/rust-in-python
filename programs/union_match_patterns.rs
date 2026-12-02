union U { a: u32, b: f32 }
fn classify(u: U) -> &'static str {
    unsafe {
        match u {
            U { a: 0 } => "zero",
            U { a: 1 } => "one",
            U { b } if b > 1.0 => "big float",
            U { a: _ } => "other",
        }
    }
}
fn main() {
    println!("{}", classify(U { a: 0 }));
    println!("{}", classify(U { a: 1 }));
    println!("{}", classify(U { b: 2.5 }));
    println!("{}", classify(U { b: 0.5 }));
    let u = U { a: 0x3f800000 };
    unsafe {
        let U { b } = u;
        println!("{}", b);
        if let U { a: 0x3f800000 } = u { println!("bits"); }
    }
}
