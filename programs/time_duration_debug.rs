use std::time::Duration;
fn main() {
    let ds = [Duration::from_millis(1500), Duration::from_millis(250), Duration::new(1, 1), Duration::from_nanos(0),
        Duration::from_nanos(1), Duration::from_micros(1500), Duration::from_secs(3600), Duration::from_nanos(123_456_789),
        Duration::from_nanos(1_000_000_000_000_000_001), Duration::from_secs_f64(2.5), Duration::from_secs_f32(0.25),
        Duration::new(5, 999_999_999), Duration::MAX, Duration::from_nanos(999_999)];
    for d in ds.iter() {
        println!("{:?} {:.2?} {:>12?} {:<10.1?}| {:+?} {:#?}", d, d, d, d, d, d);
    }
    let d = Duration::new(3, 500_000_000);
    println!("{} {} {} {} {}", d.as_secs(), d.subsec_millis(), d.subsec_micros(), d.subsec_nanos(), d.as_millis());
    println!("{} {}", d.as_secs_f64(), d.as_secs_f32());
    println!("{:?} {:?}", d.checked_sub(Duration::from_secs(5)), d.checked_add(Duration::from_secs(1)));
    println!("{:?} {:?}", d.saturating_sub(Duration::from_secs(5)), d.checked_mul(2));
    println!("{:?} {:?}", d.checked_div(0), d.checked_div(2));
    println!("{:?}", d.mul_f64(1.5));
    println!("{:?}", d.div_f64(2.0));
    println!("{}", d.is_zero());
    println!("{:?}", Duration::from_secs(10).abs_diff(Duration::from_secs(13)));
    let mut e = Duration::from_millis(10);
    e += Duration::from_millis(5);
    e -= Duration::from_millis(1);
    e *= 3;
    e /= 2;
    println!("{:?}", e);
    let total: Duration = [Duration::from_millis(1), Duration::from_millis(2)].iter().sum();
    println!("{:?}", total);
    println!("{:?}", Duration::from_secs(1) > Duration::from_millis(999));
    println!("{:?}", Duration::try_from_secs_f64(-1.0).is_err());
    println!("{}", Duration::from_secs(90).as_secs_f64() / 60.0);
}
