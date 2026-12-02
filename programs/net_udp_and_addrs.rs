use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, SocketAddrV4, ToSocketAddrs, UdpSocket};

fn main() {
    let a = UdpSocket::bind("127.0.0.1:0").unwrap();
    let b = UdpSocket::bind("127.0.0.1:0").unwrap();
    let target = b.local_addr().unwrap();
    let sent = a.send_to(b"datagram", target).unwrap();
    let mut buf = [0u8; 32];
    let (count, from) = b.recv_from(&mut buf).unwrap();
    println!("{} {} {}", sent, String::from_utf8_lossy(&buf[..count]), from == a.local_addr().unwrap());
    let parsed: SocketAddr = "127.0.0.1:8080".parse().unwrap();
    println!("{} {} {}", parsed, parsed.ip(), parsed.port());
    println!("{:?}", parsed);
    let v6: SocketAddr = "[::1]:443".parse().unwrap();
    println!("{} {} {}", v6, v6.is_ipv6(), v6.ip().is_loopback());
    let ip = Ipv4Addr::new(192, 168, 0, 1);
    println!("{} {:?} {}", ip, ip.octets(), ip.is_private());
    println!("{} {}", Ipv4Addr::LOCALHOST, Ipv4Addr::UNSPECIFIED);
    println!("{} {}", Ipv6Addr::LOCALHOST, Ipv6Addr::new(0x2001, 0xdb8, 0, 0, 0, 0, 0, 1));
    let full: Ipv6Addr = "2001:0db8:0000:0000:0000:ff00:0042:8329".parse().unwrap();
    println!("{}", full);
    println!("{:?}", "300.1.1.1".parse::<Ipv4Addr>().is_err());
    match "10.0.0.7".parse::<IpAddr>().unwrap() {
        IpAddr::V4(v4) => println!("v4 {}", v4.octets()[3]),
        IpAddr::V6(v6) => println!("v6 {}", v6),
    }
    let built = SocketAddr::new(IpAddr::V4(Ipv4Addr::new(10, 1, 2, 3)), 99);
    println!("{}", built);
    let v4 = SocketAddrV4::new(Ipv4Addr::new(1, 2, 3, 4), 5);
    println!("{} {}", v4, SocketAddr::from(v4));
    let mut resolved = ("127.0.0.1", 7000).to_socket_addrs().unwrap();
    println!("{:?}", resolved.next());
    let listed: Vec<SocketAddr> = "127.0.0.1:9".to_socket_addrs().unwrap().collect();
    println!("{:?}", listed);
    println!("{}", "nonsense".parse::<SocketAddr>().unwrap_err());
    println!("{}", IpAddr::from([127, 0, 0, 1]));
}
