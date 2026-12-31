pub mod action;
pub mod buttons;
pub mod clock;
pub mod columns;
pub mod effect;
pub mod eval;
mod facts;
pub mod fight;
pub mod frames;
pub mod gauges;
pub mod height;
pub mod layers;
pub mod mechanics;
pub mod picks;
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

// Each holds where its feature is on: rules of the game no result has depended on so far, and a step of the search.
pub mod rules {
    pub const STAMINA: bool = cfg!(feature = "stamina");
    pub const SWAP_COOLDOWN: bool = cfg!(feature = "swap-cooldown");
    // Whoever leaves stays there a moment longer.
    pub const FADE: bool = cfg!(feature = "fade");
    // A branch that gives nothing refuses the button.
    pub const REFUSING_BRANCHES: bool = cfg!(feature = "refusing-branches");
    // Whoever comes in under another's motion stop is held by it.
    pub const HELD_SWAP_IN: bool = cfg!(feature = "held-swap-in");
    // When to Tune Break is planned ahead.
    pub const BREAK_PLAN: bool = cfg!(feature = "break-plan");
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
