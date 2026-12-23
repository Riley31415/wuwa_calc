pub mod action;
pub mod clock;
pub mod eval;
pub mod fight;
pub mod frames;
pub mod gauges;
pub mod gear;
pub mod mechanics;
pub mod resonator;
pub mod rotation;
pub mod run;
pub mod schedule;
pub mod stamina;
pub mod stats;
pub mod trace;
pub mod valid;

// Rules of the game no result has depended on so far: each is played while its switch is on.
pub mod rules {
    pub const STAMINA: bool = false;
    pub const SWAP_COOLDOWN: bool = false;
    // The input of a plain swap that no cut has waited for.
    pub const SWAP_INPUT: bool = false;
    // An Outro waits for a hit still landing to fill its bar.
    pub const CONCERTO_WAIT: bool = false;
    // Whoever leaves stays there a moment longer.
    pub const FADE: bool = false;
}

// What a kit is written in.
pub mod prelude {
    pub use super::action::*;
    pub use super::fight::{Fight, Reason, Wait};
    pub use super::frames::Kind::{
        Concerto, DirectOfftune, Energy, Forte1, Forte2, Forte3, Forte4, Heal, Offtune, Stamina,
    };
    pub use super::frames::*;
    pub use super::gauges::Bars;
    pub use super::gear::*;
    pub use super::mechanics::*;
    pub use super::resonator::*;
    pub use super::rotation::*;
    pub use super::stamina::{NO_REGEN, Rate, STAMINA_MAX};
    pub use super::stats::Position::{Grounded, Midair};
    pub use super::stats::Stat::*;
    pub use super::stats::*;
    pub use super::valid::View;
    pub use crate::rotation;
}
