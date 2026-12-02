// error: await. is only allowed inside .async. functions and blocks
async fn value() -> i32 { 1 }

fn main() {
    let x = value().await;
    println!("{x}");
}
