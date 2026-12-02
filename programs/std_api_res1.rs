fn main() {
let ok: Result<i32, String> = Ok(3);
let er: Result<i32, String> = Err("bad".into());
println!("{} {}", ok.clone().is_ok_and(|x| x == 3), er.clone().is_err_and(|e| e.len() == 3));
println!("{:?}", ok.as_ref().inspect(|x| println!("ok {x}")).map(|x| x + 1));
println!("{:?}", er.as_ref().inspect_err(|e| println!("err {e}")).is_err());
println!("{:?}", er.clone().expect_err("should fail"));
println!("{:?}", ok.clone().map_or_else(|e| e.len() as i32, |v| v * 10));
println!("{:?}", er.clone().map_or(0, |v| v));
println!("{:?}", ok.clone().and_then(|x| if x > 5 { Ok(x) } else { Err(format!("small {x}")) }));
println!("{:?}", er.clone().or_else(|e| Ok::<i32, String>(e.len() as i32)));
println!("{:?}", er.clone().unwrap_or_default());
println!("{:?}", er.clone().unwrap_or_else(|e| e.len() as i32));
println!("{:?}", ok.clone().ok());
println!("{:?}", er.clone().err());
let sr: Result<String, i32> = Ok("x".into());
println!("{:?}", sr.as_deref());
println!("{:?}", ok.iter().collect::<Vec<_>>());
let rr: Result<Option<i32>, String> = Ok(Some(1));
println!("{:?}", rr.transpose());
let nested: Result<Result<i32, String>, String> = Ok(Ok(2));
println!("{:?}", nested.and_then(|x| x));
println!("{:?}", ok.clone().map_err(|e| e.len()));
println!("{:?}", Ok::<&i32, ()>(&5).copied());
println!("{:?}", Ok::<&i32, ()>(&5).cloned());
println!("{}", unsafe { ok.clone().unwrap_unchecked() });
println!("{:?}", ok.clone().into_iter().next());
println!("{:?}", ok.clone().and(Ok::<char, String>('c')));
println!("{:?}", er.clone().or(Ok::<i32, i32>(1)));
println!("{:?}", ok.is_ok() && er.is_err());
println!("{:?}", ok == Ok(3));
println!("{:?}", "12".parse::<i32>().map_err(|e| e.to_string()));
println!("{:?}", "x".parse::<i32>().map_err(|e| e.to_string()));
println!("{:?}", "".parse::<i32>().unwrap_err());
println!("{}", "99999999999".parse::<i32>().unwrap_err());
println!("{:?}", "1.5.2".parse::<f64>().unwrap_err());
let r: Result<i32, std::num::ParseIntError> = "7".parse();
match r { Ok(v) => println!("{v}"), Err(e) => println!("{e:?}") }
println!("{:?}", er.clone().unwrap_or(5));
let mut m: Result<i32, String> = Ok(1);
if let Ok(v) = m.as_mut() { *v += 1; }
println!("{:?}", m);
}
