use super::action::{FULL_CONCERTO, Press, split_stop};
use super::damage::{Dealt, dealt, motion_value};
use super::fight::{Due, Fight, Part, Wait};
use super::frames::BANKS;
use super::gauges::bank;
use super::gear::{BUFF, Duration, GAIN, Gain, Gear, NOTHING, phase};
use super::pool::Held;
use super::stats::*;
use super::tunebreak::MAX_OFFTUNE;

// What everybody's cast gives by itself, and how long before it does again.
static INTRO_PAID: Gear = Gear { duration: Duration::Frames(90), ..BUFF };
static LIBERATION_PAID: Gear = Gear { duration: Duration::Frames(300), ..BUFF };
static DODGE_PAID: Gear = Gear { duration: Duration::Frames(18), ..BUFF };

#[derive(Clone, Copy, Default)]
pub struct Outcome {
    // On the game clock.
    pub at: i32,
    pub frames: i32,
    pub avg: f64,
    // How much later its motion stop leaves everybody off field, and from when.
    pub shift: i32,
    pub shift_from: i32,
    pub rated: usize,
}
const CONVERTS: u32 = phase::CONVERT | phase::CONVERT_LATE;
const STATS: u32 = phase::APPLY | CONVERTS;

impl Fight {
    fn collect(&self, on: usize, phases: u32, out: &mut Vec<Held>) {
        let pool = &self.pools[on];
        if pool.phases() & phases != 0 {
            out.extend(pool.held().iter().filter(|h| h.phases & phases != 0));
        }
    }
    fn collect_all(&self, phases: u32, out: &mut Vec<Held>) {
        for on in [self.who, self.team(), self.enemy()] {
            self.collect(on, phases, out);
        }
    }
    fn run_hooks(&mut self, at: u32, hooks: &mut Vec<Held>) {
        for h in hooks.drain(..) {
            (self.gear, self.stacks) = (h.gear, h.stacks);
            h.gear.run(self, at);
        }
        self.gear = &NOTHING;
    }
    fn run_phase(&mut self, at: u32) {
        let mut hooks = std::mem::take(&mut self.scratch.hooks);
        self.collect_all(at, &mut hooks);
        self.run_hooks(at, &mut hooks);
        self.scratch.hooks = hooks;
    }
    // Everybody's, on or off field: a member's own as themselves, the team's and the enemy's as whoever acts.
    fn run_everywhere(&mut self, at: u32) {
        let mut hooks = std::mem::take(&mut self.scratch.hooks);
        let acting = self.who;
        // A member's as the hooks before it leave them: one put up meanwhile runs too.
        for who in 0..self.team() {
            (self.who, self.stacks) = (who, 0);
            let mut last = 0;
            while let Some(h) = self.pools[who].next_in(last, at) {
                last = h.nth;
                (self.gear, self.stacks) = (h.gear, h.stacks);
                h.gear.run(self, at);
            }
        }
        self.who = acting;
        for on in [self.team(), self.enemy()] {
            self.collect(on, at, &mut hooks);
        }
        let enemy = self.enemy();
        for h in hooks.drain(..) {
            (self.gear, self.stacks) = (h.gear, self.team_stacks(h.gear) + self.stacks_on(enemy, h.gear));
            h.gear.run(self, at);
        }
        self.gear = &NOTHING;
        self.scratch.hooks = hooks;
    }
    fn run_own(&mut self, at: u32) {
        let own = &self.press.action.gear;
        (self.gear, self.stacks) = (own, 1);
        if self.press.phases & at != 0 {
            own.run(self, at);
        }
    }

