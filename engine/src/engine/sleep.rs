use super::effect::{AT_ONCE, Ask, Asks, E, Held, Rows, Waking, phase};
use super::fight::{Fight, Running};
use super::layers::FIGHT;
use super::time::Time;

// How often what falls asleep may put others to sleep, or wake them, before it is left as it is.
const MOST_ROUNDS: usize = 8;

// A bit for each row, which others share: to pass by most that are not among some without comparing them.
pub(super) fn marks(rows: Rows) -> u64 {
    rows.iter().fold(0, |all, row| all | mark(*row))
}
pub(super) fn mark(row: u64) -> u64 {
    1 << (row % 64)
}

impl Ask {
    fn rows(&self) -> Rows {
        match self.what {
            Asks::OnField | Asks::OffField => &[],
            Asks::Any(rows) | Asks::Every(rows) | Asks::NoneOf(rows) | Asks::NotEvery(rows) => rows,
        }
    }
    fn is_of_field(&self) -> bool {
        matches!(self.what, Asks::OnField | Asks::OffField)
    }
    fn is_after(&self, effect: E) -> bool {
        self.rows().iter().any(|row| effect.rows.contains(row))
    }
}

impl Fight {
    // The team's: a bit for each of them it works for.
    fn works_for(&self, h: &Held) -> u32 {
        (0..self.team()).filter(|&who| self.has_its(h, who)).fold(0, |all, who| all | 1 << who)
    }
    fn has_its(&self, h: &Held, who: usize) -> bool {
        self.has_all(h.effect.sleeps.needs, h.effect, h.layer, who)
    }
    // The team's stays while it does for one of them.
    fn stays(&self, h: &Held, on: usize) -> bool {
        let stays = |who: usize| self.has_all(h.effect.stays, h.effect, h.layer, who);
        h.effect.stays.is_empty() || if on == self.team() { (0..on).any(stays) } else { stays(on) }
    }
    pub(super) fn has_all(&self, needs: &[Ask], effect: E, layer: usize, who: usize) -> bool {
        needs.iter().all(|Ask { what, of_giver }| {
            let who = if *of_giver { self.source_in(layer, effect).unwrap_or(who) } else { who };
            let holds = |rows: Rows| self.holds_row(who, rows, layer);
            match what {
                Asks::OnField => self.on_field == Some(who),
                Asks::OffField => self.on_field != Some(who),
                Asks::Any(rows) => holds(rows),
                Asks::NoneOf(rows) => !holds(rows),
                Asks::Every(rows) => rows.iter().all(|row| holds(std::slice::from_ref(row))),
                Asks::NotEvery(rows) => !rows.iter().all(|row| holds(std::slice::from_ref(row))),
            }
        })
    }
    // On themselves or with the team. One another layer holds is not in this one's fight.
    fn holds_row(&self, who: usize, rows: Rows, layer: usize) -> bool {
        let marked = marks(rows);
        let pools = [Some(who), (who < self.team()).then_some(self.team())];
        pools.into_iter().flatten().flat_map(|on| self.pools[on].marked(marked)).any(|h| {
            let is_one = h.effect.rows.iter().any(|row| rows.contains(row));
            if is_one && h.layer != FIGHT && h.layer != layer {
                self.layers.meet(h.layer, layer);
                return false;
            }
            is_one && h.works(who)
        })
    }

