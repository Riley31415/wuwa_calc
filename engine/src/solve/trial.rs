use std::collections::HashMap;

use super::every::Price;
use super::loadout::Loadout;

// How far the sets and rotations of a team may trail at every price they are tried at and still be played at the others.
const MARGIN: f64 = 0.05;

// How a team's sets and rotations do at a few prices, a number for each team of them.
pub struct Trial {
    // By member, which of the prices tried each of theirs is.
    tried: Vec<Vec<Option<usize>>>,
    // By sets and rotations, then by the prices tried: DPS, or less than 0 where somebody is left short.
    dealt: HashMap<usize, Vec<f64>>,
}
impl Trial {
    pub fn new(team: &[&'static Loadout], prices: &[Vec<Price>]) -> Trial {
        let of_member = |(of, prices): (&&'static Loadout, &Vec<Price>)| {
            let mut count = 0;
            let place = |price: &Price| {
                is_tried(of, *price).then(|| {
                    count += 1;
                    count - 1
                })
            };
            prices.iter().map(place).collect()
        };
        Trial { tried: team.iter().zip(prices).map(of_member).collect(), dealt: HashMap::new() }
    }
    pub fn has(&self, who: usize, price: usize) -> bool {
        self.tried[who][price].is_some()
    }
    fn count(&self) -> usize {
        self.tried.iter().map(|own| own.iter().flatten().count()).product()
    }
    pub fn note(&mut self, ways: usize, prices: impl Iterator<Item = usize>, fills: bool, dps: f64) {
        let place = |at: usize, (own, price): (&Vec<Option<usize>>, usize)| {
            Some(at * own.iter().flatten().count() + own[price]?)
        };
        let Some(at) = self.tried.iter().zip(prices).try_fold(0, place) else { return };
        let count = self.count();
        let own = &mut self.dealt.entry(ways).or_insert_with(|| vec![f64::NEG_INFINITY; count])[at];
        *own = own.max(if fills { dps } else { dps - 1e12 });
    }
    // Whether each of those tried came close enough anywhere. Any other was never playable at a price that was tried.
    pub fn close(&self) -> HashMap<usize, bool> {
        let mut best = vec![f64::NEG_INFINITY; self.count()];
        for dealt in self.dealt.values() {
            best.iter_mut().zip(dealt).for_each(|(best, dealt)| *best = best.max(*dealt));
        }
        let is_close = |dealt: &Vec<f64>| {
            let close =
                |(&dealt, &best): (&f64, &f64)| dealt > f64::NEG_INFINITY && dealt >= best - best.abs() * MARGIN;
            dealt.iter().zip(&best).any(close)
        };
        self.dealt.iter().map(|(&ways, dealt)| (ways, is_close(dealt))).collect()
    }
}
// The first and last sequence, without a signature and with the best.
fn is_tried(of: &'static Loadout, price: Price) -> bool {
    [of.min_sequence(), of.sequences.len()].contains(&price.sequence) && [0, of.weapons[0].len()].contains(&price.rank)
}
