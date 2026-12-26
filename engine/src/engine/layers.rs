use super::action::Need;
use super::fight::Fight;
use super::frames::Kind;
use super::gauges::Bars;
use super::gear::{Convert, G, Trigger};
use super::stats::{Converts, Row, Stat, StatLine, same_converts};
use std::cell::{Cell, RefCell};
use std::cmp::Ordering;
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
    // What it adds to each member's Concerto.
    concerto: Vec<f64>,
    gained: Bars,
    pub energy: Vec<Extra>,
    // Everything it ever paid a hit, each once.
    pub paid: Vec<Added>,
}
// Something the fight asked of a member's Concerto that not every build would answer alike.
#[derive(Clone, PartialEq)]
pub struct Check {
    need: Need,
    // Without any layer, and what each adds.
    bar: f64,
    pub added: Vec<(usize, f64)>,
    met: bool,
}
impl Check {
    // `added`: by the layers a build wears.
    pub fn agrees(&self, added: f64) -> bool {
        self.need.is_met(self.bar + added) == self.met
    }
    pub fn added_by(&self, worn: &[usize]) -> f64 {
        self.added.iter().filter(|(l, _)| worn.contains(l)).map(|(_, n)| n).sum()
    }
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
    // Those of the build whose Concerto the fight goes by.
    pub lead: Vec<usize>,
    checks: RefCell<Vec<Check>>,
    // The first `payers` are the running hit's: the rest only keep their room.
    paying: Vec<Paying>,
    payers: usize,
    line: Option<Box<Row>>,
    // While the fight's own gear is asked what it would do with some of them in it: those, and the ones it looked at.
    pub(super) with: Vec<usize>,
    pub(super) asked: Option<RefCell<Vec<usize>>>,
    // What each hit was paid, a layer and a place in its `paid` each.
    pub hits: Vec<(usize, usize)>,
}
impl Layers {
    pub fn new(beside: usize, team: usize) -> Layers {
        let layer = || Layer { concerto: vec![0.0; team], ..Layer::default() };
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
    pub fn checks(&self) -> Vec<Check> {
        self.checks.take()
    }
    // All a hit was paid, once it is noted elsewhere.
    pub fn forget_hits(&mut self) {
        self.hits = Vec::new();
        self.of.iter_mut().for_each(|layer| (layer.paid, layer.source) = (Vec::new(), Vec::new()));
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
            let (who, gains, window) = (self.who, Bars::of(gains), self.members[self.who].regen.closed());
            if gains[Kind::Concerto] > 0.0 && !self.bar_meets(who, Need::Least(Kind::Concerto, 0.0)) {
                self.is_beside();
            }
            let layer = &mut self.layers.of[self.layer];
            layer.concerto[who] += gains[Kind::Concerto];
            layer.fill(Extra { who, window, spent: false, flat: gains[Kind::Energy] });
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
    // The fight's own Concerto and every layer's, after it went from `was` by `moved`. As `gauges::bank` has it, a spend
    // starts from the cap and a gain from 0: all builds that share the fight are past those alike.
    pub(super) fn bank_beside(&mut self, was: f64, moved: f64) {
        let (who, bar) = (self.who, Kind::Concerto);
        if self.layers.of.len() == 1 {
            return;
        }
        self.members[who].bars[bar] = was;
        let gives = moved + self.layers.of.iter().map(|layer| layer.gained[bar]).sum::<f64>();
        if moved < 0.0 && gives >= 0.0 {
            let gains = |&l: &usize| self.layers.of[l].gained[bar] != 0.0;
            (1..self.layers.of.len()).filter(gains).for_each(|l| self.layers.meet(FIGHT, l));
        }
        let cap = self.members[who].caps[bar];
        let from = if moved < 0.0 && cap > 0.0 && self.bar_meets(who, Need::Least(bar, cap)) {
            Some(cap)
        } else if moved >= 0.0 && gives > 0.0 && !self.bar_meets(who, Need::Least(bar, 0.0)) {
            Some(0.0)
        } else {
            None
        };
        if let Some(from) = from {
            self.empty_beside();
            self.members[who].bars[bar] = from;
        }
        self.members[who].bars[bar] += moved;
        self.layers.of.iter_mut().for_each(|layer| layer.concerto[who] += std::mem::take(&mut layer.gained[bar]));
    }
    pub(super) fn empty_beside(&mut self) {
        let who = self.who;
        self.layers.of.iter_mut().for_each(|layer| layer.concerto[who] = 0.0);
    }
    // `flat`: what the fight's own moved the bar by past what ER scales, in this window. `energy` is what a hit gave.
    pub(super) fn fill_beside(&mut self, window: usize, flat: f64, energy: f64, paid: Range<usize>) {
        let (who, spent) = (self.who, flat < 0.0);
        let mut added = 0.0;
        for l in 1..self.layers.of.len() {
            let Layers { of, paying, payers, hits, .. } = &mut self.layers;
            let own = paying[..*payers].iter().find(|p| p.er != 0.0 && p.layer == l);
            let own = own.filter(|_| hits[paid.clone()].iter().any(|&(of, _)| of == l));
            let er = own.map_or(0.0, |p| p.er) * energy.max(0.0) / 100.0;
            let layer = &mut of[l];
            let flat = std::mem::take(&mut layer.gained[Kind::Energy]) + er;
            added += flat;
            layer.fill(Extra { who, window, spent, flat });
        }
        // A spend has to stay one, whichever of them are worn.
        if spent && flat + added >= 0.0 {
            (1..self.layers.of.len()).for_each(|l| self.layers.meet(FIGHT, l));
        }
    }
    // Whether a member's bar meets that, as the build has it that leads.
    pub(super) fn bar_meets(&self, who: usize, need: Need) -> bool {
        let (bar, own) = (need.bar(), self.bar(who, need.bar()));
        if bar != Kind::Concerto || self.layers.of.len() == 1 {
            return need.is_met(own);
        }
        let added = || self.layers.of.iter().map(|layer| layer.concerto[who]).enumerate().filter(|(_, n)| *n != 0.0);
        let lead = added().filter(|(l, _)| self.layers.lead.contains(l)).map(|(_, n)| n).sum::<f64>();
        let less = added().map(|(_, n)| n.min(0.0)).sum::<f64>();
        let more = added().map(|(_, n)| n.max(0.0)).sum::<f64>();
        let met = need.is_met(own + lead);
        if need.is_met(own + less) != need.is_met(own + more) {
            let added = added().collect();
            let (check, mut checks) = (Check { need, bar: own, added, met }, self.layers.checks.borrow_mut());
            if !checks.contains(&check) {
                checks.push(check);
            }
        }
        met
    }

    fn paying(&mut self) -> &mut Paying {
        let (layer, Layers { paying, payers, .. }) = (self.layer, &mut self.layers);
        let at = paying[..*payers].iter().rposition(|p| p.layer == layer).unwrap_or_else(|| {
            if *payers == paying.len() {
                paying.push(Paying::default());
            }
            let one = &mut paying[*payers];
            (one.layer, one.er) = (layer, 0.0);
            one.paid.lines.clear();
            one.paid.converts.clear();
            *payers += 1;
            *payers - 1
        });
        &mut paying[at]
    }
    // What the fight's own gear answers with these layers in it, and the others it looked at.
    fn asked_with<T>(&mut self, with: &[usize], ask: impl FnOnce(&Fight) -> T) -> (T, Vec<usize>) {
        self.layers.with.clear();
        self.layers.with.extend(with);
        self.layers.asked = Some(RefCell::default());
        let answer = ask(self);
        let mut asked = self.layers.asked.take().map(RefCell::into_inner).unwrap_or_default();
        asked.retain(|&l| !self.layers.is_out(l) && !with.contains(&l));
        asked.sort_unstable();
        asked.dedup();
        (answer, asked)
    }
    // Those the fight's own gear answers otherwise with, and what. Any two of them have to come to what each does alone,
    // as `sum` puts them on top of `plain`: three or more that are looked at together are taken not to.
    fn apart<T: PartialEq>(
        &mut self,
        plain: &T,
        mut asked: Vec<usize>,
        ask: impl Fn(&Fight) -> T,
        sum: impl Fn(&T, &T) -> Option<T>,
    ) -> Vec<(usize, T)> {
        let mut answers: Vec<(usize, T)> = Vec::new();
        let mut at = 0;
        while let Some(&l) = asked.get(at) {
            let (answer, more) = self.asked_with(&[l], &ask);
            asked.extend(more.into_iter().filter(|m| !asked.contains(m)).collect::<Vec<_>>());
            answers.push((l, answer));
            at += 1;
        }
        for (k, (a, on_a)) in answers.iter().enumerate() {
            for (b, on_b) in &answers[k + 1..] {
                let both = self.asked_with(&[*a, *b], &ask).0;
                let apart = answers.len() == 2 && sum(on_a, on_b).is_some_and(|sum| sum == both);
                let idle = on_a == plain && on_b == plain && both == *plain && answers.len() == 2;
                if !apart && !idle {
                    self.layers.meet(*a, *b);
                }
            }
        }
        answers.retain(|(_, answer)| answer != plain);
        answers
    }
    // Whether a change of the running gear happens in the layer it runs in, and which others it alone happens in.
    pub(super) fn layers_where(&mut self, when: &Trigger) -> (bool, Vec<usize>) {
        if self.layer != FIGHT {
            return (when.met(self), Vec::new());
        }
        let (plain, asked) = self.asked_with(&[], |f| when.met(f));
        if asked.is_empty() {
            return (plain, asked);
        }
        let one_of = |a: &bool, b: &bool| (*a != *b).then_some(true);
        let apart = self.apart(&plain, asked, |f| when.met(f), one_of).into_iter().map(|(l, _)| l);
        if plain {
            apart.for_each(|l| self.layers.meet(FIGHT, l));
            return (true, Vec::new());
        }
        (false, apart.collect())
    }
    // What the running gear of the fight pays the running hit, and what it would on top with each layer.
    pub(super) fn pay_fight(&mut self, row: &mut Row) {
        let (gear, word) = (self.gear, self.word);
        let ((), asked) = self.asked_with(&[], |f| gear.pay(f, row));
        if asked.is_empty() {
            return;
        }
        let lines = |f: &Fight| {
            let mut line = Row { log: Some(Vec::new()), ..Row::new(word) };
            gear.pay(f, &mut line);
            let mut lines: Vec<StatLine> = line.log.unwrap_or_default().into_iter().map(|(_, line)| line).collect();
            lines.sort_by(in_order);
            lines
        };
        let plain = self.asked_with(&[], lines).0;
        let sum = |a: &Vec<StatLine>, b: &Vec<StatLine>| {
            let (own, more) = (past(&plain, a)?, past(&plain, b)?);
            let mut all = [plain.clone(), own, more].concat();
            all.sort_by(in_order);
            Some(all)
        };
        for (l, paid) in self.apart(&plain, asked, lines, sum) {
            match past(&plain, &paid) {
                Some(more) => self.pay_layer(l, more),
                None => self.layers.meet(FIGHT, l),
            }
        }
    }
    fn pay_layer(&mut self, layer: usize, lines: Vec<StatLine>) {
        if lines.iter().any(|(stat, ..)| stat.steers()) {
            self.layers.meet(FIGHT, layer);
        }
        self.layer = layer;
        let paying = self.paying();
        paying.er += lines.iter().filter(|(stat, ..)| *stat == Stat::ER).map(|(_, n, _)| n).sum::<f64>();
        paying.paid.lines.extend(lines);
        self.layer = FIGHT;
    }
    // How many times over the fight's own turns a stat into another, and for each layer that alone has it do so.
    pub(super) fn converts_fight(&mut self, convert: &'static Convert) -> f64 {
        let (plain, asked) = self.asked_with(&[], |f| f.convert_stacks(convert));
        if asked.is_empty() {
            return plain;
        }
        let one_of = |a: &f64, b: &f64| (*a == 0.0 || *b == 0.0).then_some(a + b);
        for (l, stacks) in self.apart(&plain, asked, |f| f.convert_stacks(convert), one_of) {
            if plain != 0.0 {
                self.layers.meet(FIGHT, l);
                continue;
            }
            self.layer = l;
            self.convert_beside(convert, stacks);
            self.layer = FIGHT;
        }
        plain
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
        let lines = || line.log.iter().flatten().map(|(_, line)| *line);
        let paying = self.paying();
        paying.er += line.get(Stat::ER);
        paying.paid.lines.extend(lines());
        if lines().any(|(stat, ..)| stat.steers()) {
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
    // The layers that make a hit out of one that deals nothing in the fight.
    pub(super) fn meet_makers(&self, paid: Range<usize>) {
        for &(l, at) in &self.layers.hits[paid] {
            if self.layers.of[l].paid[at].lines.iter().any(|(stat, ..)| *stat == Stat::AddMv) {
                self.layers.meet(FIGHT, l);
            }
        }
    }
    pub(super) fn start_paying(&mut self) {
        self.layers.payers = 0;
    }
    // Where in `Layers::hits` what they paid this one is.
    pub(super) fn close_paying(&mut self) -> Range<usize> {
        let Layers { of, paying, payers, hits, .. } = &mut self.layers;
        let from = hits.len();
        for Paying { layer, paid, .. } in &mut paying[..*payers] {
            let all = &mut of[*layer].paid;
            if paid.lines.is_empty() && paid.converts.is_empty() {
                continue;
            }
            let at = all.iter().rposition(|known| known == &*paid).unwrap_or_else(|| {
                all.push(paid.clone());
                all.len() - 1
            });
            hits.push((*layer, at));
            paid.lines.clear();
            paid.converts.clear();
        }
        hits[from..].sort_unstable();
        from..hits.len()
    }
}
fn in_order(a: &StatLine, b: &StatLine) -> Ordering {
    (a.0 as u8, a.2.0).cmp(&(b.0 as u8, b.2.0)).then(a.1.total_cmp(&b.1))
}
// What a longer list has past a shorter one, both in order.
fn past(lines: &[StatLine], longer: &[StatLine]) -> Option<Vec<StatLine>> {
    let mut own = lines.iter().peekable();
    let more = longer.iter().filter(|line| own.next_if_eq(line).is_none()).copied().collect();
    own.peek().is_none().then_some(more)
}
impl Layer {
    fn fill(&mut self, extra: Extra) {
        if extra.flat != 0.0 {
            self.energy.push(extra);
        }
    }
}
