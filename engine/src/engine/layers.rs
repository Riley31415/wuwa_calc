use super::fight::Fight;
use super::frames::Kind;
use super::gauges::{Bars, bank};
use super::gear::{Convert, G};
use super::stats::{Converts, Row, Stat, StatLine, same_converts};
use std::cell::Cell;
use std::ops::Range;

pub const FIGHT: usize = 0;

// What one layer pays a hit.
#[derive(Clone, Default)]
pub struct Added {
    pub lines: Vec<StatLine>,
    pub converts: Converts,
}
impl PartialEq for Added {
    fn eq(&self, other: &Added) -> bool {
        self.lines == other.lines && same_converts(&self.converts, &other.converts)
    }
}
// Energy a layer adds to what fills one of a member's spends, or to the spend itself.
pub struct Extra {
    pub who: usize,
    pub window: usize,
    pub spent: bool,
    pub flat: f64,
}

// Gear a fight is played beside: it reads the fight, the fight never reads it, and what it gives is kept here.
#[derive(Default)]
pub struct Layer {
    // Who put up each gear, by its index.
    pub(super) source: Vec<u8>,
    // Each member's Concerto, where it isn't what they have in the fight.
    concerto: Vec<Option<f64>>,
    gained: Bars,
    pub energy: Vec<Extra>,
    // Everything it ever paid a hit, each once.
    pub paid: Vec<Added>,
}
#[derive(Default)]
struct Paying {
    layer: usize,
    paid: Added,
    // The ER of it that its wearer doesn't always have.
    er: f64,
}
// Layer 0 is the fight itself.
#[derive(Default)]
pub struct Layers {
    pub of: Vec<Layer>,
    // Which two of them ever had to do with each other: such two don't add up.
    met: Vec<Cell<bool>>,
    paying: Vec<Paying>,
    line: Option<Box<Row>>,
    // What each hit was paid, a layer and a place in its `paid` each.
    pub hits: Vec<(usize, usize)>,
}
impl Layers {
    pub fn new(beside: usize, team: usize) -> Layers {
        let layer = || Layer { concerto: vec![None; team], ..Layer::default() };
        let of: Vec<Layer> = (0..=beside).map(|_| layer()).collect();
        Layers { met: vec![Cell::new(false); of.len() * of.len()], of, ..Layers::default() }
    }
    pub fn meet(&self, a: usize, b: usize) {
        self.met[a * self.of.len() + b].set(true);
        self.met[b * self.of.len() + a].set(true);
    }
    pub fn met(&self, a: usize, b: usize) -> bool {
        self.met[a * self.of.len() + b].get()
    }
    // Whether the fight would have gone another way with it: nothing more it does counts.
    pub fn is_out(&self, layer: usize) -> bool {
        layer != FIGHT && self.met(FIGHT, layer)
    }
}

impl Fight {
    // Whether a layer is running, which can't do this to the fight.
    pub(super) fn is_beside(&self) -> bool {
        if self.layer != FIGHT {
            self.layers.meet(FIGHT, self.layer);
        }
        self.layer != FIGHT
    }
    pub(super) fn meet_holders(&self, on: usize, gear: G) {
        self.pools[on].beside(gear).filter(|&other| other != self.layer).for_each(|l| self.layers.meet(self.layer, l));
    }

