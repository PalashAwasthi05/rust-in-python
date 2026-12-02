use std::panic::{self, AssertUnwindSafe};
use std::sync::{Arc, Mutex};
use std::thread;

#[derive(Debug)]
struct Custom(u32);

fn describe(payload: &Box<dyn std::any::Any + Send>) -> String {
    if let Some(text) = payload.downcast_ref::<&str>() {
        format!("str: {text}")
    } else if let Some(text) = payload.downcast_ref::<String>() {
        format!("String: {text}")
    } else if let Some(custom) = payload.downcast_ref::<Custom>() {
        format!("custom: {}", custom.0)
    } else {
        String::from("unknown")
    }
}

fn divide(a: i32, b: i32) -> i32 {
    if b == 0 {
        panic!("division by zero");
    }
    a / b
}

fn main() {
    let ok = panic::catch_unwind(|| divide(10, 2));
    println!("{:?}", ok);

    let literal = panic::catch_unwind(|| divide(1, 0));
    println!("{}", describe(&literal.unwrap_err()));

    let formatted = panic::catch_unwind(|| -> i32 { panic!("bad value {}", 42) });
    println!("{}", describe(&formatted.unwrap_err()));

    let custom = panic::catch_unwind(|| panic::panic_any(Custom(7)));
    println!("{}", describe(&custom.unwrap_err()));

    let mut counter = 0;
    let result = panic::catch_unwind(AssertUnwindSafe(|| {
        counter += 1;
        if counter > 0 {
            panic!("counter is {}", counter);
        }
        counter
    }));
    println!("counter={counter} {}", describe(&result.unwrap_err()));

    let resumed = panic::catch_unwind(|| {
        let inner = panic::catch_unwind(|| panic!("inner"));
        panic::resume_unwind(inner.unwrap_err());
    });
    println!("{}", describe(&resumed.unwrap_err()));

    let seen = Arc::new(Mutex::new(Vec::new()));
    let log = seen.clone();
    panic::set_hook(Box::new(move |info| {
        let message = if let Some(text) = info.payload().downcast_ref::<&str>() {
            text.to_string()
        } else if let Some(text) = info.payload().downcast_ref::<String>() {
            text.clone()
        } else {
            String::from("?")
        };
        let line = info.location().map(|location| location.line()).unwrap_or(0);
        log.lock().unwrap().push(format!("{message} (line {})", line > 0));
    }));
    let hooked = panic::catch_unwind(|| {
        let values: Vec<i32> = Vec::new();
        values[3]
    });
    println!("hooked err={}", hooked.is_err());
    let _ = panic::catch_unwind(|| panic!("second"));
    println!("{:?}", seen.lock().unwrap());

    let previous = panic::take_hook();
    drop(previous);
    panic::set_hook(Box::new(|_| {}));
    let handle = thread::spawn(|| {
        panic!("worker failed");
    });
    let joined = handle.join();
    println!("{}", describe(&joined.unwrap_err()));
    let formatted_worker = thread::spawn(|| -> u8 { panic!("code {}", 3) }).join();
    println!("{}", describe(&formatted_worker.unwrap_err()));
    let fine = thread::spawn(|| 5).join();
    println!("{:?}", fine);
    let _ = panic::take_hook();

    let none: Option<u8> = None;
    let unwrapped = panic::catch_unwind(|| none.unwrap());
    println!("unwrap err={}", unwrapped.is_err());
    println!("done");
    std::process::abort();
}
