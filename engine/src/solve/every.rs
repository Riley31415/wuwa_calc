use std::collections::{BTreeMap, HashMap};

use super::breakplan::{Holds, break_plan, is_planned};
use super::dealt::{Dealt, Rated};
use super::fought::Fought;
use super::loadout::Pick;
use super::play::Play;
use super::search::{Bare, Search, fitted, product, standard_weapon};
use super::team::{Build, Choice, Fights};
use crate::engine::layers::{Check, FIGHT};

// What one member costs: a sequence, a weapon rank with 0 for no signature, and the Matrix.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Price {
    pub sequence: usize,
    pub rank: usize,
    pub matrix: bool,
}
#[derive(Clone)]
pub struct Best {
    pub dps: f64,
    // Whether everybody fills their Energy and shows the Crit Rate they are asked for.
    pub fills: bool,
    pub picks: Vec<Pick>,
    // What each member deals over the whole fight, the Tune Break's left out, and the Tune Break's.
    pub dealt: Vec<f64>,
    pub breaks: f64,
}
// A team's best build at every price: none where nothing of it can be played.
pub struct Every {
    // Each member's.
    pub prices: Vec<Vec<Price>>,
    // By the first member's price, then the second's and so on.
    pub best: Vec<Option<Best>>,
}
impl Every {
    pub fn at(&self, prices: &[Price]) -> Option<&Best> {
        let mut at = 0;
        for (own, price) in self.prices.iter().zip(prices) {
            at = at * own.len() + own.iter().position(|known| known == price)?;
        }
        self.best[at].as_ref()
    }
}

// One way to dress a member at one price.
struct Dressed {
    price: usize,
    pick: Pick,
    bare: Bare,
    choices: Vec<Choice>,
}
// Some of each member's, all of which go the same way as far as is known.
type Group = Vec<Vec<usize>>;
// Which of a member's go the same way beside a fight, whatever the others wear.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Class {
    // The layers they have to have in the fight for another of their own.
    gives: Vec<usize>,
    // Those the fight has to have where somebody else wears what they give way to, and those of the others' that give way
    // to one of these.
    yields: Vec<usize>,
    pushes: Vec<usize>,
    // The first check on their Concerto that nobody else has a part in and they fail.
    fails: Option<usize>,
    // What they add to each of the others.
    adds: Vec<u64>,
}
// Each member's ways to dress beside a fight, by the layers of each.
type Layered = Vec<HashMap<usize, Vec<usize>>>;
struct Classes<'a> {
    play: &'a Play,
    layers: &'a Layered,
    alone: Vec<(usize, &'a Check)>,
    shared: Vec<&'a Check>,
}
impl<'a> Classes<'a> {
    fn new(play: &'a Play, layers: &'a Layered) -> Classes<'a> {
        let has = |own: &HashMap<usize, Vec<usize>>, l: usize| own.values().flatten().any(|&m| m == l);
        let (mut alone, mut shared) = (Vec::new(), Vec::new());
        for check in &play.checks {
            let part = |who: &usize| check.added.iter().any(|&(l, _)| has(&layers[*who], l));
            match (0..layers.len()).filter(part).collect::<Vec<_>>()[..] {
                [who] => alone.push((who, check)),
                _ => shared.push(check),
            }
        }
        Classes { play, layers, alone, shared }
    }
    // The layers that change the fight itself.
    fn stuck(&self, who: usize, at: usize) -> Vec<usize> {
        self.layers[who][&at].iter().copied().filter(|&l| self.play.met(FIGHT, l)).collect()
    }
    fn of(&self, who: usize, at: usize) -> Class {
        let own = &self.layers[who][&at];
        let others = self.layers.iter().enumerate().filter(|(other, _)| *other != who);
        let mut others: Vec<usize> = others.flat_map(|(_, all)| all.values().flatten().copied()).collect();
        others.sort_unstable();
        others.dedup();
        let yields = |l: usize, to: &[usize]| to.iter().any(|&m| self.play.gives_way(l, m));
        let fails = |(of, check): &(usize, &Check)| *of == who && !check.agrees(check.added_by(own));
        Class {
            gives: own.iter().copied().filter(|&l| yields(l, own)).collect(),
            yields: own.iter().copied().filter(|&l| yields(l, &others)).collect(),
            pushes: others.iter().copied().filter(|&l| yields(l, own)).collect(),
            fails: self.alone.iter().position(fails),
            adds: self.shared.iter().map(|check| check.added_by(own).to_bits()).collect(),
        }
    }
    // Whether a team of one of each goes as the fight does.
    fn go_alike(&self, team: &[&Class]) -> bool {
        let pushed = |a: &Class, b: &Class| a.yields.iter().any(|l| b.pushes.contains(l));
        let adds = |k: usize| team.iter().map(|class| f64::from_bits(class.adds[k])).sum();
        team.iter().all(|class| class.gives.is_empty() && class.fails.is_none())
            && !team.iter().any(|a| team.iter().any(|b| pushed(a, b)))
            && self.shared.iter().enumerate().all(|(k, check)| check.agrees(adds(k)))
    }
}
#[derive(Clone, Copy, Default)]
struct Found {
    dps: f64,
    fills: bool,
    // How each member was dressed, on which mainstat, and what they deal but for the Tune Break's.
    on: [(u32, u32, f64); 3],
    breaks: f64,
}
struct Solver<'a, 'b> {
    search: &'a Search<'b>,
    prices: Vec<Vec<Price>>,
    dressed: Vec<Vec<Dressed>>,
    rated: Vec<Rated>,
    best: Vec<Option<Found>>,
}

