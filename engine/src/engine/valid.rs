use super::action::{Action, Begun, NEVER, P, Recharge, StackNeed};
use super::effect::{E, Holder};
use super::facts::Facts;
use super::fight::{Fight, Member};
use super::frames::Kind;
use super::picks::Walks;
use super::rules;
use super::stamina::STAMINA_MAX;
use super::stats::*;
use super::time::Time;

// What a press is asked against, where not the member's own last press and stand.
#[derive(Clone, Copy, Default)]
pub struct View {
    pub after: Option<P>,
    pub position: Position,
    // How high, in whole cm above, where it is not as high as she is now.
    pub height: Option<i16>,
    // Opening a visit: `after` holds whatever came before, and nothing outranks it.
    pub opening: bool,
    // It is being cast, and its cooldown spent.
    pub paid: bool,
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
        View { after: m.last_press, position: m.position, ..View::default() }
    }
    pub(super) fn follows(after: Option<P>, p: P) -> bool {
        let mut prev = after.map(|p| p.action);
        while let Some(a) = prev {
            if p.action.after.iter().any(|of| std::ptr::eq(*of, a)) || p.after_casts.contains(&a.press().cast) {
                return true;
            }
            prev = a.form_of;
        }
        false
    }
    pub(super) fn bar(&self, who: usize, bar: Kind) -> f64 {
        if bar != Kind::Stamina || rules::STAMINA {
            self.looks_at(if who == self.asker { Facts::bar(bar) } else { Facts::UNTOLD });
        }
        match bar {
            Kind::Offtune => *self.offtune,
            Kind::Stamina if rules::STAMINA => self.stamina.at(self.clock.game),
            Kind::Stamina => STAMINA_MAX,
            _ => self.members[who].bars[bar],
        }
    }
    pub(super) fn conditions(&self, p: P, who: usize, view: View) -> Verdict {
        if !p.conditions {
            return Verdict::Met;
        }
        let a = p.action;
        let free = view.opening || !p.chained;
        let chained = free || Self::follows(view.after, p);
        if !chained || a.cast_position != Position::Any && a.cast_position != view.position {
            return Verdict::Missed;
        }
        let held = |g| self.holds(who, g);
        let coming = |g: E| p.cast == Cast::Intro && self.is_handed(Holder::Next, g);
        let met = a.holds.iter().all(|g| held(g) || coming(g))
            && !a.lacks.iter().any(|g| held(g))
            && p.needs.iter().all(|&need| self.bar_meets(who, need))
            && a.stacks.iter().all(|&of| match of {
                StackNeed::OrOver(of, height) => held(of) || self.is_over(who, view, height),
                _ => self.stacks_meet(who, of),
            });
        if met { Verdict::Met } else { Verdict::Unmet }
    }
    #[cold]
    fn is_over(&self, who: usize, view: View, height: i32) -> bool {
        // She rises and falls by the frame, and no change tells of it.
        self.turns_at(self.clock.real + 1);
        let now = || self.members[who].stance_at(self.clock.real).cm();
        i32::from(view.height.unwrap_or_else(now)) > height
    }
    pub(super) fn stacks_meet(&self, who: usize, asked: StackNeed) -> bool {
        match asked {
            StackNeed::Least(of, n) => self.any_works(who, of, |stacks| stacks >= n),
            StackNeed::OrOver(of, _) => self.any_works(who, of, |stacks| stacks > 0),
            StackNeed::Most(of, n) => !self.any_works(who, of, |stacks| stacks > n),
        }
    }
    pub fn verdict(&self, p: P, who: usize, view: View) -> Verdict {
        let given = if self.reads(who, p.input, view) { self.given(p, who, view, &Walks::default()) } else { None };
        match given {
            Some(true) => Verdict::Met,
            Some(false) => match self.verdict_of(p, who, view) {
                Verdict::Met => Verdict::Missed,
                of => of,
            },
            None => self.verdict_of(p, who, view),
        }
    }
    // Whether the input gives this press there, and not one above it: that takes the input on its cooldown too.
    pub(super) fn verdict_of(&self, p: P, who: usize, view: View) -> Verdict {
        let own = self.conditions(p, who, view);
        // What begins by itself comes by its frame, whatever else could.
        if own != Verdict::Met || view.opening || p.action.begun != Begun::No {
            return own;
        }
        let above = self.members[who].moves.on(p.input).iter().take_while(|r| r.input_priority > p.input_priority);
        let mut over = above.filter(|r| !std::ptr::eq(r.root, p.root));
        match over.find(|r| self.conditions(r, who, view) == Verdict::Met) {
            Some(by) if by.chained || ![Position::Any, p.action.cast_position].contains(&by.action.cast_position) => {
                Verdict::Missed
            }
            Some(_) => Verdict::Unmet,
            None => Verdict::Met,
        }
    }
    pub fn valid(&self, p: P, who: usize, view: View) -> bool {
        self.valid_by(p, who, view, &Walks::default())
    }
    pub(super) fn valid_by(&self, p: P, who: usize, view: View, seen: &Walks) -> bool {
        let given = if self.reads(who, p.input, view) { self.given(p, who, view, seen) } else { None };
        given.unwrap_or_else(|| self.verdict_of(p, who, view) == Verdict::Met)
    }
    // The press an input gives: the first valid one off cooldown, else the first valid one.
    pub fn pick(&self, who: usize, input: Input, view: View) -> Option<P> {
        self.pick_by(who, input, view, &Walks::default())
    }
    pub(super) fn pick_by(&self, who: usize, input: Input, view: View, seen: &Walks) -> Option<P> {
        if self.reads(who, input, view) {
            return self.first_given(who, input, view, seen);
        }
        self.first_ready(who, self.members[who].moves.on(input).iter(), view)
    }
    pub(super) fn first_ready<'a>(&self, who: usize, of: impl Iterator<Item = &'a P>, view: View) -> Option<P> {
        let mut first = None;
        for &p in of {
            if self.verdict_of(p, who, view) == Verdict::Met {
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
        let view = View { after: None, position, opening: true, ..View::default() };
        self.members[who].moves.on(Input::SwapIn).iter().copied().find(|p| self.valid(p, who, view))
    }
}

#[derive(Clone)]
pub struct Spent {
    key: usize,
    pub charges: i32,
    // When the next comes back, on the game's clock, and the frame that is.
    next: Time,
    pub next_at: i32,
}
impl Spent {
    pub fn next(&self) -> Time {
        self.next
    }
    fn set_next(&mut self, next: Time) {
        (self.next, self.next_at) = (next, next.due());
    }
}

impl Member {
    fn spent(&self, of: Recharge, now: i32) -> Spent {
        let Some(cd) = self.cooldowns.iter().find(|c| c.key == of.key) else {
            return Spent { key: of.key, charges: of.charges, next: Time::NEVER, next_at: NEVER };
        };
        let mut spent = Spent { ..*cd };
        while spent.charges < of.charges && spent.next_at <= now {
            spent.charges += 1;
            spent.set_next(if spent.charges < of.charges { spent.next + of.time } else { Time::NEVER });
        }
        spent
    }
    pub fn next_charge_after(&self, now: i32) -> i32 {
        self.cooldowns.iter().map(|c| c.next_at).filter(|&next| next > now).min().unwrap_or(NEVER)
    }
}

impl Fight {
    // A press's cooldown as this resonator has it.
    pub(super) fn recharge(&self, who: usize, p: P) -> Option<Recharge> {
        let of = p.cooldown?;
        Some(match of.upgrade.filter(|(held, ..)| self.held(who, held).is_some()) {
            Some((_, time, charges)) => Recharge { time, charges, ..of },
            None => of,
        })
    }
    // Its charges ready and when the next comes back; none where it has no cooldown.
    pub fn spent(&self, who: usize, p: P, now: i32) -> Option<Spent> {
        let of = self.recharge(who, p)?;
        self.looks_at(Facts::CHARGES);
        Some(self.members[who].spent(of, now))
    }
    pub fn ready(&self, p: P, who: usize) -> bool {
        self.spent(who, p, self.clock.game).is_none_or(|cd| cd.charges > 0)
    }
    fn set_spent(&mut self, who: usize, spent: Spent) {
        let cooldowns = self.members[who].cooldowns.change(&mut self.changed, Facts::CHARGES);
        cooldowns.retain(|c| c.key != spent.key);
        cooldowns.push(spent);
    }
    pub(super) fn spend(&mut self, who: usize, p: P, now: i32) {
        let Some(of) = self.recharge(who, p) else { return };
        let mut spent = self.members[who].spent(of, now);
        if spent.next_at == NEVER {
            spent.set_next(Time::frames(now) + of.time);
        }
        spent.charges = (spent.charges - 1).max(0);
        self.set_spent(who, spent);
    }
    fn change_cooldown(&mut self, action: &'static Action, change: impl FnOnce(&mut Spent, Recharge)) {
        if self.is_beside() {
            return;
        }
        let (who, now) = (self.who, self.clock.game);
        let of = self.recharge(who, action.press()).expect("a press with a cooldown");
        let mut spent = self.members[who].spent(of, now);
        change(&mut spent, of);
        self.set_spent(who, spent);
    }
    // Gives back this many charges.
    pub fn reset_cooldown(&mut self, action: &'static Action, charges: i32) {
        self.change_cooldown(action, |cd, of| {
            cd.charges = of.charges.min(cd.charges + charges);
            if cd.charges == of.charges {
                cd.set_next(Time::NEVER);
            }
        });
    }
    pub fn reduce_cooldown(&mut self, action: &'static Action, by: Time) {
        self.change_cooldown(action, |cd, _| {
            if cd.next_at < NEVER {
                cd.set_next(cd.next - by);
            }
        });
    }
}
