mod my_mod {
    fn private_function() -> &'static str {
        "called my_mod::private_function()"
    }

    pub fn function() -> &'static str {
        "called my_mod::function()"
    }

    pub fn indirect_access() -> String {
        format!("called my_mod::indirect_access(), that\n> {}", private_function())
    }

    pub mod nested {
        pub fn function() -> &'static str {
            "called my_mod::nested::function()"
        }

        pub(in crate::my_mod) fn public_function_in_my_mod() -> String {
            format!("called public_function_in_my_mod, that\n> {}", public_function_in_nested())
        }

        pub(self) fn public_function_in_nested() -> &'static str {
            "called my_mod::nested::public_function_in_nested()"
        }

        pub(super) fn public_function_in_super_mod() -> &'static str {
            "called my_mod::nested::public_function_in_super_mod()"
        }
    }

    pub fn call_public_function_in_my_mod() -> String {
        let a = nested::public_function_in_my_mod();
        let b = nested::public_function_in_super_mod();
        format!("{a}\n> {b}")
    }

    pub(crate) fn public_function_in_crate() -> &'static str {
        "called my_mod::public_function_in_crate()"
    }
}

mod shapes {
    pub struct OpenBox<T> {
        pub contents: T,
    }

    pub struct ClosedBox<T> {
        contents: T,
    }

    impl<T: Clone> ClosedBox<T> {
        pub fn new(contents: T) -> ClosedBox<T> {
            ClosedBox { contents }
        }
        pub fn peek(&self) -> T {
            self.contents.clone()
        }
    }

    pub mod geometry {
        #[derive(Debug, Default, Clone, Copy)]
        pub struct Vec2 {
            pub x: f64,
            pub y: f64,
        }

        impl Vec2 {
            pub const ZERO: Vec2 = Vec2 { x: 0.0, y: 0.0 };
            pub fn len(self) -> f64 {
                self.x.hypot(self.y)
            }
        }

        pub fn centroid(points: &[Vec2]) -> Vec2 {
            let n = points.len() as f64;
            let sum = points.iter().fold(Vec2::ZERO, |a, p| Vec2 { x: a.x + p.x, y: a.y + p.y });
            Vec2 { x: sum.x / n, y: sum.y / n }
        }
    }

    pub use self::geometry::Vec2 as Point;
}

mod cool {
    pub fn function() -> &'static str {
        "called cool::function()"
    }
}

mod my {
    fn function() -> &'static str {
        "called my::function()"
    }

    mod cool {
        pub fn function() -> &'static str {
            "called my::cool::function()"
        }
    }

    pub fn indirect_call() -> Vec<&'static str> {
        vec![self::function(), function(), self::cool::function(), super::function(), crate::cool::function()]
    }
}

fn function() -> &'static str {
    "called function()"
}

mod counter {
    use std::sync::atomic::{AtomicUsize, Ordering};

    static COUNT: AtomicUsize = AtomicUsize::new(0);

    pub fn bump() -> usize {
        COUNT.fetch_add(1, Ordering::SeqCst) + 1
    }
}

use my_mod::nested;
use shapes::geometry::{self, centroid};
use shapes::{ClosedBox, OpenBox, Point};

fn main() {
    println!("{}", function());
    println!("{}", my_mod::function());
    println!("{}", my_mod::indirect_access());
    println!("{}", nested::function());
    println!("{}", my_mod::call_public_function_in_my_mod());
    println!("{}", my_mod::public_function_in_crate());
    for line in my::indirect_call() {
        println!("{line}");
    }
    let open_box = OpenBox { contents: "public information" };
    println!("The open box contains: {}", open_box.contents);
    let closed = ClosedBox::new(vec![1, 2]);
    println!("The closed box contains: {:?}", closed.peek());
    let pts = [Point { x: 0.0, y: 0.0 }, Point { x: 4.0, y: 0.0 }, Point { x: 4.0, y: 3.0 }];
    let c = centroid(&pts);
    println!("{:?} {:.4} {:?}", c, pts[2].len(), geometry::Vec2::default());
    for _ in 0..3 {
        counter::bump();
    }
    println!("count = {}", counter::bump());
    println!("{}", module_path!());
}