pub fn every(search: &Search) -> Every {
    let prices: Vec<Vec<Price>> = search
        .team
        .iter()
        .map(|m| {
            let sequences = (m.of.min_sequence()..=m.of.sequences.len()).collect();
            let ranks = (0..=m.of.weapons[0].len()).collect();
            let matrix = if m.of.resonator.matrix.is_some() { vec![0, 1] } else { vec![0] };
            let price = |on: &Vec<usize>| Price { matrix: on[0] > 0, sequence: on[1], rank: on[2] };
            product(&[matrix, sequences, ranks]).iter().map(price).collect()
        })
        .collect();
    let dressed: Vec<Vec<Dressed>> = (0..search.team.len()).map(|who| dress(search, who, &prices[who])).collect();
    let best = vec![None; prices.iter().map(Vec::len).product()];
    let rated = search.team.iter().map(|_| Rated::default()).collect();
    let mut solver = Solver { search, prices, dressed, rated, best };
    solver.solve();
    let picks = |found: Found| {
        let pick = |(all, (at, mainstat, _)): (&Vec<Dressed>, (u32, u32, f64))| Pick {
            mainstat: mainstat as usize,
            ..all[at as usize].pick
        };
        Best {
            dps: found.dps,
            fills: found.fills,
            picks: solver.dressed.iter().zip(found.on).map(pick).collect(),
            dealt: found.on.iter().take(solver.dressed.len()).map(|(.., dealt)| *dealt).collect(),
            breaks: found.breaks,
        }
    };
    let best = solver.best.iter().map(|found| found.map(picks)).collect();
    Every { best, prices: solver.prices }
}
fn dress(search: &Search, who: usize, prices: &[Price]) -> Vec<Dressed> {
    let of = search.team[who].of;
    let mut all = Vec::new();
    for (price, &Price { sequence, rank, matrix }) in prices.iter().enumerate() {
        let weapon = if rank > 0 { 0 } else { standard_weapon(of) };
        for set in search.sets(who) {
            for rotation in 0..of.kit().written[sequence].len() {
                let refinement = rank.saturating_sub(1);
                let pick = fitted(of, Pick { weapon, refinement, set, sequence, rotation, matrix, ..Pick::default() });
                let choices = pick.choices(of).map(|worn| (who, worn)).collect();
                all.push(Dressed { price, pick, bare: Bare::new(of, pick), choices });
            }
        }
    }
    all
}

