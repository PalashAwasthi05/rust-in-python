#[cfg(test)]
mod tests {
    #[test]
    fn eq_fails() {
        println!("captured line");
        assert_eq!(1 + 1, 3, "math is {}", "hard");
    }
    #[test]
    fn ne_fails() { assert_ne!(2, 2); }
    #[test]
    fn plain_assert() { let x = 1; assert!(x > 2); }
    #[test]
    #[should_panic]
    fn no_panic() {}
    #[test]
    #[should_panic(expected = "other")]
    fn wrong_message() { panic!("boom"); }
    #[test]
    fn err_result() -> Result<(), String> { Err("bad".to_string()) }
    #[test]
    #[ignore = "too slow"]
    fn ignored_reason() {}
    #[test]
    fn passes() {}
}
