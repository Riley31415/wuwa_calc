use super::action::{Press, Shot, split_stop};
use super::effect::{BUFF, Convert, Duration, Effect, Held, NOTHING, phase};
use super::facts::Facts;
use super::fight::{Due, Fight, Member, Part, Wait};
use super::frames::Kind;
use super::gauges::{Bars, bank};
use super::layers::{FIGHT, Payer};
use super::rotation::WAIT;
use super::rules;
use super::stats::*;
use std::ops::Range;

// What everybody's cast gives by itself, and how long before it does again.
static INTRO_PAID: Effect = Effect { duration: Duration::Frames(90), ..BUFF };
static LIBERATION_PAID: Effect = Effect { duration: Duration::Frames(300), ..BUFF };
static DODGE_PAID: Effect = Effect { duration: Duration::Frames(18), ..BUFF };

#[derive(Clone, Copy, Default)]
pub struct Outcome {
    // On the game clock.
    pub at: i32,
    pub frames: i32,
}

#[derive(Clone)]
pub struct AsOf<T> {
    word: u32,
    changes: [u32; 3],
    of: T,
}
impl<T> AsOf<T> {
    fn find(all: &[AsOf<T>], word: u32, changes: [u32; 3]) -> Option<&T> {
        all.iter().find(|known| known.word == word).filter(|known| known.changes == changes).map(|known| &known.of)
    }
    fn note(all: &mut Vec<AsOf<T>>, word: u32, changes: [u32; 3], of: T) {
        let new = AsOf { word, changes, of };
        match all.iter_mut().find(|known| known.word == word) {
            Some(known) => *known = new,
            None => all.push(new),
        }
    }
}
#[derive(Clone)]
pub struct Steady {
    row: Row,
    beside: Vec<Payer>,
}

impl Fight {
    // Puts what is held that runs in these phases on top of `hooks`: `run_from` there runs it.
    #[inline(always)]
    pub(super) fn collect(&mut self, on: &[usize], phases: u32) -> usize {
        let from = self.hooks.len();
        let layers = &self.layers;
        for pool in on.iter().map(|&on| &self.pools[on]).filter(|pool| pool.phases() & phases != 0) {
            if pool.phases() & phase::BY_WHO != 0 {
                pool.collect_for(self.who, phases, layers, &mut self.hooks);
                continue;
            }
            self.hooks.extend(pool.held().iter().filter(|h| h.phases & phases != 0 && !layers.is_out(h.layer)));
        }
        from
    }
    pub(super) fn reached(&self) -> [usize; 3] {
        [self.who, self.team(), self.enemy()]
    }
    pub(super) fn take_up(&mut self, h: &Held) {
        (self.effect, self.stacks, self.layer) = (h.effect, h.stacks, h.layer);
    }
    fn run_from(&mut self, from: usize, at: u32) {
        for i in from..self.hooks.len() {
            let h = self.hooks[i];
            self.take_up(&h);
            self.run_held(&h, at);
        }
        self.hooks.truncate(from);
        (self.effect, self.layer) = (&NOTHING, FIGHT);
    }
    fn run_held(&mut self, h: &Held, at: u32) {
        if h.phases & phase::ASLEEP != 0 { h.effect.end(self, at) } else { h.effect.run(self, at) }
    }
    // The press's own, then what was held before those ran.
    fn run_phase(&mut self, at: u32) {
        let from = self.collect(&self.reached(), at);
        self.run_own(at);
        self.run_from(from, at);
    }
    // The same on a hit, without the pools that have nothing for its damage row.
    fn run_hit(&mut self) {
        let damage = self.hit().map_or(0, |hit| hit.damage);
        let (mut on, mut most) = ([0; 3], 0);
        for pool in self.reached() {
            if self.pools[pool].answers(damage) {
                (on[most], most) = (pool, most + 1);
            }
        }
        let from = self.collect(&on[..most], phase::HIT);
        self.run_own(phase::HIT);
        self.run_from(from, phase::HIT);
    }
    // Everybody's, on or off field: a member's own as themselves, the team's and the enemy's as whoever acts.
    fn run_everywhere(&mut self, at: u32) {
        self.run_own(at);
        let acting = self.who;
        // A member's as the hooks before it leave them: one put up meanwhile runs too.
        for who in 0..self.team() {
            self.who = who;
            let mut last = (0, 0);
            while let Some((h, past)) = self.pools[who].next_in(last, at) {
                last = (h.nth, past);
                if !self.layers.is_out(h.layer) {
                    self.take_up(&h);
                    self.run_held(&h, at);
                }
            }
        }
        (self.who, self.layer) = (acting, FIGHT);
        let from = self.collect(&[self.team(), self.enemy()], at);
        self.run_from(from, at);
    }
    fn run_own(&mut self, at: u32) {
        let own = self.press.effect;
        (self.effect, self.stacks) = (own, 1);
        if self.press.phases & at != 0 {
            own.run(self, at);
        }
        if let Some(shot) = self.hit() {
            self.run_shot(shot, at);
        }
    }
    fn run_shot(&mut self, shot: &'static Shot, at: u32) {
        let (hook, changes) = match at {
            phase::HIT => (shot.on_hit, shot.at_hit),
            phase::EVERY_HIT => (shot.every_hit, &[][..]),
            _ => return,
        };
        if let Some(hook) = hook {
            hook(self);
        }
        self.change(changes);
    }

