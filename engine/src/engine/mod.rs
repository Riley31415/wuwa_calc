pub mod action;
pub mod buttons;
pub mod clock;
pub mod columns;
pub mod effect;
pub mod eval;
pub mod fight;
pub mod frames;
pub mod gauges;
pub mod height;
pub mod layers;
pub mod mechanics;
pub mod resonator;
mod room;
pub mod rotation;
pub mod run;
pub mod schedule;
#[cfg(feature = "shadow")]
pub mod shadow;
pub mod sleep;
pub mod stamina;
pub mod stats;
pub mod time;
pub mod title;
pub mod totals;
pub mod trace;
pub mod valid;

// Rules of the game no result has depended on so far: each is played where its feature is on.
pub mod rules {
    pub const STAMINA: bool = cfg!(feature = "stamina");
    pub const SWAP_COOLDOWN: bool = cfg!(feature = "swap-cooldown");
    // Whoever leaves stays there a moment longer.
    pub const FADE: bool = cfg!(feature = "fade");
}

// What a kit is written in.
pub mod prelude {
    pub use super::action::*;
    pub use super::effect::*;
    pub use super::fight::{Fight, Reason, Wait};
    pub use super::frames::Kind::{
        Concerto, DirectOfftune, Energy, Forte1, Forte2, Forte3, Forte4, Heal, Offtune, Stamina,
    };
    pub use super::frames::*;
    pub use super::gauges::Bars;
    pub use super::mechanics::*;
    pub use super::resonator::*;
    pub use super::rotation::*;
    pub use super::stamina::{NO_REGEN, Rate, STAMINA_MAX};
    pub use super::stats::Position::{Grounded, Midair};
    pub use super::stats::Stat::*;
    pub use super::stats::*;
    pub use super::time::Time;
    pub use super::title::*;
    pub use super::valid::View;
    pub use crate::rotation;
}
