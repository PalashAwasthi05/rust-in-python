use std::collections::BTreeMap;

struct Gradebook {
    scores: BTreeMap<String, Vec<u32>>,
}

impl Gradebook {
    fn average(&self, student: &str) -> u32 {
        let scores = self.scores.get(student).expect("student should exist");
        let total: u32 = scores.iter().sum();
        total / scores.len() as u32
    }

    fn letter(avg: u32) -> char {
        match avg {
            90..=100 => 'A',
            80..=89 => 'B',
            70..=79 => 'C',
            60..=69 => 'D',
            _ => 'F',
        }
    }
}

fn main() {
    let mut book = Gradebook { scores: BTreeMap::new() };
    book.scores.insert("ana".into(), vec![93, 88, 97]);
    book.scores.insert("ben".into(), vec![72, 65, 80, 71]);
    book.scores.insert("cy".into(), vec![]);
    book.scores.insert("dee".into(), vec![55]);
    for name in book.scores.keys() {
        print!("{name}: ");
        let avg = book.average(name);
        println!("{avg} {}", Gradebook::letter(avg));
    }
    println!("never reached");
}
