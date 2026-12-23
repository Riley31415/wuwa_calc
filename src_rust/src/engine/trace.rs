use super::action::{NEVER, Timing};
use super::damage::Dealt;
use super::fight::{Fight, Part, Wait};
use super::frames::BANKS;
use super::gear::{G, GAIN, Gain, Shows, phase};
use super::pool::Held;
use super::stats::*;
use super::steps::{By, Step};

// Energy, Concerto, the three Forte bars and Offtune.
pub type Bars = [f64; BANKS];

#[derive(Clone)]
pub struct Source {
    pub name: String,
    pub owner: Option<usize>,
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum When {
    Cast,
    Hit,
    // Outside any press of theirs, or their share of what another's hit gave.
    Between,
    Shared,
}
#[derive(Clone)]
pub struct Moved {
    pub by: Source,
    pub when: When,
    pub at: i32,
    pub gain: Gain,
}
pub struct Paid {
    pub by: Source,
    pub line: StatLine,
}
#[derive(Clone)]
pub struct Shown {
    pub by: Source,
    pub left: i32,
    // Game frames to its next tick.
    pub tick: Option<i32>,
}
// What its member, the team and the enemy hold, but for what they wear.
pub type Rosters = [Vec<Shown>; 3];

// A press's cast or one of its hits.
pub struct Moment {
    pub row: usize,
    pub part: Part,
    pub real: i32,
    pub game: i32,
    pub before: Bars,
    pub after: Bars,
    pub moved: Vec<Moved>,
    pub paid: Vec<Paid>,
    pub stats: Row,
    pub mv: f64,
    pub dealt: Option<Dealt>,
    pub held: Rosters,
    pub put_up: Vec<G>,
    // What of the bars is left to show on the next press they make.
    behind: Bars,
}
// What `Played` leaves out of a press.
pub struct Pressed {
    // What asked for it, and the gear that is.
    pub by: Option<(Source, G)>,
    pub wait: Option<Wait>,
    pub triggered: bool,
    pub opens: bool,
    pub active: bool,
    pub game: i32,
    pub frames: i32,
    pub cut: Option<Cut>,
    pub held: Option<Rosters>,
}
#[derive(Clone, Copy)]
pub struct Cut {
    pub at: i32,
    // From the input to the next press coming out.
    pub delay: i32,
    pub into: Option<Input>,
    // As the rotation has it.
    pub timing: Option<Timing>,
}

// What wears it, and its lines.
pub type Worn = (String, Vec<StatLine>);

// Everything a fight did, for whoever shows it: nothing in the fight reads it.
#[derive(Default)]
pub struct Trace {
    // Each member's stats that nothing in a fight changes, by where they come from.
    pub worn: Vec<Vec<Worn>>,
    pub presses: Vec<Pressed>,
    pub moments: Vec<Moment>,
    equipped: Vec<(usize, G)>,
    between: Vec<Vec<Moved>>,
    now: Option<Moment>,
    // The last written press, until the next one takes its place.
    ending: Option<usize>,
    pools: Vec<(i32, Rosters)>,
}
impl Trace {
    pub fn new(worn: Vec<Vec<Worn>>) -> Trace {
        Trace { between: worn.iter().map(|_| Vec::new()).collect(), worn, ..Trace::default() }
    }
}

fn plus(a: Bars, b: Bars, times: f64) -> Bars {
    std::array::from_fn(|k| a[k] + b[k] * times)
}
fn gain_of(bars: Bars) -> Gain {
    let [energy, concerto, a, b, c, direct_offtune] = bars;
    Gain { energy, concerto, forte: [a, b, c], direct_offtune, ..GAIN }
}
fn bars_of(gain: &Gain) -> Bars {
    let [a, b, c] = gain.forte;
    [gain.energy, gain.concerto, a, b, c, 0.0]
}

impl Fight {
    fn called(&self, gear: G, stacks: i32) -> String {
        match gear.shows {
            Shows::By(text) => text(self, stacks),
            Shows::Count if !gear.name.is_empty() && (gear.max_stacks > 1 || stacks > 1) => {
                format!("{} x{stacks}", gear.name)
            }
            Shows::Bits(most) => format!("{} x{}", gear.name, stacks.count_ones().min(most)),
            Shows::Slots(letters, n) => {
                let slot = |k: i32| letters.as_bytes()[(stacks >> (2 * k) & 3) as usize] as char;
                format!("{} [{}]", gear.name, (0..n).map(slot).collect::<String>())
            }
            _ => gear.name.into(),
        }
    }
    // None where it is the enemy's.
    fn owner(&self, gear: G) -> Option<usize> {
        Some(self.source_of(gear).unwrap_or(self.who)).filter(|&who| who < self.team())
    }
    pub(super) fn bars(&self, who: usize) -> Bars {
        let m = &self.members[who];
        let [a, b, c] = m.forte;
        [m.energy, m.concerto, a, b, c, self.offtune]
    }
    // The gear running, or the press where it is one of its own hooks.
    fn source(&self) -> Source {
        let own = self.rows.iter().rev().map(|row| row.press).chain([self.press]);
        let own = own.into_iter().find(|p| std::ptr::eq(&p.action.gear, self.gear));
        let name = own.map_or_else(|| self.called(self.gear, self.stacks), |p| p.name.clone());
        Source { name, owner: self.owner(self.gear) }
    }
    fn rosters(&self, who: usize) -> Rosters {
        let trace = self.trace.as_ref().unwrap();
        [who, self.team(), self.enemy()].map(|on| {
            let worn = |g: G| trace.equipped.iter().any(|(by, w)| *by == on && std::ptr::eq(*w, g));
            let left = |h: &Held| if h.expires < NEVER { h.expires - self.clock.game } else { 0 };
            let held = self.pools[on].held().iter().filter(|h| !h.gear.name.is_empty() && !worn(h.gear));
            let by = |h: &Held| Source { name: self.called(h.gear, h.stacks), owner: self.owner(h.gear) };
            held.map(|h| Shown { by: by(h), left: left(h), tick: self.next_tick(h) }).collect()
        })
    }

