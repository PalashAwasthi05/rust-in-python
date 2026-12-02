fn is_divisible_by(lhs: u32, rhs: u32) -> bool {
    if rhs == 0 {
        return false;
    }
    lhs % rhs == 0
}

fn fizzbuzz(n: u32) -> String {
    match (is_divisible_by(n, 3), is_divisible_by(n, 5)) {
        (true, true) => "fizzbuzz".to_string(),
        (true, false) => "fizz".to_string(),
        (false, true) => "buzz".to_string(),
        _ => n.to_string(),
    }
}

fn apply<F>(f: F)
where
    F: FnOnce(),
{
    f();
}

fn apply_to_3<F>(f: F) -> i32
where
    F: Fn(i32) -> i32,
{
    f(3)
}

fn call_me<F: Fn()>(f: F) {
    f();
}

fn function() {
    println!("I'm a function!");
}

fn create_fnmut() -> impl FnMut() {
    let text = "FnMut".to_owned();
    let mut calls = 0;
    move || {
        calls += 1;
        println!("This is a: {} (call {})", text, calls)
    }
}

fn create_fnonce() -> impl FnOnce() -> String {
    let text = "FnOnce".to_owned();
    move || text + "!"
}

fn sum_odd_numbers(up_to: u32) -> u32 {
    let mut acc = 0;
    for i in 0.. {
        let addition: u32 = match i % 2 == 1 {
            true => i,
            false => continue,
        };
        if i >= up_to {
            break;
        }
        acc += addition;
    }
    acc
}

fn age() -> u32 {
    15
}

fn some_number() -> Option<u32> {
    Some(42)
}

fn main() {
    let line: Vec<String> = (1..=15).map(fizzbuzz).collect();
    println!("{}", line.join(" "));
    let n = 5;
    let big_n = if n < 10 && n > -10 { 10 * n } else { n / 2 };
    println!("{} -> {}", n, big_n);
    let mut count = 0u32;
    println!("Let's count until infinity!");
    loop {
        count += 1;
        if count == 3 {
            println!("three");
            continue;
        }
        println!("{}", count);
        if count == 5 {
            println!("OK, that's enough");
            break;
        }
    }
    'outer: loop {
        println!("Entered the outer loop");
        #[allow(unused_labels)]
        'inner: loop {
            println!("Entered the inner loop");
            break 'outer;
        }
    }
    let mut counter = 0;
    let result = loop {
        counter += 1;
        if counter == 10 {
            break counter * 2;
        }
    };
    println!("result {result}");
    let mut names = vec!["Bob", "Frank", "Ferris"];
    for name in names.iter_mut() {
        *name = match name {
            &mut "Ferris" => "There is a rustacean among us!",
            _ => "Hello",
        }
    }
    println!("names: {:?}", names);
    match age() {
        0 => println!("I haven't celebrated my first birthday yet"),
        n @ 1..=12 => println!("I'm a child of age {:?}", n),
        n @ 13..=19 => println!("I'm a teen of age {:?}", n),
        n => println!("I'm an old person of age {:?}", n),
    }
    match some_number() {
        Some(n @ 42) => println!("The Answer: {}!", n),
        Some(n) => println!("Not interesting... {}", n),
        _ => (),
    }
    let mut optional = Some(0);
    while let Some(i) = optional {
        if i > 9 {
            println!("Greater than 9, quit!");
            optional = None;
        } else {
            print!("{i} ");
            optional = Some(i + 3);
        }
    }
    println!();
    let greeting = "hello";
    let mut farewell = "goodbye".to_owned();
    let diary = || {
        println!("I said {}.", greeting);
        farewell.push_str("!!!");
        println!("Then I screamed {}.", farewell);
        std::mem::drop(farewell);
    };
    apply(diary);
    let double = |x| 2 * x;
    println!("3 doubled: {}", apply_to_3(double));
    let closure = || println!("I'm a closure!");
    call_me(closure);
    call_me(function);
    let mut fn_mut = create_fnmut();
    fn_mut();
    fn_mut();
    println!("{}", create_fnonce()());
    println!("Find the sum of all the numbers with odd squares under 1000");
    let upper = 1000;
    let mut acc = 0;
    for n in 0.. {
        let n_squared = n * n;
        if n_squared >= upper {
            break;
        } else if n_squared % 2 == 1 {
            acc += n_squared;
        }
    }
    println!("imperative style: {}", acc);
    let sum_of_squared_odd_numbers: u32 = (0..)
        .map(|n| n * n)
        .take_while(|&n_squared| n_squared < upper)
        .filter(|&n_squared| n_squared % 2 == 1)
        .sum();
    println!("functional style: {}", sum_of_squared_odd_numbers);
    println!("Sum of odd numbers up to 9 (excluding): {}", sum_odd_numbers(9));
    let vec1 = vec![1, 2, 3];
    let vec2 = vec![4, 5, 6];
    println!("2 in vec1: {}", vec1.iter().any(|&x| x == 2));
    println!("2 in vec2: {}", vec2.into_iter().any(|x| x == 2));
    let array1 = [1, 2, 3];
    let mut iter = array1.iter();
    println!("Find 2 in array1: {:?}", iter.find(|&&x| x == 2));
    println!("next after find: {:?}", iter.next());
    let index_of_first_even_number = array1.iter().position(|&x| x % 2 == 0);
    println!("{:?}", index_of_first_even_number);
    let x: Option<i32> = None;
    let y = x.map_or_else(|| -1, |v| v * 2);
    println!("{y}");
}
