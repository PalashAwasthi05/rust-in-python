fn main() {
    let b: Box<[i32]> = vec![1, 2, 3].into_boxed_slice();
    let a: Box<[i32; 3]> = b.try_into().unwrap();
    println!("{:?}", a);
    let b2: Box<[i32]> = vec![1, 2].into_boxed_slice();
    let r: Result<Box<[i32; 3]>, _> = b2.try_into();
    println!("{:?}", r);
    let arr: [i32; 3] = vec![7, 8, 9].try_into().unwrap();
    println!("{:?}", arr);
    let bad: Result<[i32; 2], Vec<i32>> = vec![1].try_into();
    println!("{:?}", bad);
    let vv = vec![vec![1, 2], vec![3], vec![]];
    println!("{:?}", vv.join(&0));
    println!("{:?}", vv.join(&[9, 9][..]));
    println!("{:?}", vv.concat());
    let ss = vec!["a", "b"];
    println!("{} {}", ss.join("-"), ss.concat());
    let sv = [vec!["x".to_string()], vec!["y".to_string()]];
    println!("{:?}", sv.join(&"sep".to_string()));
    let arrs = [[1, 2], [3, 4]];
    println!("{:?} {:?}", arrs.concat(), arrs.join(&0));
    let strs = vec![String::from("p"), String::from("q")];
    println!("{} {}", strs.join(", "), strs.concat());
}
