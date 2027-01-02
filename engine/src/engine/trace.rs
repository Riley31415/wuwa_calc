use super::action::Timing;
use super::effect::{E, Held, Rows, Shows};
use super::fight::{Fight, Part, Wait};
use super::frames::Kind;
use super::gauges::Bars;
use super::stats::*;
use super::time::Time;
use std::collections::HashMap;
use std::fmt::{Display, Formatter, Result};
use std::rc::Rc;

#[derive(Clone, PartialEq, Eq, Hash)]
pub enum Name {
    Stacked(E, i32),
    Plain(&'static str),
    Worded(Rc<str>),
}
impl Display for Name {
    fn fmt(&self, to: &mut Formatter) -> Result {
        let (effect, stacks) = match self {
            Name::Stacked(effect, stacks) => (effect, *stacks),
            Name::Plain(name) => return to.write_str(name),
            Name::Worded(name) => return to.write_str(name),
        };
        match effect.shows {
            Shows::Count if !effect.name.is_empty() && (effect.max_stacks > 1 || stacks > 1) => {
                write!(to, "{} x{stacks}", effect.name)
            }
            Shows::Bits(most) => write!(to, "{} x{}", effect.name, stacks.count_ones().min(most)),
            Shows::Slots(letters, n) => {
                let slot = |k: i32| letters.as_bytes()[(stacks >> (2 * k) & 3) as usize] as char;
                write!(to, "{} [{}]", effect.name, (0..n).map(slot).collect::<String>())
            }
            _ => to.write_str(effect.name),
        }
    }
}

#[derive(Clone)]
pub struct Source {
    pub name: Name,
    pub owner: Option<usize>,
    pub rows: Rows,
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
    pub gain: Bars,
}
#[derive(Clone)]
pub struct Paid {
    pub by: Source,
    pub line: StatLine,
}
#[derive(Clone)]
pub struct Shown {
    pub by: Source,
    pub left: Time,
    pub tick: Option<Time>,
}
// What its member, the team and the enemy hold, but for what they wear.
pub type Rosters = [Vec<Shown>; 3];

// A press's cast or one of its hits.
#[derive(Clone)]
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
    pub put_up: Vec<E>,
    // What of the bars is left to show on the next press they make.
    behind: Bars,
}
// What `Played` leaves out of a press.
#[derive(Clone)]
pub struct Pressed {
    // What asked for it, and the effect that is.
    pub by: Option<(Source, E)>,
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
    pub into: Input,
    // As the rotation has it.
    pub timing: Timing,
}

// What filled a member's Energy bar for one spend, at 100% ER.
#[derive(Clone, Default)]
pub struct Supplied {
    pub hits: f64,
    pub flat: f64,
    // By the member whose hits gave it.
    pub shared: Vec<f64>,
    pub spent: f64,
}

// What wears it, and its lines.
pub type Worn = (Rc<str>, Vec<StatLine>);

// Everything a fight did, for whoever shows it: nothing in the fight reads it.
#[derive(Clone, Default)]
pub struct Trace {
    // Each member's stats that nothing in a fight changes, by where they come from.
    pub worn: Vec<Vec<Worn>>,
    pub presses: Vec<Pressed>,
    pub moments: Vec<Moment>,
    // Each member's, a spend at a time; the last is still open.
    pub supplied: Vec<Vec<Supplied>>,
    equipped: Vec<(usize, E)>,
    between: Vec<Vec<Moved>>,
    now: Option<Moment>,
    // The last written press, until the next one takes its place.
    ending: Option<usize>,
    pools: Vec<(i32, Rosters)>,
    last_press_with: HashMap<E, &'static str>,
}
impl Trace {
    pub fn new(worn: Vec<Vec<Worn>>) -> Trace {
        let team = worn.len();
        let supplied = vec![vec![Supplied { shared: vec![0.0; team], ..Supplied::default() }]; team];
        Trace { between: vec![Vec::new(); team], supplied, worn, ..Trace::default() }
    }
}

