//! Deterministic game simulation. No floats, no clocks, no unordered maps: the same commands
//! always produce the same match, which is what lets the network send only commands.
pub mod ai;
pub mod combat;
pub mod command;
pub mod data;
pub mod gate;
pub mod map;
pub mod market;
pub mod nav;
pub mod ring;
pub mod units;
pub mod world;

pub use command::{Act, Command, Directive, Res};
pub use data::*;
pub use gate::*;
pub use map::*;
pub use world::*;
