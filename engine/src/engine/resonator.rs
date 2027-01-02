use super::action::{ACTION, Action, Begun, NEVER, Need, P, Pace, StackNeed};
use super::buttons::{Buttons, NO_BUTTONS};
use super::effect::*;
use super::frames::Kind;
use super::height::{FALLING, Flight, LEVEL};
use super::mechanics::class_break;
use super::rotation::SWAP;
use super::stamina::Rate;
use super::stats::*;
use super::title::named;

pub struct Resonator {
    pub id: u32,
    pub name: &'static str,
    pub tier: Rarity,
    pub effect: Effect,
    // Sent off the field by somebody else's press.
    pub sent_off: Option<Hook>,
    // Its own damage for each stack of Glacio Chafe, while it holds the field.
    pub chafe: Option<&'static [Action]>,
    pub matrix: Option<E>,
    pub inherents: [E; 2],
    // None, or all six.
    pub sequences: &'static [E],
    // In place of the import's: it counts a gauge its own way.
    pub max_forte: Option<[f64; 3]>,
    pub actions: &'static [&'static Action],
    // And its dodges and its jump, as the data has them.
    pub dodges: &'static [&'static Action],
    pub buttons: &'static Buttons,
}
pub const RESONATOR: Resonator = Resonator {
    id: 0,
    name: "",
    tier: Rarity::Limited,
    effect: BUFF,
    sent_off: None,
    chafe: None,
    matrix: None,
    inherents: [&NOTHING; 2],
    sequences: &[],
    max_forte: None,
    actions: &[],
    dodges: &[],
    buttons: &NO_BUTTONS,
};
impl Resonator {
    // What it can be told to press: not what comes of a press, nor what stands in for one where it is written.
    pub fn presses(&self) -> impl Iterator<Item = &'static Action> {
        self.actions.iter().copied().filter(|a| a.resolve.is_none() && a.press().input != Input::None)
    }
    // How its body's own jump moves it, and an echo it calls, which no play of the data has.
    pub fn flight(&self, p: P) -> &'static Flight {
        match p.cast {
            Cast::Jump if p.end_position == Position::Midair => self.leap(),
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
pub use super::levels::INNATE;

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
    // What another begins on a frame of its own. On its first that is somebody else's, beside it.
    pub begun: Vec<P>,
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
        for p in resonator.dodges.iter().copied().chain([&GLIDE, &SWAP]).map(Action::press) {
            by[p.input as usize].push(p);
        }
        by[Input::Echo as usize] = mainslot.actions.iter().map(|a| a.press()).collect();
        for list in &mut by {
            list.sort_by_key(|p| -p.input_priority);
        }
        let pays = |a: &'static Action| a.press().cast == Cast::Liberation && a.press().gives[Kind::Concerto] > 0.0;
        let is_begun = |p: &P| matches!(p.action.begun, Begun::At(1..) | Begun::AtEnd);
        let begun = by[Input::Auto as usize].iter().copied().filter(is_begun).collect();
        Moves { by, begun, liberation_pays: resonator.presses().any(pays) }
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

// What the data has of everybody's presses: `B<row>` for a buff that a dodge leaves, `LOCKS` for what a dodge on the ground
// gives, `LOCKED` for those with the tag that the lists of the Dodge button ask to be off, and the numbers below.
pub mod everybodys {
    use super::*;
    include!(concat!(env!("OUT_DIR"), "/everybodys.rs"));
    pub static JUMP: Action = Action { form_of: None, ..LEAP };
    pub const LEAP: Action = Action {
        cast: Cast::Jump,
        input: Input::Jump,
        form_of: Some(&JUMP),
        input_priority: -1,
        anim_priority: &[(0, 0)],
        cast_priority: JUMP_PRIORITY,
        cast_position: Position::Grounded,
        end_position: Position::Midair,
        ..ACTION
    };
}
use everybodys::{GLIDE_PRIORITY, GLIDE_RATE, LOCKED, LOCKS};

// What the presses of a genre of dodge have alike, whoever's they are: each resonator's own, `Resonator.dodges`, are
// `engine/build/dodges.rs`'s, by its frames.
pub static GROUND_DODGE: Action = Action { form_of: None, ..GROUND };
pub static AIR_DODGE: Action = Action { form_of: None, ..AIR };
pub static PERFECT_DODGE: Action = Action { form_of: None, ..PERFECT };
pub const GROUND: Action = Action {
    cast: Cast::GroundDodge,
    input: Input::Dodge,
    form_of: Some(&GROUND_DODGE),
    cast_position: Position::Grounded,
    lacks: LOCKED,
    effect: LOCKS,
    ..ACTION
};
pub const AIR: Action = Action {
    cast: Cast::AirDodge,
    input: Input::Dodge,
    form_of: Some(&AIR_DODGE),
    cast_position: Position::Midair,
    ..ACTION
};
// The game casts it out of a plain dodge, which has paid and locked by then: `build.rs` gives it what that one's play has.
pub const PERFECT: Action = Action {
    cast: Cast::PerfectDodge,
    input: Input::PerfectDodge,
    form_of: Some(&PERFECT_DODGE),
    lacks: LOCKED,
    ..ACTION
};
// What the game's code says of a glide, and no table of its data does: **C#** `CharacterMoveComponent.TrySetGlide`. So high
// over the ground, over so much stamina, and so long after the last one began or ended.
const HEIGHT_TO_GLIDE: i32 = 250;
pub const STAMINA_TO_GLIDE: f64 = 10f64.next_up();
const BETWEEN_GLIDES: i32 = 18;
// The tag 跳跃进滑翔, which stands in for the height.
pub static CAN_GLIDE: Effect = Effect { duration: Duration::Frames(180), ..BUFF };
pub static GLIDE: Action = Action {
    name: named("Glide"),
    cast: Cast::Jump,
    input: Input::Jump,
    input_priority: -1,
    end_skill: Some(BETWEEN_GLIDES),
    anim_priority: &[(0, 0)],
    cast_priority: GLIDE_PRIORITY,
    cast_position: Position::Midair,
    stacks: &[StackNeed::OrOver(&CAN_GLIDE, HEIGHT_TO_GLIDE)],
    needs: &[Need::Least(Kind::Stamina, STAMINA_TO_GLIDE)],
    stamina_rate: &[Rate { from: 0, to: NEVER, per_second: GLIDE_RATE, midair: false }],
    ..ACTION
};
pub fn is_plain_dodge(p: P) -> bool {
    [&GROUND_DODGE, &AIR_DODGE, &everybodys::JUMP].iter().any(|root| std::ptr::eq(p.root, *root))
}