    fn pay_cast(&mut self) {
        let (paid, concerto) = match self.press.cast {
            Cast::Intro => (&INTRO_PAID, 1000.0),
            Cast::Liberation if !self.me().moves.liberation_pays => (&LIBERATION_PAID, 2000.0),
            Cast::PerfectDodge => (&DODGE_PAID, 1000.0),
            _ => return,
        };
        if !self.is_held(paid) {
            self.effect = self.press.effect;
            self.gain(&[(Kind::Concerto, concerto)]);
            self.effect = &NOTHING;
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
        self.run_everywhere(phase::EVERY_CAST);
        self.pay_cast();
        self.run_phase(phase::CAST);
        if !self.hits_as_cast() {
            self.see_given();
        }
    }
    fn see_given(&mut self) {
        if self.has_counts() {
            self.run_everywhere(phase::GIVEN);
            self.run_phase(phase::INFLICT);
        }
    }
    // What gives something with no hit or cast of its own there: a moment as theirs, of no press.
    pub(super) fn give_apart(&mut self, who: usize, give: impl FnOnce(&mut Fight)) {
        self.next_moment();
        give(self);
        if !self.has_counts() {
            return;
        }
        let was = (self.press, self.bullet, self.active, self.cast_at);
        (self.press, self.bullet, self.cast_at) = (WAIT.press(), None, self.clock.real);
        (self.who, self.active) = (who, who);
        self.see_given();
        (self.press, self.bullet, self.active, self.cast_at) = was;
    }
    // A frame that moves a bar runs what the kit has written on it alone.
    fn bar_side(&mut self, shot: &'static Shot) {
        self.in_hit = true;
        (self.effect, self.stacks) = (self.press.effect, 1);
        self.run_shot(shot, phase::HIT);
        self.run_shot(shot, phase::EVERY_HIT);
        self.see_given();
        self.in_hit = false;
    }
    fn hit_side(&mut self) {
        self.in_hit = true;
        self.run_hit();
        self.run_everywhere(phase::EVERY_HIT);
        self.run_phase(phase::INFLICT);
        self.in_hit = false;
    }
    fn retype(&mut self) {
        let from = self.collect(&self.reached(), phase::TYPE);
        for i in from..self.hooks.len() {
            self.layer = self.hooks[i].layer;
            if let Some((when, tag)) = &self.hooks[i].effect.retypes
                && when.met(self)
                && !self.is_beside()
            {
                self.word = tag.over(self.word);
            }
        }
        self.hooks.truncate(from);
        self.layer = FIGHT;
    }
    // What its effects pay the running hit, what turns one stat into another left for when it has them all.
    fn stats(&mut self, row: &mut Row) {
        self.converts.clear();
        let pays = if self.trace.is_some() {
            self.constants(row);
            phase::STEADY | phase::APPLY
        } else {
            self.steady(row);
            phase::APPLY
        };
        if self.trace.is_some() {
            self.trace_worn_lines(row);
        }
        let from = self.hooks.len();
        let own = phase::APPLY | self.press.phases & phase::CONVERT;
        self.hooks.push(Held { phases: own, ..Held::new(self.press.effect, 1) });
        self.collect(&self.reached(), pays | phase::CONVERT);
        let mut found = 0;
        for i in from..self.hooks.len() {
            let h = self.hooks[i];
            found |= h.phases;
            if h.phases & pays == 0 {
                continue;
            }
            self.take_up(&h);
            if h.layer == FIGHT {
                self.pay_fight(row);
                self.trace_lines(row, None);
            } else {
                self.pay_beside();
            }
        }
        let mut shown = self.trace.is_some().then(|| row.shown_with(&self.me().echoes));
        let is_told = |h: &Held| h.effect.converts.is_empty() || h.phases & phase::CONVERT != 0;
        debug_assert!(self.hooks[from..].iter().all(is_told), "a convert no phase tells of");
        let lates: &[bool] = if found & phase::CONVERT != 0 { &[false, true] } else { &[] };
        for &late in lates {
            for i in from..self.hooks.len() {
                if self.hooks[i].phases & phase::CONVERT == 0 {
                    continue;
                }
                let h = self.hooks[i];
                self.take_up(&h);
                for convert in h.effect.converts.iter().filter(|c| c.late == late) {
                    let stacks =
                        if h.layer == FIGHT { self.converts_fight(convert) } else { self.convert_stacks(convert) };
                    if stacks == 0.0 {
                        continue;
                    }
                    if let Some(shown) = &mut shown {
                        convert.pay(stacks, shown);
                        self.trace_lines(shown, convert.by);
                    }
                    if h.layer == FIGHT {
                        self.converts.push((convert, stacks));
                    } else {
                        self.convert_beside(convert, stacks);
                    }
                }
            }
        }
        self.hooks.truncate(from);
        (self.effect, self.layer) = (&NOTHING, FIGHT);
    }
    // How many times over it pays the running hit.
    pub(super) fn convert_stacks(&self, convert: &Convert) -> f64 {
        if !convert.when.met(self) {
            return 0.0;
        }
        let held = |effect| self.reached().iter().map(|&on| self.stacks_on(on, effect)).sum::<i32>();
        convert.each.map_or(1.0, |effect| held(effect) as f64)
    }
    fn steady(&mut self, row: &mut Row) {
        let (who, word, changes) = (self.who, self.word, self.reached().map(|on| self.pools[on].steady_as_of()));
        if let Some(known) = AsOf::find(&self.members[who].steady, word, changes) {
            self.layers.pay(&known.beside);
            (row.of, row.word) = (known.row.of, word);
            return;
        }
        self.constants(row);
        let from = self.collect(&self.reached(), phase::STEADY);
        for i in from..self.hooks.len() {
            let h = self.hooks[i];
            self.take_up(&h);
            if h.layer == FIGHT { h.effect.pay(self, row) } else { self.pay_beside() }
        }
        self.hooks.truncate(from);
        self.layer = FIGHT;
        self.layers.note_paying();
        let new = Steady { row: row.clone(), beside: self.layers.paid.clone() };
        AsOf::note(&mut self.members[who].steady, word, changes, new);
    }
    fn constants(&mut self, row: &mut Row) {
        let (who, word, changes) = (self.who, self.word, self.reached().map(|on| self.pools[on].constant_as_of()));
        if let Some(known) = AsOf::find(&self.members[who].constants, word, changes) {
            (row.of, row.word) = (known.of, word);
            return;
        }
        *row = Row::paid(word, &self.me().stats);
        for h in self.worn() {
            row.pay(h.effect.stats, 1.0);
        }
        AsOf::note(&mut self.members[who].constants, word, changes, row.clone());
    }
    // What pays every hit the same, whoever put it on.
    pub(super) fn worn(&self) -> impl Iterator<Item = &Held> {
        let held = self.reached().into_iter().flat_map(|on| self.pools[on].held());
        held.filter(|h| h.phases & phase::CONSTANT != 0)
    }

    fn bank_part(&mut self, casts: bool, shot: Option<usize>, row: &Row) {
        let (press, who) = (self.press, self.who);
        let hit = shot.map_or(Bars::NONE, |n| press.shots[n].gives);
        let own = if casts { press.gives } else { Bars::NONE };
        let mut moved = own + hit + self.gained;
        let raw = hit[Kind::Energy];
        let energy = if raw > 0.0 { raw * (1.0 + row.pct(Stat::HitEnergyMult)) } else { raw };
        if casts && press.empties.contains(&Kind::Concerto) {
            self.empty_beside();
        }
        if casts {
            press.empties.iter().for_each(|&bar| self.set_bar(bar, 0.0));
        }
        for &(bar, most) in shot.iter().flat_map(|&n| &press.shots[n].empties) {
            self.set_bar(bar, most);
        }
        let m = &self.members[who];
        let concerto = m.bars[Kind::Concerto];
        let flat = own[Kind::Energy] + self.gained[Kind::Energy];
        let extra = row.get(Stat::ER) - m.worn_er;
        let (scaled, rest) = if energy > 0.0 { (energy, energy * extra / 100.0) } else { (0.0, energy) };
        moved[Kind::Energy] = scaled * m.er / 100.0 + rest + flat;
        self.bank(&moved);
        let m = &mut self.members[who];
        let window = m.regen.closed();
        let spends = m.regen.bank(scaled, rest + flat);
        self.trace_energy(who, scaled, flat, spends);
        self.bank_beside(concerto, moved[Kind::Concerto]);
        self.fill_beside(window, rest + flat, energy);
        if energy > 0.0 {
            for (_, m) in self.members.iter_mut().enumerate().filter(|(i, _)| *i != who) {
                let now = bank(m.bars[Kind::Energy], energy / 2.0 * m.er / 100.0, m.caps[Kind::Energy]);
                m.bars.change(&mut self.changed, Facts::NONE)[Kind::Energy] = now;
                m.regen.bank(energy / 2.0, 0.0);
            }
            self.trace_energy_shared(who, energy / 2.0);
        }
        let mut built = moved[Kind::Offtune];
        if built > 0.0 {
            let steered = self.converts.iter().any(|(convert, _)| convert.to.0.steers());
            let turned = steered.then(|| Paid { row: row.clone(), converts: self.converts.clone() }.turned());
            let row = turned.as_ref().unwrap_or(row);
            built *= (1.0 + row.pct(Stat::OfftuneMult)) * row.pct(Stat::OfftuneBuildup);
        }
        self.fill_offtune(built + moved[Kind::DirectOfftune]);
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
            let from = self.press_frame(start, press.timestop.0);
            let frames = self.press_frame(start, press.timestop.0 + a + b) - from;
            self.clock.stop(self.active, from, frames, &mut self.changed);
            if self.wait_until > self.clock.game && start < self.plays_to {
                self.plays_to = self.plays_to.max(self.clock.real_of(self.wait_until));
            }
        }
        let (a, b) = split_stop(press.motion_stop, own, own + past);
        if a + b > 0 {
            let (who, from) = (self.active, self.press_frame(start, press.motion_stop.0));
            self.change_motion(|clock| clock.stop_motion(who, from, a + b));
        }
    }

