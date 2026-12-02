fn main() {
    let mut v: Vec<i32> = (1..=10).collect();
    let mut seen = Vec::new();
    {
        let mut it = v.extract_if(.., |x| { seen.push(*x); *x % 2 == 0 });
        println!("{:?}", it.next());
        println!("{:?}", it.next());
    }
    println!("{:?} {:?}", v, seen);
    let taken: Vec<i32> = v.extract_if(1..5, |x| { *x *= 10; *x > 40 }).collect();
    println!("{:?} {:?}", taken, v);
    let mut s = vec![String::from("a"), String::from("bb"), String::from("ccc")];
    let long: Vec<String> = s.extract_if(.., |x| x.len() > 1).collect();
    println!("{:?} {:?}", long, s);
    let first = v.extract_if(.., |_| true).next();
    println!("{:?} {:?}", first, v);
}
