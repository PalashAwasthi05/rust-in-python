use describe_derive::{square_table, traced, Describe};
use geometry::{banner, origin, Point};

trait Describe {
    fn describe() -> String;
}

#[derive(Describe, Debug)]
#[allow(dead_code)]
struct Robot {
    name: String,
    position: Point,
}

#[derive(Describe)]
#[describe(label = "a shiny widget")]
struct Widget {
    id: u32,
}

#[traced(compute)]
fn compute(values: &[u32]) -> u32 {
    values.iter().sum()
}

fn main() {
    let robot = Robot { name: "r2".to_string(), position: Point { x: 2, y: -3 } };
    println!("{}", Robot::describe());
    println!("{}", Widget::describe());
    println!("{robot:?}");
    println!("{}", banner(&robot.position));
    println!("{}", banner(&origin()));
    let squares = square_table!(5);
    println!("{squares:?} sum {}", compute(&squares));
    if let Some(first) = squares.first() && *first == 1 {
        println!("let chains from edition 2024, geometry from {}", geometry::edition_name());
    }
    let _unused = Widget { id: 7 }.id;
}
