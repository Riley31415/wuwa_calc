use super::action::{ACTION, Action, BLOCKS, Blocks, NEVER, Need, P, Pace};
use super::buttons::{Buttons, NO_BUTTONS};
use super::effect::*;
use super::frames::Kind;
use super::height::{FALLING, Flight, LEVEL};
use super::mechanics::class_break;
use super::rotation::SWAP;
use super::stamina::Rate;
use super::stats::*;
use super::title::{UNNAMED, named};
use std::sync::OnceLock;

pub struct Resonator {
    pub id: u32,
    pub name: &'static str,
    pub tier: Rarity,
    pub effect: Effect,
    // The buffs that change its body, each with the one it changes to.
    pub forms: &'static [(E, Body)],
    // Sent off the field by somebody else's press.
    pub sent_off: Option<Hook>,
    // Its own damage for each stack of Glacio Chafe, while it holds the field.
    pub chafe: Option<&'static [Action]>,
    pub matrix: Option<E>,
    pub inherents: [E; 2],
    // None, or all six.
    pub sequences: &'static [E],
    // In place of the import's: its presses are another body's, or it counts a gauge its own way.
    pub body: Option<Body>,
    pub max_forte: Option<[f64; 3]>,
    pub actions: &'static [&'static Action],
    pub buttons: &'static Buttons,
    // Its presses come by those tables, not by their own conditions, but where no branch names the skill.
    pub by_table: bool,
}
pub const RESONATOR: Resonator = Resonator {
    id: 0,
    name: "",
    tier: Rarity::Limited,
    effect: BUFF,
    forms: &[],
    sent_off: None,
    chafe: None,
    matrix: None,
    inherents: [&NOTHING; 2],
    sequences: &[],
    body: None,
    max_forte: None,
    actions: &[],
    buttons: &NO_BUTTONS,
    by_table: false,
};
impl Resonator {
    // What it can be told to press: not what comes of a press, nor what stands in for one where it is written.
    pub fn presses(&self) -> impl Iterator<Item = &'static Action> {
        self.actions.iter().copied().filter(|a| a.resolve.is_none() && a.press().input != Input::None)
    }
    // How its body's own jump and dodges in the air move it, and an echo it calls, which no play of the data has.
    pub fn flight(&self, p: P) -> &'static Flight {
        match p.cast {
            Cast::Jump if p.end_position == Position::Midair => &self.flights()[0],
            Cast::AirDodge => &self.flights()[if p.action.name == named("Forward") { 2 } else { 1 }],
            _ if p.input == Input::Echo && p.pace == Pace::Summon => &FALLING,
            _ => &LEVEL,
        }
    }
}
// `resonator!(id, name)`: a kit's `INHERENT_1` and `_2`, its `S1` to `S6` and every `Action` it declares, by `build.rs`.
include!(concat!(env!("OUT_DIR"), "/kits.rs"));
pub(crate) use resonator;
// `presses!(id)`: every press the data has whole, by its handle, but for those the kit declares; what of the data one of
// these is built on is `presses::<handle>`. Behind the id, what a state the data asks for is in the kit.
macro_rules! presses {
    ($id:literal $($said:tt)*) => {
        #[allow(dead_code, unused_imports)]
        mod presses {
            use super::*;
            include!(concat!(env!("OUT_DIR"), "/presses/", $id, ".rs"));
        }
        #[allow(unused_imports)]
        use presses::*;
    };
}
pub(crate) use presses;
// `pieces!(id)`: the sequences and inherents the data has whole, by the names `resonator!` takes, with the buffs they give,
// but for those the kit declares; what the data has of one is `pieces::<name>`. Behind the id, joins as those of `presses!`.
macro_rules! pieces {
    ($id:literal $($said:tt)*) => {
        #[allow(dead_code, unused_imports)]
        mod pieces {
            use super::*;
            include!(concat!(env!("OUT_DIR"), "/pieces/", $id, ".rs"));
        }
        #[allow(unused_imports)]
        use pieces::*;
    };
}
pub(crate) use pieces;
// What every resonator has of its own.
pub const INNATE: &[StatLine] = &[
    (Stat::CritRate, 5.0, ANY),
    (Stat::CritDmg, 150.0, ANY),
    (Stat::ER, 100.0, ANY),
    (Stat::OfftuneBuildup, 100.0, ANY),
];

