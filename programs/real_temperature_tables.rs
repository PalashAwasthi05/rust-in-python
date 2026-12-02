fn fahrenheit_to_celsius(f: f64) -> f64 {
    (f - 32.0) * 5.0 / 9.0
}

fn celsius_to_fahrenheit(c: f64) -> f64 {
    c * 9.0 / 5.0 + 32.0
}

fn fibonacci(n: u32) -> u64 {
    let (mut a, mut b) = (0u64, 1u64);
    for _ in 0..n {
        let next = a + b;
        a = b;
        b = next;
    }
    a
}

fn fib_checked(n: u32) -> Option<u64> {
    let (mut a, mut b) = (0u64, 1u64);
    for _ in 0..n {
        let next = a.checked_add(b)?;
        a = b;
        b = next;
    }
    Some(a)
}

const DAYS: [&str; 12] = [
    "first", "second", "third", "fourth", "fifth", "sixth",
    "seventh", "eighth", "ninth", "tenth", "eleventh", "twelfth",
];

const GIFTS: [&str; 12] = [
    "a partridge in a pear tree",
    "two turtle doves",
    "three French hens",
    "four calling birds",
    "five gold rings",
    "six geese a-laying",
    "seven swans a-swimming",
    "eight maids a-milking",
    "nine ladies dancing",
    "ten lords a-leaping",
    "eleven pipers piping",
    "twelve drummers drumming",
];

fn verse(day: usize) -> String {
    let mut s = format!("On the {} day of Christmas my true love sent to me:\n", DAYS[day]);
    for gift in (0..=day).rev() {
        let line = if gift == 0 && day > 0 {
            format!("And {}", GIFTS[0])
        } else {
            let g = GIFTS[gift];
            let mut chars = g.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                None => String::new(),
            }
        };
        s.push_str(&line);
        s.push_str(if gift == 0 { ".\n" } else { ",\n" });
    }
    s
}

fn main() {
    println!("{:>8} | {:>8}", "F", "C");
    println!("{:-<8}-+-{:-<8}", "", "");
    for f in (-40..=212).step_by(36) {
        let c = fahrenheit_to_celsius(f as f64);
        println!("{:>8} | {:>8.2}", f, c);
    }
    for c in [-273.15, -40.0, 0.0, 36.6, 100.0f64] {
        println!("{c:7.2}C = {:7.2}F (rt {:.3})", celsius_to_fahrenheit(c), fahrenheit_to_celsius(celsius_to_fahrenheit(c)));
    }
    let fibs: Vec<u64> = (0..15).map(fibonacci).collect();
    println!("{:?}", fibs);
    println!("fib(90) = {}", fibonacci(90));
    println!("fib(93) = {:?}", fib_checked(93));
    println!("fib(94) = {:?}", fib_checked(94));
    let last_ok = (0..200).take_while(|&n| fib_checked(n).is_some()).last();
    println!("largest n with fib in u64: {:?}", last_ok);
    for day in [0, 1, 11] {
        print!("{}", verse(day));
        println!();
    }
    let total_gifts: usize = (1..=12).map(|d| (1..=d).sum::<usize>()).sum();
    println!("total gifts: {total_gifts}");
    println!("{:e} {:E} {:.2e}", 1234.5f64, 0.00012f64, fibonacci(80) as f64);
    println!("{:+.1} {:08.3} {:<10.1}|", 3.14159f64, -2.5f64, 1e3f64);
}
