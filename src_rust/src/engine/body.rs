use std::sync::OnceLock;

use super::action::{ACTION, Action, BLOCKS, Bar, Blocks, NEVER, Need, P};
use super::frames::Kind;
use super::gear::*;
use super::rotation::SWAP;
use super::stamina::Rate;
use super::stats::*;

static FIRST_DODGE: Gear = Gear { duration: Duration::Frames(30), ..BUFF };
pub static NO_DODGE: Gear = Gear { name: "No Dash/Dodge", duration: Duration::Frames(60), ..BUFF };
// Order matters: granting FIRST_DODGE first would make the NO_DODGE line fire on the same dodge.
const LOCKED: &[G] = &[&NO_DODGE];
const DODGE_GRANTS: &[Change] = &[
    Change { when: Trigger::Held(&FIRST_DODGE), gives: &[own(&NO_DODGE)], ..CHANGE },
    Change { when: Trigger::Not(&Trigger::Held(&FIRST_DODGE)), gives: &[own(&FIRST_DODGE)], ..CHANGE },
];
pub const STAMINA_TO_GLIDE: f64 = 11.0;

// Everybody's dodges, less the frames each body plays them in.
pub static GROUND_DODGE: Action = Action { form_of: None, ..GROUND };
pub static AIR_DODGE: Action = Action { form_of: None, ..AIR };
pub static PERFECT_DODGE: Action = Action { form_of: None, ..PERFECT };
const LOCKS: Gear = Gear { grants: DODGE_GRANTS, ..BUFF };
const DODGES: Action = Action { input_priority: Some(-1), casts: &[(Kind::Stamina, -2000.0)], ..ACTION };
pub const GROUND: Action = Action {
    cast: Cast::GroundDodge,
    form_of: Some(&GROUND_DODGE),
    cast_position: Some(Position::Grounded),
    cast_priority: Some(6),
    lacks: LOCKED,
    gear: LOCKS,
    ..DODGES
};
pub const AIR: Action = Action {
    cast: Cast::AirDodge,
    form_of: Some(&AIR_DODGE),
    cast_position: Some(Position::Midair),
    cast_priority: Some(7),
    blocks: Blocks { swap: Some(12), ..BLOCKS },
    ..DODGES
};
pub const PERFECT: Action = Action {
    cast: Cast::PerfectDodge,
    form_of: Some(&PERFECT_DODGE),
    cast_priority: Some(8),
    lacks: LOCKED,
    gear: LOCKS,
    ..DODGES
};
pub static JUMP: Action = Action {
    cast: Cast::Jump,
    input_priority: Some(-1),
    end_skill: Some(7),
    anim_priority: Some(&[(0, 0)]),
    cast_priority: Some(8),
    cast_position: Some(Position::Grounded),
    end_position: Some(Position::Midair),
    blocks: Blocks { input: Some(7), ..BLOCKS },
    ..ACTION
};
pub static CAN_GLIDE: Gear = Gear { duration: Duration::Frames(180), ..BUFF };
pub static GLIDE: Action = Action {
    label: "Glide",
    cast: Cast::Jump,
    input_priority: Some(-1),
    end_skill: Some(18),
    anim_priority: Some(&[(0, 0)]),
    cast_priority: Some(5),
    cast_position: Some(Position::Midair),
    holds: &[&CAN_GLIDE],
    needs: &[Need::Least(Bar::Stamina, STAMINA_TO_GLIDE)],
    stamina_rate: &[Rate { from: 0, to: NEVER, per_second: -300.0, midair: false }],
    ..ACTION
};
pub fn is_plain_dodge(p: P) -> bool {
    [&GROUND_DODGE, &AIR_DODGE, &JUMP].iter().any(|root| std::ptr::eq(p.action.root(), *root))
}

