use super::action::NEVER;
use super::effect::{E, Every, Fire, Held, NOTHING, Tick, phase};
use super::fight::Fight;
use super::layers::FIGHT;
use super::room::keeps_room;

// The real clock and the game's, which a timestop holds: spans [start, end) on the real one, in order, merged; the
// last may lie ahead of it.
#[derive(Clone, Default)]
pub struct Clock {
    pub real: i32,
    pub game: i32,
    freezes: Vec<(i32, i32)>,
    frozen: i32,
    // The motion stop that holds what isn't the presser's.
    pub motion_from: i32,
    pub motion_until: i32,
}
keeps_room!(Clock: freezes);
impl Clock {
    pub fn set(&mut self, real: i32) {
        self.real = real;
        self.game = self.game_of(real);
    }
    fn live(&self, from: i32) -> impl Iterator<Item = &(i32, i32)> {
        self.freezes.iter().rev().take_while(move |(_, end)| *end > from)
    }
    pub fn game_of(&self, real: i32) -> i32 {
        real - self.frozen + self.live(real).map(|&(start, end)| end - start.max(real)).sum::<i32>()
    }
    pub fn real_of(&self, game: i32) -> i32 {
        if game <= self.game {
            return self.real;
        }
        let (mut real, mut at) = (self.real, self.game);
        for &(start, end) in &self.freezes {
            if end <= real {
                continue;
            }
            let run = start.max(real) - real;
            if at + run >= game {
                break;
            }
            at += run;
            real = end;
        }
        real + game - at
    }
    pub fn frozen_within(&self, from: i32, to: i32) -> i32 {
        self.live(from).map(|&(start, end)| (end.min(to) - start.max(from)).max(0)).sum()
    }
    pub fn frozen_from(&self, from: i32) -> i32 {
        self.live(from).find(|(start, _)| *start <= from).map_or(0, |(_, end)| end - from)
    }
    pub fn next_freeze_after(&self, from: i32) -> i32 {
        self.live(from).filter(|(start, _)| *start > from).last().map_or(NEVER, |(start, _)| *start)
    }
    // One stop at a time: a new one cuts what is left of the last.
    pub fn freeze(&mut self, from: i32, frames: i32) {
        self.frozen -= self.frozen_within(from, NEVER);
        while self.freezes.last().is_some_and(|(start, _)| *start >= from) {
            self.freezes.pop();
        }
        match self.freezes.last_mut() {
            Some((_, end)) if *end >= from => *end = from + frames,
            _ => self.freezes.push((from, from + frames)),
        }
        self.frozen += frames;
        self.game = self.game_of(self.real);
    }
    // How much later it leaves everybody off field.
    pub fn stop_motion(&mut self, from: i32, frames: i32) -> i32 {
        if self.motion_until < from {
            self.motion_from = from;
        }
        let was = self.motion_until.max(from);
        self.motion_until = from + frames;
        self.motion_until - was
    }
}

#[derive(Clone)]
pub(super) struct Ticked {
    at: i32,
    on: usize,
    effect: E,
    nth: i32,
    layer: usize,
}
impl Fight {
    pub(super) fn note_expiry(&mut self, at: i32, layer: usize) {
        self.next_expiry = self.next_expiry.min(at);
        if layer == FIGHT {
            self.next_own_expiry = self.next_own_expiry.min(at);
        }
    }
    pub(super) fn expire(&mut self, now: i32) {
        while self.next_expiry <= now {
            (self.next_expiry, self.next_own_expiry) = (NEVER, NEVER);
            let mut gone = Vec::new();
            for on in 0..self.pools.len() {
                for i in 0..self.pools[on].held().len() {
                    let h = self.pools[on].held()[i];
                    if h.expires <= now {
                        gone.push((on, h));
                    } else {
                        self.note_expiry(h.expires, h.layer);
                    }
                }
            }
            for (on, Held { effect, stacks, expires, layer, .. }) in gone {
                self.layer = layer;
                if effect.expires_by > 0 && stacks > effect.expires_by {
                    self.hold_from(on, effect, stacks - effect.expires_by, expires);
                } else {
                    self.revoke_on(on, effect);
                }
            }
            self.layer = FIGHT;
        }
    }

