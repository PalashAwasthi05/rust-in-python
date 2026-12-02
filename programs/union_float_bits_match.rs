#[repr(C)] union F { f: f32, bits: u32 }
fn kind(x: f32) -> &'static str {
    let u = F { f: x };
    unsafe {
        match u {
            F { bits: 0 } => "+0",
            F { bits: 0x8000_0000 } => "-0",
            F { bits: b } if b & 0x7f80_0000 == 0x7f80_0000 => if b & 0x7f_ffff == 0 { "inf" } else { "nan" },
            F { f } if f < 0.0 => "negative",
            _ => "positive",
        }
    }
}
fn main() { for x in [0.0, -0.0, f32::INFINITY, f32::NAN, -2.0, 3.5] { println!("{}", kind(x)); } }