struct Frames {
    ground: [i32; 2],
    air: [i32; 2],
    // The animation's end where it runs on past the dodge, and when another may cut it.
    air_end: Option<(i32, i32)>,
    air_locks: bool,
    perfect: [i32; 2],
    perfect_end: [i32; 2],
    perfect_drop: Option<[i32; 2]>,
    no_dodge: [i32; 2],
    priority: Option<i32>,
}
const HUMAN: Frames = Frames {
    ground: [20, 21],
    air: [18, 19],
    air_end: Some((20, 54)),
    air_locks: false,
    perfect: [32, 31],
    perfect_end: [47, 52],
    perfect_drop: None,
    no_dodge: [23, 22],
    priority: None,
};
const fn frames(body: Body) -> Frames {
    match body {
        Body::FemaleS => Frames { perfect_end: [47, 42], perfect_drop: Some([31, 30]), no_dodge: [33, 30], ..HUMAN },
        Body::FemaleM | Body::FemaleMS => HUMAN,
        Body::FemaleXL => Frames { perfect: [31, 31], perfect_end: [48, 48], no_dodge: [39, 39], ..HUMAN },
        Body::FemaleZ => Frames {
            ground: [19, 20],
            air: [19, 20],
            air_end: None,
            air_locks: true,
            perfect: [21, 26],
            perfect_end: [46, 48],
            perfect_drop: Some([29, 35]),
            no_dodge: [0, 0],
            priority: Some(7),
        },
        Body::FemaleZ2 => Frames {
            ground: [13, 12],
            air: [13, 12],
            air_end: None,
            air_locks: true,
            perfect: [29, 28],
            perfect_end: [50, 49],
            no_dodge: [0, 0],
            ..HUMAN
        },
        Body::MaleS => Frames { perfect: [31, 34], perfect_end: [51, 50], no_dodge: [38, 38], ..HUMAN },
        Body::MaleM => Frames { perfect: [31, 35], perfect_end: [47, 47], no_dodge: [38, 38], ..HUMAN },
        Body::MaleXL => {
            Frames { ground: [18, 21], perfect: [31, 35], perfect_end: [48, 49], no_dodge: [39, 36], ..HUMAN }
        }
    }
}

// Every body's own dodges, each away and forward, then what all of them press alike. A form's are there while its buff
// is, the body's own while none is.
pub fn body_presses(body: Body, forms: &[(G, Body)]) -> Vec<P> {
    static MADE: [OnceLock<Vec<P>>; Body::MaleXL as usize + 1] = [const { OnceLock::new() }; 9];
    let mut out = if forms.is_empty() {
        MADE[body as usize].get_or_init(|| dodges(body, &[], &[])).clone()
    } else {
        dodges(body, &[], &forms.iter().map(|(buff, _)| *buff).collect::<Vec<_>>())
    };
    for &(buff, body) in forms {
        out.extend(dodges(body, &[buff], &[]));
    }
    out.extend([JUMP.press(), GLIDE.press(), SWAP.press()]);
    out
}
fn dodges(body: Body, holds: &[G], form_lacks: &[G]) -> Vec<P> {
    let f = frames(body);
    let levels = |from, at, to| Some(&*Vec::leak(vec![(0, from), (at, to)]));
    let (ground, air) = (f.priority.unwrap_or(6), f.priority.unwrap_or(7));
    let holds: &[G] = Vec::leak(holds.to_vec());
    let free: &[G] = Vec::leak(form_lacks.to_vec());
    let locked: &[G] = Vec::leak([LOCKED, form_lacks].concat());
    let mut out: Vec<P> = Vec::new();
    for way in 0..2 {
        let (label, input_priority) = (["", "Forward"][way], Some(-1 - way as i32));
        let own = |of: Action| Action { label, input_priority, holds, lacks: locked, ..of };
        let window = f.air_end.unwrap_or((NEVER, f.air[way]));
        let falls = Action {
            chain_frame: Some(window.0),
            end_skill: Some(window.1),
            anim_priority: levels(air, f.air[way], 0),
            cast_priority: Some(air),
            ..own(AIR)
        };
        let made = [
            Action {
                end_skill: Some(f.ground[way]),
                anim_priority: levels(ground, NEVER, ground),
                cast_priority: Some(ground),
                ..own(GROUND)
            },
            if f.air_locks { Action { gear: LOCKS, ..falls } } else { Action { lacks: free, ..falls } },
            Action {
                chain_frame: Some(f.perfect[way]),
                end_skill: Some(f.perfect_end[way]),
                anim_priority: levels(8, f.perfect_drop.unwrap_or(f.perfect)[way], 2),
                blocks: Blocks { dodge: Some(f.no_dodge[way]), ..BLOCKS },
                ..own(PERFECT)
            },
        ];
        out.extend(made.map(|a| Box::leak(Box::new(a)).press()));
    }
    out
}
