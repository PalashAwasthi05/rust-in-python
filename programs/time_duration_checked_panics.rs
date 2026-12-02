use std::time::*;
fn main() {
    println!("{:?}", Duration::try_from_secs_f64(-0.0));
    println!("{:?}", Duration::try_from_secs_f64(-1e-20));
    println!("{:?}", Duration::try_from_secs_f64(-f64::NAN));
    println!("{:?}", Duration::try_from_secs_f64(f64::INFINITY));
    println!("{:?}", Duration::try_from_secs_f64(18446744073709551615.0));
    println!("{:?}", Duration::try_from_secs_f64(1.5e-9));
    println!("{:?}", Duration::try_from_secs_f64(2.5e-9));
    println!("{:?}", Duration::try_from_secs_f32(1e10));
    println!("{:?}", Duration::new(1, 2_000_000_000));
    const D: Duration = Duration::from_millis(5);
    const E: Duration = Duration::new(2, 5);
    println!("{:?} {:?}", D, E);
    println!("{:?}", Duration::from_secs(5).checked_sub(Duration::from_secs(6)));
    let r = std::panic::catch_unwind(|| Duration::from_secs(1) - Duration::from_secs(2));
    println!("{}", r.is_err());
    let r = std::panic::catch_unwind(|| Duration::from_secs_f64(-2.0));
    let r = std::panic::catch_unwind(|| Duration::new(u64::MAX, 1_000_000_000));
    let r = std::panic::catch_unwind(|| Duration::MAX + Duration::from_secs(1));
    let r = std::panic::catch_unwind(|| Duration::MAX * 2);
    let r = std::panic::catch_unwind(|| Duration::MAX / 0);
    let i = Instant::now();
    let r = std::panic::catch_unwind(|| i - Duration::MAX);
    let r = std::panic::catch_unwind(|| UNIX_EPOCH + Duration::MAX);
    println!("{:?}", Duration::from_secs(7) / 2);
    println!("{:?}", Duration::from_nanos_u128(5));
}
