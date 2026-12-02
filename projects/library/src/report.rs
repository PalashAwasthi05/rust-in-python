fn main() {
    let shapes = [shapes::Shape::Rect(1, 1), shapes::Shape::Square(5)];
    println!("report: {}", shapes::total_area(&shapes));
}
