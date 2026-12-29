use super::cost::{Cost, DEFAULT_COST, base_sequence};
use super::loadout::{Loadout, Pick};
use crate::engine::stats::Rarity;

// What builds can be compared by.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Axis {
    Weapons,
    Echoes,
    Mainstats,
    Sequences,
    Refinements,
    Substats,
}
// Which of a resonator's builds an axis is compared on.
#[derive(Clone, PartialEq, Debug)]
pub enum Where {
    Everywhere,
    Sequence(usize),
    Refinement(usize),
    Weapon(String),
    Ranked(String),
    Echoes(String),
}
// What the site was asked to list of one resonator, beside their best build.
#[derive(Clone, Default, Debug)]
pub struct Compared {
    pub matrix: bool,
    pub axes: Vec<(Axis, Where)>,
    // A weapon at its rank, by name, and a sequence.
    pub shown: Vec<(String, usize)>,
}
pub struct Filters {
    pub cost: &'static Cost,
    pub compared: Vec<(String, Compared)>,
}
impl Default for Filters {
    fn default() -> Filters {
        Filters { cost: DEFAULT_COST, compared: Vec::new() }
    }
}
impl Filters {
    pub fn of(&self, of: &Loadout) -> Compared {
        self.compared.iter().find(|(name, _)| name == of.resonator.name).map(|(_, c)| c.clone()).unwrap_or_default()
    }
}

impl Compared {
    pub fn any(&self) -> bool {
        !self.axes.is_empty() || !self.shown.is_empty()
    }
    pub fn uses(&self, axis: Axis) -> bool {
        self.axes.iter().any(|(a, _)| *a == axis)
    }
    pub fn open(&self, axis: Axis) -> bool {
        self.axes.contains(&(axis, Where::Everywhere))
    }
    pub fn compares(&self, axis: Axis, of: &'static Loadout, pick: Pick) -> bool {
        self.axes.iter().filter(|(a, _)| *a == axis).any(|(_, on)| match on {
            Where::Everywhere => true,
            Where::Sequence(n) => pick.sequence == *n,
            Where::Refinement(n) => of.weapons[pick.weapon][pick.refinement].rank == *n,
            Where::Weapon(name) => of.weapons[pick.weapon][0].effect.name == name,
            Where::Ranked(name) => of.weapon_name(pick.weapon, pick.refinement) == *name,
            Where::Echoes(name) => of.set_name(pick.set) == *name,
        })
    }
    // The weapons at a rank and sequence asked for by name: their places in the loadout's lists.
    pub fn ranks(&self, of: &'static Loadout) -> Vec<(usize, usize, usize)> {
        let place = |(name, sequence): &(String, usize)| {
            let ranks = |w: usize| (0..of.weapons[w].len()).map(move |r| (w, r));
            let mut all = (0..of.weapons.len()).flat_map(ranks);
            all.find(|&(w, r)| of.weapon_name(w, r) == *name).map(|(w, r)| (w, r, *sequence))
        };
        self.shown.iter().filter_map(place).collect()
    }
    // The sequences a member is listed at, the one the cost pays for unless they are all compared.
    pub fn sequences(&self, of: &'static Loadout, cost: &Cost, holds: bool) -> Vec<usize> {
        let most = of.resonator.sequences.len();
        if !self.open(Axis::Sequences) || most == 0 {
            return cost.sequence(of, holds).into_iter().collect();
        }
        let base = if of.resonator.tier == Rarity::FreeS6 { 0 } else { base_sequence(of) };
        (base.max(of.min_sequence())..=most).collect()
    }
}
