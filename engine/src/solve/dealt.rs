use std::rc::Rc;

use super::blow::Blow;
use super::outfits::Outfits;
use super::play::Play;
use super::search::Bare;
use super::team::Build;
use crate::engine::columns::{Added, Columns};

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
    fn ways(&self, mut at: usize) -> Vec<usize> {
        let way = |apart: &Vec<Vec<usize>>| {
            let way = at % apart.len();
            at /= apart.len();
            way
        };
        self.apart.iter().map(way).collect()
    }
    fn layers(&self, at: usize) -> Vec<usize> {
        let ways = self.ways(at);
        let mut layers =
            self.apart.iter().zip(ways).flat_map(|(apart, way)| apart[way].iter().copied()).collect::<Vec<_>>();
        layers.sort_unstable();
        layers
    }
}

// What a member wears where a Liberation asks for that much ER, and which mainstats leave them short of nothing.
struct Fit {
    outfit: usize,
    mainstats: Vec<(usize, bool)>,
}
// How many ways to dress are rated together: few enough that all of it stays close at hand.
const AT_ONCE: usize = 32;

// Hits that the same layers pay, in the same order, and what they deal together on everything their member may wear.
struct Summed<'a> {
    // Their Tune Breaks', or all but those.
    breaks: bool,
    blows: Vec<&'a Blow>,
    axes: Axes,
}
impl Summed<'_> {
    // On top of `sums`, which holds each of the member's mainstats in turn for every place in `asked`: how they are dressed
    // there, and on which outfit.
    fn add(&self, asked: &[(Vec<usize>, usize)], outfits: &[usize], known: &mut Rated, sums: &mut [f64]) {
        let mainstats = sums.len() / asked.len();
        let places: Vec<usize> =
            asked.iter().map(|(on, outfit)| self.axes.place(on) * outfits.len() + outfit).collect();
        let mut cells = places.clone();
        cells.sort_unstable();
        cells.dedup();
        let mut dealt = vec![0.0; cells.len() * mainstats];
        for (cells, dealt) in cells.chunks(AT_ONCE).zip(dealt.chunks_mut(AT_ONCE * mainstats)) {
            let worn = |cell: &usize| self.blows[0].worn(&self.axes.layers(cell / outfits.len()));
            let worn: Vec<Vec<usize>> = cells.iter().map(worn).collect();
            for blows in self.blows.chunk_by(|a, b| a.word() == b.word()) {
                let echoes = |cell: &usize| known.outfits.columns(outfits[cell % outfits.len()], blows[0].word());
                let echoes: Vec<Rc<Added>> = cells.iter().map(echoes).collect();
                for blow in blows {
                    known.each.clear();
                    blow.averages(&worn, &echoes, &mut known.columns, &mut known.each);
                    let mut each = known.each.iter();
                    for hit in &blow.hits {
                        let times = hit.times(self.breaks);
                        for (dealt, echoes) in dealt.chunks_mut(mainstats).zip(&echoes) {
                            let own = dealt[..echoes.wide].iter_mut().zip(each.by_ref());
                            own.for_each(|(sum, each)| *sum += each * times);
                        }
                    }
                }
            }
        }
        for (place, sums) in places.iter().zip(sums.chunks_mut(mainstats)) {
            let at = cells.binary_search(place).expect("a cell for each");
            sums.iter_mut().zip(&dealt[at * mainstats..]).for_each(|(sum, dealt)| *sum += dealt);
        }
    }
}
// What one member's mainstats and substats come to, and what the maths of their hits is done in.
#[derive(Default)]
pub struct Rated {
    outfits: Outfits,
    columns: Columns,
    each: Vec<f64>,
}
fn summed<'a>(blows: &'a [Blow], axes: &Axes) -> Vec<Summed<'a>> {
    let mut out: Vec<(Vec<usize>, Summed)> = Vec::new();
    let lands = |&(blow, breaks): &(&Blow, bool)| blow.hits.iter().any(|hit| hit.times(breaks) > 0.0);
    for (blow, breaks) in blows.iter().flat_map(|blow| [(blow, false), (blow, true)]).filter(lands) {
        let paying: Vec<usize> = blow.added.iter().map(|&(l, _)| l).collect();
        match out.iter_mut().find(|(layers, summed)| *layers == paying && summed.breaks == breaks) {
            Some((_, summed)) => summed.blows.push(blow),
            None => {
                let axes = Axes::new(&axes.apart, None, |l| paying.contains(&l));
                out.push((paying, Summed { breaks, blows: vec![blow], axes }));
            }
        }
    }
    out.iter_mut().for_each(|(_, summed)| summed.blows.sort_by_key(|blow| blow.word()));
    out.into_iter().map(|(_, summed)| summed).collect()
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
    pub fn new(play: &Play, who: usize, own: &[(Build, &Bare)], worn: &[Vec<Vec<usize>>], known: &mut Rated) -> Dealt {
        let axes = Axes::new(worn, Some(who), |l| play.reach[who].contains(&l));
        let energy = Axes::new(&axes.apart, None, |l| play.fills(who, l));
        let needs: Vec<f64> = (0..energy.size).map(|at| play.need(who, &energy.layers(at))).collect();
        let mut fits: Vec<Option<Fit>> = (0..own.len() * needs.len()).map(|_| None).collect();
        let mut outfits: Vec<usize> = Vec::new();
        let mainstats = own[0].0.0.kit().mainstats.len();
        let (mut asked, mut worn) = (Vec::with_capacity(axes.size), Vec::with_capacity(axes.size));
        for at in 0..axes.size {
            let on = axes.ways(at);
            let ((loadout, pick), bare) = own[on[who]];
            let filled = energy.place(&on);
            let fit = on[who] * needs.len() + filled;
            let outfit = fits[fit]
                .get_or_insert_with(|| {
                    let mainstats = bare.offered(loadout, pick, needs[filled]);
                    let id = known
                        .outfits
                        .place(loadout, pick, needs[filled], mainstats.iter().map(|&(mainstat, _)| mainstat))
                        .0;
                    let outfit = outfits.iter().position(|&known| known == id).unwrap_or_else(|| {
                        outfits.push(id);
                        outfits.len() - 1
                    });
                    Fit { outfit, mainstats }
                })
                .outfit;
            asked.push((on, outfit));
            worn.push(fit);
        }
        let [mut all, mut broken] = [0, 1].map(|_| vec![0.0; axes.size * mainstats]);
        for blows in summed(&play.blows[who], &axes) {
            blows.add(&asked, &outfits, known, if blows.breaks { &mut broken } else { &mut all });
        }
        all.iter_mut().zip(&broken).for_each(|(sum, broken)| *sum += broken);
        let best = |(at, (on, _)): (usize, &(Vec<usize>, usize))| {
            let fit = fits[worn[at]].as_ref().expect("one for each");
            let place = |mainstat| fit.mainstats.iter().position(|on| on.0 == mainstat);
            let of = |sums: &[f64], mainstat| place(mainstat).map_or(0.0, |k| sums[at * mainstats + k]);
            let best = Bare::best(&fit.mainstats, |mainstat| of(&all, mainstat));
            let (mainstat, fills) = best.unwrap_or((own[on[who]].0.1.mainstat, false));
            On { mainstat: mainstat as u32, fills, dealt: of(&all, mainstat), breaks: of(&broken, mainstat) }
        };
        let of = asked.iter().enumerate().map(best).collect();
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
