use std::fs::{self, OpenOptions};
use std::io::{Read, Write};

fn main() {
    let path = std::env::temp_dir().join("rust_in_python_round_trip.txt");
    fs::write(&path, "alpha\n").unwrap();
    println!("{:?}", fs::read_to_string(&path).unwrap());
    let mut file = OpenOptions::new().append(true).open(&path).unwrap();
    writeln!(file, "beta").unwrap();
    write!(file, "gamma {}", 3).unwrap();
    drop(file);
    let mut contents = String::new();
    fs::File::open(&path).unwrap().read_to_string(&mut contents).unwrap();
    println!("{:?}", contents);
    let mut file = OpenOptions::new().write(true).truncate(true).open(&path).unwrap();
    file.write_all(b"replaced").unwrap();
    file.flush().unwrap();
    println!("{:?} {}", fs::read(&path).unwrap(), fs::metadata(&path).unwrap().len());
    fs::remove_file(&path).unwrap();
    println!("exists after remove: {}", path.exists());
    match fs::read_to_string(&path) {
        Ok(_) => println!("unexpected"),
        Err(error) => println!("{} / {:?}", error, error.kind()),
    }
}
