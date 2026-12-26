use std::collections::HashMap;
use std::rc::Rc;

use super::loadout::Pick;
use super::team::{Build, Choice, Echoes, Rated, SECTIONS, Scored, Section, add, echoes};
use crate::engine::fight::{Fight, Member};
use crate::engine::gauges::Regen;
use crate::engine::layers::{FIGHT, Layers};
use crate::engine::mechanics::{Placed, TUNE_BREAK};
use crate::engine::schedule::Sections;
use crate::engine::stats::{Cast, Paid, Row, Scaling, dealt};

// Hits alike in all but when they land, and how many land in each section: the Tune Break's apart.
struct Blow {
    hit: Hit,
    // By layer, and which of all it ever paid.
    paid: Vec<(usize, usize)>,
    landed: [[f64; 2]; SECTIONS],
}
// What a hit is in the fight itself.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct Hit {
    // In its member's.
    paid: usize,
    mv: u64,
    scaling: Scaling,
}
// One fight, for every build that goes the same way: one wears `core`, and any of `beside` where that has no say in it.
pub struct Play {
    pub placed: Option<Placed>,
    pub core: Vec<Choice>,
    beside: Vec<Choice>,
    layers: Layers,
    played: Result<Sections, String>,
    sections: Vec<Section>,
    regens: Vec<(Regen, f64)>,
    // Each member's.
    paid: Vec<Vec<Paid>>,
    blows: Vec<Vec<Blow>>,
    // The layers that pay any of their hits or fill their Energy: no other changes what they deal.
    reach: Vec<Vec<usize>>,
    rated: HashMap<(usize, Pick, Vec<usize>), (f64, Rc<[Rated]>)>,
    landed: usize,
}
impl Play {
    pub fn new(mut f: Fight, played: Result<Sections, String>, worn: Vec<Choice>, beside: Vec<Choice>) -> Play {
        let is_core = |(who, worn): &Choice| !beside.iter().any(|(on, other)| on == who && other.slot() == worn.slot());
        let mut play = Play {
            placed: f.placed.take(),
            core: worn.into_iter().filter(is_core).collect(),
            beside,
            layers: Layers::default(),
            sections: Vec::new(),
            regens: Vec::new(),
            paid: f.members.iter_mut().map(|m| std::mem::take(&mut m.paid)).collect(),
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
            sort_blows(&f, sections, &mut play.sections, &mut play.blows);
        }
        let regen = |m: &mut Member| (std::mem::take(&mut m.regen), m.resonator.max_energy());
        play.regens = f.members.iter_mut().map(regen).collect();
        play.layers = f.layers;
        play.layers.hits = Vec::new();
        let reaches = |who: usize, l: usize| {
            play.layers.of[l].energy.iter().any(|extra| extra.who == who)
                || play.blows[who].iter().any(|blow| blow.paid.iter().any(|&(of, _)| of == l))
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
                None => return None,
            }
        }
        layers.sort_unstable();
        Some(layers)
    }
    // Those of them the fight has to be played with, as they change it or each other.
    pub fn stuck(&self, layers: &[usize]) -> Vec<Choice> {
        let meets = |&&l: &&usize| layers.iter().any(|&other| other != l && self.layers.met(l, other));
        let mut stuck: Vec<&usize> = layers.iter().filter(|&&l| self.layers.met(FIGHT, l)).collect();
        if stuck.is_empty() {
            stuck = layers.iter().filter(meets).collect();
        }
        stuck.into_iter().map(|&l| self.beside[l - 1]).collect()
    }

    pub fn scored(&mut self, team: &[Build], layers: &[usize]) -> Result<Scored, String> {
        let seconds = self.played.as_ref().map_err(String::clone)?.end as f64 / 60.0;
        let (needs, rated) = team.iter().enumerate().map(|(who, build)| self.member(who, build, layers)).unzip();
        Ok(Scored { seconds, sections: self.sections.clone(), rated, needs, hits: self.landed })
    }
    // The ER a member needs, and what they deal.
    fn member(&mut self, who: usize, build: &Build, layers: &[usize]) -> (f64, Rc<[Rated]>) {
        let own: Vec<usize> = self.reach[who].iter().copied().filter(|l| layers.contains(l)).collect();
        let key = (who, Pick { mainstat: 0, ..build.1 }, own);
        if let Some(known) = self.rated.get(&key) {
            return known.clone();
        }
        let (regen, max) = &self.regens[who];
        let extras = key.2.iter().flat_map(|&l| &self.layers.of[l].energy).filter(|extra| extra.who == who);
        let need = regen.with(extras).need(*max);
        let rated = (need, self.rate(who, build, need, &key.2).into());
        self.rated.entry(key).or_insert(rated).clone()
    }
    fn rate(&self, who: usize, &(of, pick): &Build, need: f64, layers: &[usize]) -> Vec<Rated> {
        let on = |mainstat: usize| echoes(&(of, Pick { mainstat, ..pick }), need);
        let worn: Vec<Echoes> = (0..of.kit().mainstats.len()).map(on).collect();
        let mut rated: Vec<Rated> = worn.iter().map(|on| Rated { er: on.er, ..Rated::default() }).collect();
        // What each wears comes to, by the tags of the hit.
        let mut by_word: Vec<(u32, Vec<Row>)> = Vec::new();
        for ((hit, paid), landed) in self.alike(who, layers) {
            let mut own = self.paid[who][hit.paid].clone();
            for (l, at) in paid {
                let added = &self.layers.of[l].paid[at];
                own.row.pay(&added.lines, 1.0);
                own.converts.extend(&added.converts);
            }
            own.converts.sort_by_key(|(convert, _)| convert.late);
            let (turned, word) = (own.turned(), own.row.word);
            let at = by_word.iter().position(|(of, _)| *of == word).unwrap_or_else(|| {
                by_word.push((word, worn.iter().map(|on| Row::paid(word, &on.lines)).collect()));
                by_word.len() - 1
            });
            for (on, echoes) in rated.iter_mut().zip(&by_word[at].1) {
                let each = dealt(hit.scaling, f64::from_bits(hit.mv), &own.on(&turned, echoes)).average();
                let times = landed.iter().flatten();
                on.dealt.iter_mut().flatten().zip(times).for_each(|(sum, times)| *sum += each * times);
            }
        }
        rated
    }
    // A member's blows, as many as differ on this build.
    fn alike(&self, who: usize, layers: &[usize]) -> HashMap<(Hit, Vec<(usize, usize)>), [[f64; 2]; SECTIONS]> {
        let mut all: HashMap<_, [[f64; 2]; SECTIONS]> = HashMap::new();
        for blow in &self.blows[who] {
            let paid: Vec<(usize, usize)> = blow.paid.iter().copied().filter(|(l, _)| layers.contains(l)).collect();
            let sums = all.entry((blow.hit, paid)).or_default().iter_mut().flatten();
            sums.zip(blow.landed.iter().flatten()).for_each(|(sum, times)| *sum += times);
        }
        all
    }
}
fn sort_blows(f: &Fight, played: &Sections, sections: &mut [Section], blows: &mut [Vec<Blow>]) {
    let mut known: HashMap<(usize, Hit, &[(usize, usize)]), usize> = HashMap::new();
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
        let hit = Hit { paid: landed.paid, mv: landed.mv.to_bits(), scaling: landed.scaling };
        let (paid, own) = (&f.layers.hits[landed.beside.clone()], &mut blows[landed.who]);
        let at = *known.entry((landed.who, hit, paid)).or_insert_with(|| {
            own.push(Blow { hit, paid: paid.to_vec(), landed: Default::default() });
            own.len() - 1
        });
        own[at].landed[k][usize::from(breaks)] += 1.0;
    }
}
