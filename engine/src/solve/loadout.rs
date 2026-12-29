use super::team::Build;
use crate::echoes::mainstats::Main;
use crate::echoes::substats::Spread;
use crate::engine::action::Made;
use crate::engine::prelude::*;
use crate::engine::trace;
use crate::gear::{Loaded, Weapons, keep};

// Its main echo, how many pieces of each sonata go with it, and who has to be on the team for it.
pub struct EchoSet {
    pub mainslot: &'static Loaded<Mainslot>,
    pub worn: [(&'static Loaded<Sonata>, i32); 3],
    pub requires: &'static [&'static Resonator],
}
static NO_SONATA: Loaded<Sonata> = Loaded::new(|| keep(SONATA));
pub const NO_SET: (&Loaded<Sonata>, i32) = (&NO_SONATA, 0);
pub const fn five(mainslot: &'static Loaded<Mainslot>, sonata: &'static Loaded<Sonata>) -> EchoSet {
    mixed(mainslot, [(sonata, 5), NO_SET, NO_SET])
}
pub const fn mixed(mainslot: &'static Loaded<Mainslot>, worn: [(&'static Loaded<Sonata>, i32); 3]) -> EchoSet {
    EchoSet { mainslot, worn, requires: &[] }
}
impl EchoSet {
    pub const fn requires(self, requires: &'static [&'static Resonator]) -> EchoSet {
        EchoSet { requires, ..self }
    }
    pub fn fits(&self, team: &[Build]) -> bool {
        self.requires.is_empty()
            || team.iter().any(|(of, _)| self.requires.iter().any(|r| std::ptr::eq(*r, of.resonator)))
    }
    // Whether these mainstats leave its main echo a place, and it has as many 4-cost echoes as they take.
    pub fn takes(&self, mains: &[Main]) -> bool {
        let mut fours: Vec<_> =
            self.worn.iter().flat_map(|(sonata, _)| sonata.echoes).filter(|e| e.cost == 4).collect();
        fours.sort_by_key(|&&e| std::ptr::from_ref(e));
        fours.dedup_by_key(|&mut &e| std::ptr::from_ref(e));
        mains.is_empty()
            || mains.iter().any(|m| m.cost() == self.mainslot.cost)
                && mains.iter().filter(|m| m.cost() == 4).count() <= fours.len()
    }
    pub fn pieces(&self) -> impl Iterator<Item = E> {
        self.worn.iter().flat_map(|&(sonata, n)| sonata.at(n).into_iter().chain((n == 5).then_some(&sonata.two)))
    }
}
pub struct Loadout {
    // The resonator's id x10 plus its place in the kit's loadouts.
    pub id: u32,
    pub resonator: &'static Resonator,
    // Each at its refinements, one alone where it is only had at that.
    pub weapons: &'static [&'static Weapons],
    pub sets: &'static [EchoSet],
    pub mainstats: fn() -> Vec<Vec<Main>>,
    pub substats: fn() -> Spread,
    pub high_substats: fn() -> Spread,
    // Every rotation there is to pick from at a sequence, none where it can't be played there.
    pub rotations: fn(usize) -> Vec<Vec<Word>>,
    pub mode: Option<E>,
    pub min_er: f64,
    pub min_crit_rate: f64,
    // Below this sequence, where the Tune Breaks land is worth a search.
    pub times_breaks_below: usize,
    pub made: Made<Kit>,
}
static NOBODY: Resonator = RESONATOR;
pub const LOADOUT: Loadout = Loadout {
    id: 0,
    resonator: &NOBODY,
    weapons: &[],
    sets: &[],
    mainstats: Vec::new,
    substats: Spread::none,
    high_substats: Spread::none,
    rotations: |_| Vec::new(),
    mode: None,
    min_er: 0.0,
    min_crit_rate: 0.0,
    times_breaks_below: 0,
    made: Made::new(),
};

