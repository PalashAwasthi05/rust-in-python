#[derive(Debug, Clone, PartialEq)]
pub enum Shape {
    Square(i64),
    Rect(i64, i64),
}

impl Shape {
    pub fn area(&self) -> i64 {
        match self {
            Shape::Square(side) => side * side,
            Shape::Rect(w, h) => w * h,
        }
    }

    pub fn checked(side: i64) -> Shape {
        if side < 0 {
            panic!("negative side: {side}");
        }
        Shape::Square(side)
    }
}

pub fn total_area(shapes: &[Shape]) -> i64 {
    shapes.iter().map(Shape::area).sum()
}

#[test]
fn area_of_rect() {
    assert_eq!(Shape::Rect(2, 5).area(), 10);
}
