struct ToDrop {
    name: String,
}

impl Drop for ToDrop {
    fn drop(&mut self) {
        println!("ToDrop({}) is being dropped", self.name);
    }
}

fn make(name: &str) -> ToDrop {
    ToDrop { name: name.to_string() }
}

fn destroy_box(c: Box<i32>) {
    println!("Destroying a box that contains {}", c);
}

fn eat_box_i32(boxed_i32: Box<i32>) {
    println!("Destroying box that contains {}", boxed_i32);
}

fn borrow_i32(borrowed_i32: &i32) {
    println!("This int is: {}", borrowed_i32);
}

#[derive(Clone, Copy)]
struct Book {
    author: &'static str,
    title: &'static str,
    year: u32,
}

fn borrow_book(book: &Book) {
    println!("I immutably borrowed {} - {} edition", book.title, book.year);
}

fn new_edition(book: &mut Book) {
    book.year = 2014;
    println!("I mutably borrowed {} - {} edition", book.title, book.year);
}

#[derive(Debug)]
struct Person {
    name: String,
    age: Box<u8>,
}

fn longest_line<'a>(text: &'a str) -> Option<&'a str> {
    text.lines().max_by_key(|l| l.len())
}

struct Parser<'t> {
    text: &'t str,
    pos: usize,
}

impl<'t> Parser<'t> {
    fn next_word(&mut self) -> Option<&'t str> {
        let rest = &self.text[self.pos..];
        let rest_trim = rest.trim_start();
        if rest_trim.is_empty() {
            return None;
        }
        let start = self.pos + (rest.len() - rest_trim.len());
        let end = rest_trim.find(' ').map(|i| start + i).unwrap_or(self.text.len());
        self.pos = end;
        Some(&self.text[start..end])
    }
}

fn main() {
    let _a = make("a");
    {
        let _b = make("b");
        {
            let _c = make("c");
            let _d = make("d");
            println!("Exiting block B");
        }
        println!("Just exited block B");
        println!("Exiting block A");
    }
    println!("Just exited block A");
    let moved = make("moved");
    drop(moved);
    let mut reassigned = make("first");
    reassigned = make("second");
    println!("reassigned to {}", reassigned.name);
    let v = vec![make("v1"), make("v2")];
    let kept: Vec<ToDrop> = v.into_iter().filter(|t| t.name == "v2").collect();
    println!("kept {}", kept.len());
    let opt = Some(make("in option"));
    if let Some(ref t) = opt {
        println!("peeking {}", t.name);
    }
    let x = 5u32;
    let y = x;
    println!("x is {}, and y is {}", x, y);
    let a = Box::new(5i32);
    println!("a contains: {}", a);
    let b = a;
    destroy_box(b);
    let boxed_i32 = Box::new(5_i32);
    let stacked_i32 = 6_i32;
    borrow_i32(&boxed_i32);
    borrow_i32(&stacked_i32);
    {
        let _ref_to_i32: &i32 = &boxed_i32;
        borrow_i32(_ref_to_i32);
    }
    eat_box_i32(boxed_i32);
    let immutabook = Book { author: "Douglas Hofstadter", title: "Gödel, Escher, Bach", year: 1979 };
    let mut mutabook = immutabook;
    borrow_book(&immutabook);
    borrow_book(&mutabook);
    new_edition(&mut mutabook);
    println!("{} by {}", immutabook.year, mutabook.author);
    let person = Person { name: String::from("Alice"), age: Box::new(20) };
    let Person { name, ref age } = person;
    println!("The person's age is {}", age);
    println!("The person's name is {}", name);
    println!("The person's age from person struct is {}", person.age);
    let text = "short\na much longer line here\nmid line";
    println!("{:?}", longest_line(text));
    let mut p = Parser { text: "  alpha beta   gamma ", pos: 0 };
    let mut words = Vec::new();
    while let Some(w) = p.next_word() {
        words.push(w);
    }
    println!("{words:?}");
    let mut point = (0i32, 0i32);
    {
        let (ref mut px, _) = point;
        *px = 10;
    }
    let r = &mut point.1;
    *r -= 3;
    println!("point is {:?}", point);
    std::mem::forget(make("forgotten"));
    let swapped = std::mem::replace(&mut reassigned, make("third"));
    println!("swapped out {}", swapped.name);
    println!("end of main");
}
