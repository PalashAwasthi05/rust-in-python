fn main() {
let a = [1, 2, 3];
let b = a.map(|x| x * 2);
println!("{:?}", b);
let s = [String::from("a"), String::from("bb")];
let r: [&String; 2] = s.each_ref();
println!("{:?}", r.map(|x| x.len()));
let mut m = [1, 2];
for x in m.each_mut() { *x += 1; }
println!("{:?}", m);
println!("{:?}", a.as_slice());
let sl: &[i32] = &[4, 5, 6, 7];
let arr: [i32; 3] = sl[..3].try_into().unwrap();
println!("{:?}", arr);
let bad: Result<[i32; 2], _> = <[i32; 2]>::try_from(sl);
println!("{:?}", bad.is_err());
let refarr: &[i32; 4] = sl.try_into().unwrap();
println!("{:?}", refarr);
for x in [String::from("x"), String::from("y")] { print!("{x} "); }
println!();
let it = [1, 2, 3].into_iter().rev().collect::<Vec<_>>();
println!("{:?}", it);
println!("{:?}", std::array::from_fn::<usize, 5, _>(|i| i * i));
println!("{:?}", [[0u8; 2]; 3]);
println!("{:?}", a.iter().sum::<i32>());
println!("{:?}", a == [1, 2, 3]);
println!("{:?}", a.len());
let z: [i32; 0] = [];
println!("{:?}", z);
println!("{:?}", [1, 5, 2].iter().max());
let mut srt = [3, 2, 1];
srt.sort();
println!("{:?}", srt);
println!("{:?}", [(1, 'a'); 2]);
let t: [u8; 4] = 0x01020304u32.to_be_bytes();
println!("{:?} {}", t, u32::from_le_bytes(t));
let v: Vec<i32> = a.into();
println!("{:?}", v);
let a2: [i32; 3] = vec![1, 2, 3].try_into().unwrap();
println!("{:?}", a2);
println!("{:?}", a.iter().copied().zip(b).collect::<Vec<_>>());
println!("{:?}", a < b);
println!("{:?}", a.first());
println!("{:?}", <[i32; 3]>::default());
}
