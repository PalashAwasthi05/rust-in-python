// error: cannot borrow 's' while 's' is immutably borrowed
struct Lexer<'a> {
    chars: std::iter::Peekable<std::str::Chars<'a>>,
}

fn main() {
    let mut s = String::from("abc");
    let mut lexer = Lexer { chars: s.chars().peekable() };
    s.push('d');
    println!("{:?}", lexer.chars.next());
}
