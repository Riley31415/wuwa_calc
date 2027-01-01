use super::action::Need;
use super::effect::{Convert, E, Trigger};
use super::facts::Facts;
use super::fight::Fight;
use super::frames::Kind;
use super::gauges::Bars;
use super::mechanics::BREAK_FILLED;
use super::room::keeps_room;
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
keeps_room!(Added: lines, converts);
impl PartialEq for Added {
    fn eq(&self, other: &Added) -> bool {
        self.lines == other.lines && same_converts(&self.converts, &other.converts)
    }
}
impl Added {
    // What an effect pays whose every number is that far from this one's to the other's, where both pay the same stats.
    pub fn towards(&self, other: &Added, share: f64) -> Option<Added> {
        let line =
            |(a, b): (&StatLine, &StatLine)| ((a.0, a.2) == (b.0, b.2)).then(|| (a.0, a.1 + (b.1 - a.1) * share, a.2));
        let is_alike = self.lines.len() == other.lines.len() && same_converts(&self.converts, &other.converts);
        let lines = self.lines.iter().zip(&other.lines).map(line).collect::<Option<_>>().filter(|_| is_alike)?;
        Some(Added { lines, converts: self.converts.clone() })
    }
}
// Energy a layer adds to what fills one of a member's spends, or to the spend itself.
#[derive(Clone, Copy)]
pub struct Extra {
    pub who: usize,
    pub window: usize,
    pub spent: bool,
    pub flat: f64,
}

