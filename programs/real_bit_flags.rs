use std::fmt;
use std::ops::{BitAnd, BitOr, BitXor, Not};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Default)]
struct Perms(u16);

impl Perms {
    const READ: Perms = Perms(0b100);
    const WRITE: Perms = Perms(0b010);
    const EXEC: Perms = Perms(0b001);
    const ALL: Perms = Perms(0b111);

    fn contains(self, other: Perms) -> bool {
        self.0 & other.0 == other.0
    }

    fn from_octal(s: &str) -> Result<[Perms; 3], String> {
        let v = u16::from_str_radix(s, 8).map_err(|e| format!("{s:?}: {e}"))?;
        if v > 0o777 {
            return Err(format!("{s:?}: out of range"));
        }
        Ok([Perms((v >> 6) & 7), Perms((v >> 3) & 7), Perms(v & 7)])
    }
}

impl BitOr for Perms {
    type Output = Perms;
    fn bitor(self, rhs: Perms) -> Perms {
        Perms(self.0 | rhs.0)
    }
}

impl BitAnd for Perms {
    type Output = Perms;
    fn bitand(self, rhs: Perms) -> Perms {
        Perms(self.0 & rhs.0)
    }
}

impl BitXor for Perms {
    type Output = Perms;
    fn bitxor(self, rhs: Perms) -> Perms {
        Perms(self.0 ^ rhs.0)
    }
}

impl Not for Perms {
    type Output = Perms;
    fn not(self) -> Perms {
        Perms(!self.0 & Perms::ALL.0)
    }
}

impl fmt::Display for Perms {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let c = |flag: Perms, ch: char| if self.contains(flag) { ch } else { '-' };
        write!(f, "{}{}{}", c(Perms::READ, 'r'), c(Perms::WRITE, 'w'), c(Perms::EXEC, 'x'))
    }
}

impl fmt::Debug for Perms {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "Perms({:#05b})", self.0)
    }
}

fn popcount_table() -> [u8; 16] {
    let mut t = [0u8; 16];
    for i in 0..16 {
        t[i] = (i as u32).count_ones() as u8;
    }
    t
}

fn gray(n: u32) -> u32 {
    n ^ (n >> 1)
}

fn main() {
    let rw = Perms::READ | Perms::WRITE;
    println!("{rw} {rw:?} {} {}", !rw, rw ^ Perms::ALL);
    println!("{} {}", rw.contains(Perms::WRITE), (rw & Perms::EXEC) == Perms::default());
    for mode in ["755", "640", "0", "778", "1000", "-1"] {
        match Perms::from_octal(mode) {
            Ok([u, g, o]) => println!("{mode:>4}: {u}{g}{o}"),
            Err(e) => println!("{mode:>4}: error {e}"),
        }
    }
    println!("{:?}", popcount_table());
    let codes: Vec<String> = (0..8).map(|n| format!("{:03b}", gray(n))).collect();
    println!("gray: {}", codes.join(" "));
    let x: u32 = 0b1011_0000_0000_0000_0000_0000_0001_0100;
    println!("{x:#034b}");
    println!("ones={} lz={} tz={} lo={}", x.count_ones(), x.leading_zeros(), x.trailing_zeros(), x.leading_ones());
    println!("{:#x} {:#X} {:#o}", x.rotate_left(4), x.reverse_bits(), x >> 28);
    println!("{} {:?} {:?}", x.is_power_of_two(), 20u32.checked_next_power_of_two(), 64u8.checked_shl(9));
    println!("{} {}", u64::MAX.count_ones(), (1u64 << 40).ilog2());
    println!("{} {} {}", (-1i32) as u32 >> 28, -16i32 >> 2, (-16i32 as u32) >> 2);
    println!("{:?} {:?}", i32::from_str_radix("-ff", 16), u8::from_str_radix("101", 2));
    println!("{:?}", u8::from_str_radix("2", 2));
    println!("{:08b} {:08b}", 0xA5u8.wrapping_shl(3), 0xA5u8.wrapping_shr(9));
    let mut mask = 0u64;
    for bit in [0, 3, 63, 17] {
        mask |= 1 << bit;
    }
    let set: Vec<u32> = (0..64).filter(|b| mask & (1u64 << b) != 0).collect();
    println!("{mask:#x} {set:?}");
    let bytes = 0x1234_5678u32.to_le_bytes();
    println!("{:02x?} {:?} {}", bytes, u32::from_be_bytes(bytes).to_string(), i16::from_ne_bytes([0xff, 0x7f]));
    println!("{:x?}", [255u8, 16, 1]);
    println!("{:#?}", (Perms::EXEC, 0xABu8));
    println!("{}", (0..=255u8).filter(|b| b.count_ones() == 4).count());
    println!("{} {}", 12u32.abs_diff(30), (-7i64).signum());
    println!("{:?} {:?}", 200u8.checked_add(56), 200u8.overflowing_mul(2));
    println!("{}", u16::MAX.wrapping_add(2));
}
