#[derive(Debug, Clone, Copy)]
struct Point {
    x: i32,
    y: i32,
}

#[derive(Debug)]
enum Color {
    Rgb(u8, u8, u8),
    Hsv(u16, u8, u8),
}

#[derive(Debug)]
enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
    ChangeColor(Color),
    Hello { id: u32 },
}

fn describe(msg: &Message) -> String {
    match msg {
        Message::Quit => "quit".to_string(),
        Message::Move { x: 0, y } => format!("vertical move to {y}"),
        Message::Move { x, y: 0 } => format!("horizontal move to {x}"),
        Message::Move { x, y } if x == y => format!("diagonal {x}"),
        Message::Move { x, y } => format!("move to ({x}, {y})"),
        Message::Write(text) if text.is_empty() => "empty write".into(),
        Message::Write(text) => format!("write {:?} ({} bytes)", text, text.len()),
        Message::ChangeColor(Color::Rgb(r, g, b)) => format!("rgb #{r:02x}{g:02x}{b:02X}"),
        Message::ChangeColor(Color::Hsv(h, s, v)) => format!("hsv({h}, {s}%, {v}%)"),
        Message::Hello { id: id_variable @ 3..=7 } => format!("Found an id in range: {id_variable}"),
        Message::Hello { id: 10..=12 } => "Found an id in another range".to_string(),
        Message::Hello { id } => format!("Found some other id: {id}"),
    }
}

fn classify(n: i64) -> &'static str {
    match n {
        i64::MIN..=-1 => "negative",
        0 => "zero",
        1 | 2 | 3 => "small",
        4..=99 => "medium",
        _ => "large",
    }
}

fn slice_shape(values: &[i32]) -> String {
    match values {
        [] => "empty".into(),
        [one] => format!("one: {one}"),
        [first, .., last] if first == last => format!("bookends {first}"),
        [first, middle @ .., last] => format!("{first}..{last} with {} inside: {middle:?}", middle.len()),
    }
}

fn main() {
    let messages = vec![
        Message::Quit,
        Message::Move { x: 0, y: 5 },
        Message::Move { x: 3, y: 0 },
        Message::Move { x: 4, y: 4 },
        Message::Move { x: -1, y: 2 },
        Message::Write(String::new()),
        Message::Write("héllo".into()),
        Message::ChangeColor(Color::Rgb(255, 10, 171)),
        Message::ChangeColor(Color::Hsv(240, 50, 75)),
        Message::Hello { id: 5 },
        Message::Hello { id: 11 },
        Message::Hello { id: 42 },
    ];
    for m in &messages {
        println!("{}", describe(m));
    }
    for n in [-5, 0, 2, 50, 1000] {
        print!("{} ", classify(n));
    }
    println!();
    for v in [&[][..], &[7], &[1, 2, 1], &[1, 2, 3, 4]] {
        println!("{}", slice_shape(v));
    }
    let p = Point { x: 0, y: 7 };
    let Point { x: a, y: b } = p;
    println!("{a} {b}");
    match p {
        Point { x, y: 0 } => println!("On the x axis at {x}"),
        Point { x: 0, y } => println!("On the y axis at {y}"),
        Point { x, y } => println!("On neither axis: ({x}, {y})"),
    }
    let ((feet, inches), Point { x, y }) = ((3, 10), Point { x: 3, y: -10 });
    println!("{feet}'{inches}\" {x},{y}");
    let points = vec![Point { x: 1, y: 2 }, Point { x: -3, y: 4 }, Point { x: 5, y: -6 }];
    let sum_sq: i32 = points.iter().map(|&Point { x, y }| x * x + y * y).sum();
    println!("sum of squares {sum_sq}");
    let mut stack = vec![1, 2, 3];
    while let Some(top) = stack.pop() {
        print!("{top} ");
    }
    println!();
    for (index, value) in ['a', 'b', 'c'].iter().enumerate() {
        print!("{value} is at index {index}; ");
    }
    println!();
    let numbers = (2, 4, 8, 16, 32);
    let (first, .., last) = numbers;
    let (_, second, ..) = numbers;
    println!("{first} {second} {last}");
    let mut setting_value = Some(5);
    let new_setting_value = Some(10);
    match (setting_value, new_setting_value) {
        (Some(_), Some(_)) => println!("Can't overwrite an existing customized value"),
        _ => setting_value = new_setting_value,
    }
    println!("setting is {setting_value:?}");
    let x = 4;
    let y = false;
    match x {
        4 | 5 | 6 if y => println!("yes"),
        _ => println!("no"),
    }
    let robot_name = Some(String::from("Bors"));
    if let Some(ref name) = robot_name {
        println!("Name: {name}");
    }
    println!("still have {robot_name:?}");
    let c = 'k';
    let kind = match c {
        'a'..='j' => "early ASCII letter",
        'k'..='z' => "late ASCII letter",
        _ => "something else",
    };
    println!("{kind}");
    let pair = (2, -2);
    match pair {
        (x, y) if x + y == 0 => println!("These are opposites"),
        (x, _) if x % 2 == 1 => println!("The first one is odd"),
        _ => println!("No correlation..."),
    }
    let msg = &messages[6];
    if let Message::Write(s) = msg {
        if let [b'h', rest @ ..] = s.as_bytes() {
            println!("starts with h, {} more bytes", rest.len());
        }
    }
    let nested = Some(Ok::<i32, String>(3));
    if let Some(Ok(n @ 1..=5)) = nested {
        println!("nested {n}");
    }
    let arr = [[1, 2], [3, 4]];
    let [[a1, _], [_, d1]] = arr;
    println!("{a1} {d1}");
    let refs = &(1, "two");
    let &(num, word) = refs;
    println!("{num} {word}");
}
