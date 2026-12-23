use super::action::{Action, P};
use super::body::body_presses;
use super::fight::{Fight, Wait};
use super::frames::Kind;
use super::gear::{BUFF, G, Gear, Hook, NOTHING};
use super::stats::*;
use super::tunebreak::class_break;

pub struct Resonator {
    pub id: u32,
    pub name: &'static str,
    pub element: Tag,
    pub weapon: WeaponType,
    pub body: Body,
    pub tier: Rarity,
    pub stats: &'static [StatLine],
    pub gear: Gear,
    // The buffs that change its body, each with the one it changes to.
    pub forms: &'static [(G, Body)],
    // Sent off the field by somebody else's press.
    pub sent_off: Option<Hook>,
    // Holds whoever has the field ahead of a press of its own.
    pub hold_before: Option<fn(&Fight, P) -> Option<Wait>>,
    // Its own damage for each stack of Glacio Chafe, while it holds the field.
    pub chafe: Option<&'static [Action]>,
    pub talent: G,
    pub matrix: Option<G>,
    pub inherents: [G; 2],
    pub max_energy: f64,
    pub max_forte: [f64; 3],
    pub actions: &'static [&'static Action],
}
pub const RESONATOR: Resonator = Resonator {
    id: 0,
    name: "",
    element: ANY,
    weapon: WeaponType::Sword,
    body: Body::FemaleM,
    tier: Rarity::Limited,
    stats: &[],
    gear: BUFF,
    forms: &[],
    sent_off: None,
    hold_before: None,
    chafe: None,
    talent: &NOTHING,
    matrix: None,
    inherents: [&NOTHING; 2],
    max_energy: 0.0,
    max_forte: [0.0; 3],
    actions: &[],
};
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
    pub gear: Gear,
}

// What it gives at each number of pieces.
pub struct Sonata {
    pub five: Gear,
    pub three: Gear,
    pub two: Gear,
    pub one: Gear,
    pub echoes: &'static [&'static Mainslot],
}
impl Sonata {
    pub fn at(&'static self, pieces: i32) -> Option<G> {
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
    pub gear: Gear,
    pub cost: i32,
    // Always on; what depends on the fight goes on its gear.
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
        for a in resonator.actions {
            for p in std::iter::once(a.press()).chain(a.also.iter().map(|&input| a.also_on(input).press())) {
                by[p.input as usize].push(p);
            }
        }
        if by[Input::TuneBreak as usize].is_empty() {
            by[Input::TuneBreak as usize].push(class_break(resonator.weapon).press());
        }
        for p in body_presses(resonator.body, resonator.forms) {
            by[p.input as usize].push(p);
        }
        by[Input::Echo as usize] = mainslot.actions.iter().map(|a| a.press()).collect();
        for list in &mut by {
            list.sort_by_key(|p| -p.input_priority);
        }
        let pays = |a: &&'static Action| a.cast == Cast::Liberation && a.press().gives[Kind::Concerto] > 0.0;
        Moves { by, liberation_pays: resonator.actions.iter().any(pays) }
    }
    pub fn on(&self, input: Input) -> &[P] {
        &self.by[input as usize]
    }
}

// A Matrix Buff's stats, by how much it adds to all of their damage.
#[macro_export]
macro_rules! matrix_stats {
    ($total:literal $(, $line:expr)*) => {
        &[(DamageReduce, -20.0 - $total, ANY), (MatrixEqualizer, 20.0, ANY) $(, $line)*]
    };
}
