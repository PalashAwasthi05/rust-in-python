// error: await. is only allowed inside .async. functions and blocks
async fn value() -> i32 { 1 }

fn main() {
    let _future = async {
        let get = || value().await;
        get()
    };
}
