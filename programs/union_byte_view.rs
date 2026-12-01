#[repr(C)]
union IntBytes {
    number: u32,
    bytes: [u8; 4],
}

union FloatBits {
    f: f32,
    bits: u32,
}

#[derive(Clone, Copy)]
union Small {
    a: u8,
    b: u16,
    c: u64,
}

union Halves {
    whole: i64,
    parts: [i32; 2],
}

fn main() {
    let mut u = IntBytes { number: 0x12345678 };
    unsafe {
        println!("{:?}", u.bytes);
        u.bytes[0] = 0xff;
        println!("{:#x}", u.number);
        u.number = 1;
        println!("{:?}", u.bytes);
    }
    let f = FloatBits { f: 1.0 };
    println!("{:#x}", unsafe { f.bits });
    let g = FloatBits { bits: 0x40490fdb };
    println!("{}", unsafe { g.f });
    let mut s = Small { c: 0x1122334455667788 };
    unsafe {
        s.a = 0;
        println!("{:#x} {:#x}", s.b, s.c);
    }
    let copy = s;
    println!("{}", unsafe { copy.b });
    let h = Halves { whole: -2 };
    println!("{:?}", unsafe { h.parts });
    println!("{} {} {}", std::mem::size_of::<IntBytes>(), std::mem::size_of::<Small>(), std::mem::align_of::<Small>());
    println!("{}", std::mem::size_of::<Halves>());
}
