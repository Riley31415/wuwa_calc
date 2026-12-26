use std::collections::HashMap;
use std::rc::Rc;

use super::blow::{Averages, Blow, Hit, Lines};
use super::loadout::Pick;
use super::team::{Build, Choice, Rated, SECTIONS, Scored, Section, add};
use crate::engine::fight::{Fight, Member};
use crate::engine::gauges::Regen;
use crate::engine::layers::{Check, FIGHT, Layers};
use crate::engine::mechanics::{Placed, TUNE_BREAK};
use crate::engine::schedule::Sections;
use crate::engine::stats::{Cast, Scaling};

// One fight, for every build that goes the same way: one wears `core`, and any of `beside` where that has no say in it.
pub struct Play {
    pub placed: Option<Placed>,
    pub core: Vec<Choice>,
    beside: Vec<Choice>,
    layers: Layers,
    pub checks: Vec<Check>,
    played: Result<Sections, String>,
    sections: Vec<Section>,
    regens: Vec<(Regen, f64)>,
    // Each member's.
    pub blows: Vec<Vec<Blow>>,
    // The layers that pay any of their hits or fill their Energy: no other changes what they deal.
    pub reach: Vec<Vec<usize>>,
    rated: HashMap<(usize, Pick, Vec<usize>), (f64, Rc<[Rated]>)>,
    landed: usize,
}
// One that is not played but worked out from two that are, by their layers, and how far it is from the first to the
// second.
pub struct Between {
    pub of: Choice,
    pub ends: [usize; 2],
    pub share: f64,
}
impl Play {
    pub fn new(
        mut f: Fight,
        played: Result<Sections, String>,
        worn: Vec<Choice>,
        mut beside: Vec<Choice>,
        between: &[Between],
    ) -> Play {
        let first = beside.len() + 1;
        beside.extend(between.iter().map(|one| one.of));
        between.iter().for_each(|one| f.layers.put_between(one.ends, one.share));
        let is_core = |own: &Choice| !beside.iter().any(|other| same_slot(own, other));
        let mut play = Play {
            placed: f.placed.take(),
            core: worn.into_iter().filter(is_core).collect(),
            beside,
            layers: Layers::default(),
            checks: f.layers.checks(),
            sections: Vec::new(),
            regens: Vec::new(),
            blows: f.members.iter().map(|_| Vec::new()).collect(),
            reach: Vec::new(),
            rated: HashMap::new(),
            landed: f.hits.len(),
            played,
        };
        if let Ok(sections) = &play.played {
            let closes = sections.starts.iter().skip(1).chain([&sections.end]);
            let section = |(from, to)| Section { seconds: (to - from) as f64 / 60.0, ..Section::default() };
            play.sections = sections.starts.iter().zip(closes).map(section).collect();
            play.blows = sort_blows(&mut f, sections, &mut play.sections, first, between);
        }
        let regen = |m: &mut Member| (std::mem::take(&mut m.regen), m.resonator.max_energy());
        play.regens = f.members.iter_mut().map(regen).collect();
        play.layers = f.layers;
        play.layers.forget_hits();
        let reaches = |who: usize, l: usize| {
            play.fills(who, l) || play.blows[who].iter().any(|blow| blow.added.iter().any(|&(of, _)| of == l))
        };
        let reach = |who| (1..play.layers.of.len()).filter(|&l| reaches(who, l)).collect();
        play.reach = (0..play.blows.len()).map(reach).collect();
        play
    }
    // The layers a build wears beside it, or none where it was played without one of them.
    pub fn layers_of(&self, worn: &[Choice]) -> Option<Vec<usize>> {
        let mut layers = Vec::new();
        for choice in worn {
            match self.beside.iter().position(|beside| beside == choice) {
                Some(at) => layers.push(at + 1),
                None if self.core.contains(choice) => {}
                None if choice.1.is_nothing() && !self.core.iter().any(|own| same_slot(own, choice)) => {}
                None => return None,
            }
        }
        layers.sort_unstable();
        Some(layers)
    }
    // Whether a build with those has all the Concerto the fight went by, and no more.
    pub fn agrees(&self, layers: &[usize]) -> bool {
        self.checks.iter().all(|check| check.agrees(check.added_by(layers)))
    }
    // Those of them the fight has to be played with, as they change it or each other.
    pub fn stuck(&self, layers: &[usize]) -> Vec<Choice> {
        let mut stuck: Vec<usize> = layers.iter().copied().filter(|&l| self.met(FIGHT, l)).collect();
        if stuck.is_empty() {
            stuck.extend(layers.iter().filter(|&&l| layers.iter().any(|&other| self.gives_way(l, other))));
        }
        stuck.into_iter().map(|l| self.beside[l - 1]).collect()
    }
    // Whether these two have to do with each other, and this is the one a fight is to have in it so that the other can
    // stay beside: the one with the fewest to take its place.
    pub fn gives_way(&self, layer: usize, to: usize) -> bool {
        let rivals = |l: usize| self.beside.iter().filter(|own| same_slot(own, &self.beside[l - 1])).count();
        let order = |l: usize| (rivals(l), self.beside[l - 1]);
        layer != to && self.met(layer, to) && order(layer) < order(to)
    }

