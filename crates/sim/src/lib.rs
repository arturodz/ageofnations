//! Deterministic game simulation. No floats, no clocks, no unordered maps: the same commands
//! always produce the same match, which is what lets the network send only commands.
pub mod ai;
mod allies;
pub mod beasts;
pub mod combat;
pub mod command;
pub mod data;
pub mod forecast;
pub mod garrison;
pub mod gate;
pub mod host;
#[cfg(test)]
mod judge;
pub mod lands;
pub mod map;
pub mod market;
pub mod micro;
pub mod nav;
mod overseas;
pub mod plan;
pub mod purse;
pub mod ring;
pub mod team;
pub mod town;
pub mod units;
pub mod victory;
pub mod world;

pub use beasts::{fauna, Fauna};
pub use command::{Act, Command, Directive, Res};
pub use data::*;
pub use garrison::{admits, room};
pub use gate::*;
pub use lands::{MapKind, Size, DRY, LUSH, MAP_KINDS, MILD, RANKED, SIZES, SNOW};
pub use map::*;
pub use victory::{Clock, How, Relic, Rules, Start, Victory, HOLD, MONUMENT, STARTS, VICTORIES, WAIT};
pub use world::*;
