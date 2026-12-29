use crate::engine::prelude::*;

// How long until a resonator's or a piece's passive answers again, by its row, as `extract/engine/` writes it.
#[derive(Clone, Copy)]
pub struct Passives(&'static [(u64, Time)]);

impl Passives {
    const fn at(self, row: u64) -> Time {
        let mut i = 0;
        while i < self.0.len() {
            if self.0[i].0 == row {
                return self.0[i].1;
            }
            i += 1;
        }
        panic!("extract/data/ has no cooldown of such a passive")
    }
    pub const fn cooldown(self, id: u64) -> Duration {
        Duration::Time(self.at(passive(id)))
    }
    // The one all of these have.
    pub const fn cooldown_of(self, rows: Rows) -> Duration {
        let one = self.at(rows[0]);
        let mut i = 1;
        while i < rows.len() {
            assert!(self.at(rows[i]).in_units() == one.in_units(), "their cooldowns differ");
            i += 1;
        }
        Duration::Time(one)
    }
}

// The times of one of a resonator's skills, as `extract/engine/actions.py` writes them with each of its plays.
#[derive(Clone, Copy)]
pub struct Skill {
    cooldown: Time,
    charges: i32,
    // The frames from its cast its next stage can be pressed in.
    next_stage: Option<(i32, i32)>,
}
#[derive(Clone, Copy)]
pub struct Skills(&'static [(u64, Skill)]);

impl Skills {
    const fn at(self, id: u64) -> Skill {
        let mut i = 0;
        while i < self.0.len() {
            if self.0[i].0 == id {
                return self.0[i].1;
            }
            i += 1;
        }
        panic!("extract/data/ has no times of such a skill")
    }
    pub const fn cooldown(self, id: u64) -> Cooldown {
        let of = self.at(id);
        assert!(of.cooldown.is_some(), "a skill with no cooldown");
        Cooldown { time: of.cooldown, charges: of.charges, ..COOLDOWN }
    }
    // What a cooldown becomes while this is held, where the game has the skill it is then in the place of the other.
    pub const fn upgrade(self, held: E, id: u64) -> Option<(E, Time, i32)> {
        let of = self.cooldown(id);
        Some((held, of.time, of.charges))
    }
    const fn next_stage(self, id: u64) -> (i32, i32) {
        self.at(id).next_stage.expect("a skill with no next stage")
    }
    pub const fn opens(self, id: u64) -> i32 {
        self.next_stage(id).0
    }
    pub const fn stays_open(self, id: u64) -> i32 {
        let (from, until) = self.next_stage(id);
        until - from
    }
}

include!(concat!(env!("OUT_DIR"), "/passives.rs"));
include!(concat!(env!("OUT_DIR"), "/skills.rs"));
