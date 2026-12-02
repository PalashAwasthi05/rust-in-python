#[derive(Debug, Clone, Copy)]
struct Stats {
    count: u8,
    sum: u16,
    max: u8,
}

impl Stats {
    fn new() -> Self {
        Stats { count: 0, sum: 0, max: 0 }
    }

    fn add(&mut self, v: u8) {
        self.count += 1;
        self.sum += v as u16;
        self.max = self.max.max(v);
    }

    fn mean(&self) -> Option<f64> {
        if self.count == 0 { None } else { Some(self.sum as f64 / self.count as f64) }
    }
}

fn checksum(data: &[u8]) -> u8 {
    data.iter().fold(0u8, |acc, &b| acc.wrapping_add(b).rotate_left(1))
}

fn factorial(n: u32) -> u32 {
    (1..=n).product()
}

fn main() {
    let mut s = Stats::new();
    for v in [10u8, 250, 3, 77, 128] {
        s.add(v);
    }
    println!("{:?} mean={:?}", s, s.mean());
    println!("{:?}", Stats::new().mean());
    let data: Vec<u8> = (0..=255).collect();
    println!("checksum {}", checksum(&data));
    println!("checksum {}", checksum(b"hello world"));
    for n in [5, 10, 12] {
        println!("{n}! = {}", factorial(n));
    }
    println!("{:?}", (1..=13u32).try_fold(1u32, |acc, n| acc.checked_mul(n)));
    println!("{:?}", 255u8.overflowing_add(1));
    println!("{:?}", i16::MAX.checked_neg());
    let mut big = Stats::new();
    for i in 0..300u32 {
        if i % 50 == 0 {
            println!("at {i}: count={} sum={}", big.count, big.sum);
        }
        big.add((i % 7) as u8);
    }
    println!("unreachable {:?}", big);
}
