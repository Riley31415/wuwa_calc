use std::rc::Rc;

use super::effect::Convert;
use super::stats::{Adds, Factors, Row, STATS, Scaling, Stat, fold, raised, split};

// What an outfit adds to a hit: a column holds a stat on each of its mainstats.
// How many numbers vector instructions take at a time, at most.
pub const LANES: usize = 4;

#[derive(Default)]
pub struct Added {
    pub wide: usize,
    // How long a column is, so that none are left over.
    room: usize,
    // A bit for each stat they add to.
    pub stats: u64,
    of: Vec<f64>,
}
impl Added {
    pub fn new(mainstats: &[Adds]) -> Added {
        let (wide, room) = (mainstats.len(), mainstats.len().next_multiple_of(LANES));
        let mut added = Added { wide, room, stats: 0, of: vec![0.0; STATS * room] };
        for (on, adds) in mainstats.iter().enumerate() {
            for &(stat, value) in adds {
                added.stats |= 1 << stat;
                added.of[stat * room + on] += value;
            }
        }
        added
    }
    pub fn column(&self, stat: usize) -> &[f64] {
        &self.of[stat * self.room..][..self.room]
    }
}
// What somebody is paid beside the fight, but for their main stats and substats.
pub struct Extra<'a> {
    pub adds: &'a [(usize, f64)],
    pub converts: &'a [(&'static Convert, f64)],
}