    fn pay_cast(&mut self) {
        let (paid, concerto) = match self.press.cast {
            Cast::Intro => (&INTRO_PAID, 1000.0),
            Cast::Liberation if !self.me().moves.liberation_pays => (&LIBERATION_PAID, 2000.0),
            Cast::PerfectDodge => (&DODGE_PAID, 1000.0),
            _ => return,
        };
        if !self.is_held(paid) {
            self.gear = &self.press.action.gear;
            self.add_gain(&Gain { concerto, ..GAIN });
            self.gear = &NOTHING;
            self.apply(paid, 1);
        }
    }
    fn cast_side(&mut self) {
        if self.casting(Cast::Intro) {
            self.hand_over(false);
            match self.press.qte_frames {
                0 => self.hand_over(true),
                n => self.schedule(self.clock.real + n, Due::Qte, self.who),
            }
        }
        self.run_own(phase::EVERY_CAST);
        self.run_everywhere(phase::EVERY_CAST);
        let mut hooks = std::mem::take(&mut self.scratch.hooks);
        self.collect_all(phase::CAST, &mut hooks);
        // Its own hooks may put up more: only what was held as it was cast answers the cast.
        self.pay_cast();
        self.run_own(phase::CAST);
        self.run_hooks(phase::CAST, &mut hooks);
        self.scratch.hooks = hooks;
    }
    fn hit_side(&mut self, shot: usize) {
        let shot = &self.press.shots[shot];
        self.in_hit = true;
        let mut hooks = std::mem::take(&mut self.scratch.hooks);
        self.collect_all(phase::HIT, &mut hooks);
        self.run_own(phase::HIT);
        if let Some(hook) = shot.on_hit {
            hook(self);
        }
        self.change(shot.at_hit);
        self.run_hooks(phase::HIT, &mut hooks);
        self.scratch.hooks = hooks;
        self.run_own(phase::EVERY_HIT);
        if let Some(hook) = shot.every_hit {
            hook(self);
        }
        self.run_everywhere(phase::EVERY_HIT);
        self.run_phase(phase::INFLICT);
        self.in_hit = false;
        for pool in &mut self.pools {
            pool.read_before();
        }
    }
    fn stats(&mut self, mv: f64) -> Row {
        let mut row = self.constants();
        let mut hooks = std::mem::take(&mut self.scratch.hooks);
        self.collect_all(STATS, &mut hooks);
        self.pay(phase::APPLY, &hooks, &mut row);
        if !self.me().others.is_empty() && self.press.action.scaling != Scaling::None {
            self.rate_others(mv, &hooks, &row);
        }
        self.pay(phase::CONVERT, &hooks, &mut row);
        self.pay(phase::CONVERT_LATE, &hooks, &mut row);
        self.trace_paid(&hooks);
        self.gear = &NOTHING;
        hooks.clear();
        self.scratch.hooks = hooks;
        row
    }
    fn pay(&mut self, at: u32, hooks: &[Held], row: &mut Row) {
        (self.gear, self.stacks) = (&NOTHING, 1);
        if self.press.phases & at != 0 {
            self.press.action.gear.pay(self, at, row);
        }
        for h in hooks.iter().filter(|h| h.phases & at != 0) {
            (self.gear, self.stacks) = (h.gear, h.stacks);
            h.gear.pay(self, at, row);
        }
    }
    // What the hit comes to on each of its member's other stats: they change what it pays, not what it does.
    fn rate_others(&mut self, mv: f64, hooks: &[Held], applied: &Row) {
        let (word, who, press) = (self.word, self.who, self.press);
        let changes = &self.members[who].changes;
        let at = changes.iter().position(|c| c.0 == word).unwrap_or_else(|| self.add_changes(word));
        let own = &press.action.gear;
        let converts =
            own.convert.is_some() || own.convert_late.is_some() || hooks.iter().any(|h| h.phases & CONVERTS != 0);
        for n in 0..self.members[who].others.len() {
            let mut row = applied.plus(&self.members[who].changes[at].1[n], 1.0);
            if converts {
                self.pay(phase::CONVERT, hooks, &mut row);
                self.pay(phase::CONVERT_LATE, hooks, &mut row);
            }
            self.rated.push(dealt(press.action.scaling, mv, &row).average());
        }
    }
    fn add_changes(&mut self, word: u32) -> usize {
        let m = &mut self.members[self.who];
        let row = |lines: &[StatLine]| {
            let mut row = Row::new(word);
            row.pay(lines, 1.0);
            row
        };
        let worn = row(&m.stats);
        m.changes.push((word, m.others.iter().map(|lines| row(lines).plus(&worn, -1.0)).collect()));
        m.changes.len() - 1
    }
    fn constants(&mut self) -> Row {
        if let Some(row) = self.me().constants.iter().find(|row| row.word == self.word) {
            return row.clone();
        }
        let mut row = Row::new(self.word);
        row.pay(&self.me().stats, 1.0);
        for on in [self.who, self.team(), self.enemy()] {
            for h in self.pools[on].held().iter().filter(|h| h.phases & phase::CONSTANT != 0) {
                h.gear.pay(self, phase::CONSTANT, &mut row);
            }
        }
        self.members[self.who].constants.push(row.clone());
        row
    }

