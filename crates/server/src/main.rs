//! Usage: server [port] [ratings file]
fn main() -> std::io::Result<()> {
    let mut args = std::env::args().skip(1);
    let port = args.next().and_then(|p| p.parse().ok()).unwrap_or(net::PORT);
    let ratings = args.next().unwrap_or_else(|| "ratings.bin".into());
    let sock = std::net::UdpSocket::bind(("0.0.0.0", port))?;
    println!("age of nations server listening on udp {port}");
    server::Server::new(sock, Some(ratings.into())).run()
}
