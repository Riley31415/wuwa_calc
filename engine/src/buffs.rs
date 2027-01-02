use crate::engine::prelude::*;
use crate::find;

// The numbers of one of a resonator's or a piece's buffs, as the data export writes them to `data/`.
#[derive(Clone, Copy)]
pub struct Row {
    stats: Option<&'static [StatLine]>,
    // Whatever its stacks.
    once: bool,
    // Each by a share of all of it, whatever its source.
    raises: &'static [StatLine],
    lasts: Time,
    keeps_time: bool,
    pauses: bool,
    stacks: i32,
    expires_by: i32,
    lost_on_swap: bool,
    period: Time,
    ticks_at_once: bool,
    cooldown: Time,
    extends: Time,
    sleeps: Sleeps,
    stays: &'static [Ask],
    // Of Tune Break Boost, for a stack of Interfered, and the stacks more that are paid.
    strain: f64,
    strain_more: f64,
    // How much of a status it deals at once, in percent, by its own stacks.
    status_now: &'static [(i32, f64)],
}

impl Row {
    const fn pays(&self) -> &'static [StatLine] {
        self.stats.expect("a buff that pays by more than its own stats")
    }
    const fn duration(&self) -> Duration {
        match (self.keeps_time, self.pauses) {
            (false, false) => Duration::Time(self.lasts),
            (true, false) => Duration::Kept(self.lasts),
            (false, true) => Duration::Pausing(self.lasts),
            (true, true) => panic!("a buff that keeps its time and pauses too"),
        }
    }
}

// A resonator's buffs or a piece's, by row: a buff's number, or a `sequence`.
#[derive(Clone, Copy)]
pub struct Table(&'static [(u64, Row)]);

impl Table {
    const fn at(self, id: u64) -> &'static (u64, Row) {
        find(self.0, id).expect("data/ has no such buff")
    }
    // Its stats are paid for each stack where it has more than one, unless the row pays once.
    pub const fn buff(self, id: u64) -> Effect {
        let (id, row) = self.at(id);
        Effect {
            rows: std::slice::from_ref(id),
            max_stacks: row.stacks,
            duration: row.duration(),
            expires_by: row.expires_by,
            stats: row.pays(),
            per_stack: row.stacks > 1 && !row.once,
            lost_on_swap: row.lost_on_swap,
            sleeps: row.sleeps,
            stays: row.stays,
            ..BUFF
        }
    }
    // What it asks for to work, for an effect that is not made of the whole row.
    pub const fn sleeps(self, id: u64) -> Sleeps {
        let sleeps = self.at(id).1.sleeps;
        assert!(!sleeps.needs.is_empty(), "a buff that asks for nothing a kit has");
        sleeps
    }
    // The same, for a part of an effect.
    pub const fn works(self, id: u64) -> Trigger {
        Trigger::Works(self.sleeps(id).needs)
    }
    pub const fn line(self, id: u64) -> StatLine {
        let stats = self.at(id).1.pays();
        assert!(stats.len() == 1, "a buff of several stats");
        stats[0]
    }
    pub const fn stats(self, id: u64) -> &'static [StatLine] {
        self.at(id).1.pays()
    }
    // What share of itself a stat is raised by.
    pub const fn raises(self, id: u64) -> f64 {
        let raises = self.at(id).1.raises;
        assert!(raises.len() == 1, "no buff that raises one stat");
        raises[0].1 / 100.0
    }
    pub const fn lasts(self, id: u64) -> Duration {
        assert!(self.at(id).1.lasts.is_some(), "a buff for good");
        self.at(id).1.duration()
    }
    // All of them, one after another.
    pub const fn lasts_in_turn(self, ids: &[u64]) -> Duration {
        let mut all = Time::NONE;
        let mut i = 0;
        while i < ids.len() {
            all = all.plus(self.time(ids[i]));
            i += 1;
        }
        Duration::Time(all)
    }
    // How long it lasts, for what is no duration: a press the game bars with a buff.
    pub const fn time(self, id: u64) -> Time {
        let lasts = self.at(id).1.lasts;
        assert!(lasts.is_some(), "a buff for good");
        lasts
    }
    // Between two ticks.
    pub const fn period(self, id: u64) -> Time {
        let every = self.at(id).1.period;
        assert!(every.is_some(), "a buff with no ticks");
        every
    }
    pub const fn ticks(self, id: u64) -> Tick {
        let first = if self.at(id).1.ticks_at_once { Some(AT_ONCE) } else { None };
        Tick { every: Every::Time(self.period(id)), first, ..TICK }
    }
    // Between two answers of a trigger.
    pub const fn cooldown(self, id: u64) -> Duration {
        Duration::Time(self.cooldown_time(id))
    }
    // The same, for a press that has it as its own.
    pub const fn cooldown_time(self, id: u64) -> Time {
        let cooldown = self.at(id).1.cooldown;
        assert!(cooldown.is_some(), "a buff with no cooldown");
        cooldown
    }
    // How much longer it makes what it extends.
    pub const fn extends(self, id: u64) -> Time {
        let by = self.at(id).1.extends;
        assert!(by.is_some(), "a buff that extends none");
        by
    }
    pub const fn strain(self, id: u64) -> Convert {
        let rate = self.at(id).1.strain;
        assert!(rate > 0.0, "a buff that pays nothing for Tune Strain - Interfered");
        Convert { per: rate / 10000.0, ..STRAIN_CONVERT }
    }
    // The same for the stacks another buff adds, whatever there are.
    pub const fn strain_more(self, id: u64, more: u64) -> Convert {
        let (strain, stacks) = (self.strain(id), self.at(more).1.strain_more);
        assert!(stacks > 0.0, "a buff that adds no stacks");
        const WHEN: Trigger = Trigger::All(&[Trigger::Enemy(&STRAIN_INTERFERED), STRAIN_CONVERT.when]);
        Convert { when: WHEN, per: stacks * strain.per, each: None, ..strain }
    }
    // What of a status it deals at once at so many stacks of its own, in percent.
    pub const fn status_now(self, id: u64, stacks: i32) -> f64 {
        let rates = self.at(id).1.status_now;
        let mut i = 0;
        while i < rates.len() {
            if rates[i].0 == stacks {
                return rates[i].1;
            }
            i += 1;
        }
        panic!("a buff that sets off no status at so many stacks")
    }
    // The first of them, where all of them last alike.
    pub const fn alike(self, ids: &[u64]) -> Effect {
        let one = self.at(ids[0]).1;
        let mut i = 1;
        while i < ids.len() {
            let other = self.at(ids[i]).1;
            assert!(
                one.lasts.in_units() == other.lasts.in_units() && one.stacks == other.stacks,
                "they don't last alike"
            );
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
include!(concat!(env!("OUT_DIR"), "/tokens.rs"));
// The rows of the enemy's statuses, and what each hands its handler in the game's code.
include!(concat!(env!("OUT_DIR"), "/statuses.rs"));
include!(concat!(env!("OUT_DIR"), "/handed.rs"));
// A value from so many stacks on, a rung for each that changes it. A number alone is from 0 on.
pub type Ladder = &'static [(i32, f64)];
pub const fn handed(id: u64, nth: usize) -> Ladder {
    find(HANDED, id).expect("no status of data/ hands that").1[nth]
}
// The total DMG half of a later cycle's General Enhancement, without its half for one type of attack.
pub const GENERAL: StatLine = T13.line(9101000103);
