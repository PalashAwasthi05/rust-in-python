// error: cannot borrow 's' while 's' is immutably borrowed
struct Token<'a> {
    text: &'a str,
}

fn parse<'a>(s: &'a str) -> Token<'a> {
    Token { text: &s[0..1] }
}

fn main() {
    let mut s = String::from("hello");
    let t = parse(&s);
    s.push('x');
    println!("{}", t.text);
}
