use std::fmt::Display;

fn largest<T: PartialOrd>(list: &[T]) -> &T {
    let mut largest = &list[0];
    for item in list {
        if item > largest {
            largest = item;
        }
    }
    largest
}

#[derive(Debug)]
struct Point<T, U> {
    x: T,
    y: U,
}

impl<T: Clone, U> Point<T, U> {
    fn mixup<V, W>(self, other: Point<V, W>) -> Point<T, W> {
        Point { x: self.x, y: other.y }
    }
    fn x(&self) -> &T {
        &self.x
    }
}

impl Point<f32, f32> {
    fn distance_from_origin(&self) -> f32 {
        (self.x.powi(2) + self.y.powi(2)).sqrt()
    }
}

pub trait Summary {
    fn summarize_author(&self) -> String;
    fn summarize(&self) -> String {
        format!("(Read more from {}...)", self.summarize_author())
    }
}

pub struct NewsArticle {
    pub headline: String,
    pub location: String,
    pub author: String,
}

impl Summary for NewsArticle {
    fn summarize_author(&self) -> String {
        self.author.clone()
    }
    fn summarize(&self) -> String {
        format!("{}, by {} ({})", self.headline, self.author, self.location)
    }
}

pub struct Tweet {
    pub username: String,
    pub content: String,
    pub reply: bool,
    pub retweet: bool,
}

impl Summary for Tweet {
    fn summarize_author(&self) -> String {
        format!("@{}", self.username)
    }
}

pub fn notify(item: &impl Summary) {
    println!("Breaking news! {}", item.summarize());
}

fn returns_summarizable(n: u32) -> impl Summary {
    Tweet { username: format!("bot{n}"), content: "beep".into(), reply: false, retweet: n % 2 == 0 }
}

fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}

fn longest_with_an_announcement<'a, T>(x: &'a str, y: &'a str, ann: T) -> &'a str
where
    T: Display,
{
    println!("Announcement! {ann}");
    longest(x, y)
}

struct ImportantExcerpt<'a> {
    part: &'a str,
}

impl<'a> ImportantExcerpt<'a> {
    fn level(&self) -> i32 {
        3
    }
    fn announce_and_return_part(&self, announcement: &str) -> &str {
        println!("Attention please: {announcement}");
        self.part
    }
}

struct Pair<T> {
    x: T,
    y: T,
}

impl<T: Display + PartialOrd> Pair<T> {
    fn cmp_display(&self) {
        if self.x >= self.y {
            println!("The largest member is x = {}", self.x);
        } else {
            println!("The largest member is y = {}", self.y);
        }
    }
}

fn main() {
    println!("{}", largest(&[34, 50, 25, 100, 65]));
    println!("{}", largest(&['y', 'm', 'a', 'q']));
    println!("{}", largest(&[1.5, -2.0, 0.25]));
    println!("{}", largest(&["delta", "alpha", "omega", "beta"]));
    let p1 = Point { x: 5, y: 10.4 };
    let p2 = Point { x: "Hello", y: 'c' };
    println!("p1.x = {}", p1.x());
    let p3 = p1.mixup(p2);
    println!("p3.x = {}, p3.y = {}, {:?}", p3.x, p3.y, p3);
    println!("{:.4}", Point { x: 3.0f32, y: 4.0f32 }.distance_from_origin());
    let tweet = Tweet { username: "horse_ebooks".into(), content: "of course".into(), reply: false, retweet: false };
    println!("1 new tweet: {} [{}; reply={} rt={}]", tweet.summarize(), tweet.content, tweet.reply, tweet.retweet);
    let article = NewsArticle {
        headline: "Penguins win the Stanley Cup Championship!".into(),
        location: "Pittsburgh, PA, USA".into(),
        author: "Iceburgh".into(),
    };
    notify(&article);
    notify(&returns_summarizable(4));
    let items: Vec<Box<dyn Summary>> = vec![Box::new(tweet), Box::new(article)];
    for it in items.iter() {
        println!("- {}", it.summarize_author());
    }
    let string1 = String::from("long string is long");
    let result;
    {
        let string2 = String::from("xyz");
        result = longest(string1.as_str(), string2.as_str()).to_string();
    }
    println!("The longest string is {result}");
    println!("{}", longest_with_an_announcement("ab", "abc", 42));
    let novel = String::from("Call me Ishmael. Some years ago...");
    let first_sentence = novel.split('.').next().expect("Could not find a '.'");
    let i = ImportantExcerpt { part: first_sentence };
    println!("{} {}", i.level(), i.announce_and_return_part("hey"));
    Pair { x: 3, y: 9 }.cmp_display();
    Pair { x: "pear", y: "apple" }.cmp_display();
    let s: &'static str = "I have a static lifetime.";
    println!("{s}");
}
