// error: cannot borrow 'value' while 'value' is mutably borrowed
struct Holder<'a> {
    reference: &'a mut i32,
}

fn main() {
    let mut value = 1;
    let holder = Holder { reference: &mut value };
    let shared = &value;
    *holder.reference += 1;
    println!("{shared}");
}
