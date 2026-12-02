fn caesar(s: &str, shift: i32) -> String {
    s.chars().map(|c| {
        if c.is_ascii_alphabetic() {
            let base = if c.is_ascii_lowercase() { b'a' } else { b'A' };
            let off = (c as u8 - base) as i32;
            (base + (off + shift).rem_euclid(26) as u8) as char
        } else { c }
    }).collect()
}

fn vigenere(s: &str, key: &str, decrypt: bool) -> String {
    let shifts: Vec<i32> = key.bytes().filter(u8::is_ascii_alphabetic).map(|b| (b.to_ascii_lowercase() - b'a') as i32).collect();
    let mut k = shifts.iter().cycle();
    s.chars().map(|c| if c.is_ascii_alphabetic() {
        let sh = *k.next().unwrap();
        caesar(&c.to_string(), if decrypt { -sh } else { sh }).chars().next().unwrap()
    } else { c }).collect()
}

fn rle_encode(s: &str) -> String {
    let mut out = String::new();
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        let mut n = 1;
        while chars.next_if_eq(&c).is_some() { n += 1; }
        if n > 1 { out.push_str(&n.to_string()); }
        out.push(c);
    }
    out
}

fn rle_decode(s: &str) -> Result<String, String> {
    let mut out = String::new();
    let mut count = String::new();
    for (i, c) in s.char_indices() {
        if c.is_ascii_digit() { count.push(c); continue; }
        let n: usize = if count.is_empty() { 1 } else { count.parse().map_err(|e| format!("at {i}: {e}"))? };
        out.extend(std::iter::repeat(c).take(n));
        count.clear();
    }
    if !count.is_empty() { return Err(format!("dangling count {:?}", count)); }
    Ok(out)
}

fn rot13(s: &str) -> String { caesar(s, 13) }

fn frequency_crack(cipher: &str) -> i32 {
    let mut counts = [0usize; 26];
    for b in cipher.bytes().filter(u8::is_ascii_alphabetic) { counts[(b.to_ascii_lowercase() - b'a') as usize] += 1; }
    let (idx, _) = counts.iter().enumerate().max_by(|a, b| a.1.cmp(b.1).then(b.0.cmp(&a.0))).unwrap();
    (idx as i32 - 4).rem_euclid(26)
}

fn main() {
    let msg = "Attack at Dawn! Meet me by the old oak tree, eleven sharp.";
    let enc = caesar(msg, 3);
    println!("{enc}");
    println!("{}", caesar(&enc, -3));
    println!("{}", caesar("xyz XYZ", 29));
    let guess = frequency_crack(&caesar(msg, 11));
    println!("cracked shift: {} -> {}", guess, caesar(&caesar(msg, 11), -guess));
    let v = vigenere(msg, "LEMON", false);
    println!("{v}");
    println!("{}", vigenere(&v, "lemon", true));
    println!("{}", rot13(&rot13("Why did the chicken cross the road?")));
    println!("{}", rot13("Gb trg gb gur bgure fvqr!"));
    for s in ["WWWWWWWWWWWWBWWWWWWWWWWWWBBBWWWWWWWWWWWWWWWWWWWWWWWWBWWWWWWWWWWWWWW", "abc", "", "aabbbcccc", "ééé日日x"] {
        let e = rle_encode(s);
        let d = rle_decode(&e).unwrap();
        println!("{:?} -> {:?} roundtrip={}", s, e, d == s);
    }
    println!("{:?}", rle_decode("3a2"));
    println!("{:?}", rle_decode("99999999999999999999999x"));
    let bytes: Vec<u8> = msg.bytes().take(8).collect();
    let xored: Vec<u8> = bytes.iter().zip(b"key".iter().cycle()).map(|(a, b)| a ^ b).collect();
    println!("{:02x?}", xored);
    println!("{}", xored.iter().map(|b| format!("{:08b}", b)).collect::<Vec<_>>().join(" "));
    let hex: String = xored.iter().map(|b| format!("{b:02X}")).collect();
    let back: Vec<u8> = (0..hex.len()).step_by(2).map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap()).collect();
    println!("{hex} {}", String::from_utf8_lossy(&back.iter().zip(b"key".iter().cycle()).map(|(a, b)| a ^ b).collect::<Vec<_>>()));
    println!("{:?}", String::from_utf8(vec![0xff, 0x41]));
    println!("{}", String::from_utf8_lossy(&[0x41, 0xe2, 0x82, 0x42]));
}
