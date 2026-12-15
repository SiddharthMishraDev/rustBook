enum IpAddrKind {
    V4,
    V6,
}

enum IpAddr {
    V4(string),
    V6(string),
}

fn main() {
    let four = IpAddrKind::V4;
    let six = IpAddrKind::V6;
    let home = IpAddr::V4(String::from("127.0.0.1"));
    let loopback = IpAddr::V6(String::from("::1"));
    println!("Hello, world!");
}

impl IpAddr {}
