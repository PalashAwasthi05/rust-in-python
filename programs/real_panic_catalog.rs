use std::cell::RefCell;
use std::collections::HashMap;
use std::panic;

fn message(payload: &Box<dyn std::any::Any + Send>) -> String {
    if let Some(s) = payload.downcast_ref::<&str>() {
        format!("&str: {s}")
    } else if let Some(s) = payload.downcast_ref::<String>() {
        format!("String: {s}")
    } else {
        "unknown payload".to_string()
    }
}

fn check<F: FnOnce() -> R + panic::UnwindSafe, R: std::fmt::Debug>(name: &str, f: F) {
    match panic::catch_unwind(f) {
        Ok(v) => println!("{name:>14}: ok {v:?}"),
        Err(p) => println!("{name:>14}: panicked with {}", message(&p)),
    }
}

fn black_box<T>(x: T) -> T {
    std::hint::black_box(x)
}

fn main() {
    panic::set_hook(Box::new(|_| {}));
    let big = black_box(i32::MAX);
    let small = black_box(i32::MIN);
    let zero = black_box(0i32);
    let bits = black_box(40u32);
    check("add", || big + 1);
    check("sub", || small - 1);
    check("mul", || big * 2);
    check("neg", || -small);
    check("shl", || 1i32 << bits);
    check("shr", || 1u8 >> black_box(8u32));
    check("div zero", || 10 / zero);
    check("rem zero", || 10 % zero);
    check("div overflow", || small / black_box(-1));
    check("rem overflow", || small % black_box(-1));
    check("abs", || small.abs());
    check("pow", || black_box(3u8).pow(6));
    check("u8 add", || black_box(200u8) + black_box(100u8));
    check("usize sub", || black_box(3usize) - black_box(4usize));
    check("i64 mul", || black_box(i64::MAX) * black_box(3i64));
    check("cast ok", || black_box(300i32) as u8);
    let v = vec![1, 2, 3];
    check("index", || v[black_box(5)]);
    check("array idx", || [10, 20][black_box(2)]);
    check("slice end", || v[..black_box(10)].len());
    check("slice order", || v[black_box(2)..black_box(1)].len());
    check("str boundary", || &"héllo"[..black_box(2)] == "h");
    check("none", || None::<i32>.unwrap());
    check("expect", || None::<i32>.expect("value should be present"));
    check("err unwrap", || "abc".parse::<i32>().unwrap());
    check("err expect", || "".parse::<u8>().expect("parse failed"));
    check("unwrap_err", || Ok::<i32, String>(3).unwrap_err());
    check("remove", || black_box(vec![1, 2, 3]).remove(5));
    check("insert", || black_box(vec![1, 2, 3]).insert(9, 0));
    check("swap_remove", || black_box(Vec::<u8>::new()).swap_remove(0));
    check("split_at", || v.split_at(black_box(4)).0.len());
    check("map index", || {
        let m: HashMap<&str, i32> = HashMap::new();
        m["missing"]
    });
    let cell = RefCell::new(5);
    check("borrow_mut", panic::AssertUnwindSafe(|| {
        let _a = cell.borrow();
        *cell.borrow_mut() += 1;
    }));
    check("borrow", panic::AssertUnwindSafe(|| {
        let _a = cell.borrow_mut();
        *cell.borrow()
    }));
    check("explicit", || -> i32 { panic!("custom {} message", 42) });
    check("literal", || -> i32 { panic!("just a literal") });
    check("unreachable", || -> i32 { unreachable!("state {}", 7) });
    check("todo", || -> i32 { todo!() });
    check("unimplemented", || -> i32 { unimplemented!("not yet: {}", "soon") });
    check("assert", || assert!(black_box(1) == 2, "math is {} broken", "very"));
    check("assert plain", || assert!(black_box(false)));
    check("assert_eq", || assert_eq!(black_box(1 + 1), 3));
    check("assert_ne", || assert_ne!(black_box("a"), "a", "should differ"));
    check("chunks zero", || v.chunks(black_box(0)).count());
    check("step_by zero", || (0..10).step_by(black_box(0)).count());
    check("from_digit", || std::char::from_digit(1, black_box(40)));
    check("checked ok", || big.checked_add(1).unwrap_or(-1));
    check("panic_any", || -> i32 { std::panic::panic_any(17u8) });
    let _ = panic::take_hook();
    println!("done; cell = {}", cell.borrow());
    let total: i32 = v.iter().sum::<i32>() + black_box(big);
    println!("unreachable {total}");
}