pub struct Weapon {
    // Its refinement, 1 to 5.
    pub rank: usize,
    pub id: u32,
    pub kind: WeaponType,
    pub tier: Rarity,
    pub effect: Effect,
}

// What it gives at each number of pieces.
pub struct Sonata {
    pub five: Effect,
    pub three: Effect,
    pub two: Effect,
    pub one: Effect,
    pub echoes: &'static [&'static Mainslot],
}
impl Sonata {
    pub fn at(&'static self, pieces: i32) -> Option<E> {
        match pieces {
            5 => Some(&self.five),
            3 => Some(&self.three),
            2 => Some(&self.two),
            1 => Some(&self.one),
            _ => None,
        }
    }
}
pub const SONATA: Sonata = Sonata { five: BUFF, three: BUFF, two: BUFF, one: BUFF, echoes: &[] };

pub struct Mainslot {
    pub effect: Effect,
    pub cost: i32,
    // Always on; what depends on the fight goes on its effect.
    pub stats: &'static [StatLine],
    pub actions: &'static [&'static Action],
}

// Every press a member has, by its input, the highest input priority first.
pub struct Moves {
    by: [Vec<P>; INPUTS],
    // Its own Liberation pays Concerto, in place of what everybody's gives.
    pub liberation_pays: bool,
}
impl Moves {
    pub fn new(resonator: &'static Resonator, mainslot: &'static Mainslot) -> Moves {
        let mut by: [Vec<P>; INPUTS] = std::array::from_fn(|_| Vec::new());
        for a in resonator.presses() {
            for p in std::iter::once(a.press()).chain(a.also.iter().map(|&input| a.also_on(input).press())) {
                by[p.input as usize].push(p);
            }
        }
        if by[Input::TuneBreak as usize].is_empty() {
            by[Input::TuneBreak as usize].push(class_break(resonator.weapon()).press());
        }
        for p in body_presses(resonator.body(), resonator.forms) {
            by[p.input as usize].push(p);
        }
        by[Input::Echo as usize] = mainslot.actions.iter().map(|a| a.press()).collect();
        for list in &mut by {
            list.sort_by_key(|p| -p.input_priority);
        }
        let pays = |a: &'static Action| a.press().cast == Cast::Liberation && a.press().gives[Kind::Concerto] > 0.0;
        Moves { by, liberation_pays: resonator.presses().any(pays) }
    }
    pub fn on(&self, input: Input) -> &[P] {
        &self.by[input as usize]
    }
}

// A Matrix Buff's stats, by how much it adds to all of their damage, with the token everybody has there.
#[macro_export]
macro_rules! matrix_stats {
    ($total:expr $(, $line:expr)*) => {
        &[$crate::buffs::GENERAL, (Amp6, $total, ANY), (MatrixEqualizer, $crate::buffs::GENERAL.1, ANY) $(, $line)*]
    };
}

static FIRST_DODGE: Effect = Effect { duration: Duration::Frames(30), ..BUFF };
static NO_DODGE: Effect = Effect { name: "No Dash/Dodge", duration: Duration::Frames(60), ..BUFF };
// Order matters: granting FIRST_DODGE first would make the NO_DODGE line fire on the same dodge.
const LOCKED: &[E] = &[&NO_DODGE];
const DODGE_GRANTS: &[Change] = &[
    Change { when: Trigger::Held(&FIRST_DODGE), gives: &[own(&NO_DODGE)], ..CHANGE },
    Change { when: Trigger::Not(&Trigger::Held(&FIRST_DODGE)), gives: &[own(&FIRST_DODGE)], ..CHANGE },
];

