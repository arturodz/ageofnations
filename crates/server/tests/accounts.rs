//! Accounts from the outside: honest clients on a bad line, and someone who writes their own packets.
use net::{account, account::Key, *};
use server::Server;
use std::{net::{SocketAddr, UdpSocket}, path::PathBuf, time::{Duration, Instant}};

const HERE: &str = "play.example.org:4655";

fn serve(file: Option<PathBuf>) -> SocketAddr { host(file, false) }
fn host(file: Option<PathBuf>, invited: bool) -> SocketAddr {
    let sock = UdpSocket::bind("127.0.0.1:0").unwrap();
    let at = sock.local_addr().unwrap();
    let mut s = Server::new(sock, file).unwrap().named("Test").with_accounts(vec![HERE.into()], invited);
    s.lead_in = Duration::ZERO;
    std::thread::spawn(|| s.run());
    at
}
fn client(at: SocketAddr, chaos: Chaos) -> Client {
    let mut c = Client::connect(&at.to_string(), 1, "ignored").unwrap();
    (c.address, c.chaos) = (HERE.into(), chaos);
    c
}
fn until(cs: &mut [&mut Client], mut done: impl FnMut(&[&mut Client]) -> bool) {
    let t = Instant::now();
    while !done(cs) {
        assert!(t.elapsed() < Duration::from_secs(30), "timed out: {:?}", cs.iter().map(|c| (&c.refused, &c.error, c.connected())).collect::<Vec<_>>());
        for c in cs.iter_mut() { c.poll() }
        std::thread::sleep(Duration::from_millis(3));
    }
}
/// Logs in and returns why it was refused, or nothing.
fn enter(c: &mut Client, name: &str, pass: Pass, new: bool) -> String {
    until(&mut [c], |c| c[0].gate);
    c.log_in(Login { name: name.into(), pass, new, invite: String::new() });
    until(&mut [c], |c| c[0].connected() || !c[0].refused.is_empty());
    c.refused.clone()
}
fn word(w: &str) -> Pass { Pass::Word(w.into()) }

#[test]
fn accounts_ratings_and_restarts() {
    let dir = std::env::temp_dir().join(format!("aon-accounts-{:x}", random()));
    std::fs::create_dir(&dir).unwrap();
    let file = dir.join("ratings.bin");
    let at = serve(Some(file.clone()));
    let bad = Chaos { loss_pct: 20, dup_pct: 20, lag_ms: 30, jitter_ms: 60 };
    let (mut a, mut b) = (client(at, bad), client(at, bad));
    assert_eq!(enter(&mut a, "Ann", word("correct horse"), true), "");
    assert_eq!(enter(&mut b, "ANN", word("another one"), true), "That name is taken.");
    assert_eq!(enter(&mut b, "Ann", word("wrong horse"), false), "Wrong name or password.");
    assert_eq!(enter(&mut b, "Nobody", word("wrong horse"), false), "Wrong name or password.");
    assert_eq!(enter(&mut b, "Bob", word("battery staple"), true), "");
    // A ranked match, which Ann wins.
    for c in [&mut a, &mut b] { c.ask(LobbyReq::Quick { mode: Mode::Duel, civ: 0, bans: 0 }) }
    until(&mut [&mut a, &mut b], |c| c.iter().all(|c| c.in_game()));
    let ann = a.room.as_ref().unwrap();
    assert_eq!(ann.seats[ann.me as usize].name, "Ann");
    let team = ann.game.as_ref().unwrap().seats[ann.me as usize].team;
    (a.winner, b.winner) = (Some(team), Some(team));
    until(&mut [&mut a, &mut b], |c| c[0].rating == 1020 && c[1].rating == 980);
    // Ann goes on at another computer with the key alone; the first one is told and does not fight for it.
    let key = a.key().unwrap().1;
    let mut c = client(at, Chaos::default());
    assert_eq!(enter(&mut c, "ann", Pass::Key(key), false), "");
    until(&mut [&mut a, &mut c], |c| c[0].refused.contains("another computer"));
    let t = Instant::now();
    until(&mut [&mut a, &mut c], |_| t.elapsed() > Duration::from_secs(5));
    assert!(c.connected() && !a.connected());
    // The same file under a new server: accounts and ratings are there.
    let at = serve(Some(file));
    let mut d = client(at, Chaos::default());
    assert_eq!(enter(&mut d, "Bob", word("battery staple"), false), "");
    until(&mut [&mut d], |c| c[0].rating == 980 && !c[0].top.is_empty());
    assert_eq!(d.top, [Best { name: "Ann".into(), rating: 1020, games: 1 }, Best { name: "Bob".into(), rating: 980, games: 1 }]);
    assert_eq!((d.top_all, d.top_mine), (2, 2));
    d.page(1);
    until(&mut [&mut d], |c| c[0].top.len() == 1 && c[0].top[0].name == "Bob");
    std::fs::remove_dir_all(dir).unwrap();
}

