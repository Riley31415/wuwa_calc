use super::effect::E;
use super::frames::Kind;
use super::gauges::Bars;
use super::room::Room;
use std::ops::{BitOr, BitOrAssign, Deref};

// The bars a question may look at, each a fact of its own.
pub const TOLD_BARS: [Kind; 4] = [Kind::Concerto, Kind::Forte1, Kind::Forte2, Kind::Forte3];

// What a question of the watch looked at, or what has changed since: a bit for each, and 64 that all effects share.
// Two effects on one bit cost an ask too many, never a wrong answer.
#[derive(Clone, Copy, Default)]
pub struct Facts {
    things: u64,
    effects: u64,
}
impl Facts {
    pub const NONE: Facts = Facts::thing(0);
    // What no change is told of: an answer that looked at it holds only while nothing at all happens.
    pub const UNTOLD: Facts = Facts::thing(1);
    pub const CHARGES: Facts = Facts::thing(1 << 1);
    pub const HANDED: Facts = Facts::thing(1 << 2);
    // What every answer goes by: where they stand, the time stops, whether the enemy's bar is full, the steps to come.
    pub const ALWAYS: Facts = Facts::thing(1 << 3);

    const fn thing(things: u64) -> Facts {
        Facts { things, effects: 0 }
    }
    #[inline]
    pub const fn bar(of: Kind) -> Facts {
        match of {
            Kind::Concerto => Facts::thing(1 << 4),
            Kind::Forte1 => Facts::thing(1 << 5),
            Kind::Forte2 => Facts::thing(1 << 6),
            Kind::Forte3 => Facts::thing(1 << 7),
            _ => Facts::UNTOLD,
        }
    }
    // Those a gain or a spend moves.
    #[inline]
    pub(super) fn moved(by: &Bars) -> Facts {
        let told = |all, bar| if by[bar] != 0.0 { all | Facts::bar(bar) } else { all };
        TOLD_BARS.into_iter().fold(Facts::NONE, told)
    }
    #[inline]
    pub fn effect(of: E) -> Facts {
        Facts { things: 0, effects: 1 << (of.index() % 64) }
    }
    // One nobody held until now had no index when it was looked for, which is the same as index 0.
    #[inline]
    pub fn changed(of: E) -> Facts {
        Facts { things: 0, effects: Facts::effect(of).effects | 1 }
    }
    pub fn is_told(self) -> bool {
        !self.meets(Facts::UNTOLD)
    }
    pub fn has_effects(self) -> bool {
        self.effects != 0
    }
    pub fn meets(self, other: Facts) -> bool {
        self.things & other.things != 0 || self.effects & other.effects != 0
    }
}
impl BitOr for Facts {
    type Output = Facts;
    #[inline]
    fn bitor(self, by: Facts) -> Facts {
        Facts { things: self.things | by.things, effects: self.effects | by.effects }
    }
}
impl BitOrAssign for Facts {
    #[inline]
    fn bitor_assign(&mut self, by: Facts) {
        *self = *self | by;
    }
}

// A part of the fight that questions look at: read as it is, and written only along with what is told of it.
#[derive(Clone, Default)]
pub struct Told<T>(T);
impl<T> Told<T> {
    pub(super) fn new(of: T) -> Told<T> {
        Told(of)
    }
    #[inline]
    pub(super) fn change(&mut self, changed: &mut Facts, what: Facts) -> &mut T {
        *changed |= what;
        &mut self.0
    }
}
impl<T> Deref for Told<T> {
    type Target = T;
    #[inline]
    fn deref(&self) -> &T {
        &self.0
    }
}
impl<T: Room> Room for Told<T> {
    fn empty(&mut self) {
        self.0.empty();
    }
}