impl Fight {
    fn called(&self, effect: E, stacks: i32) -> Name {
        match effect.shows {
            Shows::By(text) => Name::Worded(text(self, stacks).into()),
            _ => Name::Stacked(effect, stacks),
        }
    }
    // None where it is the enemy's.
    fn owner(&self, effect: E) -> Option<usize> {
        Some(self.source_of(effect).unwrap_or(self.who)).filter(|&who| who < self.team())
    }
    pub(super) fn bars(&self, who: usize) -> Bars {
        let m = &self.members[who];
        let mut bars = *m.bars;
        bars[Kind::Offtune] = *self.offtune;
        bars
    }
    // The effect running, or the press where it is one of its own hooks.
    fn source(&self) -> Source {
        let pressed = self.trace.as_ref().and_then(|t| t.last_press_with.get(self.effect).copied());
        let runs = || std::ptr::eq(self.press.effect, self.effect).then_some(&*self.press.name);
        let name = pressed.or_else(runs).map_or_else(|| self.called(self.effect, self.stacks), Name::Plain);
        Source { name, owner: self.owner(self.effect), rows: self.effect.rows }
    }
    fn rosters(&self, who: usize) -> Rosters {
        let trace = self.trace.as_ref().unwrap();
        [who, self.team(), self.enemy()].map(|on| {
            let worn = |g: E| trace.equipped.iter().any(|(by, w)| *by == on && std::ptr::eq(*w, g));
            let shows = |h: &&Held| !h.effect.name.is_empty() && !worn(h.effect) && h.works(who);
            let held = self.pools[on].held().iter().filter(shows);
            let by = |h: &Held| Source {
                name: self.called(h.effect, h.stacks),
                owner: self.owner(h.effect),
                rows: h.effect.rows,
            };
            held.map(|h| Shown { by: by(h), left: self.left_of(h), tick: self.next_tick(h) }).collect()
        })
    }

    pub(super) fn trace_worn(&mut self, on: usize, effect: E) {
        if let Some(t) = &mut self.trace {
            t.equipped.push((on, effect));
        }
    }
    pub(super) fn trace_press(&mut self, wait: Option<Wait>, by: Option<E>, opens: bool) {
        let Some(trace) = &mut self.trace else { return };
        trace.last_press_with.insert(self.press.effect, &self.press.name);
        let triggered = self.triggered || by.is_some();
        let by = by.filter(|effect| !effect.name.is_empty() || trace.last_press_with.contains_key(effect));
        let by = by.map(|effect| {
            let was = std::mem::replace(&mut self.effect, effect);
            let mut source = self.source();
            if !effect.name.is_empty() {
                source.name = Name::Plain(effect.name);
            }
            self.effect = was;
            (source, effect)
        });
        let (active, game) = (self.is_active(), self.clock.game);
        let press = Pressed { by, wait, triggered, opens, active, game, frames: 0, cut: None, held: None };
        self.trace.as_mut().unwrap().presses.push(press);
    }
    // `written`: a press of the rotation's, with how it is cut there.
    pub(super) fn trace_length(&mut self, row: usize, frames: i32, written: Option<Timing>) {
        if self.trace.is_none() {
            return;
        }
        let next = self.next_written(self.view(self.who)).map_or(Input::None, |(p, _)| p.input);
        let cut = written.map(|timing| Cut { at: frames, delay: 0, into: next, timing });
        let press = &mut self.trace.as_mut().unwrap().presses[row];
        (press.frames, press.cut) = (frames, cut);
    }
    pub(super) fn trace_cut(&mut self, row: usize, at: i32, delay: i32, into: Input) {
        if let Some(t) = &mut self.trace {
            let press = &mut t.presses[row];
            press.frames = at;
            press.cut = press.cut.map(|cut| Cut { at, delay, into, ..cut });
        }
    }

    pub(super) fn trace_waited(&mut self, row: usize, frames: i32) {
        if let Some(t) = &mut self.trace {
            let press = &mut t.presses[row];
            press.frames = frames;
            press.wait = press.wait.map(|wait| Wait { frames, ..wait });
        }
    }

