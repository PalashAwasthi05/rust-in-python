const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

#[derive(Debug, PartialEq, Eq)]
enum DecodeError { InvalidByte(usize, u8), InvalidLength(usize), InvalidPadding }

impl std::fmt::Display for DecodeError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match *self {
            DecodeError::InvalidByte(i, b) => write!(f, "invalid byte {:#04x} ({:?}) at offset {}", b, b as char, i),
            DecodeError::InvalidLength(n) => write!(f, "invalid length {}", n),
            DecodeError::InvalidPadding => write!(f, "invalid padding"),
        }
    }
}

fn encode(input: &[u8], url_safe: bool, pad: bool) -> String {
    let mut out = String::with_capacity((input.len() + 2) / 3 * 4);
    for chunk in input.chunks(3) {
        let b = [chunk[0], *chunk.get(1).unwrap_or(&0), *chunk.get(2).unwrap_or(&0)];
        let n = u32::from_be_bytes([0, b[0], b[1], b[2]]);
        let emit = chunk.len() + 1;
        for i in 0..4 {
            if i < emit {
                let mut c = ALPHABET[((n >> (18 - 6 * i)) & 0x3f) as usize];
                if url_safe { c = match c { b'+' => b'-', b'/' => b'_', o => o }; }
                out.push(c as char);
            } else if pad {
                out.push('=');
            }
        }
    }
    out
}

fn value(c: u8) -> Option<u8> {
    match c {
        b'A'..=b'Z' => Some(c - b'A'),
        b'a'..=b'z' => Some(c - b'a' + 26),
        b'0'..=b'9' => Some(c - b'0' + 52),
        b'+' | b'-' => Some(62),
        b'/' | b'_' => Some(63),
        _ => None,
    }
}

fn decode(input: &str) -> Result<Vec<u8>, DecodeError> {
    let bytes: Vec<u8> = input.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
    let trimmed_len = bytes.iter().rposition(|&b| b != b'=').map_or(0, |p| p + 1);
    let padding = bytes.len() - trimmed_len;
    if padding > 2 || (padding > 0 && bytes.len() % 4 != 0) { return Err(DecodeError::InvalidPadding); }
    let data = &bytes[..trimmed_len];
    if data.len() % 4 == 1 { return Err(DecodeError::InvalidLength(data.len())); }
    let mut out = Vec::with_capacity(data.len() * 3 / 4);
    for (ci, chunk) in data.chunks(4).enumerate() {
        let mut n: u32 = 0;
        for (j, &c) in chunk.iter().enumerate() {
            let v = value(c).ok_or(DecodeError::InvalidByte(ci * 4 + j, c))?;
            n |= (v as u32) << (18 - 6 * j);
        }
        let be = n.to_be_bytes();
        out.extend_from_slice(&be[1..chunk.len()]);
    }
    Ok(out)
}

fn main() {
    let samples: [&[u8]; 7] = [b"", b"f", b"fo", b"foo", b"foobar", b"Many hands make light work.", &[0xff, 0xfe, 0x00, 0x3e, 0x3f]];
    for s in samples.iter() {
        let e = encode(s, false, true);
        let u = encode(s, true, false);
        let d = decode(&e).unwrap();
        println!("{:<30} {:<40} {:<10} {}", format!("{:?}", String::from_utf8_lossy(s)), e, u, d == *s);
    }
    let text = "Rust ❤ Python — ünïcödé";
    let enc = encode(text.as_bytes(), false, true);
    println!("{}", enc);
    let dec = decode(&enc).map(String::from_utf8);
    println!("{:?}", dec);
    for bad in ["Zm9v!", "Zm9vY", "Zg===", "Zg=a", "TWFu\nIGlz IGdy\tZWF0", "-_8"] {
        match decode(bad) {
            Ok(v) => println!("{:?} -> {:?} {:?}", bad, v, std::str::from_utf8(&v).ok()),
            Err(e) => println!("{:?} -> error: {} / {:?}", bad, e, e),
        }
    }
    let invalid = String::from_utf8(vec![0x66, 0xff, 0x6f]);
    println!("{:?}", invalid.as_ref().map_err(|e| e.utf8_error().valid_up_to()));
    if let Err(e) = invalid { println!("{}", e); println!("{:?}", e.into_bytes()); }
    let big: Vec<u8> = (0..=255u8).collect();
    let e = encode(&big, false, true);
    println!("len {} head {} tail {} roundtrip {}", e.len(), &e[..16], &e[e.len() - 8..], decode(&e).unwrap() == big);
    let checksum = e.bytes().fold(0u32, |h, b| h.wrapping_mul(31).wrapping_add(b as u32));
    println!("checksum {:08x}", checksum);
}
