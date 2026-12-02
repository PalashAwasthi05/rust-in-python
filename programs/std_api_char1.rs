fn main() {
for c in ['a', 'Z', '9', ' ', 'é', '\n', '\u{1F600}', 'ß', '_'] {
    println!("{:?} {} {} {} {} {} {} {} {:?} {:?} {}", c, c.is_alphabetic(), c.is_numeric(), c.is_alphanumeric(), c.is_whitespace(), c.is_control(), c.is_lowercase(), c.len_utf8(), c.to_digit(16), c.to_uppercase().collect::<String>(), c as u32);
    println!("{} {} {} {} {}", c.is_ascii_punctuation(), c.is_ascii_graphic(), c.is_ascii_hexdigit(), c.len_utf16(), c.escape_unicode());
}
println!("{:?}", char::from_u32(0x41));
println!("{:?}", char::from_u32(0xD800));
println!("{:?}", char::from_digit(7, 10));
println!("{:?}", char::from_digit(11, 16));
println!("{:?}", char::from(65u8));
println!("{:?}", 'A'.to_ascii_lowercase());
println!("{:?}", 'A'.eq_ignore_ascii_case(&'a'));
println!("{:?}", u8::try_from('é'));
println!("{:?}", u32::from('é'));
println!("{:?}", char::try_from(0x1F600u32));
let mut buf = [0u8; 4];
let s = 'é'.encode_utf8(&mut buf);
println!("{:?}", s); println!("{:?}", buf);
println!("{:?}", ('a'..='e').collect::<String>());
println!("{:?}", ('a'..'e').rev().collect::<Vec<_>>());
println!("{}", '\''.escape_default());
println!("{}", '"'.escape_debug());
println!("{:?} {:?}", '\'', '"');
println!("{}", char::MAX as u32);
println!("{:?}", 'a'.is_digit(16));
println!("{:?}", 'İ'.to_lowercase().collect::<String>());
println!("{:?}", 'ﬁ'.to_uppercase().len());
println!("{}", 'a' < 'b');
println!("{:?}", char::REPLACEMENT_CHARACTER);
println!("{:?}", '\0');
println!("{:?}", '\u{200b}');
let mut c = 'x';
c.make_ascii_uppercase();
println!("{c}");
println!("{:?}", 'a'.is_ascii_lowercase());
}
