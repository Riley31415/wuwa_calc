use super::stats::{ANY, Stat, StatLine};

// What goes by level alone, of `data/levels.json`: `INNATE`, and by level from the first `STATUS` and `DEF_GROWTH`, in percent.
include!(concat!(env!("OUT_DIR"), "/levels.rs"));

pub const RESONATOR_LEVEL: usize = 90;
// Our choice, as the game has an enemy's DEF and RES by each of them: its base DEF, and its RES to every element.
pub struct Enemy {
    pub level: usize,
    pub def: f64,
    pub res: f64,
}
pub const ENEMY: Enemy = Enemy { level: 100, def: 800.0, res: 20.0 };

pub const DOT: f64 = STATUS[RESONATOR_LEVEL - 1];
// By hand: no source of it is found (`docs/engine/data.md` # levels).
pub const TUNE: f64 = 10027.0;
// `Calculation.CalculateHurt`.
pub const OWN_DEF: f64 = 800.0 + 8.0 * RESONATOR_LEVEL as f64;
pub const ENEMY_DEF: f64 = ENEMY.def * DEF_GROWTH[ENEMY.level - 1] / 100.0;