    pub(super) fn gain_beside(&mut self, gains: &[(Kind, f64)]) {
        if gains.iter().any(|&(kind, n)| !matches!(kind, Kind::Concerto | Kind::Energy) || n < 0.0) {
            self.is_beside();
        } else if self.gaining {
            self.layers.of[self.layer].gained += Bars::of(gains);
        } else {
            let (who, m) = (self.who, &self.members[self.who]);
            let (bar, gains, layer) = (m.bars[Kind::Concerto], Bars::of(gains), &mut self.layers.of[self.layer]);
            let own = bank(layer.concerto[who].unwrap_or(bar), gains[Kind::Concerto], m.caps[Kind::Concerto]);
            layer.concerto[who] = (own != bar).then_some(own);
            layer.fill(Extra { who, window: m.regen.closed(), spent: false, flat: gains[Kind::Energy] });
        }
    }
    // What the running moment has given so far, the press's own aside.
    pub fn gained_of(&self, kind: Kind) -> f64 {
        let mut gained = self.gained[kind];
        for (l, layer) in self.layers.of.iter().enumerate().filter(|(_, layer)| layer.gained[kind] != 0.0) {
            if l == self.layer {
                gained += layer.gained[kind];
            } else {
                self.layers.meet(self.layer, l);
            }
        }
        gained
    }
    // Every layer's Concerto after the fight's own went from `was` by `moved`.
    pub(super) fn bank_beside(&mut self, was: f64, moved: f64) {
        let who = self.who;
        let (bar, cap) = (self.members[who].bars[Kind::Concerto], self.members[who].caps[Kind::Concerto]);
        for layer in self.layers.of.iter_mut().skip(1) {
            let gained = std::mem::take(&mut layer.gained[Kind::Concerto]);
            if gained != 0.0 || layer.concerto[who].is_some() {
                let own = bank(layer.concerto[who].unwrap_or(was), moved + gained, cap);
                layer.concerto[who] = (own != bar).then_some(own);
            }
        }
    }
    pub(super) fn empty_beside(&mut self) {
        let who = self.who;
        self.layers.of.iter_mut().for_each(|layer| layer.concerto[who] = None);
    }
    // `flat`: what the fight's own moved the bar by past what ER scales, in this window. `energy` is what a hit gave.
    pub(super) fn fill_beside(&mut self, window: usize, flat: f64, energy: f64, paid: Range<usize>) {
        let (who, spent) = (self.who, flat < 0.0);
        let mut added = 0.0;
        for l in 1..self.layers.of.len() {
            let paid = self.layers.hits[paid.clone()].iter().any(|&(of, _)| of == l);
            let paying = self.layers.paying.iter().find(|p| paid && p.layer == l);
            let er = paying.map_or(0.0, |p| p.er) * energy.max(0.0) / 100.0;
            let layer = &mut self.layers.of[l];
            let flat = std::mem::take(&mut layer.gained[Kind::Energy]) + er;
            added += flat;
            layer.fill(Extra { who, window, spent, flat });
        }
        // A spend has to stay one, whichever of them are worn.
        if spent && flat + added >= 0.0 {
            (1..self.layers.of.len()).for_each(|l| self.layers.meet(FIGHT, l));
        }
    }
    // Whether a member's bar meets that, and so every layer's of it.
    pub(super) fn bar_meets(&self, who: usize, bar: Kind, met: impl Fn(f64) -> bool) -> bool {
        let own = met(self.bar(who, bar));
        if bar == Kind::Concerto {
            let apart = |(l, layer): (usize, &Layer)| layer.concerto[who].map(|bar| (l, bar));
            for (l, bar) in self.layers.of.iter().enumerate().filter_map(apart) {
                if met(bar) != own {
                    self.layers.meet(FIGHT, l);
                }
                let others = self.layers.of.iter().enumerate().filter_map(apart).filter(|(other, _)| *other < l);
                others.for_each(|(other, _)| self.layers.meet(l, other));
            }
        }
        own
    }

    fn paying(&mut self) -> &mut Paying {
        let (layer, all) = (self.layer, &mut self.layers.paying);
        let at = all.iter().position(|p| p.layer == layer).unwrap_or_else(|| {
            all.push(Paying { layer, ..Paying::default() });
            all.len() - 1
        });
        &mut all[at]
    }
    // What the running gear pays the running hit, for its layer to keep.
    pub(super) fn pay_beside(&mut self) {
        let mut line = self.layers.line.take().unwrap_or_else(|| Box::new(Row::new(0)));
        line.word = self.word;
        line.log.get_or_insert_default().clear();
        if self.gear.constant() {
            line.pay(self.gear.stats, 1.0);
        }
        line.of[Stat::ER as usize] = 0.0;
        self.gear.pay(self, &mut line);
        let paying = self.paying();
        paying.er += line.get(Stat::ER);
        paying.paid.lines.extend(line.log.iter().flatten().map(|(_, line)| *line));
        if paying.paid.lines.iter().any(|(stat, ..)| stat.steers()) {
            self.is_beside();
        }
        self.layers.line = Some(line);
    }
    pub(super) fn convert_beside(&mut self, convert: &'static Convert, stacks: f64) {
        self.paying().paid.converts.push((convert, stacks));
        if convert.to.0.steers() {
            self.is_beside();
        }
    }
    pub(super) fn start_paying(&mut self) {
        self.layers.paying.clear();
    }
    // Where in `Layers::hits` what they paid this one is.
    pub(super) fn close_paying(&mut self) -> Range<usize> {
        let Layers { of, paying, hits, .. } = &mut self.layers;
        let from = hits.len();
        for Paying { layer, paid, .. } in paying.iter_mut() {
            let (paid, all) = (std::mem::take(paid), &mut of[*layer].paid);
            if paid.lines.is_empty() && paid.converts.is_empty() {
                continue;
            }
            let at = all.iter().rposition(|known| *known == paid).unwrap_or_else(|| {
                all.push(paid);
                all.len() - 1
            });
            hits.push((*layer, at));
        }
        hits[from..].sort_unstable();
        from..hits.len()
    }
}
impl Layer {
    fn fill(&mut self, extra: Extra) {
        if extra.flat != 0.0 {
            self.energy.push(extra);
        }
    }
}
