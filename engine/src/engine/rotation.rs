use super::action::{ACTION, Action, Begun, FULL_CONCERTO, NEVER, Need, P, Pace, Timing};
use super::effect::E;
use super::fight::{Fight, Reason, Wait};
use super::frames::Kind;
use super::picks::Walks;
use super::stats::*;
use super::title::named;
use super::valid::{Verdict, View};

pub const DODGE: Step = STEP;
pub const JUMP: Step = Step { does: Does::Jump, ..STEP };
pub static SWAP: Action = Action {
    name: named("Swap"),
    input: Input::SwapOut,
    input_priority: -1,
    needs: &[Need::Most(Kind::Concerto, FULL_CONCERTO - 1.0)],
    ..ACTION
};

#[derive(Clone, PartialEq)]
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

// What the player sees before they press.
#[derive(Clone, Copy, PartialEq)]
pub enum Sight {
    Bar(Need),
    Full(Kind),
    // By whoever presses it, the team or the enemy.
    Held(E),
    Gone(E),
    // A charge of it is ready.
    Back(&'static Action),
}
#[derive(Clone, Copy, PartialEq)]
pub struct Until {
    pub sight: Sight,
    pub why: Reason,
}
impl Until {
    pub fn named(self, what: &'static str) -> Until {
        Until { why: Reason::Named(what), ..self }
    }
}
pub fn full(bar: Kind) -> Until {
    Until { sight: Sight::Full(bar), why: Reason::Named(bar_name(bar)) }
}
pub fn at_least(bar: Kind, n: f64) -> Until {
    Until { sight: Sight::Bar(Need::Least(bar, n)), ..full(bar) }
}
pub fn at_most(bar: Kind, n: f64) -> Until {
    Until { sight: Sight::Bar(Need::Most(bar, n)), ..full(bar) }
}
pub fn held(effect: E) -> Until {
    Until { sight: Sight::Held(effect), why: Reason::Named(effect.name) }
}
pub fn gone(effect: E) -> Until {
    Until { sight: Sight::Gone(effect), ..held(effect) }
}
pub fn back(action: &'static Action) -> Until {
    Until { sight: Sight::Back(action), why: Reason::Cooldown(action.press()) }
}
fn bar_name(bar: Kind) -> &'static str {
    match bar {
        Kind::Concerto => "Concerto",
        Kind::Forte1 => "Forte 1",
        Kind::Forte2 => "Forte 2",
        Kind::Forte3 => "Forte 3",
        Kind::Offtune => "Off-Tune",
        _ => panic!("a rotation can't wait for that bar: no fight knows how full it is"),
    }
}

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
    wait_for(until: Until) = |s| s[0].wait_for = Some(until);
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
            } else if own || !s.rides.is_some_and(|on| on.press().cast == Cast::Intro) {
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
    matches!(step.does, Does::Press(a) if a.press().cast == Cast::Outro)
}
fn opens(a: &'static Action) -> impl Iterator<Item = P> {
    [a].into_iter().chain(a.ways.iter().copied()).map(Action::press)
}
fn leak(intros: Vec<P>, opens: Option<&'static Action>, early: bool, steps: Vec<Step>) -> &'static Chain {
    let swaps = steps.last().is_some_and(is_swap);
    Box::leak(Box::new(Chain { intros, opens, steps, early, swaps }))
}

impl Rotation {
    // Steps written for an echo nobody wears are left out.
    pub fn new(words: &[Word], mainslot: E) -> Rotation {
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
                after_intro = false;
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
                    Does::Press(a) if a.press().cast == Cast::Intro => {
                        after_intro = true;
                        if follows_intro && step.wait_for.is_none() {
                            built[open.unwrap()].opens.last_mut().unwrap().2.extend(opens(a));
                            continue;
                        }
                        let early = matches!(step.visit, Visit::Double | Visit::FirstDouble);
                        if open.is_none_or(|now| built[now].swaps_in()) {
                            begin(&mut built, &mut open, if early { Order::Early } else { Order::Intro });
                        }
                        let now = &mut built[open.unwrap()];
                        now.opens.push((now.body.len(), step.visit, opens(a).collect()));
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

// Whether every swap in these rotations has a chain to come in on, and nobody's Outro is followed by their own Intro.
pub fn playable(rotations: &[&'static Rotation]) -> bool {
    let n = rotations.len();
    let swaps = |lists: &[&Chains]| lists.iter().any(|list| list.iter().any(|c| c.swaps));
    let double_leader = !rotations[0].doubles.is_empty();
    if !rotations[0].swaps_in() && !(double_leader && !rotations[0].early_openers.is_empty()) {
        return false;
    }
    if double_leader && rotations[1..].iter().all(|r| r.doubles.is_empty()) {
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

impl Default for P {
    fn default() -> P {
        WAIT.press()
    }
}
pub static WAIT: Action = Action { name: named("Wait"), ..ACTION };

#[derive(Clone, Copy, PartialEq)]
pub enum Does {
    Press(&'static Action),
    // Picked as they are pressed: the member's dodge, jump, Intro or Tune Break that is valid there.
    Dodge,
    Jump,
    Intro,
    Break,
    // What the press before it begins by itself, its button let go on this frame of that.
    Begun(i32),
    Wait(Wait),
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Visit {
    Every,
    // The first time they come in.
    First,
    // In the last slot of the team.
    LastSlot,
    // The first of the two a double Intro makes.
    Double,
    FirstDouble,
}
#[derive(Clone, Copy, PartialEq)]
pub struct Step {
    pub does: Does,
    pub timing: Timing,
    pub no_break: bool,
    // Grouped with the step before it.
    pub joined: bool,
    // Written on this press, and left out where that is.
    pub rides: Option<&'static Action>,
    pub every_other: bool,
    pub wait_for: Option<Until>,
    // Stays where a fight from rest could open past it.
    pub no_skip: bool,
    // The visit an Intro opens.
    pub visit: Visit,
    // Not the active member's.
    pub who: Option<usize>,
    // The effect whose hook asked for it, in the active member's place.
    pub effect: Option<E>,
}
pub const STEP: Step = Step {
    does: Does::Dodge,
    timing: Timing::Implied,
    no_break: false,
    joined: false,
    rides: None,
    every_other: false,
    wait_for: None,
    no_skip: false,
    visit: Visit::Every,
    who: None,
    effect: None,
};
impl Step {
    pub fn wait(wait: Wait) -> Step {
        Step { does: Does::Wait(wait), ..STEP }
    }
    pub fn written(&self) -> bool {
        self.effect.is_none() && self.who.is_none()
    }
    // Whether what it stands for can change while the press before it plays.
    pub fn varies(&self) -> bool {
        !matches!(self.does, Does::Press(a) if a.resolve.is_none() && a.ways.is_empty())
            || self.every_other
            || self.rides.is_some()
    }
}

#[derive(Clone, Default)]
pub struct Steps {
    // The last one goes first.
    ahead: Vec<Step>,
    chain: &'static [Step],
}
impl Steps {
    pub fn play(&mut self, chain: &'static [Step]) {
        self.chain = chain;
    }
    pub fn is_empty(&self) -> bool {
        self.ahead.is_empty() && self.chain.is_empty()
    }
    pub fn peek(&self) -> Option<&Step> {
        self.ahead.last().or(self.chain.first())
    }
    pub fn take(&mut self) -> Option<Step> {
        self.ahead.pop().or_else(|| {
            let (first, rest) = self.chain.split_first()?;
            self.chain = rest;
            Some(*first)
        })
    }
    pub fn put_back(&mut self, step: Step) {
        self.ahead.push(step);
    }
    pub fn iter(&self) -> impl Iterator<Item = &Step> {
        self.ahead.iter().rev().chain(self.chain)
    }
}

// What a written step comes to where it stands.
pub enum Found {
    Press(P),
    // Left out, with what is grouped with it or rides on it.
    Skip,
    Nothing,
}
// Never valid: what a dodge or a jump is where none of theirs can be made.
pub static NO_DODGE: Action = Action { input: Input::Dodge, needs: &[Need::Most(Kind::Concerto, -1.0)], ..ACTION };
pub static NO_JUMP: Action = Action { input: Input::Jump, needs: &[Need::Most(Kind::Concerto, -1.0)], ..ACTION };
// What a resolver gives to stand for no press at all, without leaving out what goes with it.
pub static NO_PRESS: Action = ACTION;

impl Fight {
    // The press a step stands for where the active member is now.
    pub fn find(&self, step: &Step, view: View) -> Found {
        self.find_by(step, view, &Walks::default())
    }
    pub(super) fn find_by(&self, step: &Step, view: View, seen: &Walks) -> Found {
        let who = self.active;
        if step.every_other && self.members[who].every_other % 2 == 1 {
            return Found::Skip;
        }
        if step.rides.is_some_and(|on| on.resolve.is_some() && self.resolved(on, view, seen).is_none()) {
            return Found::Skip;
        }
        // A dodge or a jump goes by the last press to have started, even one cut to nothing.
        let marker = |input| {
            let own = self.last_own.map(|row| &self.rows[row]).filter(|row| row.who == who);
            let last = own.map_or_else(|| self.intro(who, view), |row| Some(row.press));
            self.pick(who, input, View { after: last.map(|p| p.action.root().press()), ..view })
        };
        let press = match step.does {
            Does::Press(a) => match self.resolved(a, view, seen) {
                Some(a) if std::ptr::eq(a, &NO_PRESS) => None,
                Some(a) => Some(a.press()),
                None => return Found::Skip,
            },
            Does::Dodge => marker(Input::Dodge).or_else(|| Some(NO_DODGE.press())),
            Does::Jump => marker(Input::Jump).or_else(|| Some(NO_JUMP.press())),
            Does::Intro => self.intro(who, view),
            Does::Break => self.pick(who, Input::TuneBreak, view),
            Does::Begun(let_go) => self.begun(who, view, let_go),
            Does::Wait(wait) => Some(wait.press),
        };
        press.map_or(Found::Nothing, Found::Press)
    }
    fn resolved(&self, mut a: &'static Action, view: View, seen: &Walks) -> Option<&'static Action> {
        while let Some(resolve) = a.resolve {
            a = resolve(self, view)?;
        }
        if a.ways.is_empty() {
            return Some(a);
        }
        // The highest the input gives, as the button would. Of several not valid yet, the first whose chain and stand are right.
        let who = self.active;
        let mut all = [a].into_iter().chain(a.ways.iter().copied());
        let met = all.clone().filter(|of| self.valid_by(of.press(), who, view, seen));
        let met = met.reduce(|a, b| if b.press().input_priority > a.press().input_priority { b } else { a });
        met.or_else(|| all.find(|of| self.verdict_of(of.press(), who, view) == Verdict::Unmet)).or(Some(a))
    }
    // What that press begins first as things stand, else what it could. Of two on one frame its own go before the player's, and of
    // those the one asked latest.
    fn begun(&self, who: usize, view: View, let_go: i32) -> Option<P> {
        let end = view.after?.end_skill;
        let all = self.members[who].moves.on(Input::Auto).iter().copied();
        let of = all.filter(|p| p.action.begun != Begun::No && Self::follows(view.after, p));
        of.min_by_key(|p| {
            let at = p.action.begun.at(let_go, end);
            let from = if let Begun::LetGo(from) = p.action.begun { from } else { NEVER };
            (self.conditions(p, who, view) != Verdict::Met, at, -from)
        })
    }
    pub fn intro(&self, who: usize, view: View) -> Option<P> {
        let listed = &self.members[who].intros;
        let intros = self.members[who].moves.on(Input::Intro);
        self.first_ready(who, intros.iter().filter(|p| listed.iter().any(|l| std::ptr::eq(*l, **p))), view)
            .or_else(|| self.pick(who, Input::Intro, view))
            .or(intros.first().copied())
    }
    // What the active member presses from here on, as if from `view`.
    pub fn written(&self, view: View) -> impl Iterator<Item = (P, Step)> {
        let steps = self.steps.iter().filter(|s| s.written());
        steps.filter_map(move |s| if let Found::Press(p) = self.find(s, view) { Some((p, *s)) } else { None })
    }
    // The next of them, past any summon, which nothing is timed against.
    pub fn next_written(&self, view: View) -> Option<(P, Step)> {
        let mut skipping = false;
        for step in self.steps.iter() {
            if skipping && step.joined {
                continue;
            }
            if !step.written() {
                return None;
            }
            match self.find(step, view) {
                Found::Skip => skipping = true,
                Found::Nothing => return None,
                Found::Press(p) if p.pace == Pace::Summon => {
                    return self.written(view).find(|(p, _)| p.pace != Pace::Summon);
                }
                Found::Press(p) => return Some((p, *step)),
            }
        }
        None
    }
}
