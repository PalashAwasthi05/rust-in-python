use shapes::{total_area, Shape};

#[test]
fn integration_total() {
    assert_eq!(total_area(&[Shape::Rect(3, 3)]), 9);
}

#[test]
fn integration_label() {
    assert_eq!(shapes::label(&Shape::Square(1)), "square");
}
