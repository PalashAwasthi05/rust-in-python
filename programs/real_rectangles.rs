#[derive(Debug, Clone, Copy, PartialEq)]
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    fn new(width: u32, height: u32) -> Self {
        Self { width, height }
    }

    fn square(size: u32) -> Self {
        Self { width: size, height: size }
    }

    fn area(&self) -> u32 {
        self.width * self.height
    }

    fn perimeter(&self) -> u32 {
        2 * (self.width + self.height)
    }

    fn can_hold(&self, other: &Rectangle) -> bool {
        self.width > other.width && self.height > other.height
    }

    fn width(&self) -> bool {
        self.width > 0
    }

    fn scale(&mut self, factor: u32) {
        self.width *= factor;
        self.height *= factor;
    }
}

fn area_tuple(dimensions: (u32, u32)) -> u32 {
    dimensions.0 * dimensions.1
}

fn main() {
    let scale = 2;
    let rect1 = Rectangle {
        width: dbg!(30 * scale),
        height: 50,
    };
    println!("rect1 is {:?}", rect1);
    println!("rect1 is {:#?}", rect1);
    println!("area {} perimeter {}", rect1.area(), rect1.perimeter());
    println!("tuple area {}", area_tuple((30, 50)));
    if rect1.width() {
        println!("The rectangle has a nonzero width; it is {}", rect1.width);
    }
    let rect2 = Rectangle::new(10, 40);
    let rect3 = Rectangle::new(60, 45);
    println!("Can rect1 hold rect2? {}", rect1.can_hold(&rect2));
    println!("Can rect1 hold rect3? {}", rect1.can_hold(&rect3));
    let mut sq = Rectangle::square(7);
    sq.scale(3);
    println!("{sq:?} area={}", sq.area());
    let mut shapes = vec![rect1, rect2, rect3, sq, Rectangle::square(1)];
    shapes.sort_by_key(|r| r.area());
    for r in &shapes {
        println!("{:>4}x{:<4} {:>6}", r.width, r.height, r.area());
    }
    let mut num_sort_operations = 0;
    shapes.sort_by_key(|r| {
        num_sort_operations += 1;
        std::cmp::Reverse(r.width)
    });
    println!("{:#?}, sorted in {} operations", shapes.iter().map(|r| r.width).collect::<Vec<_>>(), num_sort_operations > 0);
    let biggest = shapes.iter().max_by_key(|r| r.perimeter()).unwrap();
    println!("biggest perimeter: {biggest:?}");
    let holders: Vec<(usize, usize)> = shapes
        .iter()
        .enumerate()
        .flat_map(|(i, a)| shapes.iter().enumerate().filter(move |(_, b)| a.can_hold(b)).map(move |(j, _)| (i, j)))
        .collect();
    println!("{holders:?}");
    println!("{}", rect1 == Rectangle::new(60, 50));
    let r = dbg!(Rectangle::square(2));
    dbg!(&r, r.area());
}