    // Where a frame of a press just cast comes on the clock.
    #[inline(always)]
    fn press_frame(&self, start: i32, frame: i32) -> i32 {
        if !rules::HELD_SWAP_IN || self.triggered {
            return start + frame;
        }
        self.held_to(self.active, self.members[self.active].since, start + frame)
    }

    fn begin(&mut self, part: Part) {
        self.who = self.active;
        self.part = part;
        self.effect = &NOTHING;
        self.stacks = 1;
        self.dropped = Cast::None;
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
        self.bullet = shot.filter(|&n| !press.shots[n].is_bar);
        self.word = self.hit().map_or(0, |hit| hit.word);
        self.waited = wait.map_or(0, |w| w.frames);
        self.begin(part);
        if self.trace.is_some() {
            self.trace_open(part);
        }
        let mut out = Outcome { at: self.clock.game, ..Outcome::default() };
        (self.gained, self.gaining) = (Bars::NONE, true);
        if casts {
            self.cast_side();
            self.length(held, wait, &mut out);
        }
        self.layers.start_paying();
        let mut row = Row::new(self.word);
        let mv = self.hit().map_or(0.0, |hit| hit.mv);
        if self.bullet.is_some() {
            if mv > 0.0 {
                self.retype();
            }
            self.stats(&mut row);
        }
        let beside = self.layers.land();
        if self.trace.is_some() {
            self.trace_held();
        }
        if self.bullet.is_some() {
            // What its own hooks change comes too late for it.
            self.hit_side();
        } else if let Some(n) = shot {
            self.bar_side(&press.shots[n]);
        }
        self.gaining = false;
        let was = self.trace.is_some().then(|| (0..self.team()).map(|who| self.bars(who)).collect::<Vec<_>>());
        self.bank_part(casts, shot, &row);
        self.trace_shared(was);
        let ends = self.collect(&self.reached(), if part == Part::Whole { phase::END } else { 0 });
        if mv > 0.0 {
            self.run_phase(phase::DEALT);
        }
        if part == Part::Whole {
            self.run_own(phase::END);
            self.run_from(ends, phase::END);
        }
        self.plays_to = self.plays_to.max(start + out.frames);
        let scaling = self.scaling();
        if self.trace.is_some() || self.log.is_some() {
            self.show(start, out.at, mv, &row, wait);
        }
        if scaling != Scaling::None && motion_value(mv, &row) != 0.0 {
            let paid = self.keep(&row);
            let alike = self.alike_to(scaling, paid, beside);
            self.hits.push(Landed { at: out.at, row: self.row, mv, alike });
        } else if scaling != Scaling::None {
            self.meet_makers(beside);
        }
        if casts && self.casting(Cast::Outro) {
            self.active = self.next;
        }
        out
    }
    pub(super) fn close_press(&mut self) {
        self.word = 0;
        self.bullet = None;
        self.begin(Part::End);
        self.run_phase(phase::END);
    }

