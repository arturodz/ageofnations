//! Usage: server [port] [ratings file] [--name NAME] [--accounts [ADDRESS,...]] [--invite-only] [--bind ADDRESS]
//!        server [port] [ratings file] --codes [N] [--accounts ADDRESS]
//! --bind :: also listens on IPv6. With --accounts only people who made an account on this server get in. Give the addresses under which players reach it,
//! such as play.example.org:4655, so that a login cannot be passed on by a server pretending to be this one.
//! With --invite-only, making an account takes an invite code. --codes prints new ones, each good for one account, also while the server runs.
fn main() -> std::io::Result<()> {
    let (mut plain, mut name, mut bind, mut accounts, mut invited, mut codes) = (vec![], String::new(), String::from("0.0.0.0"), None, false, None);
    let bad = |what: String| std::io::Error::new(std::io::ErrorKind::InvalidInput, what);
    let mut args = std::env::args().skip(1).peekable();
    while let Some(a) = args.next() {
        let mut value = || args.next_if(|v| !v.starts_with("--")).unwrap_or_default();
        match a.as_str() {
            "--name" => name = value(), "--bind" => bind = value(), "--accounts" => accounts = Some(value()), "--invite-only" => invited = true, "--codes" => codes = Some(value()),
            _ if a.starts_with("--") => return Err(bad(format!("unknown option {a}"))), _ => plain.push(a),
        }
    }
    let port = match plain.first() { Some(p) => p.parse().map_err(|_| bad(format!("{p} is not a port")))?, None => net::PORT };
    let ratings: std::path::PathBuf = plain.get(1).cloned().unwrap_or_else(|| "ratings.bin".into()).into();
    let known = accounts.iter().flat_map(|l| l.split(',')).filter(|a| !a.is_empty()).map(|a| net::account::address(a).filter(|_| a.parse::<u16>().is_err()).ok_or_else(|| bad(format!("{a} is not an address")))).collect::<Result<Vec<_>, _>>()?;
    if let Some(n) = codes {
        let n = if n.is_empty() { 1 } else { n.parse().ok().filter(|n| (1..=1000).contains(n)).ok_or_else(|| bad(format!("{n} is not a number from 1 to 1000")))? };
        for c in server::codes(ratings, n)? { println!("{}{c}", known.first().map_or(String::new(), |a| format!("aon://{a}/"))) }
        return Ok(());
    }
    let sock = std::net::UdpSocket::bind((bind.as_str(), port))?;
    let mut server = server::Server::new(sock, Some(ratings))?.named(&name);
    if accounts.is_some() || invited {
        if known.is_empty() { eprintln!("warning: without the addresses of this server after --accounts, another server could pass on the logins of its players") }
        server = server.with_accounts(known, invited);
    }
    println!("age of nations server listening on udp {port}");
    server.run()
}
