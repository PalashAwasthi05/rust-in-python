#[repr(C)]
#[derive(Clone, Copy, Debug)]
struct Pair { lo: u32, hi: u32 }
#[repr(C)]
union Wide { pair: Pair, whole: u64 }
fn main() {
    let mut w = Wide { whole: 0x0000_0002_0000_0001 };
    unsafe {
        println!("{:?}", w.pair);
        w.pair.hi = 9;
        println!("{:#x}", w.whole);
        w.pair = Pair { lo: 5, hi: 6 };
        println!("{:#x}", w.whole);
    }
}