    fn bank_part(&mut self, gives: &[f64; BANKS], hit: Option<&[f64; BANKS]>, row: &Row) {
        let (who, gain) = (self.who, self.gain);
        let empties = if self.part == Part::Cast || self.part == Part::Whole { self.press.empties } else { [false; 3] };
        let of = |k: usize| hit.map_or(0.0, |h| h[k]);
        let raw = of(0);
        let energy = if raw > 0.0 { raw * (1.0 + row.pct(Stat::HitEnergyMult)) } else { raw };
        let flat = gives[0] + gain.energy;
        let er = row.get(Stat::ER);
        for (i, m) in self.members.iter_mut().enumerate() {
            let max = m.resonator.max_energy;
            if i == who {
                let scaled = if energy > 0.0 { energy * (er - m.er.spare) / 100.0 } else { energy };
                m.energy = bank(m.energy, scaled + flat, max);
                m.concerto = bank(m.concerto, gives[1] + of(1) + gain.concerto, FULL_CONCERTO);
                for k in 0..3 {
                    let from = if empties[k] { 0.0 } else { m.forte[k] };
                    m.forte[k] = bank(from, gives[2 + k] + of(2 + k) + gain.forte[k], m.resonator.max_forte[k]);
                }
            } else if energy != 0.0 {
                m.energy = bank(m.energy, energy / 2.0 * (m.er.constant - m.er.spare) / 100.0, max);
                m.er.share(energy / 2.0);
            }
        }
        let extra = er - self.members[who].er.constant;
        let (scaled, rest) = if energy > 0.0 { (energy, energy * extra / 100.0) } else { (0.0, energy) };
        self.bank_regen(who, scaled, rest + flat);
        let declared = of(5) + gain.offtune;
        let built = if declared < 0.0 {
            declared
        } else {
            declared * (1.0 + row.pct(Stat::OfftuneMult)) * row.pct(Stat::OfftuneBuildup)
        };
        self.offtune = bank(self.offtune, built + gives[5] + gain.direct_offtune, MAX_OFFTUNE);
    }

    // The frames a cast holds the clock for, stopping it where the press does.
    fn length(&mut self, held: Option<i32>, wait: Option<Wait>, out: &mut Outcome) {
        let press: &Press = self.press;
        let start = self.clock.real;
        let (own, past) = match (wait, held) {
            (Some(w), _) if w.game => {
                self.wait_until = self.clock.game + w.frames;
                (self.clock.real_of(self.wait_until) - start, 0)
            }
            (Some(w), _) => (w.frames, 0),
            (None, Some(n)) => {
                let own = if press.end_skill > 0 { n.min(press.end_skill) } else { n };
                (own, n - own)
            }
            (None, None) => self.cast_cost(),
        };
        out.frames = own + past;
        let (a, b) = split_stop(press.timestop, own, own + past);
        if a + b > 0 {
            self.clock.freeze(start + press.timestop.0, a + b);
            if self.wait_until > self.clock.game && start < self.plays_to {
                self.plays_to = self.plays_to.max(self.clock.real_of(self.wait_until));
            }
        }
        out.shift_from = start + press.motion_stop.0;
        let (a, b) = split_stop(press.motion_stop, own, own + past);
        if a + b > 0 {
            out.shift = self.clock.stop_motion(out.shift_from, a + b);
        }
    }

