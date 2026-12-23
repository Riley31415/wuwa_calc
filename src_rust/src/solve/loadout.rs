use crate::echoes::mainstats::Main;
use crate::echoes::substats::Spread;
use crate::engine::made::Made;
use crate::engine::prelude::*;

// Its main echo, how many pieces of each sonata go with it, and who has to be on the team for it.
pub struct EchoSet {
    pub mainslot: &'static Mainslot,
    pub worn: [(&'static Sonata, i32); 3],
    pub requires: &'static [u32],
}
static NO_SONATA: Sonata = SONATA;
pub const NO_SET: (&Sonata, i32) = (&NO_SONATA, 0);
pub const fn five(mainslot: &'static Mainslot, sonata: &'static Sonata) -> EchoSet {
    mixed(mainslot, [(sonata, 5), NO_SET, NO_SET])
}
pub const fn mixed(mainslot: &'static Mainslot, worn: [(&'static Sonata, i32); 3]) -> EchoSet {
    EchoSet { mainslot, worn, requires: &[] }
}
impl EchoSet {
    pub const fn requires(self, requires: &'static [u32]) -> EchoSet {
        EchoSet { requires, ..self }
    }
    pub fn pieces(&self) -> impl Iterator<Item = G> {
        self.worn.iter().flat_map(|&(sonata, count)| match count {
            5 => vec![&sonata.five, &sonata.two],
            3 => vec![&sonata.three],
            2 => vec![&sonata.two],
            1 => vec![&sonata.one],
            _ => vec![],
        })
    }
}
pub struct Loadout {
    // The resonator's id x10 plus its place in the kit's loadouts.
    pub id: u32,
    pub resonator: &'static Resonator,
    // Each at its refinements, one alone where it is only had at that.
    pub weapons: &'static [&'static [Weapon]],
    pub sets: &'static [EchoSet],
    pub mainstats: fn() -> Vec<Vec<Main>>,
    pub substats: fn() -> Spread,
    pub high_substats: fn() -> Spread,
    // Every rotation there is to pick from at a sequence, none where it can't be played there.
    pub rotations: fn(usize) -> Vec<Vec<Word>>,
    pub sequences: &'static [G],
    pub mode: Option<G>,
    pub min_er: f64,
    pub min_crit_rate: f64,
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
    sequences: &[],
    mode: None,
    min_er: 0.0,
    min_crit_rate: 0.0,
    made: Made::new(),
};

// A loadout worked out once for every fight.
pub struct Kit {
    pub mainstats: Vec<Vec<Main>>,
    pub substats: Spread,
    pub high_substats: Spread,
    pub sets: Vec<SetKit>,
}
pub struct SetKit {
    pub moves: Moves,
    // By sequence, 0 to 6.
    pub rotations: Vec<Vec<Rotation>>,
}
impl Loadout {
    pub fn kit(&'static self) -> &'static Kit {
        self.made.get_or(|| Kit {
            mainstats: (self.mainstats)(),
            substats: (self.substats)(),
            high_substats: (self.high_substats)().worn_with(self.resonator.max_energy > 0.0),
            sets: self.sets.iter().map(|set| self.set_kit(set.mainslot)).collect(),
        })
    }
    fn set_kit(&self, mainslot: &'static Mainslot) -> SetKit {
        let compiled = |words: Vec<Vec<Word>>| words.iter().map(|w| Rotation::new(w, &mainslot.gear)).collect();
        SetKit {
            moves: Moves::new(self.resonator, mainslot),
            rotations: (0..=6).map(|sequence| compiled((self.rotations)(sequence))).collect(),
        }
    }
}

// One build of a loadout: everything by its place in the loadout's lists.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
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
    pub fn gear(self, of: &'static Loadout) -> impl Iterator<Item = G> {
        let (r, set) = (of.resonator, &of.sets[self.set]);
        let weapon = &of.weapons[self.weapon][self.refinement].gear;
        let own = [&r.gear, r.talent, r.inherents[0], r.inherents[1], weapon, &set.mainslot.gear];
        let matrix = r.matrix.filter(|_| self.matrix);
        let sequences = of.sequences.iter().take(self.sequence).copied();
        own.into_iter().chain(set.pieces()).chain(sequences).chain(of.mode).chain(matrix)
    }
    // What nothing in a fight changes, outside its gear.
    pub fn stats(self, of: &'static Loadout, tier: usize) -> Vec<StatLine> {
        let (kit, own) = (of.kit(), of.resonator.stats.iter());
        let mains = kit.mainstats[self.mainstat].iter().flat_map(|m| m.lines());
        let subs = self.spread(of).tiers[tier].lines.iter();
        own.chain(INNATE).copied().chain(mains).chain(subs.chain(of.sets[self.set].mainslot.stats).copied()).collect()
    }
    pub fn constant_er(self, of: &'static Loadout, tier: usize) -> f64 {
        let er = |lines: &[StatLine]| lines.iter().filter(|(s, ..)| *s == ER).map(|(_, n, _)| n).sum::<f64>();
        er(&self.stats(of, tier)) + self.gear(of).filter(|g| g.constant()).map(|g| er(g.stats)).sum::<f64>()
    }
}
