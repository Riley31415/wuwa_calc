use super::loadout::Loadout;
use super::search::standard_weapon;
use crate::engine::stats::Rarity;

// What a team may spend: the sequence and weapon rank it buys, for its main DPS alone or for everybody.
pub struct Cost {
    pub name: &'static str,
    pub main_only: bool,
    // 0: no signature weapon.
    grant: (usize, usize),
    rest: (usize, usize),
}
const fn everybody(name: &'static str, sequence: usize, rank: usize) -> Cost {
    Cost { name, main_only: false, grant: (sequence, rank), rest: (sequence, rank) }
}
const fn main_dps(name: &'static str, sequence: usize, rank: usize, rest: (usize, usize)) -> Cost {
    Cost { name, main_only: true, grant: (sequence, rank), rest }
}
pub static COSTS: [Cost; 9] = [
    everybody("s0r0", 0, 0),
    main_dps("s0r1mdps", 0, 1, (0, 0)),
    everybody("s0r1", 0, 1),
    main_dps("s2r1mdps", 2, 1, (0, 1)),
    main_dps("s3r1mdps", 3, 1, (0, 1)),
    main_dps("s6r1mdps", 6, 1, (0, 1)),
    main_dps("s6r1mdps_s2r1", 6, 1, (2, 1)),
    main_dps("s6r5mdps", 6, 5, (0, 1)),
    everybody("s6r5", 6, 5),
];
pub static DEFAULT_COST: &Cost = &COSTS[2];

impl Cost {
    pub fn named(name: &str) -> Option<&'static Cost> {
        COSTS.iter().find(|c| c.name == name)
    }
    fn of(&self, holds: bool) -> (usize, usize) {
        if holds { self.grant } else { self.rest }
    }
    // None where they can't be played at a sequence that low.
    pub fn sequence(&self, of: &'static Loadout, holds: bool) -> Option<usize> {
        let most = of.resonator.sequences.len();
        let at = base_sequence(of).max(self.of(holds).0).min(most);
        (at >= of.min_sequence()).then_some(at)
    }
    pub fn weapon(&self, of: &Loadout, holds: bool) -> usize {
        if self.of(holds).1 > 0 { 0 } else { standard_weapon(of) }
    }
    pub fn refinement(&self, of: &Loadout, weapon: usize, holds: bool) -> usize {
        self.of(holds).1.saturating_sub(1).min(of.weapons[weapon].len() - 1)
    }
}
// What everybody has of a resonator the game gives away.
pub fn base_sequence(of: &Loadout) -> usize {
    let given = match of.resonator.tier {
        Rarity::Limited | Rarity::FreeS0 => 0,
        Rarity::FreeS6 => 6,
        Rarity::FreeS2 => 2,
    };
    given.min(of.resonator.sequences.len())
}
