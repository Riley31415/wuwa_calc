use crate::engine::prelude::*;

// An attack that answers damage from the field: at once, then every second until 3s pass without any. Each spends a
// charge, `spent` running after it.
pub const fn answering(owner: &'static Resonator, answer: &'static Action, spent: Hook) -> Effect {
    let tick = Tick {
        every: Every::Frames(60),
        first: Some(1.2),
        fire: Fire::Play(answer),
        then: Some(spent),
        owner: Some(owner),
        ..TICK
    };
    Effect { duration: Duration::Frames(60 * 3), tick: Some(tick), ..BUFF }
}
pub fn answer_field(f: &mut Fight, answers: E, but: &[&'static Action]) {
    let Duration::Frames(lasts) = answers.duration else { return };
    let answered = lasts - f.left(f.team(), answers) < 60;
    if !answered && f.is_active() && deals(f) && !f.is_type(ECHO) && !f.runs_any(but) {
        f.apply_on(f.team(), answers, 1);
    }
}
pub fn deals(f: &Fight) -> bool {
    f.hit().is_some_and(|hit| hit.mv > 0.0)
}

// Whether whoever put up the running effect has answered nothing for a second, which this then does.
static ANSWERED: Effect =
    Effect { rows: rows(&[passive(1302101064), buff(1503031002)]), duration: Duration::Frames(60), ..BUFF };
pub fn once_a_second(f: &mut Fight) -> bool {
    let who = f.source_of(f.effect).unwrap_or(f.who);
    let ready = f.stacks_on(who, &ANSWERED) == 0;
    if ready {
        f.apply_on(who, &ANSWERED, 1);
    }
    ready
}