    #[cold]
    #[inline(never)]
    pub(super) fn trace_open(&mut self, part: Part) {
        let (who, bars) = (self.who, self.bars(self.who));
        let own = !self.triggered || self.press.cast == Cast::Outro;
        let casts = !matches!(part, Part::Hit(_)) && self.press.cast != Cast::TuneBreak;
        let (row, real, game, word) = (self.row, self.clock.real, self.clock.game, self.word);
        let Some(t) = &mut self.trace else { return };
        let lag = t.between[who].iter().fold(Bars::NONE, |all, m| all + m.gain);
        let carries = own && casts;
        t.now = Some(Moment {
            row,
            part,
            real,
            game,
            before: bars - lag,
            after: bars,
            moved: if carries { std::mem::take(&mut t.between[who]) } else { Vec::new() },
            paid: Vec::new(),
            stats: Row::new(word),
            mv: 0.0,
            dealt: None,
            held: Rosters::default(),
            put_up: Vec::new(),
            behind: if carries { Bars::NONE } else { lag },
        });
    }
    #[cold]
    #[inline(never)]
    pub(super) fn trace_held(&mut self) {
        let held = self.rosters(self.who);
        self.trace.as_mut().unwrap().now.as_mut().unwrap().held = held;
    }
    // From here on `row` logs what it is paid; what every hit is paid the same comes first.
    #[cold]
    #[inline(never)]
    pub(super) fn trace_worn_lines(&mut self, row: &mut Row) {
        let Some(trace) = &self.trace else { return };
        row.log = Some(Vec::new());
        let mut worn = Row { log: Some(Vec::new()), ..Row::new(self.word) };
        let mut paid = Vec::new();
        for (name, lines) in &trace.worn[self.who] {
            worn.pay(lines, 1.0);
            let by = Source { name: Name::Worded(name.clone()), owner: Some(self.who), rows: &[] };
            paid.extend(
                worn.log.iter_mut().flat_map(|log| log.drain(..)).map(|(_, line)| Paid { by: by.clone(), line }),
            );
        }
        self.trace.as_mut().unwrap().now.as_mut().unwrap().paid = paid;
        for h in self.worn().copied().collect::<Vec<_>>() {
            (self.effect, self.stacks) = (h.effect, h.stacks);
            worn.pay(h.effect.stats, 1.0);
            self.trace_lines(&mut worn, None);
        }
    }
    // What the running effect just paid, `by` another where it says so.
    #[inline]
    pub(super) fn trace_lines(&mut self, row: &mut Row, by: Option<E>) {
        if row.log.is_some() {
            self.trace_logged(row, by);
        }
    }
    #[cold]
    #[inline(never)]
    fn trace_logged(&mut self, row: &mut Row, by: Option<E>) {
        let Some(log) = &mut row.log else { return };
        let own = self.source();
        let paid = log.drain(..).filter(|(_, line)| line.1 != 0.0).map(|(credit, line)| {
            let credited = credit.or(by).map(|effect| Source {
                name: Name::Plain(effect.name),
                owner: self.owner(effect),
                rows: effect.rows,
            });
            Paid { by: credited.unwrap_or_else(|| own.clone()), line }
        });
        let paid: Vec<Paid> = paid.collect();
        self.trace.as_mut().unwrap().now.as_mut().unwrap().paid.extend(paid);
    }
    pub(super) fn trace_gain(&mut self, gain: Bars) {
        if self.trace.is_none() {
            return;
        }
        let when = if self.in_hit || !self.gaining { When::Hit } else { When::Cast };
        let moved = Moved { by: self.source(), when, at: self.tick_at.unwrap_or(self.clock.real), gain };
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
        let mut moved = self.bars(self.who) - was;
        if moved.0.iter().any(|&n| n != 0.0) {
            moved[Kind::DirectOfftune] = std::mem::take(&mut moved[Kind::Offtune]);
            self.trace_gain(moved);
        }
    }
    pub(super) fn trace_energy(&mut self, who: usize, hits: f64, flat: f64, spends: bool) {
        let Some(t) = &mut self.trace else { return };
        let team = t.worn.len();
        let open = t.supplied[who].last_mut().unwrap();
        open.hits += hits;
        if spends {
            open.flat += flat.max(0.0);
            open.spent = (-flat).max(0.0);
            t.supplied[who].push(Supplied { shared: vec![0.0; team], ..Supplied::default() });
        } else {
            open.flat += flat;
        }
    }
    pub(super) fn trace_energy_shared(&mut self, by: usize, each: f64) {
        let Some(t) = &mut self.trace else { return };
        for (_, windows) in t.supplied.iter_mut().enumerate().filter(|(who, _)| *who != by) {
            windows.last_mut().unwrap().shared[by] += each;
        }
    }
    pub(super) fn trace_shared(&mut self, was: Option<Vec<Bars>>) {
        let Some(was) = was else { return };
        let by = Source { name: Name::Plain(&self.press.name), owner: Some(self.who), rows: &[] };
        for (who, was) in was.iter().enumerate().filter(|(who, _)| *who != self.who) {
            let energy = self.members[who].bars[Kind::Energy] - was[Kind::Energy];
            if energy != 0.0 {
                let gain = Bars::of(&[(Kind::Energy, energy)]);
                let moved = Moved { by: by.clone(), when: When::Shared, at: self.clock.real, gain };
                self.trace.as_mut().unwrap().between[who].push(moved);
            }
        }
    }
    pub(super) fn trace_close(&mut self, mv: f64, dealt: Option<Dealt>, stats: Row) {
        let (bars, put_up) = (self.bars(self.who), self.put_up().collect());
        let Some(t) = &mut self.trace else { return };
        let mut now = t.now.take().unwrap();
        now.put_up = put_up;
        now.after = bars - now.behind;
        (now.mv, now.dealt, now.stats) = (mv, dealt, stats);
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
            let gone = Time::frames(self.clock.game_of(at) - self.clock.game_of(from));
            held = then.map(|pool| {
                let still = pool.into_iter().filter(|h| !h.left.is_some() || h.left >= gone);
                still.map(|h| Shown { left: if h.left.is_some() { h.left - gone } else { h.left }, ..h }).collect()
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