// A loadout worked out once for every fight.
pub struct Kit {
    pub mainstats: Vec<Vec<Main>>,
    // From here on they are only for who can't fill their Energy on the others: they give up a 3-cost or two to ER.
    pub fallbacks: usize,
    pub substats: Spread,
    pub high_substats: Spread,
    pub sets: Vec<SetKit>,
    // By sequence too: one number for every rotation written the same.
    pub written: Vec<Vec<usize>>,
}
pub struct SetKit {
    pub moves: Moves,
    // By sequence, 0 to 6.
    pub rotations: Vec<Vec<Rotation>>,
    pub fitting_mainstats: Vec<usize>,
}
impl Loadout {
    pub fn kit(&'static self) -> &'static Kit {
        self.made.get_or(|| {
            let mainstats = (self.mainstats)();
            Kit {
                fallbacks: mainstats
                    .iter()
                    .rposition(|m| !m.contains(&Main::ER3))
                    .map_or(mainstats.len(), |last| last + 1),
                substats: (self.substats)(),
                high_substats: (self.high_substats)().worn_with(self.resonator.max_energy() > 0.0),
                sets: self.sets.iter().map(|set| self.set_kit(set, &mainstats)).collect(),
                mainstats,
                written: self.written(),
            }
        })
    }
    // The mainstats that go with a set.
    pub fn fitting(&'static self, set: usize) -> impl Iterator<Item = usize> {
        self.kit().sets[set].fitting_mainstats.iter().copied()
    }
    pub fn min_sequence(&'static self) -> usize {
        self.kit().sets[0].rotations.iter().position(|list| !list.is_empty()).unwrap_or(0)
    }
    pub fn weapon_name(&self, weapon: usize, refinement: usize) -> String {
        let weapon = &self.weapons[weapon][refinement];
        format!("{} R{}", weapon.effect.name, weapon.rank)
    }
    // Its sonatas, and its main echo where another set differs in nothing else.
    pub fn set_name(&self, set: usize) -> String {
        let own = &self.sets[set];
        let twin = |other: &EchoSet| {
            std::ptr::eq(other.worn[0].0, own.worn[0].0)
                && other.worn[0].1 == own.worn[0].1
                && !std::ptr::eq(other.mainslot, own.mainslot)
        };
        let mainslot = self.sets.iter().any(twin).then_some(own.mainslot.effect.name);
        own.worn
            .iter()
            .filter_map(|&(sonata, n)| sonata.at(n))
            .map(|g| g.name)
            .chain(mainslot)
            .collect::<Vec<_>>()
            .join(" + ")
    }
    pub fn mainstat_name(&'static self, mainstat: usize) -> String {
        let mains = &self.kit().mainstats[mainstat];
        let costs: String = mains.iter().map(|m| m.cost().to_string()).collect();
        mains.iter().fold(costs, |name, m| name + " " + &m.name())
    }
    fn written(&self) -> Vec<Vec<usize>> {
        let mut known: Vec<Vec<Word>> = Vec::new();
        let mut number = |words: Vec<Word>| {
            known.iter().position(|one| *one == words).unwrap_or_else(|| {
                known.push(words);
                known.len() - 1
            })
        };
        (0..=6).map(|sequence| (self.rotations)(sequence).into_iter().map(&mut number).collect()).collect()
    }
    fn set_kit(&self, set: &EchoSet, mainstats: &[Vec<Main>]) -> SetKit {
        let mainslot = set.mainslot;
        let compiled = |words: Vec<Vec<Word>>| words.iter().map(|w| Rotation::new(w, &mainslot.effect)).collect();
        SetKit {
            moves: Moves::new(self.resonator, mainslot),
            rotations: (0..=6).map(|sequence| compiled((self.rotations)(sequence))).collect(),
            fitting_mainstats: (0..mainstats.len()).filter(|&on| set.takes(&mainstats[on])).collect(),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Slot {
    Kit,
    Weapon,
    Sonatas,
    Node(usize),
    Matrix,
}
// What a member has that seldom changes how a fight goes: a weapon and its refinement, a set's sonatas, and each
// sequence node and the Matrix, had or not.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Worn {
    Weapon(usize, usize),
    Sonatas(usize),
    Node(usize, bool),
    Matrix(bool),
}
impl Worn {
    pub fn is_nothing(self) -> bool {
        matches!(self, Worn::Node(_, false) | Worn::Matrix(false))
    }
    pub fn slot(self) -> Slot {
        match self {
            Worn::Weapon(..) => Slot::Weapon,
            Worn::Sonatas(_) => Slot::Sonatas,
            Worn::Node(n, _) => Slot::Node(n),
            Worn::Matrix(_) => Slot::Matrix,
        }
    }
    pub fn effect(self, of: &'static Loadout) -> impl Iterator<Item = E> {
        let (one, set): (Option<E>, Option<usize>) = match self {
            Worn::Weapon(weapon, refinement) => (Some(&of.weapons[weapon][refinement].effect), None),
            Worn::Sonatas(set) => (None, Some(set)),
            Worn::Node(n, true) => (Some(of.resonator.sequences[n]), None),
            Worn::Matrix(true) => (of.resonator.matrix, None),
            Worn::Node(_, false) | Worn::Matrix(false) => (None, None),
        };
        one.into_iter().chain(set.into_iter().flat_map(|set| of.sets[set].pieces()))
    }
}

// One build of a loadout: everything by its place in the loadout's lists.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Pick {
    pub weapon: usize,
    pub refinement: usize,
    pub set: usize,
    pub mainstat: usize,
    pub sequence: usize,
    pub rotation: usize,
    pub matrix: bool,
    pub high_subs: bool,
}
impl Pick {
    pub fn spread(self, of: &'static Loadout) -> &'static Spread {
        let kit = of.kit();
        if self.high_subs { &kit.high_substats } else { &kit.substats }
    }
    pub fn choices(self, of: &'static Loadout) -> impl Iterator<Item = Worn> {
        let nodes = (0..of.resonator.sequences.len()).map(move |n| self.node(n));
        [self.weapon(), Worn::Sonatas(self.set)].into_iter().chain(nodes).chain(self.of_matrix(of))
    }
    fn weapon(self) -> Worn {
        Worn::Weapon(self.weapon, self.refinement)
    }
    fn node(self, n: usize) -> Worn {
        Worn::Node(n, n < self.sequence)
    }
    fn of_matrix(self, of: &'static Loadout) -> Option<Worn> {
        of.resonator.matrix.map(|_| Worn::Matrix(self.matrix))
    }
    // In the order it is put on, all of each slot together: a slot with nothing in it is there too.
    pub fn slots(self, of: &'static Loadout) -> impl Iterator<Item = (Slot, impl Iterator<Item = E>)> {
        let (r, echo) = (of.resonator, &of.sets[self.set].mainslot.effect);
        let own = [&r.effect, r.talents(), r.inherents[0], r.inherents[1]].map(Some);
        let worn = |worn: Worn| (worn.slot(), [None; 4], Some(worn));
        let kit = |effect: [Option<E>; 4]| (Slot::Kit, effect, None);
        let nodes = (0..of.resonator.sequences.len()).map(move |n| worn(self.node(n)));
        [kit(own), worn(self.weapon()), kit([Some(echo), None, None, None]), worn(Worn::Sonatas(self.set))]
            .into_iter()
            .chain(nodes)
            .chain([kit([of.mode, None, None, None])])
            .chain(self.of_matrix(of).map(worn))
            .map(move |(slot, kit, worn)| {
                (slot, kit.into_iter().flatten().chain(worn.into_iter().flat_map(move |worn| worn.effect(of))))
            })
    }
    pub fn effect(self, of: &'static Loadout) -> impl Iterator<Item = (Slot, E)> {
        self.slots(of).flat_map(|(slot, effect)| effect.map(move |effect| (slot, effect)))
    }
    // What it always has but for its main stats and substats, outside its gear.
    pub fn base(self, of: &'static Loadout) -> impl Iterator<Item = &'static StatLine> {
        [of.resonator.stats(), INNATE, of.sets[self.set].mainslot.stats].into_iter().flatten()
    }
    pub fn echoes(self, of: &'static Loadout, tier: usize) -> impl Iterator<Item = StatLine> {
        let mains = of.kit().mainstats[self.mainstat].iter().flat_map(|m| m.lines());
        mains.chain(self.spread(of).tiers[tier].lines.iter().copied())
    }
    // The same lines, by what they come from.
    pub fn worn(self, of: &'static Loadout, tier: usize) -> Vec<trace::Worn> {
        let (kit, set) = (of.kit(), &of.sets[self.set]);
        let subs = if self.high_subs { "High Invest" } else { "ChemX32" };
        let mains = kit.mainstats[self.mainstat]
            .iter()
            .map(|m| (format!("{}C {}", m.cost(), m.name()).into(), m.lines().to_vec()));
        std::iter::once((of.resonator.name.into(), [of.resonator.stats(), INNATE].concat()))
            .chain([(set.mainslot.effect.name.into(), set.mainslot.stats.to_vec())])
            .chain(mains)
            .chain([(subs.into(), self.spread(of).tiers[tier].lines.clone())])
            .collect()
    }
    // What it always has of a stat.
    pub fn constant(self, of: &'static Loadout, tier: usize, stat: Stat) -> f64 {
        self.bare(of, stat, |_| true) + total(self.echoes(of, tier), stat)
    }
    // The same without its main stats and substats, and of these slots alone.
    pub fn bare(self, of: &'static Loadout, stat: Stat, slots: impl Fn(Slot) -> bool) -> f64 {
        let worn = self.effect(of).filter(|(slot, g)| g.constant() && slots(*slot));
        let effect = worn.map(|(_, g)| total(g.stats.iter().copied(), stat));
        total(self.base(of).copied(), stat) + effect.sum::<f64>()
    }
    // How many ER substats it takes to have that much ER, and what the loadout asks for.
    pub fn er_rolls(self, of: &'static Loadout, need: f64) -> i32 {
        self.er_rolls_past(of, self.bare(of, ER, |_| true), need)
    }
    // `bare`: its ER without main stats and substats.
    pub fn er_rolls_past(self, of: &'static Loadout, bare: f64, need: f64) -> i32 {
        let spread = self.spread(of);
        let (base, need) = (spread.tiers[0].rolls, need.max(of.min_er));
        if need == 0.0 {
            return base;
        }
        base + (((need - (bare + total(self.echoes(of, 0), ER))) / spread.er_roll).ceil() as i32).max(0)
    }
}
pub fn total(lines: impl Iterator<Item = StatLine>, stat: Stat) -> f64 {
    lines.filter(|(s, _, tag)| *s == stat && *tag == ANY).map(|(_, n, _)| n).sum()
}