    pub(super) fn ticks_ran_to(&self) -> i32 {
        self.clock.game.max(self.ticked_to)
    }
    pub fn progress(&self, held: &Held) -> f64 {
        f64::from(self.ticks_ran_to()) - held.clock_from
    }
    // From one game frame to another, `real_from` being the first on the real clock.
    pub(super) fn run_ticks(&mut self, from: i32, to: i32, motion_stop: i32, real_from: i32) {
        self.expire(from);
        if motion_stop > 0 {
            self.pause_held(motion_stop);
        }
        let has_expiry = self.next_expiry < to;
        let mut due = std::mem::take(&mut self.ticked);
        for on in 0..self.pools.len() {
            let goes_on = motion_stop == 0 && !has_expiry && self.pools[on].known_tick().is_some_and(|at| to < at);
            if !self.pools[on].ticking() || goes_on {
                continue;
            }
            self.pools[on].forget_tick();
            self.who = if on < self.team() { on } else { self.active };
            for i in 0..self.pools[on].held().len() {
                let h = &self.pools[on].held()[i];
                if h.phases & phase::TICK == 0 || self.layers.is_out(h.layer) {
                    continue;
                }
                let mut h = *h;
                self.layer = h.layer;
                let tick = h.effect.tick.as_ref().unwrap();
                let owner = tick.owner.map(|r| self.member_of(r)).or((on < self.team()).then_some(on));
                let held = tick.field && owner.is_some() && self.presser.is_some() && owner != self.presser;
                let skip = if held { motion_stop } else { 0 };
                let until = h.expires.min(to);
                let mut every = self.tick_span(tick, h.ticks);
                if until - from <= skip || every <= 0.0 {
                    h.clock_from += f64::from(to - from);
                    self.pools[on].set_clock(i, h);
                    continue;
                }
                h.clock_from += f64::from(skip + to - until);
                while f64::from(to) - h.clock_from >= every {
                    h.clock_from += every;
                    h.ticks += 1;
                    due.push(Ticked {
                        at: from.max((h.clock_from - f64::from(to - until) + 0.5).floor() as i32),
                        on,
                        effect: h.effect,
                        nth: h.ticks,
                        layer: h.layer,
                    });
                    every = self.tick_span(tick, h.ticks);
                    if every <= 0.0 {
                        break;
                    }
                }
                self.pools[on].set_clock(i, h);
            }
        }
        self.ticked_to = to;
        // In time order, and none whose buff ran out or was spent before its frame.
        due.sort_by_key(|t| t.at);
        let game = self.clock.game;
        for Ticked { at, on, effect, nth, layer } in due.drain(..) {
            self.expire(at - 1);
            self.layer = layer;
            let stacks = self.stacks_on(on, effect);
            if stacks == 0 {
                continue;
            }
            self.who = if on < self.team() { on } else { self.active };
            (self.effect, self.stacks) = (effect, stacks);
            (self.tick_at, self.tick_nth) = (Some(real_from + at - from), nth);
            self.clock.game = at;
            let tick = effect.tick.as_ref().unwrap();
            for _ in 0..tick.hits {
                let who = tick.owner.map_or(self.who, |r| self.member_of(r));
                match tick.fire {
                    Fire::Play(action) => self.queue_on(who, action),
                    Fire::Do(hook) => self.do_as(who, hook),
                    Fire::Now(hook) => hook(self),
                }
            }
            if let Some(hook) = tick.then {
                hook(self);
            }
            if tick.spends {
                self.remove_on(on, effect, 1);
            }
        }
        self.ticked = due;
        self.clock.game = game;
        self.tick_at = None;
        self.who = self.active;
        (self.effect, self.layer) = (&NOTHING, FIGHT);
    }
    // Whoever left the field is no longer held, and neither are their buffs.
    fn pause_held(&mut self, frames: i32) {
        for on in (0..self.team()).filter(|&on| Some(on) != self.presser) {
            if self.members[on].stands_at(self.clock.real) {
                self.pools[on].pause(frames);
            }
        }
    }
    fn tick_span(&self, tick: &Tick, ticks: i32) -> f64 {
        match (tick.first.filter(|_| ticks == 0), tick.every) {
            (Some(first), _) => first,
            (None, Every::Frames(frames)) => frames as f64,
            (None, Every::By(frames)) => frames(self) as f64,
        }
    }
    pub(super) fn next_tick(&self, h: &Held) -> Option<i32> {
        let every = h.effect.tick.as_ref().map_or(0.0, |tick| self.tick_span(tick, h.ticks));
        (every > 0.0).then(|| (every - self.progress(h)).ceil() as i32)
    }
    // The soonest anything held ticks.
    pub(super) fn ticks_in(&mut self) -> i32 {
        let is_uneven = self.pools.iter().any(|pool| pool.phases() & phase::UNEVEN != 0);
        let mut least = if is_uneven { self.next_expiry - self.clock.game } else { NEVER };
        let who = self.who;
        for on in 0..self.pools.len() {
            if !self.pools[on].ticking() {
                continue;
            }
            if let Some(at) = self.pools[on].known_tick() {
                least = least.min(at - self.clock.game);
                continue;
            }
            self.who = if on < self.team() { on } else { self.active };
            let mut soonest = NEVER;
            for i in 0..self.pools[on].held().len() {
                let h = self.pools[on].held()[i];
                if h.phases & phase::TICK != 0 && !self.layers.is_out(h.layer) {
                    self.layer = h.layer;
                    soonest = soonest.min(self.next_tick(&h).map_or(NEVER, |frames| self.clock.game + frames));
                }
            }
            self.pools[on].note_tick(soonest);
            least = least.min(soonest - self.clock.game);
        }
        (self.who, self.layer) = (who, FIGHT);
        least
    }
}
