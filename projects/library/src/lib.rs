pub mod area;

pub use area::{Shape, total_area};

#[cfg(feature = "names")]
pub fn label(shape: &Shape) -> &'static str {
    match shape {
        Shape::Square(_) => "square",
        Shape::Rect(..) => "rectangle",
    }
}

#[cfg(not(feature = "names"))]
pub fn label(_shape: &Shape) -> &'static str {
    "shape"
}

pub fn unit() -> &'static str {
    if cfg!(feature = "metric") { "m2" } else { "units" }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn squares_add_up() {
        assert_eq!(total_area(&[Shape::Square(2), Shape::Square(3)]), 13);
    }

    #[test]
    fn labels() {
        assert_eq!(label(&Shape::Rect(1, 2)), "rectangle");
        assert_ne!(label(&Shape::Square(1)), "rectangle");
    }

    #[test]
    #[should_panic(expected = "negative side")]
    fn rejects_negative() {
        Shape::checked(-1);
    }

    #[test]
    #[ignore]
    fn slow_one() {
        assert!(false, "never runs");
    }

    #[test]
    fn parses() -> Result<(), std::num::ParseIntError> {
        let side: i64 = "4".parse()?;
        assert_eq!(Shape::Square(side).area(), 16);
        Ok(())
    }
}
