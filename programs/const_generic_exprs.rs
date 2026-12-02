const fn size() -> usize {
    let mut n = 1;
    let mut i = 0;
    while i < 3 {
        n *= 2;
        i += 1;
    }
    n
}

const fn double(n: usize) -> usize {
    n * 2
}

struct Buffer<const N: usize> {
    data: [u8; N],
}

impl<const N: usize> Buffer<N> {
    fn new() -> Self {
        Buffer { data: [0; N] }
    }

    fn capacity(&self) -> usize {
        N
    }
}

fn length<const N: usize>() -> usize {
    N
}

fn main() {
    let fixed: [u8; size()] = [7; size()];
    println!("{}", fixed.len());
    println!("{}", length::<{ size() }>());
    println!("{}", length::<{ double(size()) + 1 }>());
    let buffer: Buffer<{ double(3) }> = Buffer::new();
    println!("{} {}", buffer.capacity(), buffer.data.len());
    let inline = const { double(size()) - 1 };
    println!("{}", inline);
    println!("{}", [0u16; const { size() * 3 }].len());
}