// Effects a fight is played beside: they read the fight, the fight never reads them, and what they give is kept here.
#[derive(Clone, Default)]
pub struct Layer {
    // Who put up each effect, by its index.
    pub(super) source: Vec<u8>,
    // What it adds to each member's Concerto.
    concerto: Vec<f64>,
    gained: Bars,
    pub energy: Vec<Extra>,
    // Everything it ever paid a hit, each once.
    pub paid: Vec<Added>,
}
keeps_room!(Layer: source, concerto, energy, paid);
// Something the fight asked of a member's Concerto that not every build would answer alike.
#[derive(Clone, PartialEq)]
pub struct Check {
    // Without any layer, and what each adds.
    bar: f64,
    pub added: Vec<(usize, f64)>,
    // From where to where the fight goes the same way, both ends with it.
    spans: Vec<(f64, f64)>,
}
// A question whose answer may be the same whatever Concerto a member has: what of theirs was asked for in it, and how
// much they are taken to have.
#[derive(Clone)]
struct Hedge {
    who: usize,
    needs: Vec<Need>,
    has: Option<f64>,
}
impl Check {
    // `added`: by the layers a build wears.
    pub fn agrees(&self, added: f64) -> bool {
        let has = self.bar + added;
        self.spans.iter().any(|&(from, to)| from <= has && has <= to)
    }
    pub fn added_by(&self, worn: &[usize]) -> f64 {
        self.added.iter().filter(|(l, _)| worn.contains(l)).map(|(_, n)| n).sum()
    }
}
#[derive(Clone, Default)]
struct Paying {
    layer: usize,
    paid: Added,
    // The ER of it that its wearer doesn't always have.
    er: f64,
}
keeps_room!(Paying: paid);
#[derive(Clone, Copy)]
pub struct Payer {
    layer: usize,
    at: usize,
    er: f64,
}
// Layer 0 is the fight itself.
#[derive(Clone, Default)]
pub struct Layers {
    pub of: Vec<Layer>,
    // Which two of them ever had to do with each other: such two don't add up.
    met: Vec<Cell<bool>>,
    // Those of the build whose Concerto the fight goes by.
    pub lead: Vec<usize>,
    checks: RefCell<Vec<Check>>,
    hedge: RefCell<Option<Hedge>>,
    pub(super) paid: Vec<Payer>,
    // The first `payers` are the running hit's: the rest only keep their room.
    paying: Vec<Paying>,
    payers: usize,
    line: Option<Box<Row>>,
    // While the fight's own effects are asked what they would do with some of them in it: those, and the ones they looked at.
    pub(super) is_asking: bool,
    pub(super) with: Vec<usize>,
    pub(super) asked: RefCell<Vec<usize>>,
    // What each hit was paid, a layer and a place in its `paid` each.
    pub hits: Vec<(usize, usize)>,
}
keeps_room!(Layers: met, lead, paid, line, with, hits; each of of, paying);
impl Layers {
    pub(super) fn make(&mut self, beside: usize, team: usize) {
        self.of.resize_with(beside + 1, Layer::default);
        self.of.iter_mut().for_each(|layer| layer.concerto.resize(team, 0.0));
        self.met.resize(self.of.len() * self.of.len(), Cell::new(false));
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
    pub fn energy_and_met(&self) -> (Vec<(usize, Extra)>, Vec<bool>) {
        let energy =
            self.of.iter().enumerate().flat_map(|(l, layer)| layer.energy.iter().map(move |extra| (l, *extra)));
        (energy.collect(), self.met.iter().map(Cell::get).collect())
    }
    // A layer that was not played, as an effect whose every number is that far from one's to the other's. What it pays hits is
    // left to `Added::towards`.
    pub fn put_between(&mut self, [low, high]: [usize; 2], share: f64) {
        let (was, new) = (self.of.len(), self.of.len() + 1);
        let towards = |a: f64, b: f64| a + (b - a) * share;
        let both = |a: usize, b: usize| a < was && b < was && self.met(a, b);
        let has_met = |a: usize, b: usize| match (a == was, b == was) {
            (true, false) => both(low, b) || both(high, b),
            (false, true) => both(a, low) || both(a, high),
            _ => both(a, b),
        };
        self.met = (0..new * new).map(|k| Cell::new(has_met(k / new, k % new))).collect();
        let [a, b] = [low, high].map(|l| &self.of[l].energy);
        let extra = |(a, b): (&Extra, &Extra)| {
            let is_alike = (a.who, a.window, a.spent) == (b.who, b.window, b.spent);
            is_alike.then(|| Extra { flat: towards(a.flat, b.flat), ..*a })
        };
        let energy: Option<Vec<Extra>> = a.iter().zip(b).map(extra).collect();
        let energy = energy.filter(|_| a.len() == b.len());
        let is_alike = energy.is_some();
        self.of.push(Layer { energy: energy.unwrap_or_default(), ..Layer::default() });
        if !is_alike {
            self.meet(FIGHT, was);
        }
        for check in self.checks.get_mut() {
            let of = |l: usize| check.added.iter().find(|(own, _)| *own == l).map_or(0.0, |(_, n)| *n);
            let added = towards(of(low), of(high));
            check.added.extend((added != 0.0).then_some((was, added)));
        }
    }
    pub(super) fn start_paying(&mut self) {
        self.paid.clear();
        self.payers = 0;
    }
    pub(super) fn pay(&mut self, steady: &[Payer]) {
        let Layers { of, met, paid, .. } = self;
        paid.extend(steady.iter().filter(|kept| !met[FIGHT * of.len() + kept.layer].get()));
    }
    pub(super) fn note_paying(&mut self) {
        let Layers { of, paid, paying, payers, .. } = self;
        for Paying { layer, paid: own, er } in &mut paying[..std::mem::take(payers)] {
            if own.lines.is_empty() && own.converts.is_empty() {
                continue;
            }
            let all = &mut of[*layer].paid;
            let at = all.iter().rposition(|known| known == &*own).unwrap_or_else(|| {
                all.push(own.clone());
                all.len() - 1
            });
            paid.push(Payer { layer: *layer, at, er: *er });
        }
    }
    // Where in `Layers::hits` what they paid this one is.
    pub(super) fn land(&mut self) -> Range<usize> {
        let from = self.hits.len();
        if self.paid.is_empty() && self.payers == 0 {
            return from..from;
        }
        self.note_paying();
        self.hits.extend(self.paid.iter().map(|kept| (kept.layer, kept.at)));
        self.hits[from..].sort_unstable();
        from..self.hits.len()
    }
    #[cold]
    fn looked_at(&mut self) -> Vec<usize> {
        let mut asked = self.asked.take();
        asked.retain(|&l| !self.is_out(l));
        asked.sort_unstable();
        asked.dedup();
        asked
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
    pub(super) fn meet_holders(&self, on: usize, effect: E) {
        self.pools[on]
            .beside(effect)
            .filter(|&other| other != self.layer)
            .for_each(|l| self.layers.meet(self.layer, l));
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
            self.changed |= self.told(who, Facts::moved(&gains));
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
        let gives = moved + self.layers.of.iter().map(|layer| layer.gained[bar]).sum::<f64>();
        let told = if gives != 0.0 || moved != 0.0 { self.told(who, Facts::bar(bar)) } else { Facts::NONE };
        self.members[who].bars.change(&mut self.changed, told)[bar] = was;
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
            self.members[who].bars.change(&mut self.changed, told)[bar] = from;
        }
        self.members[who].bars.change(&mut self.changed, told)[bar] += moved;
        self.layers.of.iter_mut().for_each(|layer| layer.concerto[who] += std::mem::take(&mut layer.gained[bar]));
    }
    pub(super) fn empty_beside(&mut self) {
        let who = self.who;
        self.changed |= self.told(who, Facts::bar(Kind::Concerto));
        self.layers.of.iter_mut().for_each(|layer| layer.concerto[who] = 0.0);
    }
    // `flat`: what the fight's own moved the bar by past what ER scales, in this window. `energy` is what a hit gave.
    pub(super) fn fill_beside(&mut self, window: usize, flat: f64, energy: f64) {
        let (who, spent) = (self.who, flat < 0.0);
        let Layers { of, paid, .. } = &mut self.layers;
        for kept in paid.iter() {
            of[kept.layer].gained[Kind::Energy] += kept.er * energy.max(0.0) / 100.0;
        }
        let mut added = 0.0;
        for layer in &mut of[1..] {
            let flat = std::mem::take(&mut layer.gained[Kind::Energy]);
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
        if need == BREAK_FILLED {
            return self.is_offtune_full();
        }
        let (bar, own) = (need.bar(), self.bar(who, need.bar()));
        if bar != Kind::Concerto || self.layers.of.len() == 1 {
            return need.is_met(own);
        }
        let [lead, less, more] = self.concertos(who);
        let met = need.is_met(lead);
        if need.is_met(less) == need.is_met(more) {
            return met;
        }
        if let Some(hedge) = self.layers.hedge.borrow_mut().as_mut().filter(|hedge| hedge.who == who) {
            if !hedge.needs.contains(&need) {
                hedge.needs.push(need);
            }
            return hedge.has.map_or(met, |has| need.is_met(has));
        }
        let (below, above) = need.sides();
        self.check(
            who,
            vec![if need.is_met(below) == met { (f64::NEG_INFINITY, below) } else { (above, f64::INFINITY) }],
        );
        met
    }
    // What the build that leads has of it, and the least and the most any may.
    fn concertos(&self, who: usize) -> [f64; 3] {
        let own = self.bar(who, Kind::Concerto);
        let added = || self.layers.of.iter().map(|layer| layer.concerto[who]).enumerate().filter(|(_, n)| *n != 0.0);
        let lead = added().filter(|(l, _)| self.layers.lead.contains(l)).map(|(_, n)| n).sum::<f64>();
        let less = added().map(|(_, n)| n.min(0.0)).sum::<f64>();
        let more = added().map(|(_, n)| n.max(0.0)).sum::<f64>();
        [own + lead, own + less, own + more]
    }
    fn check(&self, who: usize, spans: Vec<(f64, f64)>) {
        let added = self.layers.of.iter().map(|layer| layer.concerto[who]).enumerate().filter(|(_, n)| *n != 0.0);
        let check = Check { bar: self.bar(who, Kind::Concerto), added: added.collect(), spans };
        let mut checks = self.layers.checks.borrow_mut();
        if !checks.contains(&check) {
            checks.push(check);
        }
    }
    // What comes of a question that may turn on a member's Concerto. A build is only held to have as much as this one
    // where the answer isn't `alike`.
    pub(super) fn hedged<T>(&self, who: usize, ask: impl Fn(&Fight) -> T, alike: impl Fn(&T, &T) -> bool) -> T {
        let hedge = &self.layers.hedge;
        if hedge.borrow().is_some() {
            return ask(self);
        }
        *hedge.borrow_mut() = Some(Hedge { who, needs: Vec::new(), has: None });
        let answer = ask(self);
        // Between any two of the ends a need may set, every answer is the same.
        let mut sides: Vec<(f64, bool)> = Vec::new();
        let mut at = 0;
        while let Some(need) = { hedge.borrow().as_ref().and_then(|hedge| hedge.needs.get(at).copied()) } {
            for has in [need.sides().0, need.sides().1] {
                hedge.borrow_mut().as_mut().expect("asking").has = Some(has);
                sides.push((has, alike(&answer, &ask(self))));
            }
            at += 1;
        }
        // The sides go by how much a member has, which no change is told of.
        if at > 0 {
            self.looks_at(Facts::UNTOLD);
        }
        *hedge.borrow_mut() = None;
        if sides.iter().any(|(_, alike)| !alike) {
            sides.sort_by(|a, b| a.0.total_cmp(&b.0));
            let last = sides.len() - 1;
            let mut spans: Vec<(f64, f64)> = Vec::new();
            for (k, &(has, _)) in sides.iter().enumerate().filter(|(_, (_, alike))| *alike) {
                let from = if k == 0 { f64::NEG_INFINITY } else { has };
                let to = if k == last { f64::INFINITY } else { has };
                match spans.last_mut().filter(|_| sides[k - 1].1) {
                    Some(span) => span.1 = to,
                    None => spans.push((from, to)),
                }
            }
            self.check(who, spans);
        }
        answer
    }

    fn paying(&mut self) -> &mut Paying {
        let (layer, Layers { of, paid, paying, payers, .. }) = (self.layer, &mut self.layers);
        let at = paying[..*payers].iter().rposition(|p| p.layer == layer).unwrap_or_else(|| {
            if *payers == paying.len() {
                paying.push(Paying::default());
            }
            let one = &mut paying[*payers];
            (one.layer, one.er) = (layer, 0.0);
            one.paid.lines.clear();
            one.paid.converts.clear();
            if let Some(at) = paid.iter().position(|kept| kept.layer == layer) {
                let kept = paid.swap_remove(at);
                one.er = kept.er;
                one.paid.lines.extend(&of[layer].paid[kept.at].lines);
            }
            *payers += 1;
            *payers - 1
        });
        &mut paying[at]
    }
    // What the fight's own effects answer with these layers in them, and the others they looked at.
    fn asked_with<T>(&mut self, with: &[usize], ask: impl FnOnce(&Fight) -> T) -> (T, Vec<usize>) {
        self.layers.with.extend(with);
        let (answer, mut asked) = self.asked(ask);
        self.layers.with.clear();
        asked.retain(|l| !with.contains(l));
        (answer, asked)
    }
    // The same with none of them. Hardly any question looks at one.
    fn asked<T>(&mut self, ask: impl FnOnce(&Fight) -> T) -> (T, Vec<usize>) {
        self.layers.is_asking = true;
        let answer = ask(self);
        self.layers.is_asking = false;
        let asked = if self.layers.asked.get_mut().is_empty() { Vec::new() } else { self.layers.looked_at() };
        (answer, asked)
    }
    // Any two layers it `asked` of have to come to what each does alone, as `sum` puts them on top of `plain`: three or
    // more that are looked at together are taken not to.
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
    // Whether a change of the running effect happens in the layer it runs in, and which others it alone happens in.
    #[inline(always)]
    pub(super) fn layers_where(&mut self, when: &Trigger) -> (bool, Vec<usize>) {
        if self.layer != FIGHT {
            return (when.met(self), Vec::new());
        }
        let (plain, asked) = self.asked(|f| when.met(f));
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
    // What the running effect of the fight pays the running hit, and what it would on top with each layer.
    pub(super) fn pay_fight(&mut self, row: &mut Row) {
        let (effect, word) = (self.effect, self.word);
        let ((), asked) = self.asked(|f| effect.pay(f, row));
        if asked.is_empty() {
            return;
        }
        let lines = |f: &Fight| {
            let mut line = Row { log: Some(Vec::new()), ..Row::new(word) };
            effect.pay(f, &mut line);
            let mut lines: Vec<StatLine> = line.log.unwrap_or_default().into_iter().map(|(_, line)| line).collect();
            lines.sort_by(in_order);
            lines
        };
        let plain = self.asked(lines).0;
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
        let (plain, asked) = self.asked(|f| f.convert_stacks(convert));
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
    // What the running effect pays the running hit, for its layer to keep.
    pub(super) fn pay_beside(&mut self) {
        let mut line = self.layers.line.take().unwrap_or_else(|| Box::new(Row::new(0)));
        line.word = self.word;
        line.log.get_or_insert_default().clear();
        if self.effect.constant() {
            line.pay(self.effect.stats, 1.0);
        }
        line.of[Stat::ER as usize] = 0.0;
        self.effect.pay(self, &mut line);
        let lines = || line.log.iter().flatten().map(|(_, line)| *line);
        if lines().next().is_none() {
            self.layers.line = Some(line);
            return;
        }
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