    pub(super) fn trace_worn(&mut self, on: usize, gear: G) {
        if let Some(t) = &mut self.trace {
            t.equipped.push((on, gear));
        }
    }
    pub(super) fn trace_press(&mut self, wait: Option<Wait>, step: &Step, opens: bool) {
        if self.trace.is_none() {
            return;
        }
        let own = |gear: G| self.rows.iter().any(|row| std::ptr::eq(&row.press.action.gear, gear));
        let by = step.gear.filter(|gear| !gear.name.is_empty() || own(gear)).map(|gear| {
            let was = std::mem::replace(&mut self.gear, gear);
            let mut source = self.source();
            if !gear.name.is_empty() {
                source.name = gear.name.into();
            }
            self.gear = was;
            (source, gear)
        });
        let triggered = self.triggered || step.by != By::Rotation;
        let (active, game) = (self.is_active(), self.clock.game);
        let press = Pressed { by, wait, triggered, opens, active, game, frames: 0, cut: None, held: None };
        self.trace.as_mut().unwrap().presses.push(press);
    }
    // `written`: a press of the rotation's, with how it is cut there.
    pub(super) fn trace_length(&mut self, row: usize, frames: i32, written: Option<Option<Timing>>) {
        if self.trace.is_none() {
            return;
        }
        let next = self.next_written(self.view(self.who)).map(|(p, _)| p.input);
        let cut = written.map(|timing| Cut { at: frames, delay: 0, into: next, timing });
        let press = &mut self.trace.as_mut().unwrap().presses[row];
        (press.frames, press.cut) = (frames, cut);
    }
    pub(super) fn trace_cut(&mut self, row: usize, at: i32, delay: i32, into: Input) {
        if let Some(t) = &mut self.trace {
            let press = &mut t.presses[row];
            press.frames = at;
            press.cut = press.cut.map(|cut| Cut { at, delay, into: Some(into), ..cut });
        }
    }

