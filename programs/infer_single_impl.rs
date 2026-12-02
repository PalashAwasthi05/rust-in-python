use std::collections::HashMap;
use std::io::{self, BufRead, Cursor, Read, Write};

fn main() -> io::Result<()> {
    let mut cursor = Cursor::new(Vec::new());
    cursor.write_all(b"hello")?;
    writeln!(cursor, " x={}", 1)?;
    println!("{:?}", String::from_utf8(cursor.into_inner()));

    let mut reader = Cursor::new(b"abc".to_vec());
    let mut out = Vec::new();
    io::copy(&mut reader, &mut out)?;
    println!("{:?}", out);
    let copied = io::copy(&mut Cursor::new("xyz"), &mut Vec::new())?;
    println!("{copied}");

    let data = b"line1\nline2\n";
    let mut slice: &[u8] = data;
    let mut sink = Vec::new();
    let count = io::copy(&mut slice, &mut sink)?;
    println!("{count} {:?}", String::from_utf8(sink));
    let lines: Vec<String> = Cursor::new("a\nb").lines().collect::<Result<_, _>>()?;
    println!("{:?}", lines);
    let mut buffer = Vec::new();
    Cursor::new(vec![1u8, 2]).read_to_end(&mut buffer)?;
    println!("{:?}", buffer);

    let mut items = Vec::new();
    let mut map = HashMap::new();
    let mut found = None;
    for i in 0..3u8 {
        items.push(i);
        map.insert(i, i as u32 * 2);
        if i == 1 {
            found = Some(i);
        }
    }
    println!("{:?} {:?} {:?}", items, map.get(&2), found);
    let mut chars = Vec::new();
    chars.extend("ab".chars());
    let mut copies = Vec::new();
    copies.extend(&[1, 2]);
    copies.extend(vec![3]);
    println!("{:?} {:?}", chars, copies);
    let value = Default::default();
    let wide: u64 = value;
    let parsed = "5".parse().unwrap();
    let small: i8 = parsed;
    println!("{wide} {small}");
    Ok(())
}
