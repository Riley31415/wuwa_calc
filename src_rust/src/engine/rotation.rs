use super::action::{ACTION, Action, FULL_CONCERTO, Need, P, Timing};
use super::frames::Kind;
use super::gear::G;
use super::stats::*;
use super::steps::{Does, STEP, Step, Visit};

pub const DODGE: Step = STEP;
pub const JUMP: Step = Step { does: Does::Jump, ..STEP };
pub static SWAP: Action = Action {
    label: "Swap",
    input: Input::SwapOut,
    input_priority: -1,
    needs: &[Need::Most(Kind::Concerto, FULL_CONCERTO - 1.0)],
    ..ACTION
};

#[derive(Clone)]
pub enum Word {
    // The resonator comes in without an Intro: whenever they do, or the first time only.
    SwapIn,
    SwapInOpener,
    // What is pressed before the first visit, up to a swap: by anybody, or by the last slot in place of that.
    Start,
    StartLast,
    Steps(Vec<Step>),
}
pub const SWAP_IN: Word = Word::SwapIn;
pub const SWAP_IN_OPENER: Word = Word::SwapInOpener;
pub const START: Word = Word::Start;
pub const START_LAST: Word = Word::StartLast;

// Several stages of a move written as one: a cut goes on the last, a condition on the first.
#[derive(Clone, Copy)]
pub struct Group(pub &'static [&'static Action]);
#[derive(Clone)]
pub struct Seq(pub Vec<Step>);

macro_rules! written {
    ($($(#[$doc:meta])* $name:ident($($arg:ident: $of:ty),*) = |$steps:ident| $change:expr;)*) => {
        pub trait Written: Sized {
            fn steps(&self) -> Vec<Step>;
            $(fn $name(&self $(, $arg: $of)*) -> Seq {
                let mut $steps = self.steps();
                $change;
                Seq($steps)
            })*
        }
        impl Action {
            $(pub fn $name(&'static self $(, $arg: $of)*) -> Seq {
                Written::$name(&self.step() $(, $arg)*)
            })*
        }
    };
}
written! {
    commit(n: i32) = |s| last(&mut s).timing = Timing::Commit(n);
    hit(n: i32) = |s| last(&mut s).timing = Timing::Hit(n);
    insta() = |s| last(&mut s).timing = Timing::Instant;
    no_break() = |s| last(&mut s).no_break = true;
    no_skip() = |s| s[0].no_skip = true;
    every_other() = |s| s[0].every_other = true;
    first_intro() = |s| s[0].visit = Visit::First;
    in_last_slot() = |s| s[0].visit = Visit::LastSlot;
    previsit() = |s| s[0].visit = Visit::Double;
    first_previsit() = |s| s[0].visit = Visit::FirstDouble;
    then(next: impl Written) = |s| ride(&mut s, next.steps());
}
fn last(steps: &mut [Step]) -> &mut Step {
    steps.last_mut().unwrap()
}
fn ride(steps: &mut Vec<Step>, mut next: Vec<Step>) {
    if let Does::Press(on) = steps[0].does {
        next[0].rides = Some(on);
    }
    steps.append(&mut next);
}
impl Action {
    pub const fn step(&'static self) -> Step {
        Step { does: Does::Press(self), ..STEP }
    }
}
impl Written for Step {
    fn steps(&self) -> Vec<Step> {
        vec![*self]
    }
}
impl Written for &'static Action {
    fn steps(&self) -> Vec<Step> {
        vec![self.step()]
    }
}
impl Written for Group {
    fn steps(&self) -> Vec<Step> {
        self.0.iter().enumerate().map(|(k, a)| Step { joined: k > 0, ..a.step() }).collect()
    }
}
impl Written for Seq {
    fn steps(&self) -> Vec<Step> {
        self.0.clone()
    }
}
impl From<&Word> for Word {
    fn from(word: &Word) -> Word {
        word.clone()
    }
}
impl From<&'static Action> for Word {
    fn from(action: &'static Action) -> Word {
        Word::Steps(action.steps())
    }
}
macro_rules! words {
    ($($of:ty),*) => {
        $(impl From<&$of> for Word {
            fn from(written: &$of) -> Word {
                Word::Steps(written.steps())
            }
        })*
    };
}
words! { Step, Group, Seq }
#[macro_export]
macro_rules! rotation {
    ($($word:expr),* $(,)?) => { vec![$($crate::engine::rotation::Word::from(&$word)),*] };
}