// One hit's stats on everything it is rated on at once: every way to dress in turn, on each of its mainstats.
#[derive(Default)]
pub struct Columns {
    row: Vec<f64>,
    // Where each way to dress ends.
    ends: Vec<usize>,
    wide: usize,
    of: Vec<f64>,
    // A bit for each stat that isn't what it is in the row: only those have a column, but where one is asked for.
    apart: u64,
    filled: u64,
    // The last stat that was read, until something adds to it, and the steps some convert made of it.
    read: Vec<f64>,
    read_of: Option<Stat>,
    steps: Vec<f64>,
    steps_of: Option<(Stat, u64, u64)>,
    // Of a hit that scales with a stat: that, its bonus, its Crit Rate and its Crit DMG.
    on: [Vec<f64>; 4],
    converts: Vec<(&'static Convert, f64, Option<usize>)>,
    // How far each of these holds.
    factors: Vec<(usize, Factors)>,
}
pub fn each_bit(mut bits: u64) -> impl Iterator<Item = usize> {
    std::iter::from_fn(move || {
        let first = (bits != 0).then(|| bits.trailing_zeros() as usize);
        bits &= bits.wrapping_sub(1);
        first
    })
}
impl Columns {
    // What each of those hits in turn deals on average on everything. `alone`: their factors on nothing but `row`.
    pub fn averages<'a, I: Iterator<Item = Extra<'a>>>(
        &mut self,
        (row, converts, alone): (&Row, &[(&'static Convert, f64)], &Factors),
        extras: impl Fn(usize) -> I,
        echoes: &[Rc<Added>],
        mvs: impl Iterator<Item = f64>,
        out: &mut Vec<f64>,
    ) {
        self.start(row, echoes);
        let mut all = std::mem::take(&mut self.converts);
        all.clear();
        all.extend(converts.iter().map(|&(convert, stacks)| (convert, stacks, None)));
        for on in 0..echoes.len() {
            let own = extras(on).flat_map(|extra| extra.converts);
            all.extend(own.map(|&(convert, stacks)| (convert, stacks, Some(on))));
        }
        let scaling = alone.scaling();
        let counts = reaching(&mut all, row.word, Factors::reads(scaling));
        for on in 0..echoes.len() {
            for &(stat, value) in extras(on).flat_map(|extra| extra.adds).filter(|(stat, _)| counts & 1 << stat != 0) {
                self.own(stat, on).iter_mut().for_each(|own| *own += value);
            }
        }
        let (first, last) = all.split_at(all.partition_point(|(convert, ..)| convert.from.off_echoes()));
        first.iter().for_each(|(convert, stacks, on)| self.pay(convert, *stacks, *on));
        for (on, echoes) in echoes.iter().enumerate() {
            for stat in each_bit(echoes.stats & counts) {
                let more = &echoes.column(stat)[..echoes.wide];
                self.own(stat, on).iter_mut().zip(more).for_each(|(own, more)| *own += more);
            }
        }
        last.iter().for_each(|(convert, stacks, on)| self.pay(convert, *stacks, *on));
        self.converts = all;
        self.settle(alone);
        mvs.for_each(|mv| self.hit(mv, scaling, out));
    }
    fn start(&mut self, row: &Row, echoes: &[Rc<Added>]) {
        self.row.clear();
        self.row.extend(row.of);
        self.wide = 0;
        self.ends.clear();
        for echoes in echoes {
            self.wide += echoes.wide;
            self.ends.push(self.wide);
        }
        if self.of.len() < STATS * self.wide {
            self.of.resize(STATS * self.wide, 0.0);
        }
        (self.filled, self.apart, self.read_of, self.steps_of) = (0, 0, None, None);
    }
    fn fill(&mut self, stat: usize) -> &mut [f64] {
        let column = &mut self.of[stat * self.wide..][..self.wide];
        if self.filled & 1 << stat == 0 {
            self.filled |= 1 << stat;
            column.fill(self.row[stat]);
        }
        column
    }
    // One way to dress's part of a stat something is about to be added to.
    fn own(&mut self, stat: usize, on: usize) -> &mut [f64] {
        self.apart |= 1 << stat;
        if self.read_of.is_some_and(|read| read.bits() & 1 << stat != 0) {
            (self.read_of, self.steps_of) = (None, None);
        }
        let from = if on > 0 { self.ends[on - 1] } else { 0 };
        let to = self.ends[on];
        &mut self.fill(stat)[from..to]
    }
    fn column(&self, stat: Stat) -> &[f64] {
        &self.of[stat as usize * self.wide..][..self.wide]
    }
    fn read(&mut self, stat: Stat) {
        if self.read_of == Some(stat) {
            return;
        }
        let mut read = std::mem::take(&mut self.read);
        read.clear();
        if let Some(parts) = stat.folds() {
            parts.iter().for_each(|&part| _ = self.fill(part as usize));
            let [base, bonus, flat] = parts.map(|part| self.column(part));
            read.extend(base.iter().zip(bonus).zip(flat).map(|((&base, &bonus), &flat)| fold(base, bonus, flat)));
        } else {
            read.extend_from_slice(self.fill(stat as usize));
        }
        (self.read, self.read_of, self.steps_of) = (read, Some(stat), None);
    }
    // `on`: the one way to dress it is for, or all of them.
    fn pay(&mut self, convert: &Convert, stacks: f64, on: Option<usize>) {
        self.read(convert.from);
        let steps_of = Some((convert.from, convert.over.to_bits(), convert.step.to_bits()));
        if self.steps_of != steps_of {
            self.steps.clear();
            self.steps.extend(self.read.iter().map(|&from| convert.steps(from)));
            self.steps_of = steps_of;
        }
        let steps = std::mem::take(&mut self.steps);
        let (stat, tag) = convert.to;
        let ways = on.map_or(0..self.ends.len(), |on| on..on + 1);
        for stat in [Some(stat), split(stat, tag)].into_iter().flatten() {
            for on in ways.clone() {
                let from = if on > 0 { self.ends[on - 1] } else { 0 };
                let own = self.own(stat as usize, on).iter_mut().zip(&steps[from..]);
                own.for_each(|(own, &steps)| *own += convert.made(steps) * stacks);
            }
        }
        self.steps = steps;
    }
    // All that every hit on these stats has in common.
    fn settle(&mut self, alone: &Factors) {
        let echoed = alone.scaling().echoed();
        let held = self.apart & if echoed.is_some() { Factors::HELD } else { Factors::HELD | Factors::OFF_STAT };
        self.factors.clear();
        if held == 0 {
            self.factors.push((self.wide, *alone));
        } else {
            let mut row = Row::new(0);
            row.of.copy_from_slice(&self.row);
            for on in 0..self.wide {
                let is_apart = |stat: usize| self.of[stat * self.wide + on] != self.of[stat * self.wide + on - 1];
                if on == 0 || each_bit(held).any(is_apart) {
                    each_bit(held).for_each(|stat| row.of[stat] = self.of[stat * self.wide + on]);
                    self.factors.push((0, Factors::new(alone.scaling(), &row)));
                }
                self.factors.last_mut().expect("the first is apart").0 = on + 1;
            }
        }
        let Some(own) = echoed else { return };
        self.read(own);
        let parts = [Stat::DmgBonus, Stat::CritRate, Stat::CritDmg];
        parts.iter().for_each(|&stat| _ = self.fill(stat as usize));
        if self.apart & Factors::OWN_MV != 0 {
            [Stat::AddMv, Stat::MulMv].iter().for_each(|&stat| _ = self.fill(stat as usize));
        }
        let mut on = std::mem::take(&mut self.on);
        on.iter_mut().for_each(Vec::clear);
        let [bonus, rate, crit] = parts.map(|stat| self.column(stat).iter());
        on[0].extend_from_slice(&self.read);
        on[1].extend(bonus.map(|bonus| 1.0 + bonus / 100.0));
        on[2].extend(rate.map(|rate| rate / 100.0));
        on[3].extend(crit.map(|crit| crit / 100.0));
        self.on = on;
    }
    fn hit(&self, mv: f64, scaling: Scaling, out: &mut Vec<f64>) {
        let mut from = 0;
        for (to, factors) in &self.factors {
            let here = from..*to;
            from = *to;
            if scaling.echoed().is_none() {
                out.extend(std::iter::repeat_n(factors.dealt(mv).average(), here.len()));
                continue;
            }
            let [stats, bonuses, rates, crits] = self.on.each_ref().map(|of| &of[here.clone()]);
            let on = stats.iter().zip(bonuses).zip(rates).zip(crits);
            if self.apart & Factors::OWN_MV != 0 {
                let [add, mul] = [Stat::AddMv, Stat::MulMv].map(|stat| &self.column(stat)[here.clone()]);
                let raised = add.iter().zip(mul).map(|(add, mul)| raised(mv, *add, mul / 100.0));
                let all = on.zip(raised);
                out.extend(
                    all.map(|((((stat, bonus), rate), crit), mv)| factors.average(mv, *stat, *bonus, *rate, *crit)),
                );
            } else {
                let mv = factors.raised(mv);
                out.extend(on.map(|(((stat, bonus), rate), crit)| factors.average(mv, *stat, *bonus, *rate, *crit)));
            }
        }
    }
}
// Only those that matter to a hit, in order, those that no main stat or substat has a part in first. A bit for each stat
// that does: `counts`, and what they read.
pub fn reaching(converts: &mut Vec<(&Convert, f64, Option<usize>)>, word: u32, mut counts: u64) -> u64 {
    if converts.is_empty() {
        return counts;
    }
    converts.sort_by_key(|(convert, ..)| (!convert.from.off_echoes(), convert.late));
    converts.reverse();
    converts.retain(|(convert, ..)| {
        let (stat, tag) = convert.to;
        let mut to = [Some(stat), split(stat, tag)].into_iter().flatten();
        let reaches = tag.pays(stat, word) && to.any(|stat| counts & 1 << stat as u64 != 0);
        counts |= if reaches { convert.from.bits() } else { 0 };
        reaches
    });
    converts.reverse();
    counts
}