/// Everyone who tests this on one machine shares an address, so each server here sees one attacker.
struct Raw { sock: UdpSocket, cookie: u64 }
impl Raw {
    fn new(at: SocketAddr) -> Raw {
        let sock = UdpSocket::bind("127.0.0.1:0").unwrap();
        sock.connect(at).unwrap();
        sock.set_read_timeout(Some(Duration::from_millis(400))).unwrap();
        let mut r = Raw { sock, cookie: 0 };
        let Some(ToClient::Challenge { cookie }) = r.say(&ToServer::Hello { version: VERSION, cookie: 0, secret: 1, session: 1, name: String::new() }) else { panic!() };
        r.cookie = cookie;
        r
    }
    fn say(&mut self, m: &ToServer) -> Option<ToClient> { self.raw(&encode(m)).and_then(|b| decode(&b)) }
    fn raw(&mut self, b: &[u8]) -> Option<Vec<u8>> {
        self.sock.send(b).unwrap();
        let mut b = [0; 2048];
        // Whoever is in also hears about the lobby twice a second.
        loop { let n = self.sock.recv(&mut b).ok()?; if !matches!(decode(&b[..n]), Some(ToClient::Lobby { .. })) { return Some(b[..n].to_vec()) } }
    }
    fn salt(&mut self, name: &str) -> ([u8; 16], Key) {
        let Some(ToClient::Salt { salt, nonce }) = self.say(&ToServer::Salt { version: VERSION, cookie: self.cookie, name: name.into() }) else { panic!("no salt") };
        (salt, nonce)
    }
    fn form(&self, name: &str, k: &Key, nonce: Key, session: u64, address: &str, new: bool) -> ToServer {
        let new = new.then(|| account::public(k));
        ToServer::Enter { cookie: self.cookie, session, name: name.into(), address: address.into(), nonce, new, invite: String::new(), sig: account::sign(k, &nonce, session, name, address, &new) }
    }
    fn enter(&mut self, name: &str, k: &Key, new: bool) -> Option<ToClient> { let (_, n) = self.salt(name); let m = self.form(name, k, n, 5, HERE, new); self.say(&m) }
}
fn why(m: Option<ToClient>) -> String { match m { Some(ToClient::Login { why, .. }) => why, m => panic!("{m:?}") } }

#[test]
fn logins_cannot_be_forged_replayed_or_passed_on() {
    let at = serve(None);
    let (mut a, mut thief) = (Raw::new(at), Raw::new(at));
    let k = account::secure();
    assert!(matches!(a.enter("Ann", &k, true), Some(ToClient::Welcome { .. })));
    // Without logging in nobody gets past the greeting, whatever secret they claim.
    assert_eq!(why(thief.say(&ToServer::Hello { version: VERSION, cookie: thief.cookie, secret: 1, session: 5, name: "Ann".into() })), "");
    let (_, n) = a.salt("Ann");
    let heard = a.form("Ann", &k, n, 6, HERE, false);
    assert!(matches!(a.say(&heard), Some(ToClient::Welcome { .. })));
    // The same words from somewhere else, with that place's own cookie.
    let ToServer::Enter { session, name, address, nonce, new, sig, .. } = heard.clone() else { panic!() };
    assert_eq!(thief.say(&ToServer::Enter { cookie: thief.cookie, session, name, address, nonce, new, invite: String::new(), sig: sig.clone() }), None, "a used login is worth nothing");
    let (_, n) = thief.salt("Ann");
    assert_eq!(why(thief.say(&ToServer::Enter { cookie: thief.cookie, session: 6, name: "Ann".into(), address: HERE.into(), nonce: n, new: None, invite: String::new(), sig })), "Wrong name or password.");
    // Signed with another key, and with no signature at all.
    assert_eq!(why(thief.enter("Ann", &account::secure(), false)), "Wrong name or password.");
    let (_, n) = thief.salt("Ann");
    assert_eq!(why(thief.say(&ToServer::Enter { cookie: thief.cookie, session: 6, name: "Ann".into(), address: HERE.into(), nonce: n, new: None, invite: String::new(), sig: vec![] })), "Wrong name or password.");
    // A login the real player made for another server, which passes it on.
    let (_, n) = thief.salt("Ann");
    let m = thief.form("Ann", &k, n, 6, "evil.example.org:4655", false);
    assert!(why(thief.say(&m)).contains(HERE));
    // Names: taken ones, hidden letters, and salts that tell nothing.
    assert_eq!(why(thief.enter("aNN", &account::secure(), true)), "That name is taken.");
    assert!(why(thief.enter("Ann\u{200b}", &account::secure(), true)).contains("3 to 16"));
    assert_eq!((a.salt("ann").0, a.salt("nobody").0), (a.salt("Ann").0, a.salt("NOBODY").0));
    assert_ne!(a.salt("ann").0, a.salt("nobody").0);
}

