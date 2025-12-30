#[derive(Debug)]
struct Ipv4Addr {
    a: u8,
    b: u8,
    c: u8,
    d: u8,
}

#[derive(Debug)]
struct Ipv6Addr {
    addr: String,
}

#[derive(Debug)]
enum IpAddr {
    V4(Ipv4Addr),
    V6(Ipv6Addr),
}

impl IpAddr {
    fn call(&self) {
        println!("Calling {:?}", self);
        let _ = match self {
            IpAddr::V4(addr) => {
                println!("IPv4 address: {} {} {} {}", addr.a, addr.b, addr.c, addr.d)
            }
            IpAddr::V6(addr) => println!("IPv6 address: {:?}", addr.addr),
        };
    }
}

fn route(ip_kind: &IpAddr) {
    println!("Routing for {:?}", ip_kind);
    match ip_kind {
        IpAddr::V4(addr) => println!("IPv4 address: {:?}", addr),
        IpAddr::V6(addr) => println!("IPv6 address: {:?}", addr),
    }
}

fn main() {
    let home = IpAddr::V4(Ipv4Addr {
        a: 127,
        b: 0,
        c: 0,
        d: 1,
    });
    let loopback = IpAddr::V6(Ipv6Addr {
        addr: "::1".to_string(),
    });

    route(&home);
    home.call();

    route(&loopback);
    loopback.call();

    println!("Hello, world!");
}
