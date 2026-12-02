mod point;

pub use point::Point;

pub fn origin() -> Point {
    Point { x: 0, y: 0 }
}

#[cfg(feature = "fancy")]
pub fn banner(point: &Point) -> String {
    format!("*** ({}, {}) ***", point.x, point.y)
}

#[cfg(not(feature = "fancy"))]
pub fn banner(point: &Point) -> String {
    format!("({}, {})", point.x, point.y)
}

pub fn edition_name() -> &'static str {
    let async_is_an_identifier = 2018;
    if async_is_an_identifier > 0 { "2018" } else { "?" }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn origin_is_zero() {
        assert_eq!(origin(), Point { x: 0, y: 0 });
    }

    #[test]
    fn manhattan() {
        assert_eq!(Point { x: 3, y: -4 }.manhattan(), 7);
    }
}
