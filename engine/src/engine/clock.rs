use super::action::NEVER;
use super::fight::Fight;
use super::gear::{Every, Fire, G, Held, NOTHING, Pool, Tick, phase};
use super::layers::FIGHT;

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

pub(super) struct Ticked {
    at: i32,
    on: usize,
    gear: G,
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
            for (on, Held { gear, stacks, expires, layer, .. }) in gone {
                self.layer = layer;
                if gear.expires_by > 0 && stacks > gear.expires_by {
                    self.hold_from(on, gear, stacks - gear.expires_by, expires);
                } else {
                    self.revoke_on(on, gear);
                }
            }
            self.layer = FIGHT;
        }
    }

    // From one game frame to another, `real_from` being the first on the real clock.
    pub(super) fn run_ticks(&mut self, from: i32, to: i32, motion_stop: i32, real_from: i32) {
        self.expire(from);
        if !self.pools.iter().any(Pool::ticking) {
            return;
        }
        let mut due = std::mem::take(&mut self.ticked);
        for on in 0..self.pools.len() {
            if !self.pools[on].ticking() {
                continue;
            }
            self.who = if on < self.team() { on } else { self.active };
            for i in 0..self.pools[on].held().len() {
                let h = &self.pools[on].held()[i];
                if h.phases & phase::TICK == 0 || self.layers.is_out(h.layer) {
                    continue;
                }
                let mut h = *h;
                self.layer = h.layer;
                let tick = h.gear.tick.as_ref().unwrap();
                let owner = tick.owner.map(|r| self.member_of(r)).or((on < self.team()).then_some(on));
                let held = tick.field && owner.is_some() && self.presser.is_some() && owner != self.presser;
                let skip = if held { motion_stop } else { 0 };
                let span = h.expires.min(to) - from - skip;
                let mut every = self.tick_span(tick, h.ticks);
                if span <= 0 || every <= 0.0 {
                    continue;
                }
                let mut at = (from + skip) as f64 - h.progress;
                h.progress += span as f64;
                while h.progress >= every {
                    h.progress -= every;
                    at += every;
                    h.ticks += 1;
                    due.push(Ticked {
                        at: from.max((at + 0.5).floor() as i32),
                        on,
                        gear: h.gear,
                        nth: h.ticks,
                        layer: h.layer,
                    });
                    every = self.tick_span(tick, h.ticks);
                    if every <= 0.0 {
                        break;
                    }
                }
                self.pools[on].held_mut()[i] = h;
            }
        }
        // In time order, and none whose buff ran out or was spent before its frame.
        due.sort_by_key(|t| t.at);
        let game = self.clock.game;
        for Ticked { at, on, gear, nth, layer } in due.drain(..) {
            self.expire(at - 1);
            self.layer = layer;
            let stacks = self.stacks_on(on, gear);
            if stacks == 0 {
                continue;
            }
            self.who = if on < self.team() { on } else { self.active };
            (self.gear, self.stacks) = (gear, stacks);
            (self.tick_at, self.tick_nth) = (Some(real_from + at - from), nth);
            self.clock.game = at;
            let tick = gear.tick.as_ref().unwrap();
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
                self.remove_on(on, gear, 1);
            }
        }
        self.ticked = due;
        self.clock.game = game;
        self.tick_at = None;
        self.who = self.active;
        (self.gear, self.layer) = (&NOTHING, FIGHT);
    }
    fn tick_span(&self, tick: &Tick, ticks: i32) -> f64 {
        match (tick.first.filter(|_| ticks == 0), tick.every) {
            (Some(first), _) => first,
            (None, Every::Frames(frames)) => frames as f64,
            (None, Every::By(frames)) => frames(self) as f64,
        }
    }
    pub(super) fn next_tick(&self, h: &Held) -> Option<i32> {
        let every = h.gear.tick.as_ref().map_or(0.0, |tick| self.tick_span(tick, h.ticks));
        (every > 0.0).then(|| (every - h.progress).ceil() as i32)
    }
    // The soonest anything held ticks.
    pub(super) fn ticks_in(&mut self) -> i32 {
        let (mut least, who) = (NEVER, self.who);
        for on in 0..self.pools.len() {
            if !self.pools[on].ticking() {
                continue;
            }
            self.who = if on < self.team() { on } else { self.active };
            for i in 0..self.pools[on].held().len() {
                let h = &self.pools[on].held()[i];
                if h.phases & phase::TICK != 0 && !self.layers.is_out(h.layer) {
                    let h = *h;
                    self.layer = h.layer;
                    least = least.min(self.next_tick(&h).unwrap_or(NEVER));
                }
            }
        }
        (self.who, self.layer) = (who, FIGHT);
        least
    }
}
