//! Protocol shared by the game and the server, and the client half of the connection.
//!
//! Everything travels over UDP. Nothing is ever "sent once": each packet restates whatever the other side has
//! not confirmed yet, so a lost packet costs one interval (50 ms), never a stall behind a retransmission timer.
pub mod account;
mod client;
mod look;
mod playout;
pub mod record;
pub use client::{random, Chaos, Client, Login, Pass};
pub use look::{look, Seen};
pub use playout::Playout;

use serde::{Deserialize, Serialize};
use sim::{command::MAX_IDS, Command, MapKind, Setup, Rules, Size};

pub const VERSION: u16 = 10;
/// As the seat in a `Pause`: nobody paused, the match is about to begin and everybody is still loading.
pub const START: u8 = u8::MAX;
pub const PORT: u16 = 4655;
/// Stays under every common path MTU.
pub const PACKET: usize = 1200;
/// How long a question about a server has to be: the answer is never longer, so nobody can flood others through it.
pub const INFO: usize = 160;
pub const TURN_MS: u64 = 50;
pub const MAX_SEATS: usize = 8;
/// Longest chat message, in characters.
pub const MAX_CHAT: usize = 120;
/// Maps ranked matches are played on, and how many of them each player may strike out.
pub const POOL: [MapKind; 9] = [MapKind::Plains, MapKind::Lake, MapKind::River, MapKind::Arabia, MapKind::Arena, MapKind::Islands, MapKind::GoldRush, MapKind::Hideout, MapKind::Acropolis];
pub const BANS: u32 = 3;
/// Players on one page of the list of the best.
pub const PAGE: usize = 10;

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug)]
pub enum Mode { Duel, Teams }

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub enum LobbyReq {
    Create { map: MapKind, pop: u16 },
    Join(String),
    /// Matchmaking against players of similar rating. `bans` has a bit for every map of `POOL` the player does not want.
    Quick { mode: Mode, civ: u8, bans: u16 },
    Leave,
    Civ(u8),
    Team(u8),
    /// Host only.
    AddAi { level: u8 },
    RemoveSeat(u8),
    SeatCiv { seat: u8, civ: u8 },
    SeatTeam { seat: u8, team: u8 },
    /// Handicap in percent, for anyone in a private game.
    SeatBoost { seat: u8, boost: u8 },
    Rules { map: MapKind, size: Size, pop: u16, rules: Rules },
    Start,
    /// During a match it can be for allies only.
    Chat { text: String, allies: bool },
    /// Points allies to a tile of the map.
    Signal { x: u16, y: u16 },
    /// Stops the match for everyone, or lets it go on.
    Pause(bool),
    /// Once a match is over: wants to play again with the same people, or no longer.
    Rematch(bool),
    /// Watches a running match, some minutes behind it.
    Watch(String),
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub enum Talk { Text(String), Signal(u16, u16) }

/// Something a player said. It never enters the command log, so it cannot influence the match.
#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct Line {
    /// Grows with every line of a room.
    pub n: u32,
    pub seat: u8,
    pub name: String,
    pub allies: bool,
    pub what: Talk,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub enum ToServer {
    /// `secret` identifies the player across restarts; it is what makes reconnecting automatic.
    /// `session` changes whenever the program starts, telling the server that numbering begins anew.
    /// `cookie` is what the last `Challenge` said, or zero.
    Hello { version: u16, cookie: u64, secret: u64, session: u64, name: String },
    /// `clock` and `ping` as in `Play`.
    Lobby { token: u64, reqs: Vec<(u32, LobbyReq)>, clock: u32, ping: u16 },
    Play {
        token: u64,
        /// Log entries and turns received without gaps.
        entries: u32,
        turn: u32,
        /// Unconfirmed commands, oldest first.
        cmds: Vec<(u32, Command)>,
        /// Echoed back to measure the round trip.
        clock: u32,
        /// The round trip measured so far, for the others to see. Zero before the first.
        ping: u16,
        hash: (u32, u64),
        winner: Option<u8>,
    },
    Bye { token: u64 },
    /// Who are you? Anyone may ask, in a packet of `INFO` bytes.
    Info { nonce: u64 },
    /// What logging in as `name` needs.
    Salt { version: u16, cookie: u64, name: String },
    /// Logs in, or with `new`, a public key, makes the account, for which some servers want an invite code. See `account`.
    Enter { cookie: u64, session: u64, name: String, address: String, nonce: [u8; 32], new: Option<[u8; 32]>, invite: String, sig: Vec<u8> },
    /// Asks for the best players, from this place on.
    Top { token: u64, from: u32 },
    /// Asks which ranked matches can be watched.
    Matches { token: u64 },
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct SeatView {
    pub name: String,
    pub civ: u8,
    pub team: u8,
    pub ai: u8,
    pub boost: u8,
    pub online: bool,
    /// Milliseconds to the server and back, as this player measures them; zero while unknown and for computers.
    pub ping: u16,
    /// Wants a rematch.
    pub again: bool,
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug)]
pub struct Pause {
    pub seat: u8,
    /// Seconds until play goes on: by itself, or, once `resuming`, because somebody asked.
    pub left: u16,
    pub resuming: bool,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct RoomView {
    pub code: String,
    pub map: MapKind,
    pub size: Size,
    pub pop: u16,
    pub rules: Rules,
    pub seats: Vec<SeatView>,
    pub me: u8,
    pub host: bool,
    pub ranked: bool,
    /// The newest lines this player may read, oldest first.
    pub chat: Vec<Line>,
    /// Present once the match is running.
    pub game: Option<Setup>,
    pub pause: Option<Pause>,
    /// How often this player may still pause.
    pub pauses: u8,
    /// This one only looks on and sees everything, late; `me` means nothing then.
    pub watch: bool,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub enum ToClient {
    /// Greet again with this cookie. Only the real owner of an address hears it, so nobody can
    /// have the server send traffic to someone else.
    Challenge { cookie: u64 },
    Welcome { token: u64 },
    /// `seq` grows with every snapshot, so one that was overtaken on the way can be ignored.
    Lobby { seq: u32, ack: u32, clock: u32, rating: i32, waiting: u16, room: Option<RoomView>, error: String },
    Turns {
        /// Index of the first entry in this packet.
        first: u32,
        entries: Vec<(u32, u8, Command)>,
        /// Once a client holds this many entries, every turn before `turn` is complete.
        upto: u32,
        turn: u32,
        ack: u32,
        /// The client's clock, moved on by the time it lay here, so that only the way counts.
        clock: u32,
        online: u8,
        desync: bool,
    },
    Reject(String),
    Info { nonce: u64, version: u16, name: String, players: u16, door: Door },
    /// This server wants an account; why a try failed, or nothing. `nonce` says which try, as an answer may come late.
    Login { why: String, door: Door, nonce: Option<[u8; 32]> },
    Salt { salt: [u8; 16], nonce: [u8; 32] },
    /// `mine` is the place of who asks, from 1, or 0 without one; `all` is how many have a place.
    Top { from: u32, all: u32, mine: u32, list: Vec<Best> },
    Matches(Vec<Running>),
}

/// Who gets in on a server.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug, Default)]
pub enum Door { #[default] Open, Accounts, Invited }

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct Best { pub name: String, pub rating: i32, pub games: u32 }

/// A ranked match that can be watched: its players with rating and team, and how many minutes have been played.
#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct Running { pub code: String, pub map: MapKind, pub minutes: u16, pub players: Vec<(String, i32, u8)> }

pub fn encode<T: Serialize>(m: &T) -> Vec<u8> { postcard::to_stdvec(m).expect("message types always serialise") }
pub fn decode<'a, T: Deserialize<'a>>(b: &'a [u8]) -> Option<T> { postcard::from_bytes(b).ok() }

/// Text from another machine without control characters and with an end.
pub fn clean(s: &str, max: usize) -> String { s.chars().filter(|c| !c.is_control()).take(max).collect::<String>().trim().to_string() }

/// Memory a command takes in the log, or None if no honest game would send it.
pub fn weigh(c: &Command) -> Option<usize> {
    let on = |x: i32, y: i32| (-1024..1024).contains(&x) && (-1024..1024).contains(&y);
    let ids = match c {
        Command::Order { ids, .. } | Command::Delete { ids } | Command::Lock { ids, .. } | Command::Donate { ids, .. } => ids,
        // Far enough off the map, tile arithmetic would wrap around and stop everyone's game.
        Command::Place { ids, x, y, .. } | Command::Gate { ids, x, y, .. } if on(*x, *y) => ids,
        Command::WallLine { ids, from, to, .. } if on(from.0, from.1) && on(to.0, to.1) => ids,
        Command::Place { .. } | Command::Gate { .. } | Command::WallLine { .. } => return None,
        _ => return Some(std::mem::size_of::<(u32, u8, Command)>()),
    };
    (ids.len() <= MAX_IDS).then(|| std::mem::size_of::<(u32, u8, Command)>() + ids.len() * 4)
}
