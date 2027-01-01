use super::action::NEVER;
use super::effect::{E, Every, Fire, Held, NOTHING, Tick, phase};
use super::facts::{Changes, Facts};
use super::fight::Fight;
use super::layers::FIGHT;
use super::room::keeps_room;
use super::rules;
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
    // Each holds what is out as it starts, but for its own and that of whoever has one of their own.
    motion_stops: Vec<Stop>,
    // The frame by which every one of them is over.
    motion_over: i32,
}
// It stands for as long as the play of `who` that put it up.
#[derive(Clone, Copy)]
struct Stop {
    who: usize,
    from: i32,
    until: i32,
}
impl Stop {
    // Below 0 `since` lets every stop hold, but none before the frame it is the negative of.
    #[inline(always)]
    fn least(from: i32, since: i32) -> i32 {
        if rules::HELD_SWAP_IN { from.max(-since) } else { from }
    }
    // The frame from which it holds what is due then, where it does.
    fn holds(&self, who: usize, since: i32, now: i32, due: i32) -> Option<i32> {
        let from = Stop::least(self.from.max(now), since);
        (self.who != who && self.from >= since && self.until > from && due > from).then_some(from)
    }
}
keeps_room!(Clock: freezes, stops, motion_stops);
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
    pub(super) fn stop(&mut self, who: usize, from: i32, frames: i32, changed: &mut Changes) {
        self.stops.push(Stop { who, from, until: from + frames });
        self.settle_stops(changed);
    }
    // The play that stopped it is over.
    pub(super) fn resume(&mut self, who: usize, changed: &mut Changes) {
        if self.stops.iter().any(|stop| stop.who == who) {
            let now = self.real;
            self.stops.iter_mut().filter(|stop| stop.who == who).for_each(|stop| stop.until = stop.until.min(now));
            self.settle_stops(changed);
        }
    }
    // A play that a motion stop holds ends as much later, and its time stop with it.
    pub(super) fn move_stops(&mut self, to: impl Fn(&Clock, usize, i32) -> i32) -> bool {
        let mut moved = false;
        let mut stops = std::mem::take(&mut self.stops);
        for stop in &mut stops {
            let until = to(self, stop.who, stop.until);
            moved |= std::mem::replace(&mut stop.until, until) != until;
        }
        self.stops = stops;
        moved
    }
    pub(super) fn settle_stops(&mut self, changed: &mut Changes) {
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
    pub(super) fn stop_motion(&mut self, who: usize, from: i32, frames: i32) {
        let now = self.real;
        self.motion_stops.retain(|stop| stop.until > now);
        self.motion_stops.push(Stop { who, from, until: from + frames });
        self.motion_over = self.motion_over.max(from + frames);
    }
    pub(super) fn end_motion_stops(&mut self, who: usize) {
        let now = self.real;
        self.motion_stops.retain_mut(|stop| {
            if stop.who == who {
                stop.until = stop.until.min(now);
            }
            stop.until > stop.from.max(now)
        });
        self.motion_over = self.motion_stops.iter().map(|stop| stop.until).fold(now, i32::max);
    }
    pub(super) fn has_motion_stop(&self, who: usize) -> bool {
        self.real < self.motion_over && self.motion_stops.iter().any(|stop| stop.who == who && stop.until > self.real)
    }
    // The next frame on which one starts, or ends while another may stand.
    #[inline]
    pub fn next_motion_after(&self, from: i32) -> i32 {
        match self.motion_stops[..] {
            _ if from >= self.motion_over => NEVER,
            [stop] => {
                if stop.from > from {
                    stop.from
                } else {
                    NEVER
                }
            }
            _ => self.next_turn_after(from),
        }
    }
    #[inline(never)]
    fn next_turn_after(&self, from: i32) -> i32 {
        let turns = self.motion_stops.iter().flat_map(|stop| [stop.from, stop.until]);
        turns.filter(|&turn| turn > from).min().unwrap_or(NEVER)
    }
    // The first frame from which none of the stops put up yet holds what `who` presses now.
    pub(super) fn past_motion(&self, who: usize) -> i32 {
        if self.real >= self.motion_over {
            return self.real;
        }
        let others = self.motion_stops.iter().filter(|stop| stop.who != who);
        others.map(|stop| stop.from + 1).fold(self.real, i32::max)
    }
    // The next stretch that holds what was out by `since`: another's stop, while none of their own stands.
    pub(super) fn next_hold(&self, who: usize, since: i32, from: i32) -> Option<(i32, i32)> {
        let own = || self.motion_stops.iter().filter(|stop| stop.who == who);
        let others = || self.motion_stops.iter().filter(|stop| stop.who != who && stop.from >= since);
        let mut start = Stop::least(from, since);
        loop {
            start = others().filter(|stop| stop.until > start).map(|stop| stop.from.max(start)).min()?;
            match own().find(|stop| stop.from <= start && start < stop.until) {
                Some(stop) => start = stop.until,
                None => break,
            }
        }
        let mut end = start;
        while let Some(stop) = others().find(|stop| stop.from <= end && end < stop.until) {
            end = stop.until;
        }
        Some((start, own().map(|stop| stop.from).filter(|&from| from > start).fold(end, i32::min)))
    }
    pub(super) fn has_motion_stops(&self) -> bool {
        self.real < self.motion_over
    }
    // The frame something would be due on if nothing held it from now on, and the frame it is on as things stand.
    #[inline]
    pub(super) fn unheld(&self, who: usize, since: i32, due: i32) -> i32 {
        match self.motion_stops[..] {
            [stop] => due - stop.holds(who, since, self.real, due).map_or(0, |from| stop.until.min(due) - from),
            _ => self.unheld_by_all(who, since, due),
        }
    }
    #[inline]
    pub(super) fn held(&self, who: usize, since: i32, due: i32) -> i32 {
        match self.motion_stops[..] {
            [stop] => due + stop.holds(who, since, self.real, due).map_or(0, |from| stop.until - from),
            _ => self.held_by_all(who, since, due),
        }
    }
    #[inline(never)]
    fn unheld_by_all(&self, who: usize, since: i32, due: i32) -> i32 {
        let (mut at, mut held) = (self.real, 0);
        while let Some((start, end)) = self.next_hold(who, since, at).filter(|(start, _)| due > *start) {
            (held, at) = (held + end.min(due) - start, end);
        }
        due - held
    }
    #[inline(never)]
    fn held_by_all(&self, who: usize, since: i32, due: i32) -> i32 {
        let (mut at, mut due) = (self.real, due);
        while let Some((start, end)) = self.next_hold(who, since, at).filter(|(start, _)| due > *start) {
            (due, at) = (due + end - start, end);
        }
        due
    }
    // For how much of a stretch anything is held, and for how much of it whatever `who` has out is.
    #[inline]
    pub(super) fn motion_within(&self, from: i32, to: i32) -> i32 {
        match self.motion_stops[..] {
            _ if from >= self.motion_over => 0,
            [stop] => (to.min(stop.until) - from.max(stop.from)).max(0),
            _ => self.stood_within(from, to),
        }
    }
    #[inline(never)]
    fn stood_within(&self, from: i32, to: i32) -> i32 {
        let (mut at, mut held) = (from, 0);
        while at < to {
            let standing = |stop: &&Stop| stop.from <= at && at < stop.until;
            let until = self.motion_stops.iter().filter(standing).map(|stop| stop.until).max();
            let next = until.unwrap_or_else(|| self.next_motion_after(at)).min(to);
            (held, at) = (held + if until.is_some() { next - at } else { 0 }, next);
        }
        held
    }
    #[inline]
    pub(super) fn held_within(&self, who: usize, since: i32, from: i32, to: i32) -> i32 {
        match self.motion_stops[..] {
            [stop] => stop.holds(who, since, from, to).map_or(0, |start| stop.until.min(to) - start),
            _ => self.held_within_by_all(who, since, from, to),
        }
    }
    #[inline(never)]
    fn held_within_by_all(&self, who: usize, since: i32, from: i32, to: i32) -> i32 {
        let (mut at, mut held) = (from, 0);
        while let Some((start, end)) = self.next_hold(who, since, at).filter(|(start, _)| *start < to) {
            (held, at) = (held + end.min(to) - start, end);
        }
        held
    }
}

