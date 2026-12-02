const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

fn encode(input: &[u8]) -> String {
    let mut out = String::with_capacity((input.len() + 2) / 3 * 4);
    for chunk in input.chunks(3) {
        let b = [chunk[0], *chunk.get(1).unwrap_or(&0), *chunk.get(2).unwrap_or(&0)];
        let n = u32::from_be_bytes([0, b[0], b[1], b[2]]);
        for i in 0..4 {
            if i <= chunk.len() { out.push(ALPHABET[(n >> (18 - 6 * i) & 63) as usize] as char); } else { out.push('='); }
        }
    }
    out
}

#[derive(Debug, PartialEq)]
enum DecodeError { InvalidByte(usize, u8), InvalidLength(usize) }

fn decode(input: &str) -> Result<Vec<u8>, DecodeError> {
    let bytes = input.as_bytes();
    if bytes.len() % 4 != 0 { return Err(DecodeError::InvalidLength(bytes.len())); }
    let mut out = Vec::new();
    for (ci, chunk) in bytes.chunks_exact(4).enumerate() {
        let mut n = 0u32;
        let mut pad = 0;
        for (i, &c) in chunk.iter().enumerate() {
            let v = match c {
                b'A'..=b'Z' => c - b'A',
                b'a'..=b'z' => c - b'a' + 26,
                b'0'..=b'9' => c - b'0' + 52,
                b'+' => 62,
                b'/' => 63,
                b'=' if i >= 2 => { pad += 1; 0 }
                _ => return Err(DecodeError::InvalidByte(ci * 4 + i, c)),
            };
            n = n << 6 | v as u32;
        }
        out.extend_from_slice(&n.to_be_bytes()[1..4 - pad]);
    }
    Ok(out)
}

fn fnv1a(data: &[u8]) -> u64 {
    data.iter().fold(0xcbf29ce484222325u64, |h, &b| (h ^ b as u64).wrapping_mul(0x100000001b3))
}

fn adler32(data: &[u8]) -> u32 {
    let (mut a, mut b) = (1u32, 0u32);
    for &d in data { a = (a + d as u32) % 65521; b = (b + a) % 65521; }
    b << 16 | a
}

fn crc32(data: &[u8]) -> u32 {
    let mut table = [0u32; 256];
    for i in 0..256u32 {
        let mut c = i;
        for _ in 0..8 { c = if c & 1 != 0 { 0xEDB88320 ^ (c >> 1) } else { c >> 1 }; }
        table[i as usize] = c;
    }
    !data.iter().fold(!0u32, |c, &b| table[((c ^ b as u32) & 0xff) as usize] ^ (c >> 8))
}

fn main() {
    let samples: [&[u8]; 6] = [b"", b"f", b"fo", b"foo", b"foobar", "héllo ✓".as_bytes()];
    for s in samples {
        let e = encode(s);
        let d = decode(&e).unwrap();
        println!("{:<14} -> {:<16} roundtrip={} fnv={:016x} adler={:08x} crc={:08X}", format!("{:?}", String::from_utf8_lossy(s)), e, d == s, fnv1a(s), adler32(s), crc32(s));
    }
    println!("{:?}", decode("Zm9v!"));
    println!("{:?}", decode("Zm9v!A=="));
    println!("{:?}", decode("Zg=="));
    println!("{:?}", decode("=Zg="));
    let text = "The quick brown fox jumps over the lazy dog";
    println!("crc32 {:#010x} {}", crc32(text.as_bytes()), crc32(text.as_bytes()));
    let words: Vec<u64> = text.split(' ').map(|w| fnv1a(w.as_bytes()) % 1000).collect();
    println!("{:?}", words);
    let x: u32 = 0xDEADBEEF;
    println!("{:?} {:?} {:#x} {:#b}", x.to_le_bytes(), x.to_be_bytes(), x.swap_bytes(), x.rotate_left(4) & 0xff);
    println!("{} {} {} {}", x.leading_zeros(), x.trailing_zeros(), x.count_ones(), (x as i32));
    println!("{:o} {:X} {:e}", 511u16, 255u8, 1500000u32 as f32);
    println!("{}", u64::from_str_radix("ffffffffffffffff", 16).unwrap());
    println!("{:?}", i8::from_str_radix("-80", 16));
    println!("{:?}", u8::from_str_radix("100", 16));
}
