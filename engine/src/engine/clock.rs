use super::action::NEVER;
use super::effect::{E, Every, Fire, Held, NOTHING, Tick, phase};
use super::facts::Facts;
use super::fight::Fight;
use super::layers::FIGHT;
use super::room::keeps_room;
use super::time::Time;

// The real clock and the game's, which a time stop holds: spans [start, end) on the real one, in order, merged; the
// last may lie ahead of it.
#[derive(Clone, Default)]
pub struct Clock {
    pub real: i32,
    pub game: i32,
    freezes: Vec<(i32, i32)>,
    frozen: i32,
    // The time stops those are of, as far as they may still end sooner.
    stops: Vec<Stop>,
    // The motion stop that holds what isn't the presser's.
    pub motion_from: i32,
    pub motion_until: i32,
    motion_by: usize,
}
// It stands for as long as the play of `who` that put it up.
#[derive(Clone, Copy)]
struct Stop {
    who: usize,
    from: i32,
    until: i32,
}
keeps_room!(Clock: freezes, stops);
impl Clock {
    pub fn set(&mut self, real: i32) {
        self.real = real;
        self.game = self.game_of(real);
    }
    // Those that end past it, mostly none.
    fn live(&self, from: i32) -> &[(i32, i32)] {
        let ended = self.freezes.iter().rposition(|(_, end)| *end <= from).map_or(0, |at| at + 1);
        &self.freezes[ended..]
    }
    pub fn game_of(&self, real: i32) -> i32 {
        real - self.frozen + self.live(real).iter().map(|&(start, end)| end - start.max(real)).sum::<i32>()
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
        self.live(from).iter().map(|&(start, end)| (end.min(to) - start.max(from)).max(0)).sum()
    }
    pub fn frozen_from(&self, from: i32) -> i32 {
        self.live(from).iter().rev().find(|(start, _)| *start <= from).map_or(0, |(_, end)| end - from)
    }
    pub fn next_freeze_after(&self, from: i32) -> i32 {
        self.live(from).iter().find(|(start, _)| *start > from).map_or(NEVER, |(start, _)| *start)
    }
    pub(super) fn stop(&mut self, who: usize, from: i32, frames: i32, changed: &mut Facts) {
        self.stops.push(Stop { who, from, until: from + frames });
        self.settle_stops(changed);
    }
    // The play that stopped it is over.
    pub(super) fn resume(&mut self, who: usize, changed: &mut Facts) {
        if self.stops.iter().any(|stop| stop.who == who) {
            let now = self.real;
            self.stops.iter_mut().filter(|stop| stop.who == who).for_each(|stop| stop.until = stop.until.min(now));
            self.settle_stops(changed);
        }
    }
    // A play that a motion stop holds ends as much later, and its time stop with it.
    pub(super) fn hold_stops(&mut self, but: Option<usize>, from: i32, frames: i32, changed: &mut Facts) {
        let is_held = |stop: &Stop| Some(stop.who) != but && stop.until > from;
        if self.stops.iter().any(is_held) {
            let held = self.stops.iter_mut().filter(|stop| is_held(stop));
            held.for_each(|stop| stop.until = from.max(stop.until + frames));
            self.settle_stops(changed);
        }
    }
    fn settle_stops(&mut self, changed: &mut Facts) {
        *changed |= Facts::ALWAYS;
        let now = self.real;
        self.stops.retain(|stop| stop.until > stop.from.max(now));
        self.stops.sort_by_key(|stop| stop.from);
        self.frozen -= self.frozen_within(now, NEVER);
        while self.freezes.last().is_some_and(|(start, _)| *start >= now) {
            self.freezes.pop();
        }
        if let Some((_, end)) = self.freezes.last_mut() {
            *end = now.min(*end);
        }
        for &Stop { from, until, .. } in &self.stops {
            let from = from.max(now);
            match self.freezes.last_mut() {
                Some((_, end)) if *end >= from => {
                    self.frozen += (until - *end).max(0);
                    *end = until.max(*end);
                }
                _ => {
                    self.frozen += until - from;
                    self.freezes.push((from, until));
                }
            }
        }
        self.game = self.game_of(now);
    }
    // How much later it leaves everybody off field.
    pub(super) fn stop_motion(&mut self, who: usize, from: i32, frames: i32) -> i32 {
        self.motion_by = who;
        if self.motion_until < from {
            self.motion_from = from;
        }
        let was = self.motion_until.max(from);
        self.motion_until = from + frames;
        self.motion_until - was
    }
    // The play that put it up is over: how much of it is lost, and from when on.
    pub(super) fn release_motion(&mut self, who: usize) -> Option<(i32, i32)> {
        let from = self.real.max(self.motion_from);
        let lost = self.motion_until - from;
        if self.motion_by != who || lost <= 0 {
            return None;
        }
        self.motion_until = from;
        Some((lost, from))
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
    pub(super) fn note_expiry(&mut self, at: Time, layer: usize) {
        let at = at.due();
        self.next_expiry = self.next_expiry.min(at);
        if layer == FIGHT {
            self.next_own_expiry = self.next_own_expiry.min(at);
        }
    }
    #[inline]
    pub(super) fn expire(&mut self, now: i32) {
        while self.next_expiry <= now {
            self.run_out(now);
        }
    }
    #[inline(never)]
    fn run_out(&mut self, now: i32) {
        let mut gone = std::mem::take(&mut self.gone);
        let mut next = [Time::NEVER; 2];
        for (on, pool) in self.pools.iter_mut().enumerate() {
            let first = pool.run_out(Time::frames(now), |h| gone.push((on, *h)));
            next = [next[0].min(first[0]), next[1].min(first[1])];
        }
        [self.next_expiry, self.next_own_expiry] = next.map(Time::due);
        for (on, Held { effect, stacks, expires, layer, .. }) in gone.drain(..) {
            self.layer = layer;
            if effect.expires_by > 0 && stacks > effect.expires_by {
                self.hold_from(on, effect, stacks - effect.expires_by, expires.due());
            } else {
                let is_lost = self.lose(on, effect);
                self.pools[on].look_again_for(effect, layer);
                if is_lost && !effect.at_lapse.is_empty() {
                    let game = std::mem::replace(&mut self.clock.game, expires.due());
                    self.change_as(on, effect, effect.at_lapse);
                    (self.clock.game, self.layer) = (game, layer);
                }
            }
        }
        self.gone = gone;
        self.layer = FIGHT;
    }

    pub(super) fn ticks_ran_to(&self) -> i32 {
        self.clock.game.max(self.ticked_to)
    }
    pub fn progress(&self, held: &Held) -> Time {
        Time::frames(self.ticks_ran_to()) - held.clock_from
    }
    // From one game frame to another, `real_from` being the first on the real clock.
    pub fn run_ticks(&mut self, from: i32, to: i32, motion_stop: i32, real_from: i32) {
        self.expire(from);
        if motion_stop > 0 {
            self.pause_held(motion_stop);
        }
        let has_expiry = self.next_expiry < to;
        for on in 0..self.pools.len() {
            let pool = &mut self.pools[on];
            if !pool.ticking() {
                continue;
            }
            let is_even = motion_stop == 0 && !(has_expiry && pool.may_lose_by(to));
            if is_even && pool.known_tick().is_some_and(|at| to < at) {
                continue;
            }
            self.tick_pool(on, from, to, motion_stop);
        }
        self.ticked_to = to;
        if !self.ticked.is_empty() {
            self.fire_ticks(from, real_from);
        }
        self.who = self.active;
        (self.effect, self.layer) = (&NOTHING, FIGHT);
    }
    // Moves its clocks on, and notes what ticks meanwhile.
    fn tick_pool(&mut self, on: usize, from: i32, to: i32, motion_stop: i32) {
        let (start, end) = (Time::frames(from), Time::frames(to));
        self.who = if on < self.team() { on } else { self.active };
        let (mut next, mut soonest) = (0, Time::NEVER);
        while let Some(i) = self.pools[on].next_ticking(next) {
            next = i + 1;
            let mut h = self.pools[on].held()[i];
            if self.layers.is_out(h.layer) {
                continue;
            }
            self.layer = h.layer;
            let tick = h.effect.tick.as_ref().unwrap();
            let owner = || tick.owner.map(|r| self.member_of(r)).or((on < self.team()).then_some(on));
            let held = tick.field && self.presser.is_some_and(|presser| owner().is_some_and(|owner| owner != presser));
            let skip = Time::frames(if held { motion_stop } else { 0 });
            let until = h.expires.min(end);
            let mut every = self.tick_span(tick, h.ticks);
            let runs = until - start > skip && every.is_some();
            h.clock_from += if runs { skip + end - until } else { end - start };
            while runs && every.is_some() && end - h.clock_from >= every {
                h.clock_from += every;
                h.ticks += 1;
                self.ticked.push(Ticked {
                    at: from.max((h.clock_from - (end - until)).due()),
                    on,
                    effect: h.effect,
                    nth: h.ticks,
                    layer: h.layer,
                });
                every = self.tick_span(tick, h.ticks);
            }
            self.pools[on].set_clock(i, h);
            if every.is_some() {
                soonest = soonest.min(h.clock_from + every);
            }
        }
        self.pools[on].note_tick(soonest.due());
    }
    // In time order, and none whose buff ran out or was spent before its frame.
    fn fire_ticks(&mut self, from: i32, real_from: i32) {
        let mut due = std::mem::take(&mut self.ticked);
        due.sort_by_key(|t| t.at);
        let game = self.clock.game;
        for Ticked { at, on, effect, nth, layer } in due.drain(..) {
            self.expire(at - 1);
            self.layer = layer;
            self.who = if on < self.team() { on } else { self.active };
            let stacks = self.held(on, effect).filter(|h| h.works(self.who)).map_or(0, |h| h.stacks);
            if stacks == 0 {
                continue;
            }
            (self.effect, self.stacks) = (effect, stacks);
            (self.tick_at, self.tick_nth) = (Some(real_from + at - from), nth);
            self.clock.game = at;
            let tick = effect.tick.as_ref().unwrap();
            for _ in 0..tick.hits {
                let who = tick.owner.map_or(self.who, |r| self.member_of(r));
                match tick.fire {
                    Fire::Play(action) => self.queue_on(who, action),
                    Fire::Change(changes) => self.change(changes),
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
    }
    // Whoever left the field is no longer held, and neither are their buffs.
    fn pause_held(&mut self, frames: i32) {
        for on in (0..self.team()).filter(|&on| Some(on) != self.presser) {
            if self.members[on].stands_at(self.clock.real) {
                self.pools[on].pause(Time::frames(frames));
            }
        }
    }
    pub(super) fn tick_span(&self, tick: &Tick, ticks: i32) -> Time {
        match (tick.first.filter(|_| ticks == 0), tick.every) {
            (Some(first), _) => first,
            (None, Every::Frames(frames)) => Time::frames(frames),
            (None, Every::Time(time)) => time,
            (None, Every::By(time)) => time(self),
        }
    }
    pub(super) fn next_tick(&self, h: &Held) -> Option<Time> {
        let every = h.effect.tick.as_ref().map_or(Time::NONE, |tick| self.tick_span(tick, h.ticks));
        every.is_some().then(|| every - self.progress(h))
    }
    // The soonest anything held ticks.
    pub(super) fn ticks_in(&mut self) -> i32 {
        let (mut least, mut phases) = (NEVER, 0);
        let who = self.who;
        for on in 0..self.pools.len() {
            if !self.pools[on].ticking() {
                continue;
            }
            phases |= self.pools[on].phases();
            let known = self.pools[on].known_tick();
            // A span that never ends is `NEVER` units, a hundredth of that in frames.
            let is_far = |at: i32| at >= Time::NEVER.in_units() / 100;
            debug_assert!(
                known.is_none_or(|at| at <= self.next_tick_of(on) || is_far(self.next_tick_of(on))),
                "a tick nobody waits for"
            );
            let at = known.unwrap_or_else(|| {
                let at = self.next_tick_of(on);
                self.pools[on].note_tick(at);
                at
            });
            least = least.min(at - self.clock.game);
        }
        (self.who, self.layer) = (who, FIGHT);
        if phases & phase::UNEVEN != 0 { least.min(self.next_expiry - self.clock.game) } else { least }
    }
    fn next_tick_of(&mut self, on: usize) -> i32 {
        self.who = if on < self.team() { on } else { self.active };
        let (mut next, mut soonest) = (0, Time::NEVER);
        while let Some(i) = self.pools[on].next_ticking(next) {
            next = i + 1;
            let layer = self.pools[on].held()[i].layer;
            if !self.layers.is_out(layer) {
                self.layer = layer;
                soonest = soonest.min(self.next_tick(&self.pools[on].held()[i]).unwrap_or(Time::NEVER));
            }
        }
        self.clock.game + soonest.due()
    }
}
