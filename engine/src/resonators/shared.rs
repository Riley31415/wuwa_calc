use crate::buffs::{B1503, Table};
use crate::engine::prelude::*;

// A tag the skill holds as it runs: what gives it renews it, and any other cast ends it (`lost_at_cast`).
pub const WHILE_IT_PLAYS: Duration = Duration::By(|f, _| Time::frames(f.press.end_skill));

// An attack that answers damage from the field: at once, then every second until 3s pass without any. Each spends a
// charge, `spent` running after it.
pub const fn answering(of: Table, row: u64, owner: &'static Resonator, answer: &'static Action, spent: Hook) -> Effect {
    let tick = Tick { fire: Fire::Play(answer), then: Some(spent), owner: Some(owner), ..of.ticks(row) };
    Effect { duration: of.lasts(row), tick: Some(tick), ..BUFF }
}
pub fn answer_field(f: &mut Fight, answers: E, but: &[&'static Action]) {
    let (Duration::Time(lasts), Some(Tick { every: Every::Time(every), .. })) = (answers.duration, answers.tick) else {
        return;
    };
    let answered = lasts - f.left(f.team(), answers) < every;
    if !answered && f.is_active() && deals(f) && !f.is_type(ECHO) && !f.runs_any(but) {
        f.apply_on(f.team(), answers, 1);
    }
}
pub fn deals(f: &Fight) -> bool {
    f.hit().is_some_and(|hit| hit.mv > 0.0)
}

// Whether whoever put up the running effect has answered nothing for a second, which this then does.
static ANSWERED: Effect =
    Effect { rows: rows(&[passive(1302101064), buff(1503031002)]), duration: B1503.lasts(1503031002), ..BUFF };
pub fn once_a_second(f: &mut Fight) -> bool {
    let who = f.source_of(f.effect).unwrap_or(f.who);
    let ready = f.stacks_on(who, &ANSWERED) == 0;
    if ready {
        f.apply_on(who, &ANSWERED, 1);
    }
    ready
}
