// error: cannot borrow 'value' while 'value' is mutably borrowed
fn main() {
    let mut value = 1;
    let holder = (1, &mut value);
    let shared = &value;
    *holder.1 += 1;
    println!("{shared}");
}
