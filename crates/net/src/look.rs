//! Asks a server who it is, for the list of servers, without joining it.
use crate::*;
use std::{net::{SocketAddr, ToSocketAddrs, UdpSocket}, sync::mpsc::{channel, Receiver}, time::{Duration, Instant}};

#[derive(Clone, Debug, PartialEq)]
pub struct Seen { pub at: SocketAddr, pub name: String, pub version: u16, pub players: u16, pub door: Door, pub ping: u16 }

/// The answer comes once, None if nobody answered. On a thread of its own, because finding a name can take seconds.
pub fn look(address: String) -> Receiver<Option<Seen>> {
    let (tell, hear) = channel();
    std::thread::spawn(move || { let _ = tell.send(ask(&address)); });
    hear
}

fn ask(address: &str) -> Option<Seen> {
    let at = address.to_socket_addrs().ok()?.next()?;
    let sock = UdpSocket::bind(if at.is_ipv4() { "0.0.0.0:0" } else { "[::]:0" }).ok()?;
    let mut buf = [0u8; PACKET];
    for _ in 0..3 {
        let nonce = random();
        // As long as the longest answer: a server never sends more than it was sent.
        let mut b = encode(&ToServer::Info { nonce });
        b.resize(INFO, 0);
        let sent = Instant::now();
        sock.send_to(&b, at).ok()?;
        while let Some(left) = Duration::from_millis(700).checked_sub(sent.elapsed()).filter(|d| !d.is_zero()) {
            sock.set_read_timeout(Some(left)).ok()?;
            let Ok((n, from)) = sock.recv_from(&mut buf) else { break };
            let Some(ToClient::Info { nonce: echo, version, name, players, door }) = decode(&buf[..n]) else { continue };
            if from == at && echo == nonce { return Some(Seen { at, name: clean(&name, 24), version, players, door, ping: sent.elapsed().as_millis().clamp(1, 9999) as u16 }) }
        }
    }
    None
}
