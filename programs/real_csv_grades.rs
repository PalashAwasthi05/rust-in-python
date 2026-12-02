use std::collections::{BTreeMap, BTreeSet};
use std::io::{BufRead, Cursor};
use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Term { Fall, Spring }

impl FromStr for Term {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_ascii_lowercase().as_str() {
            "fall" => Ok(Term::Fall),
            "spring" => Ok(Term::Spring),
            other => Err(format!("unknown term '{}'", other)),
        }
    }
}

#[derive(Debug)]
struct Row { student: String, course: String, term: Term, score: f32 }

fn parse_line(line: &str) -> Result<Row, String> {
    let parts: Vec<&str> = line.split(';').map(str::trim).collect();
    let [student, course, term, score] = parts.as_slice() else {
        return Err(format!("bad arity {}", parts.len()));
    };
    let score: f32 = score.parse().map_err(|e| format!("{e} in {score:?}"))?;
    if !(0.0..=100.0).contains(&score) {
        return Err(format!("score out of range: {}", score));
    }
    Ok(Row { student: student.to_string(), course: course.to_string(), term: term.parse()?, score })
}

fn letter(avg: f32) -> char {
    match avg as u32 {
        90..=100 => 'A',
        80..=89 => 'B',
        70..=79 => 'C',
        60..=69 => 'D',
        _ => 'F',
    }
}

fn main() {
    let input = "# student; course; term; score
ana; math; fall; 91.5
ben; math; fall; 78
ana; physics; spring; 88.25
cy; math; spring; 59.9
ben; physics; fall; 101
dee; art; winter; 70
cy; art; spring; 95
ana; art; fall; abc
dee; math; spring; 66.6
ben; art; spring; 84
";
    let reader = Cursor::new(input);
    let mut rows = vec![];
    for (n, line) in reader.lines().map(Result::unwrap).enumerate() {
        if line.starts_with('#') || line.is_empty() {
            continue;
        }
        match parse_line(&line) {
            Ok(r) => rows.push(r),
            Err(e) => eprintln!("skip {}: {}", n, e),
        }
    }
    println!("parsed {} rows", rows.len());

    let mut per_student: BTreeMap<&str, Vec<f32>> = BTreeMap::new();
    let mut courses = BTreeSet::new();
    for r in &rows {
        per_student.entry(r.student.as_str()).or_default().push(r.score);
        courses.insert(r.course.as_str());
    }
    println!("courses: {:?}", courses);
    for (s, scores) in &per_student {
        let avg = scores.iter().sum::<f32>() / scores.len() as f32;
        let min = scores.iter().copied().fold(f32::MAX, f32::min);
        println!("{s:<5} n={} avg={avg:>6.2} min={min:5.1} grade={}", scores.len(), letter(avg));
    }

    let mut by_term: BTreeMap<Term, (usize, f32)> = BTreeMap::new();
    for r in &rows {
        let e = by_term.entry(r.term).or_insert((0, 0.0));
        e.0 += 1;
        e.1 += r.score;
    }
    for (t, (n, sum)) in by_term {
        println!("{:?}: {} rows avg {:.2}", t, n, sum / n as f32);
    }

    let mut ranked: Vec<&Row> = rows.iter().collect();
    ranked.sort_by(|a, b| b.score.total_cmp(&a.score).then_with(|| a.student.cmp(&b.student)));
    let podium: Vec<String> = ranked.iter().take(3).map(|r| format!("{}@{}={}", r.student, r.course, r.score)).collect();
    println!("podium: {}", podium.join(", "));
    let variance = {
        let mean = rows.iter().map(|r| r.score as f64).sum::<f64>() / rows.len() as f64;
        rows.iter().map(|r| (r.score as f64 - mean).powi(2)).sum::<f64>() / rows.len() as f64
    };
    println!("stddev {:.4}", variance.sqrt());
    println!("{:?}", "fall".parse::<Term>());
    println!("{:?}", "summer".parse::<Term>());
    println!("{:?}", parse_line("x; y; fall; 1e3"));
    println!("{:?}", parse_line("x; y; fall; nan?"));
}
