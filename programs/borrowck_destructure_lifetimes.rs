// References destructured from tuples keep only their own element's borrow, and struct results keep the
// inputs their named lifetime arguments come from borrowed for as long as the struct is used.
#[derive(Debug)]
struct Token<'a> {
    text: &'a str,
}

struct Pair<'a, 'b> {
    left: &'a str,
    right: &'b str,
}

struct Cursor<'a> {
    rest: &'a str,
}

impl<'a> Cursor<'a> {
    fn new(source: &'a str) -> Self {
        Cursor { rest: source }
    }
    fn word(&mut self) -> Token<'a> {
        let end = self.rest.find(' ').unwrap_or(self.rest.len());
        let (word, rest) = self.rest.split_at(end);
        self.rest = rest.trim_start();
        Token { text: word }
    }
}

fn first<'a>(s: &'a str) -> Token<'a> {
    Token { text: &s[..1] }
}

fn pair<'a, 'b>(left: &'a str, right: &'b str) -> Pair<'a, 'b> {
    Pair { left, right }
}

fn label<'a>(_counter: &'a mut i32) -> Token<'static> {
    Token { text: "label" }
}

fn split<'a>(x: &'a mut i32, y: &'a mut i32) -> (&'a mut i32, &'a mut i32) {
    (x, y)
}

fn main() {
    let mut x = 1;
    let mut y = 2;
    let (a, b) = (&mut x, &mut y);
    *a += 10;
    x += 1;
    *b += 20;
    println!("{x} {y}");

    let (p, q) = split(&mut x, &mut y);
    std::mem::swap(p, q);
    println!("{x} {y}");

    let (name, count, mut list) = (&String::from("temp"), 3, vec![1]);
    list.push(count);
    println!("{name} {list:?}");

    let mut source = String::from("let x");
    let t = first(&source);
    println!("{:?}", t);
    source.push_str(" = 1");
    let n = first(&source).text.len();
    source.push(';');
    println!("{n} {source}");

    let left = String::from("l");
    let mut right = String::from("r");
    let width = {
        let p = pair(&left, &right);
        p.left.len() + p.right.len()
    };
    right.push('!');
    println!("{width} {right}");

    let mut counter = 0;
    let fixed = label(&mut counter);
    counter += 1;
    println!("{} {counter}", fixed.text);

    let mut cursor = Cursor::new(&source);
    let words = [cursor.word(), cursor.word(), cursor.word()];
    println!("{:?}", words.iter().map(|t| t.text).collect::<Vec<_>>());
}