// One visit to the field: what it opens on, then every step to the Outro or the swap it ends on.
pub struct Chain {
    // The Intros that open it, or the press that does after a swap.
    pub intros: Vec<P>,
    pub opens: Option<&'static Action>,
    pub steps: Vec<Step>,
    // Whether it is the first visit of a double Intro, or runs into one.
    pub early: bool,
    pub swaps: bool,
}
pub type Chains = Vec<&'static Chain>;
#[derive(Default)]
pub struct Rotation {
    pub start: Option<Vec<Step>>,
    pub start_last: Option<Vec<Step>>,
    pub openers: Chains,
    pub first_openers: Chains,
    pub early_openers: Chains,
    pub mains: Chains,
    pub first_intros: Chains,
    pub last_intros: Chains,
    pub doubles: Chains,
    pub first_doubles: Chains,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Order {
    Intro,
    Early,
    SwapIn,
    SwapInOpener,
}
struct Building {
    kind: Order,
    body: Vec<Step>,
    // Where in the body an Intro opens a chain of its own.
    opens: Vec<(usize, Visit, Vec<P>)>,
    exit: Option<Step>,
    // The chain it runs into.
    into: Option<usize>,
}
impl Building {
    fn swaps_in(&self) -> bool {
        matches!(self.kind, Order::SwapIn | Order::SwapInOpener)
    }
    // What follows the Intro at `k`: neither another Intro, nor what rides on one it didn't open with.
    fn tail(&self, k: usize, mut own: bool) -> Vec<Step> {
        let mut out = Vec::new();
        for s in &self.body[k + 1..] {
            if matches!(s.does, Does::Intro) {
                own = false;
            } else if own || !s.rides.is_some_and(|on| on.cast == Cast::Intro) {
                out.push(*s);
            }
        }
        out
    }
}
pub fn is_swap(step: &Step) -> bool {
    matches!(step.does, Does::Press(a) if std::ptr::eq(a, &SWAP))
}
fn is_outro(step: &Step) -> bool {
    matches!(step.does, Does::Press(a) if a.cast == Cast::Outro)
}
fn leak(intros: Vec<P>, opens: Option<&'static Action>, early: bool, steps: Vec<Step>) -> &'static Chain {
    let swaps = steps.last().is_some_and(is_swap);
    Box::leak(Box::new(Chain { intros, opens, steps, early, swaps }))
}

impl Rotation {
    // Steps written for an echo nobody wears are left out.
    pub fn new(words: &[Word], mainslot: G) -> Rotation {
        let mut out = Rotation::default();
        let mut built: Vec<Building> = Vec::new();
        let mut open: Option<usize> = None;
        let mut start: Option<Vec<Step>> = None;
        let mut starts_last = false;
        let mut after_intro = false;
        let begin = |built: &mut Vec<Building>, open: &mut Option<usize>, kind| {
            if let Some(now) = open.replace(built.len()) {
                built[now].into = Some(built.len());
            }
            built.push(Building { kind, body: Vec::new(), opens: Vec::new(), exit: None, into: None });
        };
        for word in words {
            let steps = match word {
                Word::Start | Word::StartLast => {
                    start = Some(Vec::new());
                    starts_last = matches!(word, Word::StartLast);
                    continue;
                }
                Word::SwapIn => {
                    begin(&mut built, &mut open, Order::SwapIn);
                    continue;
                }
                Word::SwapInOpener => {
                    begin(&mut built, &mut open, Order::SwapInOpener);
                    continue;
                }
                Word::Steps(steps) => steps,
            };
            if let Does::Press(a) = steps[0].does
                && a.mainslot.is_some_and(|echo| !std::ptr::eq(echo, mainslot))
            {
                continue;
            }
            for &step in steps {
                if let Some(presses) = &mut start {
                    presses.push(step);
                    if is_swap(&step) {
                        *(if starts_last { &mut out.start_last } else { &mut out.start }) = start.take();
                    }
                    continue;
                }
                let follows_intro = std::mem::take(&mut after_intro);
                match step.does {
                    Does::Press(a) if a.cast == Cast::Intro => {
                        after_intro = true;
                        if follows_intro {
                            built[open.unwrap()].opens.last_mut().unwrap().2.push(a.press());
                            continue;
                        }
                        let early = matches!(step.visit, Visit::Double | Visit::FirstDouble);
                        if open.is_none_or(|now| built[now].swaps_in()) {
                            begin(&mut built, &mut open, if early { Order::Early } else { Order::Intro });
                        }
                        let now = &mut built[open.unwrap()];
                        now.opens.push((now.body.len(), step.visit, vec![a.press()]));
                        now.body.push(Step { does: Does::Intro, ..step });
                    }
                    _ => {
                        let now = open.expect("a rotation's press outside any chain");
                        if is_outro(&step) || is_swap(&step) {
                            built[now].exit = Some(step);
                            open = None;
                        } else {
                            built[now].body.push(step);
                        }
                    }
                }
            }
        }
        assert!(open.is_none(), "a rotation's chain left open, with neither an Outro nor a swap");
        out.chain(&built);
        out
    }
    fn chain(&mut self, built: &[Building]) {
        for b in built.iter().filter(|b| !b.swaps_in()) {
            for (k, visit, intros) in &b.opens {
                let mut steps = vec![b.body[*k]];
                steps.extend(b.tail(*k, true));
                steps.extend(b.exit);
                let list = match visit {
                    Visit::Every => &mut self.mains,
                    Visit::First => &mut self.first_intros,
                    Visit::LastSlot => &mut self.last_intros,
                    Visit::Double => &mut self.doubles,
                    Visit::FirstDouble => &mut self.first_doubles,
                };
                list.push(leak(intros.clone(), None, b.kind == Order::Early, steps));
            }
        }
        if self.mains.is_empty() {
            self.mains = self.last_intros.clone();
        }
        for b in built.iter().filter(|b| b.swaps_in()) {
            let (mut steps, mut exit, mut into) = (b.body.clone(), b.exit, b.into);
            while let Some(next) = into.map(|k| &built[k]) {
                exit = exit.or(next.exit);
                if !next.swaps_in() {
                    steps.extend(next.tail(0, false));
                    break;
                }
                steps.extend(&next.body);
                into = next.into;
            }
            steps.extend(exit);
            let swaps = exit.as_ref().is_some_and(is_swap);
            let early = into.is_some_and(|k| built[k].kind == Order::Early) && swaps;
            let opens = if let Does::Press(a) = steps[0].does { Some(a.root()) } else { None };
            let list = match b.kind {
                _ if early => &mut self.early_openers,
                Order::SwapIn => &mut self.openers,
                _ => &mut self.first_openers,
            };
            list.push(leak(Vec::new(), opens, early, steps));
        }
    }
    pub fn intros(&self) -> Vec<P> {
        let lists = [&self.mains, &self.first_intros, &self.last_intros, &self.doubles, &self.first_doubles];
        lists.into_iter().flatten().flat_map(|c| c.intros.iter().copied()).collect()
    }
    fn swaps_in(&self) -> bool {
        !self.openers.is_empty() || !self.first_openers.is_empty()
    }
}

// The slot a member's chains are picked by: first, last or neither. A leader with a double Intro plays their main
// visit after a last slot with none, so that slot isn't last.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Seat {
    First,
    Last,
    Middle,
}
pub fn slot(rotations: &[&'static Rotation], i: usize) -> Seat {
    let last = rotations.len() - 1;
    if i == 0 {
        Seat::First
    } else if i == last && (rotations[0].doubles.is_empty() || !rotations[last].doubles.is_empty()) {
        Seat::Last
    } else {
        Seat::Middle
    }
}

// Whether every swap in these rotations has a chain to come in on.
pub fn playable(rotations: &[&'static Rotation]) -> bool {
    let n = rotations.len();
    let swaps = |lists: &[&Chains]| lists.iter().any(|list| list.iter().any(|c| c.swaps));
    let double_leader = !rotations[0].doubles.is_empty();
    if !rotations[0].swaps_in() && !(double_leader && !rotations[0].early_openers.is_empty()) {
        return false;
    }
    rotations.iter().enumerate().all(|(i, r)| {
        let (next, before) = (rotations[(i + 1) % n], rotations[(i + n - 1) % n]);
        if double_leader {
            let leaves = [&r.mains, &r.doubles, &r.first_doubles, &r.early_openers, &r.openers];
            return !swaps(&leaves) || next.swaps_in() || !next.early_openers.is_empty();
        }
        let none = Chains::new();
        let last = if slot(rotations, i) == Seat::Last { &r.last_intros } else { &none };
        let leaves = [last, &r.mains, &r.first_intros, &r.first_openers, &r.openers];
        (!swaps(&leaves) || next.swaps_in()) && (!r.doubles.first().is_some_and(|c| c.swaps) || before.swaps_in())
    })
}
