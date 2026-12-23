use super::action::{Action, Bar, Need, P};
use super::fight::Fight;
use super::gear::G;
use super::stats::*;

// What a press is asked against, where not the member's own last press and stand.
#[derive(Clone, Copy, Default)]
pub struct View {
    pub after: Option<P>,
    pub position: Option<Position>,
    // Opening a visit: `after` holds whatever came before, and nothing outranks it.
    pub opening: bool,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Verdict {
    Met,
    // By the chain or the stand, so another press before it could have met it.
    Missed,
    Unmet,
}

impl Fight {
    pub fn view(&self, who: usize) -> View {
        let m = &self.members[who];
        View { after: m.last_press, position: m.position, opening: false }
    }
    fn follows(after: Option<P>, p: P) -> bool {
        let mut prev = after.map(|p| p.action);
        while let Some(a) = prev {
            if p.action.after.iter().any(|of| std::ptr::eq(*of, a)) || p.after_casts.contains(&a.cast) {
                return true;
            }
            prev = a.form_of;
        }
        false
    }
    fn bar(&self, who: usize, bar: Bar) -> f64 {
        let m = &self.members[who];
        match bar {
            Bar::Concerto => m.concerto,
            Bar::Forte1 => m.forte[0],
            Bar::Forte2 => m.forte[1],
            Bar::Forte3 => m.forte[2],
            Bar::Offtune => self.offtune,
            Bar::Stamina => self.stamina.at(self.clock.game),
        }
    }
    fn conditions(&self, p: P, who: usize, view: View) -> Verdict {
        if !p.conditions {
            return Verdict::Met;
        }
        let a = p.action;
        let free = a.after.is_empty() && p.after_casts.is_empty() || Self::follows(view.after, p);
        let chained = view.opening || free && !view.after.is_some_and(|last| a.not_after.iter().any(|of| last.is(of)));
        if !chained || a.cast_position.is_some_and(|at| view.position != Some(at)) {
            return Verdict::Missed;
        }
        let held = |g| self.holds(who, g);
        let coming = |g: G| p.cast == Cast::Intro && self.outro_queue.iter().any(|q| std::ptr::eq(*q, g));
        let met = a.holds.iter().all(|g| held(g) || coming(g))
            && !a.lacks.iter().any(|g| held(g))
            && p.needs.iter().all(|need| match *need {
                Need::Least(bar, n) => self.bar(who, bar) >= n,
                Need::Most(bar, n) => self.bar(who, bar) <= n,
            });
        if met { Verdict::Met } else { Verdict::Unmet }
    }
    // Whether the input gives this press there, and not one above it.
    pub fn verdict(&self, p: P, who: usize, view: View) -> Verdict {
        let own = self.conditions(p, who, view);
        if own != Verdict::Met || view.opening {
            return own;
        }
        let above = self.members[who].moves.on(p.input).iter().take_while(|r| r.input_priority > p.input_priority);
        let mut over = above.filter(|r| !std::ptr::eq(r.action.root(), p.action.root()));
        match over.find(|r| self.conditions(r, who, view) == Verdict::Met && self.ready(r, who)) {
            Some(by) if by.chain_bound => Verdict::Missed,
            Some(_) => Verdict::Unmet,
            None => Verdict::Met,
        }
    }
    pub fn valid(&self, p: P, who: usize, view: View) -> bool {
        self.verdict(p, who, view) == Verdict::Met
    }
    // The press an input gives: the first valid one off cooldown, else the first valid one.
    pub fn pick(&self, who: usize, input: Input, view: View) -> Option<P> {
        self.first_ready(who, self.members[who].moves.on(input).iter(), view)
    }
    pub fn first_ready<'a>(&self, who: usize, of: impl Iterator<Item = &'a P>, view: View) -> Option<P> {
        let mut first = None;
        for &p in of {
            if self.valid(p, who, view) {
                if self.ready(p, who) {
                    return Some(p);
                }
                first = first.or(Some(p));
            }
        }
        first
    }
    // Whether one of the resonator's own presses could be made there.
    pub fn open(&self, action: &'static Action, view: View) -> bool {
        self.valid(action.press(), self.who, view)
    }
    pub fn swap_in(&self, who: usize, position: Position) -> Option<P> {
        let view = View { after: None, position: Some(position), opening: true };
        self.members[who].moves.on(Input::SwapIn).iter().copied().find(|p| self.valid(p, who, view))
    }
}
