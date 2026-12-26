use std::collections::HashMap;
use std::rc::Rc;

use super::outfits::Outfits;
use super::print::{ByPrint, Print};
use super::team::SECTIONS;
use crate::engine::columns::{Added, Columns, Extra};
use crate::engine::layers;
use crate::engine::stats::{Adds, Converts, Factors, Paid, Scaling, adds};
use crate::engine::totals::{Counts, Light, Stand, Together, Totals};

// Hits on the same stats, whatever is worn beside the fight.
pub struct Blow {
    paid: Paid,
    // What each layer adds.
    pub added: Vec<(usize, Lines)>,
    pub hits: Vec<Hit>,
    // With none of them.
    alone: Factors,
    print: Print,
}
pub struct Lines {
    adds: Adds,
    converts: Converts,
    print: Print,
}
#[derive(Clone)]
pub struct Hit {
    pub mv: f64,
    // How many land in each section, those of the Tune Break after the others.
    pub landed: Vec<(usize, f64)>,
}
impl Hit {
    // How many are a Tune Break's, or how many aren't.
    pub fn times(&self, breaks: bool) -> f64 {
        self.landed.iter().filter(|(section, _)| (*section >= SECTIONS) == breaks).map(|(_, times)| times).sum()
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
fn parts(converts: &Converts) -> impl Iterator<Item = u64> {
    converts.iter().flat_map(|(convert, stacks)| [std::ptr::from_ref(*convert).addr() as u64, stacks.to_bits()])
}
impl Lines {
    pub fn new(word: u32, added: &layers::Added) -> Lines {
        let (adds, converts) = (adds(word, &added.lines), added.converts.clone());
        let print = adds.iter().flat_map(|&(stat, n)| [stat as u64, n.to_bits()]).chain(parts(&converts));
        Lines { print: Print::of(print), adds, converts }
    }
}
impl Blow {
    pub fn word(&self) -> u32 {
        self.paid.row.word
    }
    pub fn new(paid: Paid, scaling: Scaling, added: Vec<(usize, Lines)>, mut hits: Vec<Hit>) -> Blow {
        hits.sort_by(|a, b| a.mv.total_cmp(&b.mv));
        let stats = paid.row.of.iter().map(|n| n.to_bits()).chain(parts(&paid.converts));
        let print = [u64::from(paid.row.word), scaling as u64].into_iter().chain(stats);
        let print = Print::of(print.chain(hits.iter().map(|hit| hit.mv.to_bits())));
        let alone = Factors::new(scaling, &paid.row);
        Blow { paid, added, hits, alone, print }
    }
    // Which of what the layers add they pay with these: a place in `added` for each.
    pub fn worn(&self, layers: &[usize]) -> Vec<usize> {
        self.added.iter().enumerate().filter(|(_, (l, _))| layers.contains(l)).map(|(at, _)| at).collect()
    }
    // Each hit's in turn, on everything: by way to dress, what they wear and what their mainstats come to.
    pub fn averages(&self, worn: &[Vec<usize>], echoes: &[Rc<Added>], columns: &mut Columns, out: &mut Vec<f64>) {
        let extra = |&at: &usize| Extra { adds: &self.added[at].1.adds, converts: &self.added[at].1.converts };
        let own = (&self.paid.row, &self.paid.converts, &self.alone);
        columns.averages(own, |on| worn[on].iter().map(extra), echoes, self.hits.iter().map(|hit| hit.mv), out);
    }
    // Of everything these hits come to, whatever is worn.
    pub fn print(&self, hits: Together) -> Print {
        let print = self.added.iter().fold(self.print, |print, (_, lines)| print.and(lines.print));
        print.with(hits.mv.to_bits()).with(hits.hits.to_bits())
    }
    fn extra(&self, at: usize) -> Extra<'_> {
        Extra { adds: &self.added[at].1.adds, converts: &self.added[at].1.converts }
    }
    // `worn`: by member, a place in `added` for each layer of each of their ways to dress. `echoed`: the stats some outfit
    // adds to.
    pub fn laid(&self, worn: &[Vec<Vec<usize>>], echoed: u64) -> Laid {
        let layers = self.added.iter().flat_map(|(_, lines)| &lines.converts);
        let converts = self.paid.converts.iter().chain(layers).map(|&(convert, _)| convert);
        let counts = Counts::new(self.alone.scaling(), self.word(), converts, echoed);
        let heavy: Vec<bool> = (0..self.added.len()).map(|at| counts.is_heavy(&self.extra(at))).collect();
        let own: Vec<Light> = (0..self.added.len()).map(|at| counts.light(&self.extra(at))).collect();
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
        &self,
        laid: &Laid,
        worn: impl Iterator<Item = usize>,
        echoes: &Added,
        hits: Together,
        totals: &mut Totals,
    ) -> Stand {
        let heavy = worn.filter(|&at| laid.heavy[at]).map(|at| self.extra(at));
        totals.stand((&self.paid.row, &self.paid.converts, &self.alone), heavy, echoes, hits)
    }
    // Those of the Tune Break, or all the others.
    pub fn together(&self, breaks: bool) -> Together {
        let none = Together { mv: 0.0, hits: 0.0 };
        self.hits.iter().fold(none, |sum, hit| {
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
    pub fn of(&mut self, blow: &Blow, layers: &[usize], outfit: usize) -> &[f64] {
        let worn = blow.added.iter().filter(|(l, _)| layers.contains(l));
        let print = worn.fold(blow.print, |print, (_, lines)| print.and(lines.print)).with(outfit as u64);
        let wide = self.outfits.mainstats(outfit);
        if self.all.len() > KEPT {
            self.at.clear();
            self.all.clear();
        }
        let from = *self.at.entry(print).or_insert_with(|| {
            let from = self.all.len();
            let echoes = self.outfits.columns(outfit, blow.paid.row.word);
            blow.averages(&[blow.worn(layers)], &[echoes], &mut self.columns, &mut self.all);
            from
        });
        &self.all[from..from + blow.hits.len() * wide]
    }
}