    pub fn scored(&mut self, team: &[Build], layers: &[usize], averages: &mut [Averages]) -> Result<Scored, String> {
        self.played.as_ref().map_err(String::clone)?;
        let seconds = self.seconds().unwrap_or_default();
        let (needs, rated) = team
            .iter()
            .zip(averages)
            .enumerate()
            .map(|(who, (build, averages))| self.member(who, build, layers, averages))
            .unzip();
        Ok(Scored { seconds, sections: self.sections.clone(), rated, needs, hits: self.landed })
    }
    // The ER a member needs, and what they deal.
    fn member(&mut self, who: usize, build: &Build, layers: &[usize], averages: &mut Averages) -> (f64, Rc<[Rated]>) {
        let own: Vec<usize> = self.reach[who].iter().copied().filter(|l| layers.contains(l)).collect();
        let key = (who, Pick { mainstat: 0, ..build.1 }, own);
        if let Some(known) = self.rated.get(&key) {
            return known.clone();
        }
        let need = self.need(who, &key.2);
        let rated = (need, self.rate(who, build, need, &key.2, averages).into());
        self.rated.entry(key).or_insert(rated).clone()
    }
    // The ER a member needs with those layers.
    pub fn need(&self, who: usize, layers: &[usize]) -> f64 {
        let (regen, max) = &self.regens[who];
        let extras = layers.iter().flat_map(|&l| &self.layers.of[l].energy).filter(|extra| extra.who == who);
        regen.with(extras).need(*max)
    }
    pub fn fills(&self, who: usize, layer: usize) -> bool {
        self.layers.of[layer].energy.iter().any(|extra| extra.who == who)
    }
    pub fn met(&self, a: usize, b: usize) -> bool {
        self.layers.met(a, b)
    }
    pub fn seconds(&self) -> Option<f64> {
        self.played.as_ref().ok().map(|sections| sections.end as f64 / 60.0)
    }
    fn rate(&self, who: usize, build: &Build, need: f64, layers: &[usize], averages: &mut Averages) -> Vec<Rated> {
        let (outfit, er) = averages.outfits.place(build.0, build.1, need, 0..build.0.kit().mainstats.len());
        let mut sums = vec![[0.0; SECTIONS * 2]; er.len()];
        for blow in &self.blows[who] {
            for (hit, each) in blow.hits.iter().zip(averages.of(blow, layers, outfit).chunks(er.len())) {
                for (sum, each) in sums.iter_mut().zip(each) {
                    hit.landed.iter().for_each(|&(at, times)| sum[at] += each * times);
                }
            }
        }
        let by_section = |sum: [f64; SECTIONS * 2]| std::array::from_fn(|k| [sum[k], sum[SECTIONS + k]]);
        er.into_iter().zip(sums).map(|(er, sum)| Rated { er, dealt: by_section(sum) }).collect()
    }
}
fn same_slot(a: &Choice, b: &Choice) -> bool {
    a.0 == b.0 && a.1.slot() == b.1.slot()
}
// `first`: the layer of the first of those in `between`.
fn sort_blows(
    f: &mut Fight,
    played: &Sections,
    sections: &mut [Section],
    first: usize,
    between: &[Between],
) -> Vec<Vec<Blow>> {
    let mut hits: Vec<Vec<Hit>> = Vec::new();
    let mut known: HashMap<(usize, usize, Scaling, &[(usize, usize)]), usize> = HashMap::new();
    for landed in &f.hits {
        let row = &f.rows[landed.row];
        // An Outro's hits belong past its handoff; any other on the frame a section closes stays in it.
        let outro = row.press.cast == Cast::Outro;
        if landed.at > played.end || outro && landed.at == played.end {
            continue;
        }
        let mut k = played.starts.partition_point(|&start| start <= landed.at) - 1;
        if k > 0 && landed.at == played.starts[k] && !outro && row.section == k - 1 {
            k -= 1;
        }
        let breaks = row.press.is(&TUNE_BREAK);
        add(&mut sections[k].by_source, if breaks { f.members.len() } else { landed.who }, 0.0);
        let key = (landed.who, landed.paid, landed.scaling, &f.layers.hits[landed.beside.clone()]);
        let at = *known.entry(key).or_insert_with(|| {
            hits.push(Vec::new());
            hits.len() - 1
        });
        let hits = &mut hits[at];
        let at = hits.iter().position(|hit| hit.mv == landed.mv).unwrap_or_else(|| {
            hits.push(Hit { mv: landed.mv, landed: Vec::new() });
            hits.len() - 1
        });
        let (landed, section) = (&mut hits[at].landed, if breaks { SECTIONS + k } else { k });
        match landed.iter_mut().find(|(of, _)| *of == section) {
            Some((_, times)) => *times += 1.0,
            None => landed.push((section, 1.0)),
        }
    }
    let mut sorted: Vec<_> = known.into_iter().collect();
    sorted.sort_unstable_by_key(|(_, at)| *at);
    let mut blows: Vec<Vec<Blow>> = f.members.iter().map(|_| Vec::new()).collect();
    for ((who, paid, scaling, added), at) in sorted {
        let paid = f.members[who].paid[paid].clone();
        let paid_word = paid.row.word;
        let lines = |&(l, at): &(usize, usize)| (l, Lines::new(paid_word, &f.layers.of[l].paid[at]));
        let paid_by = |l: usize| added.iter().find(|(own, _)| *own == l).map(|&(l, at)| &f.layers.of[l].paid[at]);
        let mut added: Vec<(usize, Lines)> = added.iter().map(lines).collect();
        for (layer, one) in (first..).zip(between) {
            let ends = one.ends.map(paid_by);
            match ends {
                [None, None] => {}
                [Some(low), Some(high)] if let Some(paid) = low.towards(high, one.share) => {
                    added.push((layer, Lines::new(paid_word, &paid)));
                }
                _ => f.layers.meet(FIGHT, layer),
            }
        }
        blows[who].push(Blow::new(paid, scaling, added, std::mem::take(&mut hits[at])));
    }
    blows
}