// Whoever holds the field is only held where a swap-in is.
fn may_be_held(who: usize, presser: Option<usize>) -> bool {
    rules::HELD_SWAP_IN || Some(who) != presser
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
            self.pause_held(real_from, real_from + to - from);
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
            self.tick_pool(on, from, to, motion_stop, real_from);
        }
        self.ticked_to = to;
        if !self.ticked.is_empty() {
            self.fire_ticks(from, real_from);
        }
        self.who = self.active;
        (self.effect, self.layer) = (&NOTHING, FIGHT);
    }
    // Moves its clocks on, and notes what ticks meanwhile.
    fn tick_pool(&mut self, on: usize, from: i32, to: i32, motion_stop: i32, real_from: i32) {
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
            let skip = if tick.field && motion_stop > 0 {
                let held = owner().filter(|&owner| may_be_held(owner, self.presser));
                held.map_or(0, |owner| self.clock.held_within(owner, 0, real_from, real_from + to - from))
            } else {
                0
            };
            let skip = Time::frames(skip);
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
    fn pause_held(&mut self, from: i32, to: i32) {
        let presser = self.presser;
        for on in (0..self.team()).filter(|&on| may_be_held(on, presser)) {
            if self.members[on].stands_at(self.clock.real) {
                self.pools[on].pause(Time::frames(self.clock.held_within(on, 0, from, to)));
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
