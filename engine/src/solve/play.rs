use std::collections::HashMap;
use std::rc::Rc;

use super::blow::{Averages, Blows, Sorted};
use super::loadout::Pick;
use super::print::ByParts;
use super::team::{Build, Choice, Rated, SECTIONS, Scored, Section, add};
use crate::engine::fight::{Fight, Member};
use crate::engine::gauges::Regen;
use crate::engine::layers::{Check, Extra, FIGHT};
use crate::engine::mechanics::{Placed, TUNE_BREAK};
use crate::engine::schedule::Sections;
use crate::engine::stats::Cast;

// One fight, for every build that goes the same way: one wears `core`, and any of `beside` where that has no say in it.
pub struct Play {
    pub placed: Placed,
    pub core: Vec<Choice>,
    pub beside: Vec<Choice>,
    energy: Vec<(usize, Extra)>,
    met: Vec<bool>,
    pub checks: Vec<Check>,
    played: Result<Sections, String>,
    sections: Rc<[Section]>,
    regens: Vec<(Regen, f64)>,
    pub blows: Blows,
    // The layers that pay any of their hits or fill their Energy: no other changes what they deal.
    pub reach: Vec<Vec<usize>>,
    rated: HashMap<(usize, Pick, Vec<usize>), (f64, Rc<[Rated]>), ByParts>,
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
        f: &mut Fight,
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
            placed: std::mem::take(&mut f.placed),
            core: worn.into_iter().filter(is_core).collect(),
            beside,
            energy: Vec::new(),
            met: Vec::new(),
            checks: f.layers.checks(),
            sections: Rc::default(),
            regens: Vec::new(),
            blows: Blows::default(),
            reach: Vec::new(),
            rated: HashMap::default(),
            landed: f.hits.len(),
            played,
        };
        if let Ok(sections) = &play.played {
            let closes = sections.starts.iter().skip(1).chain([&sections.end]);
            let section = |(from, to)| Section { seconds: (to - from) as f64 / 60.0, ..Section::default() };
            let mut own: Vec<Section> = sections.starts.iter().zip(closes).map(section).collect();
            play.blows = sort_blows(f, sections, &mut own, first, between);
            play.sections = own.into();
        }
        let regen = |m: &mut Member| (std::mem::take(&mut m.regen), m.resonator.max_energy());
        play.regens = f.members.iter_mut().map(regen).collect();
        (play.energy, play.met) = f.layers.energy_and_met();
        let reaches = |who: usize, l: usize| {
            play.fills(who, l) || play.blows.of(who).any(|blow| blow.added().iter().any(|&(of, _)| of == l))
        };
        let reach = |who| (1..=play.beside.len()).filter(|&l| reaches(who, l)).collect();
        play.reach = (0..f.members.len()).map(reach).collect();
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
    pub fn steering(&self) -> impl Iterator<Item = Choice> {
        self.beside.iter().enumerate().filter(|(at, _)| self.met(FIGHT, at + 1)).map(|(_, choice)| *choice)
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
        let given = |l: usize| self.energy.iter().filter(move |(of, extra)| *of == l && extra.who == who);
        regen.with(layers.iter().flat_map(|&l| given(l)).map(|(_, extra)| extra)).need(*max)
    }
    pub fn fills(&self, who: usize, layer: usize) -> bool {
        self.energy.iter().any(|(of, extra)| *of == layer && extra.who == who)
    }
    pub fn met(&self, a: usize, b: usize) -> bool {
        self.met[a * (self.beside.len() + 1) + b]
    }
    pub fn seconds(&self) -> Option<f64> {
        self.played.as_ref().ok().map(|sections| sections.end as f64 / 60.0)
    }
    fn rate(&self, who: usize, build: &Build, need: f64, layers: &[usize], averages: &mut Averages) -> Vec<Rated> {
        let (outfit, er) = averages.outfits.place(build.0, build.1, need, 0..build.0.kit().mainstats.len());
        let wide = er.len();
        // By section, then by main stat.
        let mut sums = vec![0.0; SECTIONS * 2 * wide];
        let mut on = vec![false; self.beside.len() + 1];
        layers.iter().for_each(|&layer| on[layer] = true);
        let mut worn = Vec::new();
        for blow in self.blows.of(who) {
            blow.worn(&on, &mut worn);
            for (hit, each) in blow.hits().iter().zip(averages.of(blow, &worn, outfit).chunks_exact(wide)) {
                for (at, &times) in hit.landed.iter().enumerate().filter(|(_, times)| **times > 0) {
                    let times = f64::from(times);
                    sums[at * wide..][..wide].iter_mut().zip(each).for_each(|(sum, each)| *sum += each * times);
                }
            }
        }
        let sum = |k: usize, on: usize| sums[k * wide + on];
        let by_section = |on| std::array::from_fn(|k| [sum(k, on), sum(SECTIONS + k, on)]);
        er.into_iter().enumerate().map(|(on, er)| Rated { er, dealt: by_section(on) }).collect()
    }
}
fn same_slot(a: &Choice, b: &Choice) -> bool {
    a.0 == b.0 && a.1.slot() == b.1.slot()
}
// `first`: the layer of the first of those in `between`.
fn sort_blows(f: &Fight, played: &Sections, sections: &mut [Section], first: usize, between: &[Between]) -> Blows {
    let mut hits = Vec::with_capacity(f.hits.len());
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
        add(&mut sections[k].by_source, if breaks { f.members.len() } else { f.alike[landed.alike].who }, 0.0);
        hits.push(Sorted { alike: landed.alike, mv: landed.mv, section: if breaks { SECTIONS + k } else { k } });
    }
    Blows::new(f, hits, |alike| {
        let paid = &f.layers.hits[alike.beside.clone()];
        let paid_by = |l: usize| paid.iter().find(|(own, _)| *own == l).map(|&(l, at)| &f.layers.of[l].paid[at]);
        let added = |(layer, one): (usize, &Between)| match one.ends.map(paid_by) {
            [None, None] => None,
            [Some(low), Some(high)] if let Some(paid) = low.towards(high, one.share) => Some((layer, paid)),
            _ => {
                f.layers.meet(FIGHT, layer);
                None
            }
        };
        (first..).zip(between).filter_map(added).collect()
    })
}
