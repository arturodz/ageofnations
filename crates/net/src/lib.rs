//! Protocol shared by the game and the server, and the client half of the connection.
//!
//! Everything travels over UDP. Nothing is ever "sent once": each packet restates whatever the other side has
//! not confirmed yet, so a lost packet costs one interval (50 ms), never a stall behind a retransmission timer.
mod client;
mod playout;
pub use client::{random, Chaos, Client};
pub use playout::Playout;

use serde::{Deserialize, Serialize};
use sim::{Command, MapKind, Setup};

pub const VERSION: u16 = 1;
pub const PORT: u16 = 4655;
/// Stays under every common path MTU.
pub const PACKET: usize = 1200;
pub const TURN_MS: u64 = 50;
pub const MAX_SEATS: usize = 8;

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug)]
pub enum Mode { Duel, Teams }

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub enum LobbyReq {
    Create { map: MapKind, pop: u16 },
    Join(String),
    /// Matchmaking against players of similar rating.
    Quick { mode: Mode, civ: u8 },
    Leave,
    Civ(u8),
    Team(u8),
    /// Host only.
    AddAi { level: u8 },
    RemoveSeat(u8),
    SeatCiv { seat: u8, civ: u8 },
    SeatTeam { seat: u8, team: u8 },
    Rules { map: MapKind, pop: u16 },
    Start,
    Chat(String),
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub enum ToServer {
    /// `secret` identifies the player across restarts; it is what makes reconnecting automatic.
    /// `session` changes whenever the program starts, telling the server that numbering begins anew.
    /// `cookie` is what the last `Challenge` said, or zero.
    Hello { version: u16, cookie: u64, secret: u64, session: u64, name: String },
    Lobby { token: u64, reqs: Vec<(u32, LobbyReq)> },
    Play {
        token: u64,
        /// Log entries and turns received without gaps.
        entries: u32,
        turn: u32,
        /// Unconfirmed commands, oldest first.
        cmds: Vec<(u32, Command)>,
        /// Echoed back to measure the round trip.
        clock: u32,
        hash: (u32, u64),
        winner: Option<u8>,
    },
    Bye { token: u64 },
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct SeatView {
    pub name: String,
    pub civ: u8,
    pub team: u8,
    pub ai: u8,
    pub online: bool,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct RoomView {
    pub code: String,
    pub map: MapKind,
    pub pop: u16,
    pub seats: Vec<SeatView>,
    pub me: u8,
    pub host: bool,
    pub ranked: bool,
    pub chat: Vec<String>,
    /// Present once the match is running.
    pub game: Option<Setup>,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub enum ToClient {
    /// Greet again with this cookie. Only the real owner of an address hears it, so nobody can
    /// have the server send traffic to someone else.
    Challenge { cookie: u64 },
    Welcome { token: u64 },
    /// `seq` grows with every snapshot, so one that was overtaken on the way can be ignored.
    Lobby { seq: u32, ack: u32, rating: i32, waiting: u16, room: Option<RoomView>, error: String },
    Turns {
        /// Index of the first entry in this packet.
        first: u32,
        entries: Vec<(u32, u8, Command)>,
        /// Once a client holds this many entries, every turn before `turn` is complete.
        upto: u32,
        turn: u32,
        ack: u32,
        clock: u32,
        online: u8,
        desync: bool,
    },
    Reject(String),
}

pub fn encode<T: Serialize>(m: &T) -> Vec<u8> { postcard::to_stdvec(m).expect("message types always serialise") }
pub fn decode<'a, T: Deserialize<'a>>(b: &'a [u8]) -> Option<T> { postcard::from_bytes(b).ok() }
