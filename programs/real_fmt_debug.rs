use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};
use std::fmt;

#[derive(Debug, Clone, PartialEq)]
enum Shape {
    Circle { r: f64 },
    Rect(f64, f64),
    Empty,
    Group(Vec<Shape>),
}

#[derive(Debug, Default)]
struct Unit;

#[derive(Debug)]
struct Wrapper(i32, &'static str);

#[derive(Debug)]
struct Scene<'a> {
    name: &'a str,
    shapes: Vec<Shape>,
    tags: BTreeMap<&'a str, Option<u8>>,
    origin: (i32, i32),
    unit: Unit,
    nothing: Option<Box<Scene<'a>>>,
    flags: [bool; 2],
}

struct Hex(u32);

impl fmt::Debug for Hex {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        if f.alternate() { write!(f, "Hex({:#x})", self.0) } else { write!(f, "0x{:x}", self.0) }
    }
}

struct Point { x: i32, y: i32 }

impl fmt::Debug for Point {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Point").field("x", &self.x).field("y", &self.y).finish()
    }
}

struct Pair(i32, String);
impl fmt::Debug for Pair {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.debug_tuple("Pair").field(&self.0).field(&self.1).finish()
    }
}

struct Bag(Vec<(String, i32)>);
impl fmt::Debug for Bag {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.debug_map().entries(self.0.iter().map(|(k, v)| (k, v))).finish()
    }
}

struct Set(Vec<i32>);
impl fmt::Debug for Set {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.debug_set().entries(&self.0).finish()?;
        f.debug_list().entry(&1).entries(self.0.iter().rev()).finish()
    }
}

struct Opaque;
impl fmt::Debug for Opaque {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.debug_struct("Opaque").field("visible", &true).finish_non_exhaustive()
    }
}

fn main() {
    let mut tags = BTreeMap::new();
    tags.insert("color", Some(3));
    tags.insert("alpha", None);
    let scene = Scene {
        name: "demo \"one\"",
        shapes: vec![Shape::Circle { r: 1.0 }, Shape::Rect(2.0, 0.5), Shape::Empty, Shape::Group(vec![Shape::Empty, Shape::Circle { r: -0.0 }])],
        tags,
        origin: (-1, 2),
        unit: Unit,
        nothing: None,
        flags: [true, false],
    };
    println!("{:?}", scene);
    println!("{:#?}", scene);
    println!("{:?} {:#?}", Wrapper(1, "w"), Wrapper(-2, "\t"));
    println!("{:?}", "tab\there \"quoted\" back\\slash nl\n cr\r nul\0 bell\x07 del\x7f");
    println!("{:?} {:?} {:?} {:?} {:?}", 'a', '\'', '"', '\n', '\u{0}');
    println!("{:?}", "unicode: héllo wörld 日本 🦀 \u{200b} \u{feff} \u{301} e\u{301}");
    println!("{:?} {:?}", '\u{301}', '\u{10ffff}');
    println!("{:?}", String::from("ß and ﬁ"));
    println!("{:?} {:#?}", Hex(255), Hex(4096));
    println!("{:?}", Point { x: 1, y: -2 });
    println!("{:#?}", Point { x: 3, y: 4 });
    println!("{:?} {:#?}", Pair(1, "a".into()), Pair(2, "b".into()));
    let bag = Bag(vec![("k1".into(), 1), ("k2".into(), 2)]);
    println!("{:?}", bag);
    println!("{:#?}", bag);
    println!("{:?}", Set(vec![3, 1]));
    println!("{:?} {:#?}", Opaque, Opaque);
    let nested: Vec<Option<Result<(u8, char), String>>> = vec![Some(Ok((1, 'x'))), None, Some(Err("bad".into()))];
    println!("{:?}", nested);
    println!("{:#?}", nested);
    let mut hm: HashMap<&str, Vec<i32>> = HashMap::new();
    hm.insert("only", vec![1, 2]);
    println!("{:?} {:#?}", hm, hm);
    let hs: HashSet<u8> = [7].into_iter().collect();
    let bs: BTreeSet<&str> = ["b", "a", "c"].into_iter().collect();
    let dq: VecDeque<i32> = (1..4).collect();
    println!("{:?} {:?} {:?}", hs, bs, dq);
    println!("{:#?}", bs);
    println!("{:?} {:#?}", (), (1,));
    println!("{:#?}", (1, "two", [3.0, 4.5], Some(Unit)));
    let empty: Vec<i32> = vec![];
    let empty_map: BTreeMap<i32, i32> = BTreeMap::new();
    println!("{:?} {:#?} {:?} {:#?}", empty, empty, empty_map, empty_map);
    println!("{:?}", Box::new(Shape::Rect(1.0, 1e-10)));
    println!("{:?}", std::rc::Rc::new(std::cell::RefCell::new(vec![Unit])));
    println!("{:?}", std::cell::Cell::new(5));
    println!("{:>10?}|{:<8?}|{:^12?}", Some(1), "ab", (1, 2));
    println!("{:08.2?} {:+?} {:#x?} {:#X?}", vec![1.0, -2.5], vec![1, -1], vec![255, 16], (10u8, 11u8));
    println!("{:?} {:?}", &&&5, &mut 6);
    println!("{:?}", ["a"; 3].iter().map(|s| s.to_string() + "!").collect::<Vec<_>>());
    println!("{:?}", b"bytes\n\x00\xff");
    println!("{:?}", "bytes".as_bytes());
    println!("{:?} {:?}", 1..5, ..=3);
    println!("{:?} {:?}", std::cmp::Ordering::Less, Some(std::cmp::Reverse(3)));
    println!("{:?}", "x".parse::<i32>());
    println!("{:?}", "1.5x".parse::<f64>());
    println!("{:?}", u8::try_from(300i32));
    println!("{:?}", "é".chars().next());
}
