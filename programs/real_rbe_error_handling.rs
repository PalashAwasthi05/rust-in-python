use std::error;
use std::fmt;
use std::num::ParseIntError;

type BoxResult<T> = std::result::Result<T, Box<dyn error::Error>>;

#[derive(Debug, Clone)]
struct EmptyVec;

impl fmt::Display for EmptyVec {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "invalid first item to double")
    }
}

impl error::Error for EmptyVec {}

fn double_first_boxed(vec: Vec<&str>) -> BoxResult<i32> {
    let first = vec.first().ok_or(EmptyVec)?;
    let parsed = first.parse::<i32>()?;
    Ok(2 * parsed)
}

#[derive(Debug)]
enum DoubleError {
    EmptyVec,
    Parse(ParseIntError),
}

type Result<T> = std::result::Result<T, DoubleError>;

impl fmt::Display for DoubleError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match *self {
            DoubleError::EmptyVec => write!(f, "please use a vector with at least one element"),
            DoubleError::Parse(..) => write!(f, "the provided string could not be parsed as int"),
        }
    }
}

impl error::Error for DoubleError {
    fn source(&self) -> Option<&(dyn error::Error + 'static)> {
        match *self {
            DoubleError::EmptyVec => None,
            DoubleError::Parse(ref e) => Some(e),
        }
    }
}

impl From<ParseIntError> for DoubleError {
    fn from(err: ParseIntError) -> DoubleError {
        DoubleError::Parse(err)
    }
}

fn double_first_wrapped(vec: Vec<&str>) -> Result<i32> {
    let first = vec.first().ok_or(DoubleError::EmptyVec)?;
    let parsed = first.parse::<i32>()?;
    Ok(2 * parsed)
}

fn double_first_option(vec: Vec<&str>) -> Option<std::result::Result<i32, ParseIntError>> {
    vec.first().map(|first| first.parse::<i32>().map(|n| 2 * n))
}

fn double_first_transposed(vec: Vec<&str>) -> std::result::Result<Option<i32>, ParseIntError> {
    let opt = vec.first().map(|first| first.parse::<i32>().map(|n| 2 * n));
    opt.transpose()
}

fn print_boxed(result: BoxResult<i32>) {
    match result {
        Ok(n) => println!("The first doubled is {}", n),
        Err(e) => {
            let is_empty = e.downcast_ref::<EmptyVec>().is_some();
            let is_parse = e.is::<ParseIntError>();
            println!("Error: {} (empty={is_empty}, parse={is_parse})", e)
        }
    }
}

fn print_wrapped(result: Result<i32>) {
    match result {
        Ok(n) => println!("The first doubled is {}", n),
        Err(e) => {
            println!("Error: {}", e);
            if let Some(source) = error::Error::source(&e) {
                println!("  Caused by: {}", source);
            }
        }
    }
}

fn multiply(first_number_str: &str, second_number_str: &str) -> std::result::Result<i32, ParseIntError> {
    first_number_str.parse::<i32>().and_then(|first_number| {
        second_number_str.parse::<i32>().map(|second_number| first_number * second_number)
    })
}

fn main() {
    let numbers = vec!["42", "93", "18"];
    let empty = vec![];
    let strings = vec!["tofu", "93", "18"];
    print_boxed(double_first_boxed(numbers.clone()));
    print_boxed(double_first_boxed(empty.clone()));
    print_boxed(double_first_boxed(strings.clone()));
    print_wrapped(double_first_wrapped(numbers.clone()));
    print_wrapped(double_first_wrapped(empty.clone()));
    print_wrapped(double_first_wrapped(strings.clone()));
    println!("{:?} {:?} {:?}", double_first_option(numbers.clone()), double_first_option(empty.clone()), double_first_option(strings.clone()));
    println!("{:?} {:?} {:?}", double_first_transposed(numbers), double_first_transposed(empty), double_first_transposed(strings));
    println!("{:?} {:?}", multiply("10", "2"), multiply("t", "2"));
    let strings = vec!["tofu", "93", "18"];
    let numbers: Vec<_> = strings.iter().filter_map(|s| s.parse::<i32>().ok()).collect();
    println!("Results: {:?}", numbers);
    let mut errors = vec![];
    let numbers: Vec<_> = strings
        .iter()
        .map(|s| s.parse::<u8>())
        .filter_map(|r| r.map_err(|e| errors.push(e)).ok())
        .collect();
    println!("Numbers: {:?}", numbers);
    println!("Errors: {:?}", errors);
    let numbers: std::result::Result<Vec<_>, _> = strings.iter().map(|s| s.parse::<i32>()).collect();
    println!("Results: {:?}", numbers);
    let (numbers, errors): (Vec<_>, Vec<_>) = strings.iter().map(|s| s.parse::<i32>()).partition(std::result::Result::is_ok);
    let numbers: Vec<_> = numbers.into_iter().map(std::result::Result::unwrap).collect();
    let errors: Vec<_> = errors.into_iter().map(std::result::Result::unwrap_err).collect();
    println!("Numbers: {:?}", numbers);
    println!("Errors: {:?}", errors);
    let boxed: Box<dyn error::Error + Send + Sync> = From::from("a plain string error");
    println!("{} / {:?}", boxed, boxed.to_string());
    let from_string: Box<dyn error::Error> = String::from("owned").into();
    println!("{from_string:?}");
    let opt: Option<i32> = numbers.iter().copied().reduce(|a, b| a.max(b));
    println!("{:?} {:?}", opt, opt.ok_or_else(|| "none".to_string()).and_then(|v| if v > 50 { Ok(v) } else { Err(format!("{v} too small")) }));
}