    pub(super) fn trace_open(&mut self, part: Part) {
        let (who, bars) = (self.who, self.bars(self.who));
        let own = !self.triggered || self.press.cast == Cast::Outro;
        let casts = !matches!(part, Part::Hit(_)) && self.press.cast != Cast::TuneBreak;
        let (row, real, game, word) = (self.row, self.clock.real, self.clock.game, self.word);
        let Some(t) = &mut self.trace else { return };
        let lag = t.between[who].iter().fold([0.0; BANKS], |all, m| plus(all, bars_of(&m.gain), 1.0));
        let carries = own && casts;
        t.now = Some(Moment {
            row,
            part,
            real,
            game,
            before: plus(bars, lag, -1.0),
            after: bars,
            moved: if carries { std::mem::take(&mut t.between[who]) } else { Vec::new() },
            paid: Vec::new(),
            stats: Row::new(word),
            mv: 0.0,
            dealt: None,
            held: Rosters::default(),
            put_up: Vec::new(),
            behind: if carries { [0.0; BANKS] } else { lag },
        });
    }
    pub(super) fn trace_held(&mut self) {
        if self.trace.is_none() {
            return;
        }
        let (held, put_up) = (self.rosters(self.who), self.put_up().collect());
        let now = self.trace.as_mut().unwrap().now.as_mut().unwrap();
        (now.held, now.put_up) = (held, put_up);
    }
    // Every line the hit is paid, by who pays it.
    pub(super) fn trace_paid(&mut self, hooks: &[Held]) {
        if self.trace.is_none() {
            return;
        }
        let who = self.who;
        let mut row = Row { log: Some(Vec::new()), ..Row::new(self.word) };
        let mut paid = Vec::new();
        let take = |f: &Fight, paid: &mut Vec<Paid>, row: &mut Row, by: Source| {
            paid.extend(row.log.as_mut().unwrap().drain(..).map(|(credit, line)| {
                let credited = credit.map(|gear| Source { name: gear.name.into(), owner: f.owner(gear) });
                Paid { by: credited.unwrap_or_else(|| by.clone()), line }
            }));
        };
        for (name, lines) in &self.trace.as_ref().unwrap().worn[who] {
            row.pay(lines, 1.0);
            take(self, &mut paid, &mut row, Source { name: name.clone(), owner: Some(who) });
        }
        let constant = [who, self.team(), self.enemy()].into_iter().flat_map(|on| self.pools[on].held().to_vec());
        let own = Held {
            gear: &self.press.action.gear,
            stacks: 1,
            phases: u32::MAX,
            expires: NEVER,
            progress: 0.0,
            ticks: 0,
            nth: 0,
        };
        let constant: Vec<Held> = constant.collect();
        let all: Vec<Held> = std::iter::once(own).chain(hooks.iter().copied()).collect();
        for (at, held) in
            [(phase::CONSTANT, &constant), (phase::APPLY, &all), (phase::CONVERT, &all), (phase::CONVERT_LATE, &all)]
        {
            for h in held.iter().filter(|h| h.phases & at != 0) {
                (self.gear, self.stacks) = (h.gear, h.stacks);
                h.gear.pay(self, at, &mut row);
                take(self, &mut paid, &mut row, self.source());
            }
        }
        self.trace.as_mut().unwrap().now.as_mut().unwrap().paid = paid;
    }
    pub(super) fn trace_gain(&mut self, gain: &Gain) {
        if self.trace.is_none() {
            return;
        }
        let when = if self.in_hit || !self.gaining { When::Hit } else { When::Cast };
        let moved = Moved { by: self.source(), when, at: self.tick_at.unwrap_or(self.clock.real), gain: *gain };
        self.note_moved(self.who, moved);
    }
    fn note_moved(&mut self, who: usize, moved: Moved) {
        let own = |now: &&mut Moment| self.rows[now.row].who == who;
        let t = self.trace.as_mut().unwrap();
        match t.now.as_mut().filter(own) {
            Some(now) => now.moved.push(moved),
            None => t.between[who].push(Moved { when: When::Between, ..moved }),
        }
    }
    pub(super) fn traced_bars(&self) -> Option<Bars> {
        self.trace.is_some().then(|| self.bars(self.who))
    }
    // All that changed since, given by itself.
    pub(super) fn trace_loose(&mut self, was: Option<Bars>) {
        let Some(was) = was else { return };
        let moved = plus(self.bars(self.who), was, -1.0);
        if moved.iter().any(|&n| n != 0.0) {
            self.trace_gain(&gain_of(moved));
        }
    }
    pub(super) fn trace_shared(&mut self, was: Option<Vec<Bars>>) {
        let Some(was) = was else { return };
        let by = Source { name: self.press.name.clone(), owner: Some(self.who) };
        for (who, was) in was.iter().enumerate().filter(|(who, _)| *who != self.who) {
            let energy = self.members[who].energy - was[0];
            if energy != 0.0 {
                let gain = Gain { energy, ..GAIN };
                let moved = Moved { by: by.clone(), when: When::Shared, at: self.clock.real, gain };
                self.trace.as_mut().unwrap().between[who].push(moved);
            }
        }
    }
    pub(super) fn trace_close(&mut self, mv: f64, dealt: Option<Dealt>, stats: &Row) {
        let bars = self.bars(self.who);
        let Some(t) = &mut self.trace else { return };
        let mut now = t.now.take().unwrap();
        now.after = plus(bars, now.behind, -1.0);
        (now.mv, now.dealt, now.stats) = (mv, dealt, stats.clone());
        t.moments.push(now);
    }

    pub(super) fn trace_pools(&mut self) {
        let Some(row) = self.trace.as_ref().and_then(|t| t.ending) else { return };
        let held = self.rosters(self.rows[row].who);
        self.trace.as_mut().unwrap().pools.push((self.clock.real, held));
    }
    // The last written press shows what was held as it ended: the clock may be past that already.
    pub(super) fn trace_end(&mut self, at: i32) {
        let Some(row) = self.trace.as_mut().and_then(|t| t.ending.take()) else { return };
        let mut held = self.rosters(self.rows[row].who);
        let t = self.trace.as_mut().unwrap();
        if at < self.clock.real
            && let Some((from, then)) = std::mem::take(&mut t.pools).into_iter().rfind(|(from, _)| *from <= at)
        {
            let gone = self.clock.game_of(at) - self.clock.game_of(from);
            held = then.map(|pool| {
                let still = pool.into_iter().filter(|h| h.left == 0 || h.left >= gone);
                still.map(|h| Shown { left: if h.left == 0 { 0 } else { h.left - gone }, ..h }).collect()
            });
        }
        t.pools.clear();
        t.presses[row].held = Some(held);
    }
    pub(super) fn trace_ending(&mut self, row: usize) {
        if let Some(t) = &mut self.trace {
            t.ending = Some(row);
            t.pools.clear();
        }
    }
}
