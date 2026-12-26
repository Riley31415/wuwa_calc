use std::collections::HashMap;
use std::rc::Rc;

use super::outfits::Outfits;
use super::print::{ByPrint, Print};
use super::team::SECTIONS;
use crate::engine::columns::{Added, Columns, Extra};
use crate::engine::layers;
use crate::engine::stats::{Adds, Converts, Factors, Paid, Scaling, adds};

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