#[test]
fn guessing_and_flooding_run_into_limits() {
    let at = serve(None);
    let mut r = Raw::new(at);
    let (k, mut made) = (account::secure(), 0);
    for i in 0..14 { match r.enter(&format!("many{i}"), &k, true) { Some(ToClient::Welcome { .. }) => made += 1, m => assert!(why(m).contains("Too many new accounts")) } }
    assert_eq!(made, 10);
    let tries: Vec<String> = (0..14).map(|_| why(r.enter("many0", &account::secure(), false))).collect();
    assert!(tries[0].starts_with("Wrong") && tries[13].starts_with("Too many tries"), "{tries:?}");
    let mut r = Raw::new(at);
    // Questions about the server: no answer longer than the question, none to short ones, and not without end.
    let mut b = encode(&ToServer::Info { nonce: 9 });
    assert_eq!(r.raw(&b), None);
    b.resize(INFO, 0);
    let a = r.raw(&b).unwrap();
    assert!(a.len() <= b.len() && matches!(decode(&a), Some(ToClient::Info { nonce: 9, version: VERSION, door: Door::Accounts, .. })));
    for _ in 0..500 { r.sock.send(&b).unwrap(); }
    let (mut n, mut buf) = (0, [0; 2048]);
    while r.sock.recv(&mut buf).is_ok() { n += 1 }
    assert!((20..120).contains(&n), "{n} answers");
    // And the server is still there for others.
    assert!(look(at.to_string()).recv().unwrap().is_some_and(|s| s.name == "Test" && s.door == Door::Accounts && s.ping > 0));
    // Rubbish of every kind does no harm.
    let mut x = 1u64;
    for i in 0..20_000 { let v: Vec<u8> = (0..i % 90).map(|j| { x ^= x << 13; x ^= x >> 7; x ^= x << 17; if j == 0 { (x % 9) as u8 } else { x as u8 } }).collect(); let _ = r.sock.send(&v); }
    std::thread::sleep(Duration::from_secs(1));
    assert!(look(at.to_string()).recv().unwrap().is_some());
}

#[test]
fn by_invitation_only() {
    let dir = std::env::temp_dir().join(format!("aon-invite-{:x}", random()));
    std::fs::create_dir(&dir).unwrap();
    let file = dir.join("ratings.bin");
    assert!(server::codes(file.clone(), 1).is_err(), "codes of a file that is not there would fit nothing");
    let at = host(Some(file.clone()), true);
    let t = Instant::now();
    while !file.exists() { assert!(t.elapsed() < Duration::from_secs(10)); std::thread::sleep(Duration::from_millis(50)) }
    let code = server::codes(file.clone(), 1).unwrap().remove(0);
    let join = |name: &str, code: &str| {
        let mut c = client(at, Chaos { loss_pct: 20, dup_pct: 20, ..Chaos::default() });
        until(&mut [&mut c], |c| c[0].gate);
        assert_eq!(c.door, Door::Invited);
        c.log_in(Login { name: name.into(), pass: word("correct horse"), new: true, invite: code.into() });
        until(&mut [&mut c], |c| c[0].connected() || !c[0].refused.is_empty());
        c.refused.clone()
    };
    assert!(join("Ann", "").starts_with("You need an invite code"));
    assert!(join("Ann", "0000-0000-0000-0000").starts_with("That invite code is wrong"));
    assert_eq!(join("Ann", &code), "");
    assert!(join("Bob", &code).starts_with("That invite code is wrong or already used"));
    // A name that is taken does not cost the code.
    let code = server::codes(file, 1).unwrap().remove(0);
    assert_eq!(join("Ann", &code), "That name is taken.");
    assert_eq!(join("Bob", &code), "");
    // Who has an account needs no code.
    let mut c = client(at, Chaos::default());
    assert_eq!(enter(&mut c, "Ann", word("correct horse"), false), "");
    std::fs::remove_dir_all(dir).unwrap();
}
