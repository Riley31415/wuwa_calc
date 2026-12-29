use super::ranks;
use crate::engine::prelude::*;

static CONCERTO_GAP: Effect = Effect { duration: Duration::Frames(60 * 20), ..BUFF };
pub fn concerto_on(f: &mut Fight, cast: Cast, amount: f64) {
    if f.casting(cast) && !f.is_held(&CONCERTO_GAP) {
        f.gain(&[(Concerto, amount)]);
        f.apply(&CONCERTO_GAP, 1);
    }
}

static WINDOW: Effect =
    Effect { duration: Duration::Frames(60 * 10), lost_on_swap: true, lost_with_it: &[&COUNTED, &ECHOES], ..BUFF };
static WINDOW_GAP: Effect = Effect { duration: Duration::Frames(60 * 10), ..BUFF };
static COUNTED: Effect = Effect { max_stacks: 2, ..BUFF };
static ECHOES: Effect = BUFF;
pub fn stack_per_echo(f: &mut Fight, stacks: E) {
    if (f.casting(Cast::Intro) || f.casting(Cast::Basic)) && !f.is_held(&WINDOW_GAP) {
        f.apply(&WINDOW, 1);
        f.apply(&WINDOW_GAP, 1);
    }
    let counts = f.casting(Cast::Echo) && f.is_held(&WINDOW) && f.stacks_of(&COUNTED) < 2;
    if counts && f.first_echo(&ECHOES) {
        f.apply(&COUNTED, 1);
        f.apply(stacks, 1);
    }
}

// The wearer gets it as anybody's Tune Break ends.
macro_rules! after_tune_break {
    ($buff:ident) => {{
        static WORN: Effect = BUFF;
        static BREAKS: Effect = Effect {
            on_end: Some(|f| {
                if f.casting(Cast::TuneBreak) {
                    for who in 0..f.team() {
                        if f.holds(who, &WORN) {
                            f.as_member(who, |f| f.apply(&$buff, 1));
                        }
                    }
                }
            }),
            ..BUFF
        };
        Effect { at_start: &[Change { gives: &[own(&WORN), team(&BREAKS)], ..CHANGE }], ..PIECE }
    }};
}
pub(super) use after_tune_break;

pub const CONCERTO_ON_SKILL: [Effect; 5] = ranks!(R => {
    static GAP: Effect = Effect { duration: Duration::Frames(60 * 20), ..BUFF };
    Effect {
        grants: &[Change {
            when: Trigger::All(&[Trigger::Cast(&[Cast::Skill]), Trigger::Not(&Trigger::Held(&GAP))]),
            gives: &[own(&GAP)],
            gains: &[(Concerto, [800.0, 1000.0, 1200.0, 1400.0, 1600.0][R])],
            ..CHANGE
        }],
        ..PIECE
    }
});

macro_rules! gaze {
    ($weapon:literal) => {
        const {
            ranks!(R => {
                static INTERGALACTIC_GAZE: Effect = Effect {
                    name: concat!($weapon, ": Intergalactic Gaze"),
                    duration: Duration::Frames(60 * 16),
                    stats: &[(BonusAtk, [10.0, 12.5, 15.0, 17.5, 20.0][R], ANY)],
                    ..BUFF
                };
                static GAP: Effect = Effect { duration: Duration::Frames(60 * 20), ..BUFF };
                Effect {
                    grants: &[Change {
                        when: Trigger::All(&[Trigger::Cast(&[Cast::Skill]), Trigger::Not(&Trigger::Held(&GAP))]),
                        gives: &[own(&INTERGALACTIC_GAZE), own(&GAP)],
                        gains: &[(Energy, [600.0, 700.0, 800.0, 900.0, 1000.0][R])],
                        ..CHANGE
                    }],
                    ..PIECE
                }
            })
        }
    };
}
pub(super) use gaze;