impl Solver<'_, '_> {
    // One team of a group, for all of them.
    fn first(&self, group: &Group) -> Vec<Build> {
        let first = |(who, own): (usize, &Vec<usize>)| (self.search.team[who].of, self.dressed[who][own[0]].pick);
        group.iter().enumerate().map(first).collect()
    }
    fn solve(&mut self) {
        let mut plans = Fought::default();
        for group in product(&self.by_rotation()) {
            if !self.search.goes_together(&self.first(&group)) {
                continue;
            }
            for (holds, group) in self.by_plan(group, &mut plans) {
                self.play(&group, holds.as_deref());
            }
        }
    }
    // Each member's, those on one rotation and main echo together.
    fn by_rotation(&self) -> Vec<Group> {
        let of_member = |(who, all): (usize, &Vec<Dressed>)| {
            let of = self.search.team[who].of;
            let key = |on: &Dressed| {
                let echo = std::ptr::from_ref(of.sets[on.pick.set].mainslot).addr();
                (of.kit().written[on.pick.sequence][on.pick.rotation], echo)
            };
            sorted_by(0..all.len(), |&at| key(&all[at]))
        };
        self.dressed.iter().enumerate().map(of_member).collect()
    }
    // Apart by when they Tune Break, which goes by everybody's sequence and Matrix.
    fn by_plan(&self, group: Group, plans: &mut Fought) -> Vec<(Option<Holds>, Group)> {
        let planned = |(who, own): (usize, &Vec<usize>)| {
            own.iter().any(|&at| is_planned(&[(self.search.team[who].of, self.dressed[who][at].pick)]))
        };
        if !group.iter().enumerate().any(planned) {
            return vec![(None, group)];
        }
        let level = |who: usize, at: &usize| (self.dressed[who][*at].pick.sequence, self.dressed[who][*at].pick.matrix);
        let levels: Vec<Group> =
            group.into_iter().enumerate().map(|(who, own)| sorted_by(own.into_iter(), |at| level(who, at))).collect();
        let groups = product(&levels);
        for group in &groups {
            plans.expect(&self.first(group));
        }
        let plan = |group: Group| (break_plan(&self.first(&group), plans), group);
        groups.into_iter().map(plan).collect()
    }
    // One fight for as many of them as go the same way, and others for the rest.
    fn play(&mut self, group: &Group, holds: Option<&[usize]>) {
        let play = Fights { holds, ..Fights::default() }.play(&self.first(group), &self.differing(group));
        let layers = |who: usize, at: usize| play.layers_of(&self.dressed[who][at].choices).expect("its own slots");
        let layers: Layered =
            group.iter().enumerate().map(|(who, own)| own.iter().map(|&at| (at, layers(who, at))).collect()).collect();
        let classes = Classes::new(&play, &layers);
        let stuck = |(who, own): (usize, &Vec<usize>)| -> Vec<(bool, Vec<usize>)> {
            let own = sorted_by(own.iter().copied(), |&at| classes.stuck(who, at)).into_iter();
            own.map(|own| (!classes.stuck(who, own[0]).is_empty(), own)).collect()
        };
        let sorted = |(who, own): (usize, &Vec<usize>)| -> Vec<(Class, Vec<usize>)> {
            let own = sorted_by(own.iter().copied(), |&at| classes.of(who, at)).into_iter();
            own.map(|own| (classes.of(who, own[0]), own)).collect()
        };
        let mut again: Vec<Group> = Vec::new();
        // Whatever else is between builds that change the fight shows once they have one of their own.
        let (free, others): (Vec<_>, Vec<_>) = product(&group.iter().enumerate().map(stuck).collect::<Vec<_>>())
            .into_iter()
            .partition(|one| one.iter().all(|(stuck, _)| !stuck));
        again.extend(others.into_iter().map(|one| one.into_iter().map(|(_, own)| own).collect()));
        for free in free {
            for one in product(&free.iter().map(|(_, own)| own).enumerate().map(sorted).collect::<Vec<_>>()) {
                let alike = classes.go_alike(&one.iter().map(|(class, _)| class).collect::<Vec<_>>());
                let group: Group = one.into_iter().map(|(_, own)| own).collect();
                if alike {
                    self.weigh(&play, &group, &layers);
                } else {
                    again.push(group);
                }
            }
        }
        drop(play);
        for group in again {
            self.play(&group, holds);
        }
    }
    // What they wear where they don't all wear the same.
    fn differing(&self, group: &Group) -> Vec<Choice> {
        let mut out = Vec::new();
        for (who, own) in group.iter().enumerate() {
            for slot in 0..self.dressed[who][own[0]].choices.len() {
                let mut here: Vec<Choice> = own.iter().map(|&at| self.dressed[who][at].choices[slot]).collect();
                here.sort_unstable();
                here.dedup();
                if here.len() > 1 {
                    out.extend(here.into_iter().filter(|(_, worn)| !worn.is_nothing()));
                }
            }
        }
        out
    }
    // Every build of these against the best known at its price: all go as that fight does.
    fn weigh(&mut self, play: &Play, group: &Group, layers: &Layered) {
        let Some(seconds) = play.seconds() else { return };
        let n = group.len();
        let worn: Vec<Vec<Vec<usize>>> =
            group.iter().zip(layers).map(|(own, of)| own.iter().map(|at| of[at].clone()).collect()).collect();
        let dealt = |(who, rated): (usize, &mut Rated)| {
            let build = |&at: &usize| {
                let on = &self.dressed[who][at];
                ((self.search.team[who].of, on.pick), &on.bare)
            };
            Dealt::new(play, who, &group[who].iter().map(build).collect::<Vec<_>>(), &worn, rated)
        };
        let dealt: Vec<Dealt> = self.rated.iter_mut().enumerate().map(dealt).collect();
        let count: usize = group.iter().map(Vec::len).product();
        let last = &group[n - 1];
        let mut on = vec![0; n];
        for at in (0..count).step_by(last.len()) {
            let mut rest = at / last.len();
            for who in (0..n - 1).rev() {
                (rest, on[who]) = (rest / group[who].len(), rest % group[who].len());
            }
            on[n - 1] = 0;
            let price = |who: usize, k: usize| self.dressed[who][group[who][k]].price;
            let ahead = (0..n - 1).fold(0, |at, who| at * self.prices[who].len() + price(who, on[who]));
            let base: Vec<usize> = dealt.iter().map(|of| of.place(&on)).collect();
            for (k, &own) in last.iter().enumerate() {
                let of = |who: usize| dealt[who].at(base[who] + dealt[who].step(n - 1, k));
                let all = (0..n).map(of).fold((0.0, true), |sum, one| (sum.0 + one.dealt, sum.1 && one.fills));
                let found = (all.1, all.0 / seconds);
                let best = &mut self.best[ahead * self.prices[n - 1].len() + self.dressed[n - 1][own].price];
                if best.is_some_and(|best| (best.fills, best.dps) >= found) {
                    continue;
                }
                on[n - 1] = k;
                let worn = |who: usize| {
                    let on = (who < n).then(|| (group[who][on[who]], of(who)));
                    on.map_or((0, 0, 0.0), |(at, on)| (at as u32, on.mainstat, on.dealt - on.breaks))
                };
                let breaks = (0..n).map(|who| of(who).breaks).sum();
                *best = Some(Found { fills: found.0, dps: found.1, on: std::array::from_fn(worn), breaks });
            }
        }
    }
}
fn sorted_by<K: Ord>(all: impl Iterator<Item = usize>, key: impl Fn(&usize) -> K) -> Group {
    let mut by: BTreeMap<K, Vec<usize>> = BTreeMap::new();
    all.for_each(|at| by.entry(key(&at)).or_default().push(at));
    by.into_values().collect()
}
