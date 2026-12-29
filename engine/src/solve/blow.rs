use std::collections::HashMap;
use std::ops::Range;
use std::rc::Rc;

use super::outfits::Outfits;
use super::print::{ByPrint, Print};
use super::team::SECTIONS;
use crate::engine::columns::{Added, Columns, Extra};
use crate::engine::effect::Convert;
use crate::engine::fight::Fight;
use crate::engine::layers;
use crate::engine::stats::{Adds, Alike, Converts, Factors, Paid, Row, adds};
use crate::engine::totals::{Counts, Light, Stand, Together, Totals};

#[derive(Default)]
pub struct Blows {
    all: Vec<Struck>,
    hits: Vec<Hit>,
    paid: Vec<(Row, Range<usize>)>,
    // What each layer adds to a blow, a place in `lines`.
    added: Vec<(usize, usize)>,
    lines: Vec<Lines>,
    adds: Adds,
    converts: Converts,
}
struct Struck {
    who: usize,
    paid: usize,
    added: Range<usize>,
    hits: Range<usize>,
    // With none of what the layers add.
    alone: Factors,
    print: Print,
}
// Hits on the same stats, whatever is worn beside the fight.
#[derive(Clone, Copy)]
pub struct Blow<'a> {
    of: &'a Blows,
    own: &'a Struck,
}
struct Lines {
    adds: Range<usize>,
    converts: Range<usize>,
    print: Print,
}
#[derive(Clone, Copy)]
pub struct Hit {
    pub mv: f64,
    // How many land in each section, those of the Tune Break after the others.
    pub landed: [u32; SECTIONS * 2],
}
impl Hit {
    // How many are a Tune Break's, or how many aren't.
    pub fn times(&self, breaks: bool) -> f64 {
        let from = if breaks { SECTIONS } else { 0 };
        f64::from(self.landed[from..from + SECTIONS].iter().sum::<u32>())
    }
}
// What each way to dress is to one blow, everybody's ways in turn.
pub struct Laid {
    pub light: Vec<Light>,
    // By place in `added`, whether where the hits stand goes by it.
    heavy: Vec<bool>,
    // How far along each way is among all that stand apart, and how many those are.
    pub step: Vec<usize>,
    pub size: usize,
}
fn parts(converts: &[(&'static Convert, f64)]) -> impl Iterator<Item = u64> {
    converts.iter().flat_map(|(convert, stacks)| [std::ptr::from_ref(*convert).addr() as u64, stacks.to_bits()])
}
pub struct Sorted {
    pub alike: usize,
    pub mv: f64,
    pub section: usize,
}
impl Blows {
    pub fn new(
        f: &Fight,
        mut sorted: Vec<Sorted>,
        not_played: impl Fn(&Alike) -> Vec<(usize, layers::Added)>,
    ) -> Blows {
        sorted.sort_unstable_by(|a, b| a.alike.cmp(&b.alike).then(a.mv.total_cmp(&b.mv)));
        let mut blows = Blows::default();
        let mut paid_at = HashMap::new();
        let mut lines_at = HashMap::new();
        for own in sorted.chunk_by(|a, b| a.alike == b.alike) {
            let alike = &f.alike[own[0].alike];
            let paid = *paid_at.entry((alike.who, alike.paid)).or_insert_with(|| blows.pay(f.paid(alike)));
            let word = blows.paid[paid].0.word;
            let (added_from, hits_from) = (blows.added.len(), blows.hits.len());
            for &(layer, at) in &f.layers.hits[alike.beside.clone()] {
                let known = lines_at.entry((layer, at, word));
                let lines = *known.or_insert_with(|| blows.add(word, &f.layers.of[layer].paid[at]));
                blows.added.push((layer, lines));
            }
            for (layer, added) in not_played(alike) {
                let lines = blows.add(word, &added);
                blows.added.push((layer, lines));
            }
            for same in own.chunk_by(|a, b| a.mv == b.mv) {
                let mut landed = [0; SECTIONS * 2];
                same.iter().for_each(|hit| landed[hit.section] += 1);
                blows.hits.push(Hit { mv: same[0].mv, landed });
            }
            let (row, converts) = &blows.paid[paid];
            let stats = row.of.iter().map(|n| n.to_bits()).chain(parts(&blows.converts[converts.clone()]));
            let mvs = blows.hits[hits_from..].iter().map(|hit| hit.mv.to_bits());
            let print = Print::of([u64::from(word), alike.scaling as u64].into_iter().chain(stats).chain(mvs));
            let alone = Factors::new(alike.scaling, row);
            let (added, hits) = (added_from..blows.added.len(), hits_from..blows.hits.len());
            blows.all.push(Struck { who: alike.who, paid, added, hits, alone, print });
        }
        blows
    }
    fn pay(&mut self, paid: &Paid) -> usize {
        let from = self.converts.len();
        self.converts.extend(&paid.converts);
        self.paid.push((paid.row.clone(), from..self.converts.len()));
        self.paid.len() - 1
    }
    fn add(&mut self, word: u32, added: &layers::Added) -> usize {
        let (adds_from, converts_from) = (self.adds.len(), self.converts.len());
        self.adds.extend(adds(word, &added.lines));
        self.converts.extend(&added.converts);
        let own = self.adds[adds_from..].iter().flat_map(|&(stat, n)| [stat as u64, n.to_bits()]);
        let print = Print::of(own.chain(parts(&added.converts)));
        let (adds, converts) = (adds_from..self.adds.len(), converts_from..self.converts.len());
        self.lines.push(Lines { adds, converts, print });
        self.lines.len() - 1
    }
    pub fn of(&self, who: usize) -> impl Iterator<Item = Blow<'_>> {
        self.all.iter().filter(move |own| own.who == who).map(|own| Blow { of: self, own })
    }
    fn extra(&self, lines: &Lines) -> Extra<'_> {
        Extra { adds: &self.adds[lines.adds.clone()], converts: &self.converts[lines.converts.clone()] }
    }
}
impl<'a> Blow<'a> {
    pub fn word(self) -> u32 {
        self.of.paid[self.own.paid].0.word
    }
    pub fn added(self) -> &'a [(usize, usize)] {
        &self.of.added[self.own.added.clone()]
    }
    pub fn hits(self) -> &'a [Hit] {
        &self.of.hits[self.own.hits.clone()]
    }
    fn paid(self) -> (&'a Row, &'a [(&'static Convert, f64)], &'a Factors) {
        let (row, converts) = &self.of.paid[self.own.paid];
        (row, &self.of.converts[converts.clone()], &self.own.alone)
    }
    fn lines(self, at: usize) -> &'a Lines {
        &self.of.lines[self.added()[at].1]
    }
    fn extra(self, at: usize) -> Extra<'a> {
        self.of.extra(self.lines(at))
    }
    // What the layers add that are among these.
    fn worn(self, layers: &[usize]) -> impl Iterator<Item = &'a Lines> {
        self.added().iter().filter(|(l, _)| layers.contains(l)).map(|&(_, lines)| &self.of.lines[lines])
    }
    // Each hit's in turn, on what these layers add: by what they wear and what their mainstats come to.
    fn averages(self, layers: &[usize], echoes: &[Rc<Added>], columns: &mut Columns, out: &mut Vec<f64>) {
        let extras = |_| self.worn(layers).map(|lines| self.of.extra(lines));
        columns.averages(self.paid(), extras, echoes, self.hits().iter().map(|hit| hit.mv), out);
    }
    // Of everything these hits come to, whatever is worn.
    pub fn print(self, hits: Together) -> Print {
        let added = self.added().iter().map(|&(_, lines)| self.of.lines[lines].print);
        added.fold(self.own.print, Print::and).with(hits.mv.to_bits()).with(hits.hits.to_bits())
    }
    // `worn`: by member, a place in `added` for each layer of each of their ways to dress. `echoed`: the stats some outfit
    // adds to.
    pub fn laid(self, worn: &[Vec<Vec<usize>>], echoed: u64) -> Laid {
        let (added, (_, converts, alone)) = (self.added().len(), self.paid());
        let layers = (0..added).flat_map(|at| self.extra(at).converts);
        let converts = converts.iter().chain(layers).map(|&(convert, _)| convert);
        let counts = Counts::new(alone.scaling(), self.word(), converts, echoed);
        let heavy: Vec<bool> = (0..added).map(|at| counts.is_heavy(&self.extra(at))).collect();
        let own: Vec<Light> = (0..added).map(|at| counts.light(&self.extra(at))).collect();
        let mut laid = Laid { light: Vec::new(), heavy, step: Vec::new(), size: 1 };
        let mut apart: Vec<&Vec<usize>> = Vec::new();
        for ways in worn {
            apart.clear();
            for way in ways {
                let mut sum = [0.0; 7];
                for &at in way.iter().filter(|&&at| !laid.heavy[at]) {
                    sum.iter_mut().zip(own[at]).for_each(|(sum, own)| *sum += own);
                }
                laid.light.push(sum);
                let is_heavy = |at: &&usize| laid.heavy[**at];
                let is_known = |one: &&Vec<usize>| one.iter().filter(is_heavy).eq(way.iter().filter(is_heavy));
                let known = apart.iter().position(is_known).unwrap_or_else(|| {
                    apart.push(way);
                    apart.len() - 1
                });
                laid.step.push(laid.size * known);
            }
            laid.size *= apart.len();
        }
        laid
    }
    // With only the heavy layers of those worn.
    pub fn stand(
        self,
        laid: &Laid,
        worn: impl Iterator<Item = usize>,
        echoes: &Added,
        hits: Together,
        totals: &mut Totals,
    ) -> Stand {
        totals.stand(self.paid(), worn.filter(|&at| laid.heavy[at]).map(|at| self.extra(at)), echoes, hits)
    }
    // Those of the Tune Break, or all the others.
    pub fn together(self, breaks: bool) -> Together {
        let none = Together { mv: 0.0, hits: 0.0 };
        self.hits().iter().fold(none, |sum, hit| {
            let times = hit.times(breaks);
            Together { mv: sum.mv + hit.mv * times, hits: sum.hits + times }
        })
    }
}

// How many averages are kept at most.
const KEPT: usize = 1 << 23;

// What one member's hits deal, whatever fight they are in.
#[derive(Default)]
pub struct Averages {
    pub outfits: Outfits,
    at: HashMap<Print, usize, ByPrint>,
    all: Vec<f64>,
    columns: Columns,
}
impl Averages {
    // A blow's with those layers: each hit's in turn, on all of the outfit's mainstats.
    pub fn of(&mut self, blow: Blow, layers: &[usize], outfit: usize) -> &[f64] {
        let print = blow.worn(layers).fold(blow.own.print, |print, lines| print.and(lines.print)).with(outfit as u64);
        let wide = self.outfits.mainstats(outfit);
        if self.all.len() > KEPT {
            self.at.clear();
            self.all.clear();
        }
        let from = *self.at.entry(print).or_insert_with(|| {
            let from = self.all.len();
            let echoes = self.outfits.columns(outfit, blow.word());
            blow.averages(layers, &[echoes], &mut self.columns, &mut self.all);
            from
        });
        &self.all[from..from + blow.hits().len() * wide]
    }
}