    pub fn set_field(&mut self, to: Option<usize>) {
        self.on_field = to;
        if self.asks_of_field && self.settled_for != Some(to) {
            self.settled_for = Some(to);
            self.settle(|sleeper| sleeper.asks_any(Ask::is_of_field));
        }
    }
    fn is_asked_after(&self, effect: E) -> bool {
        marks(effect.rows) & self.asked_marks != 0 && effect.rows.iter().any(|row| self.asked_after.contains(row))
    }
    pub(super) fn stir_by(&mut self, effect: E) {
        if self.is_asked_after(effect) {
            self.settle(|sleeper| sleeper.asks_any(|ask| ask.is_after(effect)));
        }
    }
    // One just put up.
    #[inline(never)]
    pub(super) fn lay_down(&mut self, on: usize, effect: E) {
        self.asks_of_field |= effect.asks_any(Ask::is_of_field);
        self.settled_for = self.settled_for.filter(|on| *on == self.on_field);
        for row in [effect.sleeps.needs, effect.stays].into_iter().flatten().flat_map(|ask| ask.rows()) {
            self.asked_marks |= marks(std::slice::from_ref(row));
            if !self.asked_after.contains(row) {
                self.asked_after.push(*row);
            }
        }
        let is_it = |h: &Held| h.layer == self.layer && std::ptr::eq(h.effect, effect);
        let at = self.pools[on].held().iter().position(is_it).unwrap();
        if !self.stays(&self.pools[on].held()[at], on) {
            self.lose(on, effect);
            return;
        }
        if effect.sleeps.needs.is_empty() {
            return;
        }
        if on == self.team() {
            debug_assert!(effect.sleeps.waking == Waking::RunsOn, "{}: each of them has its own ticks", effect.name);
            let whose = self.works_for(&self.pools[on].held()[at]);
            self.wake_for(at, whose);
            return;
        }
        let h = self.pools[on].held()[at];
        if !self.has_its(&h, on) {
            // Its first tick comes at once only where it can.
            if let Some(tick) = &effect.tick
                && let Some(first) = tick.first
            {
                let from = h.clock_from + self.tick_span(tick, 1) - first;
                self.pools[on].set_clock(at, Held { clock_from: from, ..h });
            }
            self.pools[on].put_to_sleep(at, &mut self.changed);
        }
    }
    // Puts to sleep and wakes whatever now has to: first of those that may, then of all where one did.
    fn settle(&mut self, may: impl Fn(E) -> bool) {
        for round in 0..MOST_ROUNDS {
            let mut is_settled = true;
            for on in 0..self.pools.len() {
                if self.pools[on].phases() & phase::SLEEPS == 0 {
                    continue;
                }
                let mut next = 0;
                while let Some(h) = self.pools[on].held().get(next) {
                    let at = next;
                    next += 1;
                    if h.phases & phase::SLEEPS == 0 || round == 0 && !may(h.effect) {
                        continue;
                    }
                    let h = *h;
                    if !self.stays(&h, on) {
                        // What hangs on it is settled as it goes, and may have gone from before it.
                        if self.give_up(on, &h) {
                            next = 0;
                        }
                        continue;
                    }
                    if h.effect.sleeps.needs.is_empty() {
                        continue;
                    }
                    if on == self.team() {
                        let whose = self.works_for(&h);
                        if h.phases / phase::FOR_FIRST != whose {
                            self.wake_for(at, whose);
                            is_settled &= !self.is_asked_after(h.effect);
                        }
                        continue;
                    }
                    let is_asleep = h.phases & phase::ASLEEP != 0;
                    if self.has_its(&h, on) != is_asleep {
                        continue;
                    }
                    is_settled &= !self.is_asked_after(h.effect);
                    if is_asleep {
                        self.wake(on, at);
                    } else {
                        self.pools[on].put_to_sleep(at, &mut self.changed);
                    }
                }
            }
            if is_settled {
                break;
            }
        }
    }
    #[cold]
    #[inline(never)]
    fn give_up(&mut self, on: usize, h: &Held) -> bool {
        self.as_running(Running { layer: h.layer, ..self.running() }, |f| f.revoke_on(on, h.effect));
        !self.pools[on].held().iter().any(|other| other.nth == h.nth)
    }
    // One of the team's. Where it works for all of them, nobody has to be told apart when it runs.
    fn wake_for(&mut self, at: usize, whose: u32) {
        let (on, all) = (self.team(), (1 << self.team()) - 1);
        let by_who = if whose == all { 0 } else { phase::BY_WHO };
        self.pools[on].wake(at, by_who | phase::FOR_FIRST * whose, &mut self.changed);
    }
    fn wake(&mut self, on: usize, at: usize) {
        let mut h = self.pools[on].held()[at];
        if let Some(tick) = &h.effect.tick {
            let who = if on < self.team() { on } else { self.active };
            self.as_running(Running { who, layer: h.layer, ..self.running() }, |f| {
                let now = Time::frames(f.ticks_ran_to());
                let mut every = f.tick_span(tick, h.ticks);
                if h.effect.sleeps.waking == Waking::RunsOn {
                    while every.is_some() && now - h.clock_from >= every {
                        h.clock_from += every;
                        h.ticks += 1;
                        every = f.tick_span(tick, h.ticks);
                    }
                } else {
                    let is_at_once = h.effect.sleeps.waking == Waking::AtOnce;
                    let next = if is_at_once { AT_ONCE } else { f.tick_span(tick, 1) };
                    h.clock_from = now + next - every;
                }
            });
            self.pools[on].set_clock(at, h);
        }
        self.pools[on].wake(at, 0, &mut self.changed);
    }
}
