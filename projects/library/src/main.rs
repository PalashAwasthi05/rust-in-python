use shapes::{label, total_area, unit, Shape};

fn main() {
    let shapes = vec![Shape::Square(3), Shape::Rect(2, 4)];
    for shape in &shapes {
        println!("{} has area {}", label(shape), shape.area());
    }
    println!("total {} {}", total_area(&shapes), unit());
    let args: Vec<String> = std::env::args().skip(1).collect();
    println!("args {args:?}");
}
