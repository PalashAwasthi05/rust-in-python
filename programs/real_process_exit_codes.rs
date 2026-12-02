use std::fmt;
use std::process::{self, ExitCode, Termination};

struct Guard(&'static str);

impl Drop for Guard {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

#[derive(Debug)]
enum Outcome {
    Clean,
    Warnings(u8),
}

impl Termination for Outcome {
    fn report(self) -> ExitCode {
        match self {
            Outcome::Clean => ExitCode::SUCCESS,
            Outcome::Warnings(n) => ExitCode::from(10 + n),
        }
    }
}

struct Report {
    errors: Vec<String>,
}

impl fmt::Display for Report {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        for (i, e) in self.errors.iter().enumerate() {
            writeln!(f, "  {}. {}", i + 1, e)?;
        }
        Ok(())
    }
}

fn validate(input: &[i64]) -> Result<Outcome, Report> {
    let mut errors = Vec::new();
    let mut warnings = 0u8;
    for (i, &v) in input.iter().enumerate() {
        if v < 0 {
            errors.push(format!("item {i} is negative ({v})"));
        } else if v > 1000 {
            warnings += 1;
        }
    }
    if errors.is_empty() {
        Ok(if warnings == 0 { Outcome::Clean } else { Outcome::Warnings(warnings) })
    } else {
        Err(Report { errors })
    }
}

fn exit_code_for(result: &Result<Outcome, Report>) -> i32 {
    match result {
        Ok(Outcome::Clean) => 0,
        Ok(Outcome::Warnings(n)) => 10 + *n as i32,
        Err(r) => 2 + r.errors.len() as i32,
    }
}

fn main() {
    let _outer = Guard("outer");
    let batches: [&[i64]; 4] = [&[1, 2, 3], &[5, 5000, 7000], &[-1, 4, -9], &[]];
    let mut worst = 0;
    for batch in batches {
        let result = validate(batch);
        let code = exit_code_for(&result);
        match &result {
            Ok(o) => println!("{batch:?}: {o:?} (code {code})"),
            Err(r) => print!("{batch:?}: failed (code {code})\n{r}"),
        }
        if let Ok(o) = result {
            let reported = o.report();
            println!("  report == SUCCESS? {}", reported == ExitCode::SUCCESS);
        }
        worst = worst.max(code);
    }
    {
        let _inner = Guard("inner");
        println!("worst code {worst}");
    }
    let _never = Guard("never dropped");
    if worst > 0 {
        println!("exiting with {worst}");
        process::exit(worst);
    }
    println!("unreachable");
}
