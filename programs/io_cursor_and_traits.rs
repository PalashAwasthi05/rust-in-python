use std::io::{self, BufRead, Read, Write, Cursor, Seek, SeekFrom, ErrorKind};
use std::error::Error;

fn main() {
    let e = io::Error::new(ErrorKind::Other, "boom");
    println!("{} | {:?} | {:?}", e, e, e.kind());
    let e2 = io::Error::other(format!("x{}", 1));
    println!("{} | {:?}", e2, e2);
    let e3 = io::Error::from_raw_os_error(2);
    println!("{} | {:?} | {:?}", e3, e3, e3.raw_os_error());
    let e4: io::Error = ErrorKind::NotFound.into();
    println!("{} | {:?}", e4, e4);
    println!("{}", ErrorKind::PermissionDenied);
    for code in [1, 13, 17, 20, 21, 22, 39, 18] {
        let e = io::Error::from_raw_os_error(code);
        println!("{:?}", e);
    }
    let mut c = Cursor::new("alpha\nbeta\r\ngamma".as_bytes());
    let mut line = String::new();
    c.read_line(&mut line).unwrap();
    println!("{:?}", line);
    for l in c.lines() { println!("{:?}", l.unwrap()); }
    let mut out: Vec<u8> = Vec::new();
    write!(out, "hello {}", 5).unwrap();
    writeln!(&mut out, "!").unwrap();
    out.write_all(b"raw").unwrap();
    println!("{:?}", String::from_utf8(out.clone()).unwrap());
    let mut w = Cursor::new(Vec::<u8>::new());
    w.write_all(b"abcdef").unwrap();
    w.seek(SeekFrom::Start(2)).unwrap();
    w.write_all(b"XY").unwrap();
    println!("{:?} {}", w.get_ref(), w.position());
    let mut r = Cursor::new(vec![1u8, 2, 3, 4, 5]);
    let mut buf = [0u8; 2];
    r.read_exact(&mut buf).unwrap();
    println!("{:?}", buf);
    let mut rest = Vec::new();
    r.read_to_end(&mut rest).unwrap();
    println!("{:?}", rest);
    let err = r.read_exact(&mut buf).unwrap_err();
    println!("{} {:?}", err, err);
    let mut src: &[u8] = b"copy me";
    let mut dst: Vec<u8> = Vec::new();
    let n = io::copy(&mut src, &mut dst).unwrap();
    println!("{} {:?}", n, dst);
    let mut s = String::new();
    let bad: &[u8] = &[0xff, 0xfe];
    let mut bad_reader = bad;
    let err = bad_reader.read_to_string(&mut s).unwrap_err();
    println!("{} {:?}", err, err);
    let boxed: Box<dyn Error> = Box::new(io::Error::new(ErrorKind::InvalidInput, "bad"));
    println!("{}", boxed);
    let out = io::stdout();
    let mut lock = out.lock();
    writeln!(lock, "locked").unwrap();
    lock.flush().unwrap();
    let words: Vec<_> = Cursor::new(b"a,b,c").split(b',').map(|p| String::from_utf8(p.unwrap()).unwrap()).collect();
    println!("{:?}", words);
}
