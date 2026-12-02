struct Holder<'a> {
    reference: &'a mut i32,
}

struct View<'a> {
    data: &'a [i32],
    label: &'static str,
}

enum Slot<'a> {
    Full(&'a mut String),
    Empty,
}

fn view_of(data: &Vec<i32>) -> View<'_> {
    View { data, label: "view" }
}

fn bump(holder: Holder) {
    *holder.reference += 10;
}

fn main() {
    let mut value = 1;
    let holder = (1, &mut value);
    *holder.1 += 1;
    let shared = &value;
    println!("{shared}");

    let mut count = 5;
    let mut holder = Holder { reference: &mut count };
    *holder.reference += 1;
    let mut other = 100;
    holder = Holder { reference: &mut other };
    *holder.reference += 1;
    println!("{count} {other}");
    bump(Holder { reference: &mut count });
    println!("{count}");

    let mut numbers = vec![1, 2, 3];
    let view = view_of(&numbers);
    println!("{} {:?}", view.label, view.data);
    numbers.push(4);
    let view = view_of(&numbers);
    let longest = view.data.len();
    numbers.push(5);
    println!("{longest} {numbers:?}");

    let mut text = String::from("a");
    let slot = Slot::Full(&mut text);
    if let Slot::Full(inner) = slot {
        inner.push('b');
    }
    text.push('c');
    let empty: Slot = Slot::Empty;
    println!("{text} {}", matches!(empty, Slot::Empty));

    let (mut left, mut right) = (1, 2);
    let pair = [&mut left, &mut right];
    for item in pair {
        *item *= 10;
    }
    println!("{left} {right}");

    let mut name = String::from("n");
    let wrapped = Some(&mut name);
    if let Some(inner) = wrapped {
        inner.push('!');
    }
    println!("{name}");

    let first = String::from("first");
    let r: &String;
    {
        let holder = (0, &first);
        r = holder.1;
    }
    println!("{r}");
}
