use crate::engine::prelude::*;

// The numbers of one of a resonator's buffs, as `extract/engine/buffs.py` writes them to `extract/data/`.
#[derive(Clone, Copy)]
pub struct Row {
    stats: Option<&'static [StatLine]>,
    frames: i32,
    stacks: i32,
    expires_by: i32,
    lost_on_swap: bool,
    // In frames, whole or not.
    period: f64,
    ticks_at_once: bool,
    cooldown: i32,
}

impl Row {
    const fn pays(&self) -> &'static [StatLine] {
        self.stats.expect("a buff that pays by more than its own stats")
    }
}

// The game's 0.02 s, in frames: a tick's clock keeps the part of a frame it is past.
const AT_ONCE: f64 = 1.2;

// A resonator's buffs, by row: a buff's number, or a `sequence`.
#[derive(Clone, Copy)]
pub struct Table(&'static [(u64, Row)]);

impl Table {
    const fn at(self, id: u64) -> &'static (u64, Row) {
        let mut i = 0;
        while i < self.0.len() {
            if self.0[i].0 == id {
                return &self.0[i];
            }
            i += 1;
        }
        panic!("extract/data/ has no such buff")
    }
    // Its stats are paid for each stack where it has more than one.
    pub const fn buff(self, id: u64) -> Effect {
        let (id, row) = self.at(id);
        Effect {
            rows: std::slice::from_ref(id),
            max_stacks: row.stacks,
            duration: Duration::Frames(row.frames),
            expires_by: row.expires_by,
            stats: row.pays(),
            per_stack: row.stacks > 1,
            lost_on_swap: row.lost_on_swap,
            ..BUFF
        }
    }
    pub const fn line(self, id: u64) -> StatLine {
        let stats = self.at(id).1.pays();
        assert!(stats.len() == 1, "a buff of several stats");
        stats[0]
    }
    pub const fn lasts(self, id: u64) -> Duration {
        Duration::Frames(self.frames(id))
    }
    // How long it lasts, for what is no duration: a press the game bars with a buff, a sum of rows.
    pub const fn frames(self, id: u64) -> i32 {
        let frames = self.at(id).1.frames;
        assert!(frames > 0, "a buff for good");
        frames
    }
    const fn every(self, id: u64) -> f64 {
        let every = self.at(id).1.period;
        assert!(every > 0.0, "a buff with no ticks");
        every
    }
    // Between two ticks.
    pub const fn period(self, id: u64) -> i32 {
        let (every, whole) = (self.every(id), self.every(id).round());
        assert!(
            (every - whole).abs() < 1e-6,
            "no whole frames: the game keeps the rest for the next tick (`ticks_by`)"
        );
        whole as i32
    }
    // How often it has ticked so many frames after its first.
    pub const fn ticks_by(self, id: u64, frames: i32) -> i32 {
        (frames as f64 / self.every(id) + 1e-6).floor() as i32 + 1
    }
    pub const fn ticks(self, id: u64) -> Tick {
        let first = if self.at(id).1.ticks_at_once { Some(AT_ONCE) } else { None };
        Tick { every: Every::Frames(self.period(id)), first, ..TICK }
    }
    // Between two answers of a trigger.
    pub const fn cooldown(self, id: u64) -> i32 {
        let cooldown = self.at(id).1.cooldown;
        assert!(cooldown > 0, "a buff with no cooldown");
        cooldown
    }
    // The first of them, where all of them last alike.
    pub const fn alike(self, ids: &[u64]) -> Effect {
        let one = self.at(ids[0]).1;
        let mut i = 1;
        while i < ids.len() {
            let other = self.at(ids[i]).1;
            assert!(one.frames == other.frames && one.stacks == other.stacks, "they don't last alike");
            assert!(
                one.expires_by == other.expires_by && one.lost_on_swap == other.lost_on_swap,
                "they don't go alike"
            );
            i += 1;
        }
        self.buff(ids[0])
    }
}
// Several of a resonator's buffs that come and go together, as one.
#[macro_export]
macro_rules! buffs {
    ($of:ident, $($id:expr),+) => {
        Effect { rows: rows(&[$($id),+]), stats: &[$($of.line($id)),+], ..$of.alike(&[$($id),+]) }
    };
}

include!(concat!(env!("OUT_DIR"), "/buffs.rs"));
