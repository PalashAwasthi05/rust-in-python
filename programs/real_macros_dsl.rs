use std::collections::BTreeMap;

macro_rules! my_vec {
    () => { Vec::new() };
    ($elem:expr; $n:expr) => { std::vec::from_elem($elem, $n) };
    ($($x:expr),+ $(,)?) => {{
        let mut temp_vec = Vec::new();
        $(temp_vec.push($x);)+
        temp_vec
    }};
}

macro_rules! hashmap {
    ($($key:expr => $value:expr),* $(,)?) => {{
        let mut map = BTreeMap::new();
        $(map.insert($key, $value);)*
        map
    }};
}

macro_rules! max {
    ($x:expr) => { $x };
    ($x:expr, $($rest:expr),+) => {{
        let a = $x;
        let b = max!($($rest),+);
        if a > b { a } else { b }
    }};
}

macro_rules! count {
    () => { 0usize };
    ($head:tt $($tail:tt)*) => { 1usize + count!($($tail)*) };
}

macro_rules! make_struct {
    ($name:ident { $($field:ident : $ty:ty = $default:expr),* $(,)? }) => {
        #[derive(Debug, Clone, PartialEq)]
        struct $name {
            $($field: $ty),*
        }
        impl $name {
            fn new() -> Self {
                $name { $($field: $default),* }
            }
            fn field_names() -> &'static [&'static str] {
                &[$(stringify!($field)),*]
            }
        }
    };
}

macro_rules! calculate {
    (eval $e:expr) => {
        {
            let val: usize = $e;
            println!("{} = {}", stringify!($e), val);
        }
    };
    (eval $e:expr, $(eval $es:expr),+) => {{
        calculate! { eval $e }
        calculate! { $(eval $es),+ }
    }};
}

macro_rules! impl_shape {
    ($($t:ident => $area:expr),* $(,)?) => {
        $(
            impl Shape for $t {
                fn area(&self) -> f64 {
                    let f: fn(&$t) -> f64 = $area;
                    f(self)
                }
                fn name(&self) -> &'static str {
                    stringify!($t)
                }
            }
        )*
    };
}

macro_rules! test_cases {
    ($func:ident: $($input:expr => $expected:expr),+) => {
        $(
            let got = $func($input);
            println!("{}({:?}) = {:?} {}", stringify!($func), $input, got, if got == $expected { "ok" } else { "FAIL" });
        )+
    };
}

trait Shape {
    fn area(&self) -> f64;
    fn name(&self) -> &'static str;
}

struct Circle(f64);
struct Square(f64);
struct Tri(f64, f64);

impl_shape! {
    Circle => |c| 3.14159 * c.0 * c.0,
    Square => |s| s.0 * s.0,
    Tri => |t| 0.5 * t.0 * t.1,
}

make_struct!(Settings { verbose: bool = false, level: u8 = 3, name: String = String::from("default") });

fn double(x: i32) -> i32 {
    x * 2
}

fn main() {
    let v: Vec<i32> = my_vec![1, 2, 3,];
    let e: Vec<u8> = my_vec![];
    let z = my_vec![0u8; 4];
    println!("{v:?} {e:?} {z:?}");
    let m = hashmap! { "one" => 1, "two" => 2, "three" => 3 };
    println!("{m:?}");
    println!("{}", max!(3, 9, 2, 7));
    println!("{}", max!("pear", "apple"));
    println!("{}", count!(a b c d e));
    let mut s = Settings::new();
    println!("{s:?} {:?}", Settings::field_names());
    s.level += 1;
    println!("{} {}", s == Settings::new(), s.level);
    calculate! {
        eval 1 + 2,
        eval (1 + 2) * (3 / 4),
        eval 7 * 6
    }
    let shapes: Vec<Box<dyn Shape>> = vec![Box::new(Circle(1.5)), Box::new(Square(2.0)), Box::new(Tri(3.0, 4.0))];
    for sh in &shapes {
        println!("{:>6}: {:.3}", sh.name(), sh.area());
    }
    test_cases!(double: 2 => 4, -3 => -6, 0 => 1);
    println!("{}", concat!("a", 1, 2.5, true, 'c'));
    println!("{}", stringify!(x + y * (z - 1)));
    let line = line!();
    println!("{}", line > 0);
    assert!(v.len() == 3, "length was {}", v.len());
    assert_ne!(v[0], v[1], "elements should differ");
    debug_assert!(true);
    let r: Result<(), String> = (|| {
        if v.is_empty() {
            return Err(format!("empty at {}", line!()));
        }
        Ok(())
    })();
    println!("{r:?}");
    println!("{}", format_args!("{} + {} = {}", 2, 2, 2 + 2));
    let width = 10;
    println!("[{:^width$}] [{:>1$}] [{:*<w2$.p$}]", "mid", 6, 3.14159, w2 = 9, p = 2);
}
