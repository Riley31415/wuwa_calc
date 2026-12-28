use std::collections::HashMap;
use std::rc::Rc;

use super::blow::{Blow, Laid};
use super::outfits::Outfits;
use super::play::Play;
use super::print::{ByPrint, Print};
use super::search::Bare;
use super::team::Build;
use crate::engine::columns::LANES;
use crate::engine::totals::{Stand, Together, Totals};

// Everybody's ways to dress, told apart only by those of their layers that matter to something.
struct Axes {
    // By member, how far along each of their ways is.
    steps: Vec<Vec<usize>>,
    // By member, the layers of each that are told apart.
    apart: Vec<Vec<Vec<usize>>>,
    size: usize,
}
impl Axes {
    fn new(worn: &[Vec<Vec<usize>>], whole: Option<usize>, matters: impl Fn(usize) -> bool) -> Axes {
        let mut axes = Axes { steps: Vec::new(), apart: Vec::new(), size: 1 };
        for (who, ways) in worn.iter().enumerate() {
            let mut apart: Vec<Vec<usize>> = Vec::new();
            let step = |layers: &Vec<usize>| {
                let own: Vec<usize> = layers.iter().copied().filter(|&l| matters(l)).collect();
                let known = if whole == Some(who) { None } else { apart.iter().position(|one| *one == own) };
                axes.size
                    * known.unwrap_or_else(|| {
                        apart.push(own);
                        apart.len() - 1
                    })
            };
            let steps = ways.iter().map(step).collect();
            axes.size *= apart.len();
            axes.steps.push(steps);
            axes.apart.push(apart);
        }
        axes
    }
    fn place(&self, on: &[usize]) -> usize {
        self.steps.iter().zip(on).map(|(steps, &way)| steps[way]).sum()
    }
    fn ways(&self, mut at: usize) -> impl Iterator<Item = usize> {
        self.apart.iter().map(move |apart| {
            let way = at % apart.len();
            at /= apart.len();
            way
        })
    }
    // Everybody's at each place in turn.
    fn each(&self) -> Vec<usize> {
        let (mut all, mut on) = (Vec::with_capacity(self.size * self.apart.len()), vec![0; self.apart.len()]);
        for _ in 0..self.size {
            all.extend_from_slice(&on);
            for (way, apart) in on.iter_mut().zip(&self.apart) {
                *way = (*way + 1) % apart.len();
                if *way > 0 {
                    break;
                }
            }
        }
        all
    }
    fn layers(&self, at: usize) -> Vec<usize> {
        let ways = self.ways(at);
        let mut layers =
            self.apart.iter().zip(ways).flat_map(|(apart, way)| apart[way].iter().copied()).collect::<Vec<_>>();
        layers.sort_unstable();
        layers
    }
}

// How many numbers of a member's are kept at most.
const KEPT: usize = 1 << 22;

