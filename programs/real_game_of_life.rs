use std::collections::HashSet;
use std::fmt;

#[derive(Clone, PartialEq, Eq, Hash)]
struct Board { w: usize, h: usize, cells: Vec<bool> }

impl Board {
    fn parse(s: &str) -> Board {
        let rows: Vec<&str> = s.lines().map(str::trim_end).filter(|l| !l.is_empty()).collect();
        let w = rows.iter().map(|r| r.len()).max().unwrap_or(0);
        let mut cells = vec![false; w * rows.len()];
        for (y, row) in rows.iter().enumerate() {
            for (x, b) in row.bytes().enumerate() { cells[y * w + x] = b == b'#'; }
        }
        Board { w, h: rows.len(), cells }
    }
    fn alive(&self, x: isize, y: isize) -> bool {
        let x = x.rem_euclid(self.w as isize) as usize;
        let y = y.rem_euclid(self.h as isize) as usize;
        self.cells[y * self.w + x]
    }
    fn step(&self) -> Board {
        let mut next = vec![false; self.cells.len()];
        for y in 0..self.h {
            for x in 0..self.w {
                let mut n = 0;
                for dy in -1..=1 {
                    for dx in -1..=1 {
                        if (dx, dy) != (0, 0) && self.alive(x as isize + dx, y as isize + dy) { n += 1; }
                    }
                }
                next[y * self.w + x] = matches!((self.cells[y * self.w + x], n), (true, 2) | (_, 3));
            }
        }
        Board { cells: next, ..*self }
    }
    fn population(&self) -> usize { self.cells.iter().filter(|&&c| c).count() }
}

impl fmt::Display for Board {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for row in self.cells.chunks(self.w) {
            let line: String = row.iter().map(|&c| if c { '█' } else { '·' }).collect();
            writeln!(f, "{}", line)?;
        }
        Ok(())
    }
}

impl fmt::Debug for Board {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Board").field("w", &self.w).field("h", &self.h).field("pop", &self.population()).finish()
    }
}

fn main() {
    let glider = Board::parse("
.#....
..#...
###...
......
......
......
");
    let mut b = glider.clone();
    println!("{:?}", b);
    print!("{}", b);
    for gen in 1..=4 {
        b = b.step();
        println!("gen {gen}: {:?}", b);
    }
    print!("{b}");
    let mut seen = HashSet::new();
    let mut cur = glider.clone();
    let mut gen = 0;
    while seen.insert(cur.clone()) { cur = cur.step(); gen += 1; }
    println!("glider repeats after {} generations", gen);

    let blinker = Board::parse(".....\n..#..\n..#..\n..#..\n.....");
    let s1 = blinker.step();
    println!("blinker period 2: {} {}", s1 != blinker, s1.step() == blinker);
    print!("{}", s1);
    let mut r = Board::parse("
..........
...##.....
..##......
...#......
..........
..........
..........
..........
");
    let offsets: Vec<(isize, isize)> = (-1..=1).flat_map(|dy| (-1..=1).map(move |dx| (dx, dy))).filter(|&d| d != (0, 0)).collect();
    println!("offsets: {:?}", offsets);
    let mut pops = Vec::new();
    for _ in 0..12 { pops.push(r.population()); r = r.step(); }
    println!("r-pentomino pops: {:?}", pops);
    println!("max {} at gen {}", pops.iter().max().unwrap(), pops.iter().enumerate().max_by_key(|&(_, p)| p).unwrap().0);
    println!("{:#?}", Board::parse("#"));
}
