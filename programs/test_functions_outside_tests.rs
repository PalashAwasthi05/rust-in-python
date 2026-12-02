#[test]
fn only_in_tests() {
    panic!("test functions are not part of a normal build");
}

#[cfg(test)]
mod tests {
    pub fn helper() -> i32 {
        1
    }
}

fn only_in_tests() -> &'static str {
    "the non-test item with the same name"
}

fn main() {
    println!("{}", only_in_tests());
    println!("cfg(test) is {}", cfg!(test));
}
