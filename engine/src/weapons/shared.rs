use super::ranks;
use crate::buffs::B21010024;
use crate::engine::prelude::*;

pub fn concerto_on(f: &mut Fight, cast: Cast, amount: f64, gap: E) {
    if f.casting(cast) && !f.is_held(gap) {
        f.gain(&[(Concerto, amount)]);
        f.apply(gap, 1);
    }
}

pub const ECHO_WINDOW: Effect = Effect { lost_on_swap: true, lost_with_it: &[&COUNTED, &ECHOES], ..BUFF };
static COUNTED: Effect = Effect { max_stacks: 2, ..BUFF };
static ECHOES: Effect = BUFF;
pub fn stack_per_echo(f: &mut Fight, window: E, gap: E, stacks: E) {
    if (f.casting(Cast::Intro) || f.casting(Cast::Basic)) && !f.is_held(gap) {
        f.apply(window, 1);
        f.apply(gap, 1);
    }
    let counts = f.casting(Cast::Echo) && f.is_held(window) && f.stacks_of(&COUNTED) < 2;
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
    static GAP: Effect = Effect { rows: rows(&[buff(110002102)]), duration: B21010024.cooldown(110002102), ..BUFF };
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
    ($of:ident, $weapon:literal) => {
        const {
            ranks!(R => {
                static INTERGALACTIC_GAZE: Effect = Effect {
                    name: concat!($weapon, ": Intergalactic Gaze"),
                    rows: rows(&[buff(110007103)]),
                    duration: $of.lasts(110007103),
                    stats: &[(BonusAtk, [10.0, 12.5, 15.0, 17.5, 20.0][R], ANY)],
                    ..BUFF
                };
                static GAP: Effect = Effect {
                    rows: rows(&[buff(110007101)]),
                    duration: $of.cooldown(110007101),
                    ..BUFF
                };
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