// What a member wears where a Liberation asks for that much ER, and which mainstats leave them short of nothing.
struct Fit {
    outfit: usize,
    mainstats: Vec<(usize, bool)>,
}
// Hits that the same layers pay, in the same order, and what they deal together on everything their member may wear.
struct Summed<'a> {
    // Their Tune Breaks', or all but those.
    breaks: bool,
    blows: Vec<(Blow<'a>, Together)>,
    axes: Axes,
}
impl Summed<'_> {
    // On top of `sums`, which holds each of the member's mainstats in turn for every place in `worn`: which outfit they are
    // on there, with how everybody is dressed in `asked`.
    fn add(&self, asked: &[usize], on: &[usize], outfits: &[usize], known: &mut Workings, sums: &mut [f64]) {
        let (mainstats, members) = (sums.len() / on.len(), self.axes.apart.len());
        let places: Vec<usize> = asked
            .chunks(members)
            .zip(on)
            .map(|(ways, outfit)| outfit * self.axes.size + self.axes.place(ways))
            .collect();
        let mut cell_of = vec![0; outfits.len() * self.axes.size];
        places.iter().for_each(|&place| cell_of[place] = 1);
        let cells: Vec<usize> = (0..cell_of.len()).filter(|&place| cell_of[place] > 0).collect();
        cells.iter().enumerate().for_each(|(at, &place)| cell_of[place] = at);
        // The layers that pay these hits are all told apart, so each has a place in what every one of them is paid.
        let mut paying = Vec::new();
        for (at, &(layer, _)) in self.blows[0].0.added().iter().enumerate() {
            paying.resize(paying.len().max(layer + 1), usize::MAX);
            paying[layer] = at;
        }
        let place = |layers: &Vec<usize>| layers.iter().map(|&l| paying[l]).collect();
        let worn: Vec<Vec<Vec<usize>>> = self.axes.apart.iter().map(|ways| ways.iter().map(place).collect()).collect();
        let ids = cells.iter().flat_map(|cell| [outfits[cell / self.axes.size], cell % self.axes.size]);
        let ways = worn.iter().flat_map(|ways| ways.iter().flat_map(|way| [way.len()].into_iter().chain(way.clone())));
        let print = Print::of(ids.chain(ways).map(|part| part as u64));
        if known.kept.len() > KEPT {
            known.at.clear();
            known.kept.clear();
        }
        let room = cells.len() * mainstats;
        let (mut kept, mut missing) = (Vec::with_capacity(self.blows.len()), Vec::new());
        for &(blow, hits) in &self.blows {
            let from = *known.at.entry(blow.print(hits).and(print)).or_insert_with(|| {
                missing.push((blow, hits, known.kept.len()));
                known.kept.resize(known.kept.len() + room, 0.0);
                known.kept.len() - room
            });
            kept.push(from);
        }
        self.work_out(&missing, (&cells, &worn), outfits, mainstats, known);
        let mut dealt = vec![0.0; room];
        for from in kept {
            dealt.iter_mut().zip(&known.kept[from..]).for_each(|(sum, own)| *sum += own);
        }
        for (&place, sums) in places.iter().zip(sums.chunks_mut(mainstats)) {
            sums.iter_mut().zip(&dealt[cell_of[place] * mainstats..]).for_each(|(sum, dealt)| *sum += dealt);
        }
    }
    // What each of these blows deals in every cell, from its place in what is kept on.
    fn work_out(
        &self,
        blows: &[(Blow, Together, usize)],
        (cells, worn): (&[usize], &[Vec<Vec<usize>>]),
        outfits: &[usize],
        mainstats: usize,
        known: &mut Workings,
    ) {
        if blows.is_empty() {
            return;
        }
        let members = self.axes.apart.len();
        let mut echoed = |word| outfits.iter().fold(0, |all, &id| all | known.outfits.columns(id, word).stats);
        let laid: Vec<Laid> = blows.iter().map(|(blow, ..)| blow.laid(worn, echoed(blow.word()))).collect();
        let worn: Vec<&Vec<usize>> = worn.iter().flatten().collect();
        let mut count = 0;
        let before = |ways: &Vec<Vec<usize>>| {
            count += ways.len();
            count - ways.len()
        };
        let before: Vec<usize> = self.axes.apart.iter().map(before).collect();
        let places_of = |cell: &usize| self.axes.ways(cell % self.axes.size).zip(&before).map(|(way, from)| way + from);
        let ways: Vec<usize> = cells.iter().flat_map(places_of).collect();
        let mut from = 0;
        let mut stands: Vec<Option<Stand>> = Vec::new();
        for cells in cells.chunk_by(|a, b| a / self.axes.size == b / self.axes.size) {
            let to = from + cells.len();
            let (ways, before) = (&ways[from * members..to * members], from * mainstats);
            from = to;
            let mut word = None;
            let mut echoes = known.outfits.columns(outfits[cells[0] / self.axes.size], blows[0].0.word());
            for (&(blow, hits, at), laid) in blows.iter().zip(&laid) {
                if word.replace(blow.word()) != Some(blow.word()) {
                    echoes = known.outfits.columns(outfits[cells[0] / self.axes.size], blow.word());
                    known.totals.dress();
                }
                known.totals.clear();
                stands.clear();
                stands.resize_with(laid.size, || None);
                let wide = echoes.wide.next_multiple_of(LANES);
                let kept = &mut known.kept[at + before..];
                for (ways, dealt) in ways.chunks(members).zip(kept.chunks_mut(mainstats)) {
                    let stand = &mut stands[ways.iter().map(|&way| laid.step[way]).sum::<usize>()];
                    let stand = stand.get_or_insert_with(|| {
                        let worn = ways.iter().flat_map(|&way| worn[way]).copied();
                        blow.stand(laid, worn, &echoes, hits, &mut known.totals)
                    });
                    let mut light = [0.0; 7];
                    for &way in ways {
                        light.iter_mut().zip(&laid.light[way]).for_each(|(sum, own)| *sum += own);
                    }
                    known.totals.add(stand, &light, &echoes, hits, &mut dealt[..wide]);
                }
            }
        }
    }
}
// What one member's mainstats and substats come to, and what the maths of their hits is done in.
#[derive(Default)]
pub struct Workings {
    outfits: Outfits,
    // By way to dress and the ER it is asked for.
    fits: HashMap<(usize, u64), Rc<Fit>>,
    totals: Totals,
    // What blows came to in every cell they were ever asked for in, and where each is.
    kept: Vec<f64>,
    at: HashMap<Print, usize, ByPrint>,
}
fn summed<'a>(blows: impl Iterator<Item = Blow<'a>>, axes: &Axes) -> Vec<Summed<'a>> {
    let mut out: Vec<(Vec<usize>, Summed)> = Vec::new();
    for (blow, breaks) in blows.flat_map(|blow| [(blow, false), (blow, true)]) {
        let hits = blow.together(breaks);
        if hits.hits == 0.0 {
            continue;
        }
        let paying: Vec<usize> = blow.added().iter().map(|&(l, _)| l).collect();
        match out.iter_mut().find(|(layers, summed)| *layers == paying && summed.breaks == breaks) {
            Some((_, summed)) => summed.blows.push((blow, hits)),
            None => {
                let axes = Axes::new(&axes.apart, None, |l| paying.contains(&l));
                out.push((paying, Summed { breaks, blows: vec![(blow, hits)], axes }));
            }
        }
    }
    out.iter_mut().for_each(|(_, summed)| summed.blows.sort_by_key(|(blow, _)| blow.word()));
    out.into_iter().map(|(_, summed)| summed).collect()
}
// One way a member is dressed, and its number among all of theirs.
#[derive(Clone, Copy)]
pub struct Own<'a> {
    pub at: usize,
    pub build: Build,
    pub bare: &'a Bare,
}
#[derive(Clone, Copy)]
pub struct On {
    pub mainstat: u32,
    // Whether that leaves them short of nothing.
    pub fills: bool,
    // All they deal, and how much of it is the Tune Break's.
    pub dealt: f64,
    pub breaks: f64,
}
// What one member deals on their best mainstat, for every way everybody is dressed as far as it reaches them.
pub struct Dealt {
    of: Vec<On>,
    axes: Axes,
}
impl Dealt {
    // `worn`: by member, the layers of each of their ways to dress. `own`: this one's.
    pub fn new(play: &Play, who: usize, own: &[Own], worn: &[Vec<Vec<usize>>], known: &mut Workings) -> Dealt {
        let axes = Axes::new(worn, Some(who), |l| play.reach[who].contains(&l));
        let energy = Axes::new(&axes.apart, None, |l| play.fills(who, l));
        let needs: Vec<f64> = (0..energy.size).map(|at| play.need(who, &energy.layers(at))).collect();
        let mut fits: Vec<Option<(usize, Rc<Fit>)>> = (0..own.len() * needs.len()).map(|_| None).collect();
        let mut outfits: Vec<usize> = Vec::new();
        let mainstats = own[0].build.0.kit().mainstats.len().next_multiple_of(LANES);
        let members = worn.len();
        let asked: Vec<usize> = axes.each();
        let (mut dressed, mut worn) = (Vec::with_capacity(axes.size), Vec::with_capacity(axes.size));
        for on in asked.chunks(members) {
            let Own { at, build: (loadout, pick), bare } = own[on[who]];
            let filled = energy.place(on);
            let fit = on[who] * needs.len() + filled;
            let outfit = fits[fit]
                .get_or_insert_with(|| {
                    let need = needs[filled];
                    let fit = known.fits.entry((at, need.to_bits())).or_insert_with(|| {
                        let mainstats = bare.offered(loadout, pick, need);
                        let outfit = known.outfits.place(loadout, pick, need, mainstats.iter().map(|on| on.0)).0;
                        Rc::new(Fit { outfit, mainstats })
                    });
                    let outfit = outfits.iter().position(|&known| known == fit.outfit).unwrap_or_else(|| {
                        outfits.push(fit.outfit);
                        outfits.len() - 1
                    });
                    (outfit, fit.clone())
                })
                .0;
            dressed.push(outfit);
            worn.push(fit);
        }
        let [mut all, mut broken] = [0, 1].map(|_| vec![0.0; axes.size * mainstats]);
        for blows in summed(play.blows.of(who), &axes) {
            blows.add(&asked, &dressed, &outfits, known, if blows.breaks { &mut broken } else { &mut all });
        }
        all.iter_mut().zip(&broken).for_each(|(sum, broken)| *sum += broken);
        let best = |(at, on): (usize, &[usize])| {
            let (_, fit) = fits[worn[at]].as_ref().expect("one for each");
            let place = |mainstat| fit.mainstats.iter().position(|on| on.0 == mainstat);
            let of = |sums: &[f64], mainstat| place(mainstat).map_or(0.0, |k| sums[at * mainstats + k]);
            let best = Bare::best(&fit.mainstats, |mainstat| of(&all, mainstat));
            let (mainstat, fills) = best.unwrap_or((own[on[who]].build.1.mainstat, false));
            On { mainstat: mainstat as u32, fills, dealt: of(&all, mainstat), breaks: of(&broken, mainstat) }
        };
        let of = asked.chunks(members).enumerate().map(best).collect();
        Dealt { of, axes }
    }
    // Where a team dressed those ways is: as far along as every one of its members' ways is.
    pub fn place(&self, on: &[usize]) -> usize {
        self.axes.place(on)
    }
    pub fn step(&self, who: usize, way: usize) -> usize {
        self.axes.steps[who][way]
    }
    pub fn at(&self, place: usize) -> On {
        self.of[place]
    }
}
