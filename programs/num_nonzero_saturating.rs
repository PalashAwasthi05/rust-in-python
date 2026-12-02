use std::collections::HashSet;
use std::num::{IntErrorKind, NonZero, NonZeroI32, NonZeroU8, NonZeroU32, NonZeroU64, NonZeroUsize, ParseFloatError,
               ParseIntError, Saturating, TryFromIntError, Wrapping};

fn parse(text: &str) -> Result<i32, ParseIntError> {
    text.parse::<i32>()
}

fn main() {
    let five = NonZeroU32::new(5).unwrap();
    println!("{five} {five:?} {} {:?}", five.get(), NonZeroU32::new(0));
    let generic: NonZero<u16> = NonZero::new(12).unwrap();
    println!("{} {} {}", generic, generic.leading_zeros(), generic.trailing_zeros());
    let unchecked = unsafe { NonZeroU8::new_unchecked(200) };
    println!("{:?} {:?}", unchecked.checked_add(55), unchecked.checked_add(56));
    println!("{} {}", unchecked.saturating_add(100), unchecked.saturating_mul(NonZeroU8::new(2).unwrap()));
    println!("{:?} {:?}", unchecked.checked_mul(NonZeroU8::new(2).unwrap()), NonZeroU8::new(3).unwrap().checked_pow(5));
    println!("{} {}", NonZeroU8::new(3).unwrap().saturating_pow(6), NonZeroU64::new(64).unwrap().is_power_of_two());
    println!("{}", NonZeroU64::new(65).unwrap().is_power_of_two());
    let negative = NonZeroI32::new(-7).unwrap();
    println!("{} {} {} {:?}", negative.abs(), negative.is_negative(), negative.is_positive(), negative.checked_neg());
    println!("{}", NonZeroI32::new(i32::MIN).unwrap().saturating_abs());
    let mut ordered = vec![NonZeroUsize::new(9).unwrap(), NonZeroUsize::new(2).unwrap(), NonZeroUsize::new(5).unwrap()];
    ordered.sort();
    println!("{ordered:?} max={:?}", ordered.iter().max());
    let set: HashSet<NonZeroU32> = [five, five, NonZeroU32::new(6).unwrap()].into_iter().collect();
    println!("{}", set.len());
    let converted: Result<NonZeroU32, TryFromIntError> = NonZeroU32::try_from(0u32);
    println!("{:?} {:?}", converted.is_err(), NonZeroU32::try_from(8u32).map(|n| n.get()));
    let raw: u32 = five.into();
    println!("{raw} {}", u32::from(five) + 1);
    println!("{}", std::mem::size_of::<Option<NonZeroU32>>() == std::mem::size_of::<u32>());

    let mut wrapped = Wrapping(250u8);
    wrapped += Wrapping(10);
    println!("{wrapped} {:?}", wrapped - Wrapping(5));
    let mut saturated = Saturating(250u8);
    saturated += Saturating(10);
    println!("{saturated} {:?} {}", saturated - Saturating(5), Saturating(0u8) - Saturating(1));
    let signed = Saturating(i8::MIN);
    println!("{} {} {}", -signed, signed * Saturating(2), signed / Saturating(-1));
    println!("{}", Saturating(100i16).0 + 1);

    match parse("") {
        Err(error) => println!("{error} {:?} {}", error.kind(), *error.kind() == IntErrorKind::Empty),
        Ok(value) => println!("{value}"),
    }
    match parse("99999999999") {
        Err(error) => println!("{error} {:?}", error.kind()),
        Ok(value) => println!("{value}"),
    }
    let float: Result<f64, ParseFloatError> = "x".parse();
    println!("{:?}", float.map_err(|error| error.to_string()));
    let narrowed: Result<u8, TryFromIntError> = u8::try_from(300i32);
    println!("{:?}", narrowed.is_err());
}