    fn keep(&mut self, row: &Row) -> usize {
        let (converts, Member { paid, marks, .. }) = (&self.converts, &mut self.members[self.who]);
        let mark = row.mark();
        let same = |own: &Paid| own.row.is_same(row) && same_converts(&own.converts, converts);
        let known = marks.iter().enumerate().rev().find(|&(at, known)| known.0 == mark && same(&paid[at]));
        if let Some((at, _)) = known {
            return at;
        }
        paid.push(Paid { row: row.clone(), converts: converts.clone() });
        marks.push((mark, None));
        paid.len() - 1
    }
    // Which of those told already it is, or where it is now told.
    fn alike_to(&mut self, scaling: Scaling, paid: usize, beside: Range<usize>) -> usize {
        let (all, hits, who) = (&mut self.alike, &mut self.layers.hits, self.who);
        let last = &mut self.members[who].marks[paid].1;
        let mut at = *last;
        while let Some(known) = at {
            let one = &all[known];
            if one.scaling == scaling && hits[one.beside.clone()] == hits[beside.clone()] {
                hits.truncate(beside.start);
                return known;
            }
            at = one.before;
        }
        all.push(Alike { who, scaling, paid, before: *last, beside });
        *last = Some(all.len() - 1);
        all.len() - 1
    }
    #[cold]
    #[inline(never)]
    fn show(&mut self, start: i32, at: i32, mv: f64, row: &Row, wait: Option<Wait>) {
        let hits = self.bullet.is_some();
        let paid = Paid { row: row.clone(), converts: if hits { self.converts.clone() } else { Converts::new() } };
        let echoes = Row::paid(row.word, if hits { &self.me().echoes } else { &[] });
        let row = paid.on(&paid.turned(), &echoes);
        let (dealt, mv) = (dealt(self.scaling(), mv, &row), motion_value(mv, &row));
        if self.log.is_some() {
            self.note(start, at, dealt.average(), mv, wait);
        }
        self.trace_close(mv, self.bullet.map(|_| dealt), row);
    }
    fn note(&mut self, start: i32, at: i32, avg: f64, mv: f64, wait: Option<Wait>) {
        let part = match self.part {
            Part::Whole => "whole".into(),
            Part::Hit(n) => format!("hit{n}"),
            _ => "cast".to_string(),
        };
        let is_open = self.awaited.is_some_and(|a| a.row == Some(self.row));
        let name = match wait {
            Some(w) if is_open => format!("Wait {}", w.why),
            Some(w) => format!("Wait {} {}", w.why, w.frames),
            None => self.press.name.clone(),
        };
        let short = |n: f64| (n * 1e6).round() / 1e6 + 0.0;
        let m = self.me();
        let b = m.bars.0;
        let bars = [b[0], b[1], b[2], b[3], b[4], *self.offtune].map(|n| short(n).to_string());
        let line = format!(
            "{start} {} {} | {name} | {part} | {} {} | {} | {} {}",
            at,
            m.resonator.name,
            short(avg),
            short(mv),
            bars.join(" "),
            self.pools[self.who].held().len(),
            self.pools[self.team()].held().len(),
        );
        self.log.as_mut().unwrap().push(line);
    }
}
