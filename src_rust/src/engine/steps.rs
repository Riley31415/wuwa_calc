use super::action::{ACTION, Action, Need, P, Pace, Timing};
use super::fight::{Fight, Part, Wait};
use super::frames::Kind;
use super::gear::G;
use super::stats::*;
use super::valid::View;

impl Default for P {
    fn default() -> P {
        WAIT.press()
    }
}
pub static WAIT: Action = Action { label: "Wait", ..ACTION };

#[derive(Clone, Copy)]
pub enum Does {
    Press(&'static Action),
    // Picked as they are pressed: the member's dodge, jump, Intro or Tune Break that is valid there.
    Dodge,
    Jump,
    Intro,
    Break,
    Wait(Wait),
}
// Why a press happens: written in the rotation, queued by a hook, or taken in the active member's place.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum By {
    Rotation,
    Hook,
    Event,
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
#[derive(Clone, Copy)]
pub struct Step {
    pub does: Does,
    pub part: Part,
    pub who: Option<usize>,
    pub by: By,
    pub timing: Timing,
    pub no_break: bool,
    // Grouped with the step before it.
    pub joined: bool,
    // Written on this press, and left out where that is.
    pub rides: Option<&'static Action>,
    pub every_other: bool,
    // Stays where a fight from rest could open past it.
    pub no_skip: bool,
    // The visit an Intro opens.
    pub visit: Visit,
    // Has had the wait a swap asks for.
    pub waited: bool,
    // How much later its hits land.
    pub shift: i32,
    // None: whenever the last press is done.
    pub at: Option<i32>,
    // The press it is a part of.
    pub row: Option<usize>,
    pub away: bool,
    pub triggered: bool,
    // The gear whose hook asked for it.
    pub gear: Option<G>,
}
pub const STEP: Step = Step {
    does: Does::Dodge,
    part: Part::Whole,
    who: None,
    by: By::Rotation,
    timing: Timing::Implied,
    no_break: false,
    joined: false,
    rides: None,
    every_other: false,
    no_skip: false,
    visit: Visit::Every,
    waited: false,
    shift: 0,
    at: None,
    row: None,
    away: false,
    triggered: false,
    gear: None,
};
impl Step {
    pub fn wait(wait: Wait, at: Option<i32>) -> Step {
        Step { does: Does::Wait(wait), at, ..STEP }
    }
    pub fn hooked(does: Does, who: usize, at: i32, gear: G) -> Step {
        Step { does, who: Some(who), by: By::Hook, at: Some(at), gear: Some(gear), ..STEP }
    }
    pub fn written(&self) -> bool {
        self.by == By::Rotation && self.who.is_none()
    }
    // Whether what it stands for can change while the press before it plays.
    pub fn varies(&self) -> bool {
        !matches!(self.does, Does::Press(a) if a.resolve.is_none()) || self.every_other || self.rides.is_some()
    }
}

#[derive(Default)]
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
    // Puts what went ahead since there were `from` of them in the order it was put.
    pub fn turn(&mut self, from: usize) {
        self.ahead[from..].reverse();
    }
    pub fn ahead(&self) -> usize {
        self.ahead.len()
    }
    pub fn put_first(&mut self, steps: impl DoubleEndedIterator<Item = Step>) {
        self.ahead.extend(steps.rev());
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
        let who = self.active;
        if step.every_other && self.members[who].every_other % 2 == 1 {
            return Found::Skip;
        }
        if step.rides.is_some_and(|on| on.resolve.is_some() && self.resolved(on, view).is_none()) {
            return Found::Skip;
        }
        // A dodge or a jump goes by the last press to have started, even one cut to nothing.
        let marker = |input| {
            let own = self.last_own.map(|row| &self.rows[row]).filter(|row| row.who == who);
            let last = own.map_or_else(|| self.intro(who, view), |row| Some(row.press));
            self.pick(who, input, View { after: last.map(|p| p.action.root().press()), ..view })
        };
        let press = match step.does {
            Does::Press(a) => match self.resolved(a, view) {
                Some(a) if std::ptr::eq(a, &NO_PRESS) => None,
                Some(a) => Some(a.press()),
                None => return Found::Skip,
            },
            Does::Dodge => marker(Input::Dodge).or_else(|| Some(NO_DODGE.press())),
            Does::Jump => marker(Input::Jump).or_else(|| Some(NO_JUMP.press())),
            Does::Intro => self.intro(who, view),
            Does::Break => self.pick(who, Input::TuneBreak, view),
            Does::Wait(wait) => Some(wait.press),
        };
        press.map_or(Found::Nothing, Found::Press)
    }
    fn resolved(&self, mut a: &'static Action, view: View) -> Option<&'static Action> {
        while let Some(resolve) = a.resolve {
            a = resolve(self, view)?;
        }
        Some(a)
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
