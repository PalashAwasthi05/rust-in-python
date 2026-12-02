use std::io::{Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::thread;

fn main() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    println!("{} {}", addr.ip(), addr.port() != 0);
    let server = thread::spawn(move || {
        for stream in listener.incoming().take(2) {
            let mut stream = stream.unwrap();
            let mut head = [0u8; 5];
            stream.read_exact(&mut head).unwrap();
            stream.write_all(&head).unwrap();
            let mut rest = String::new();
            stream.read_to_string(&mut rest).unwrap();
            stream.write_all(rest.to_uppercase().as_bytes()).unwrap();
        }
        "served"
    });
    for word in ["hello", "world"] {
        let mut client = TcpStream::connect(addr).unwrap();
        println!("{}", client.peer_addr().unwrap() == addr);
        client.write_all(word.as_bytes()).unwrap();
        client.write_all(b" and more").unwrap();
        client.shutdown(Shutdown::Write).unwrap();
        let mut reply = String::new();
        client.read_to_string(&mut reply).unwrap();
        println!("{}", reply);
    }
    println!("{}", server.join().unwrap());
    let (listener, mut stream) = {
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let port = listener.local_addr().unwrap().port();
        let stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
        (listener, stream)
    };
    let (mut accepted, _) = listener.accept().unwrap();
    stream.write(b"ping").unwrap();
    let mut buf = [0u8; 16];
    let count = accepted.read(&mut buf).unwrap();
    println!("{}", String::from_utf8_lossy(&buf[..count]));
}