    fn begin(&mut self, part: Part) {
        self.who = self.active;
        self.part = part;
        self.gear = &NOTHING;
        self.stacks = 1;
        self.dropped = None;
        self.next_moment();
        self.expire(self.clock.game);
    }
    // `held`: the frames it takes where a cut or the horizon it may be cut by sets them.
    pub(super) fn evaluate(&mut self, part: Part, held: Option<i32>, wait: Option<Wait>) -> Outcome {
        let press = self.press;
        let casts = matches!(part, Part::Whole | Part::Cast);
        let shot = match part {
            Part::Hit(n) => Some(n),
            Part::Whole if !press.shots.is_empty() => Some(0),
            _ => None,
        };
        let (start, busy) = (self.clock.real, self.clock.real < self.plays_to);
        if casts && !self.triggered && !busy {
            self.wait_until = 0;
        }
        self.bullet = shot;
        self.word = shot.map_or(0, |n| press.shots[n].word);
        self.waited = wait.map_or(0, |w| w.frames);
        self.begin(part);
        self.trace_open(part);
        let mut out = Outcome { at: self.clock.game, ..Outcome::default() };
        (self.gain, self.gaining) = (GAIN, true);
        if casts {
            self.cast_side();
            self.length(held, wait, &mut out);
        }
        let mut row = Row::new(self.word);
        let mut mv = 0.0;
        if let Some(n) = shot {
            self.hit_side(n);
            mv = press.shots[n].mv;
            out.rated = self.rated.len();
            row = self.stats(mv);
        }
        self.trace_held();
        self.gaining = false;
        let gives = if casts { press.gives } else { [0.0; BANKS] };
        let was = self.trace.is_some().then(|| (0..self.team()).map(|who| self.bars(who)).collect::<Vec<_>>());
        self.bank_part(&gives, shot.map(|n| &press.shots[n].gives), &row);
        self.trace_shared(was);
        for pool in &mut self.pools {
            pool.close_hit();
        }
        let mut ends = std::mem::take(&mut self.scratch.ends);
        if part == Part::Whole {
            self.collect_all(phase::END, &mut ends);
        }
        if mv > 0.0 {
            let mut hooks = std::mem::take(&mut self.scratch.hooks);
            self.collect_all(phase::DEALT, &mut hooks);
            self.run_own(phase::DEALT);
            self.run_hooks(phase::DEALT, &mut hooks);
            self.scratch.hooks = hooks;
        }
        if part == Part::Whole {
            self.run_own(phase::END);
            self.run_hooks(phase::END, &mut ends);
        }
        self.scratch.ends = ends;
        self.plays_to = self.plays_to.max(start + out.frames);
        let hit = shot.map(|_| dealt(press.action.scaling, mv, &row));
        out.avg = hit.as_ref().map_or(0.0, Dealt::average);
        self.trace_close(motion_value(mv, &row), hit, &row);
        if self.log.is_some() {
            self.note(start, &out, motion_value(mv, &row), wait);
        }
        if casts && self.casting(Cast::Outro) {
            self.active = self.next_out();
        }
        out
    }
    pub(super) fn close_press(&mut self) {
        self.word = 0;
        self.bullet = None;
        self.begin(Part::End);
        let mut hooks = std::mem::take(&mut self.scratch.hooks);
        self.collect_all(phase::END, &mut hooks);
        self.run_own(phase::END);
        self.run_hooks(phase::END, &mut hooks);
        self.scratch.hooks = hooks;
    }

    fn note(&mut self, start: i32, out: &Outcome, mv: f64, wait: Option<Wait>) {
        let part = match self.part {
            Part::Whole => "whole".into(),
            Part::Hit(n) => format!("hit{n}"),
            _ => "cast".to_string(),
        };
        let name = wait.map_or(self.press.name.clone(), |w| format!("Wait {} {}", w.why, w.frames));
        let short = |n: f64| (n * 1e6).round() / 1e6 + 0.0;
        let m = self.me();
        let bars =
            [m.energy, m.concerto, m.forte[0], m.forte[1], m.forte[2], self.offtune, self.stamina.at(self.clock.game)]
                .map(|n| short(n).to_string());
        let line = format!(
            "{start} {} {} | {name} | {part} | {} {} | {} | {} {}",
            out.at,
            m.resonator.name,
            short(out.avg),
            short(mv),
            bars.join(" "),
            self.pools[self.who].held().len(),
            self.pools[self.team()].held().len(),
        );
        self.log.as_mut().unwrap().push(line);
    }
}