// Everybody's dodges, less the frames each body plays them in.
pub static GROUND_DODGE: Action = Action { form_of: None, ..GROUND };
pub static AIR_DODGE: Action = Action { form_of: None, ..AIR };
pub static PERFECT_DODGE: Action = Action { form_of: None, ..PERFECT };
const LOCKS: Effect = Effect { grants: DODGE_GRANTS, ..BUFF };
const DODGES: Action = Action { input_priority: -1, casts: &[(Kind::Stamina, -2000.0)], ..ACTION };
pub const GROUND: Action = Action {
    cast: Cast::GroundDodge,
    input: Input::Dodge,
    form_of: Some(&GROUND_DODGE),
    cast_position: Position::Grounded,
    cast_priority: 6,
    lacks: LOCKED,
    effect: LOCKS,
    ..DODGES
};
pub const AIR: Action = Action {
    cast: Cast::AirDodge,
    input: Input::Dodge,
    form_of: Some(&AIR_DODGE),
    cast_position: Position::Midair,
    cast_priority: 7,
    blocks: Blocks { swap: Some(12), ..BLOCKS },
    ..DODGES
};
pub const PERFECT: Action = Action {
    cast: Cast::PerfectDodge,
    input: Input::PerfectDodge,
    form_of: Some(&PERFECT_DODGE),
    cast_priority: 8,
    lacks: LOCKED,
    effect: LOCKS,
    ..DODGES
};
static JUMP: Action = Action {
    cast: Cast::Jump,
    input: Input::Jump,
    input_priority: -1,
    end_skill: Some(7),
    anim_priority: &[(0, 0)],
    cast_priority: 8,
    cast_position: Position::Grounded,
    end_position: Position::Midair,
    blocks: Blocks { input: Some(7), ..BLOCKS },
    ..ACTION
};
pub const STAMINA_TO_GLIDE: f64 = 11.0;
pub static CAN_GLIDE: Effect = Effect { duration: Duration::Frames(180), ..BUFF };
pub static GLIDE: Action = Action {
    name: named("Glide"),
    cast: Cast::Jump,
    input: Input::Jump,
    input_priority: -1,
    end_skill: Some(18),
    anim_priority: &[(0, 0)],
    cast_priority: 5,
    cast_position: Position::Midair,
    holds: &[&CAN_GLIDE],
    needs: &[Need::Least(Kind::Stamina, STAMINA_TO_GLIDE)],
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
    // 0: a person's.
    priority: i32,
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
    priority: 0,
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
            priority: 7,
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
pub fn body_presses(body: Body, forms: &[(E, Body)]) -> Vec<P> {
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
fn dodges(body: Body, holds: &[E], form_lacks: &[E]) -> Vec<P> {
    let f = frames(body);
    let levels = |from, at, to| &*Vec::leak(vec![(0, from), (at, to)]);
    let (ground, air) = if f.priority == 0 { (6, 7) } else { (f.priority, f.priority) };
    let holds: &[E] = Vec::leak(holds.to_vec());
    let free: &[E] = Vec::leak(form_lacks.to_vec());
    let locked: &[E] = Vec::leak([LOCKED, form_lacks].concat());
    let mut out: Vec<P> = Vec::new();
    for way in 0..2 {
        let (name, input_priority) = ([UNNAMED, named("Forward")][way], -1 - way as i32);
        let own = |of: Action| Action { name, input_priority, holds, lacks: locked, ..of };
        let window = f.air_end.unwrap_or((NEVER, f.air[way]));
        let falls = Action {
            chain_frame: Some(window.0),
            end_skill: Some(window.1),
            anim_priority: levels(air, f.air[way], 0),
            cast_priority: air,
            ..own(AIR)
        };
        let made = [
            Action {
                end_skill: Some(f.ground[way]),
                anim_priority: levels(ground, NEVER, ground),
                cast_priority: ground,
                ..own(GROUND)
            },
            if f.air_locks { Action { effect: LOCKS, ..falls } } else { Action { lacks: free, ..falls } },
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
