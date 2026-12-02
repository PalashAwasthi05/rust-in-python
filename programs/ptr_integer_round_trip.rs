fn main() {
    let x = 42i32;
    let a = &x as *const i32 as usize;
    let p = a as *const i32;
    println!("{}", unsafe { *p });
    let arr = [10u16, 20, 30, 40];
    let base = arr.as_ptr() as usize;
    let third = (base + 2 * std::mem::size_of::<u16>()) as *const u16;
    println!("{}", unsafe { *third });
    let tagged = base | 1;
    let untagged = (tagged & !1) as *const u16;
    println!("{} {}", tagged & 1, unsafe { *untagged.add(3) });
    println!("{}", a % std::mem::align_of::<i32>() == 0);
}
