use std::ops::Range;

use super::fight::Fight;
use super::stats::{Row, Scaling, Stat, floored};

const DOT: f64 = 3674.0;
const TUNE: f64 = 10027.0;
const OWN_DEF: f64 = 1520.0;
const ENEMY_DEF: f64 = 1592.0;

// All a hit's damage comes to but for its member's main stats and substats, which play the same fight whatever they are.
pub struct Hit {
    // On the game clock.
    pub at: i32,
    pub row: usize,
    pub who: usize,
    pub mv: f64,
    pub stats: Row,
    // What those have a part in, in `Fight::converted`.
    pub converts: Range<usize>,
}
impl Fight {
    pub fn hit_with(&self, hit: &Hit, echoes: &Row) -> (Row, Dealt) {
        let mut row = hit.stats.plus(echoes);
        self.converted[hit.converts.clone()].iter().for_each(|(convert, stacks)| convert.pay(*stacks, &mut row));
        let dealt = dealt(self.rows[hit.row].press.action.scaling, hit.mv, &row);
        (row, dealt)
    }
}

pub fn motion_value(mv: f64, row: &Row) -> f64 {
    (mv + row.get(Stat::AddMv)) * (1.0 + row.pct(Stat::MulMv))
}

fn res_factor(res: f64) -> f64 {
    if res < 0.0 {
        1.0 - res / 2.0
    } else if res < 0.8 {
        1.0 - res
    } else {
        1.0 / (1.0 + 5.0 * res)
    }
}

// Before the game floors it.
pub struct Dealt {
    plain: f64,
    rate: f64,
    crit: f64,
}
impl Dealt {
    pub fn average(&self) -> f64 {
        let crit = if self.rate >= 1.0 { self.crit } else { (1.0 - self.rate) + self.crit * self.rate };
        (self.plain * crit).floor()
    }
    pub fn plain(&self) -> f64 {
        self.plain.floor()
    }
    pub fn crit(&self) -> f64 {
        (self.plain * self.crit).floor()
    }
}
// The order of every product is the TypeScript engine's, so both round alike.
pub fn dealt(scaling: Scaling, mv: f64, row: &Row) -> Dealt {
    let flat = |plain| Dealt { plain, rate: 0.0, crit: 1.0 };
    let stat = match scaling {
        Scaling::None => return flat(0.0),
        Scaling::Fixed => return flat(mv / 100.0),
        Scaling::Atk => row.fold(Stat::BaseAtk),
        Scaling::Hp => row.fold(Stat::BaseHp),
        Scaling::Def => row.fold(Stat::BaseDef),
        Scaling::Dot => DOT,
        Scaling::Tune | Scaling::Concord => TUNE,
    };
    let dot = scaling == Scaling::Dot;
    let tune = matches!(scaling, Scaling::Tune | Scaling::Concord);
    let pierce = if dot { 0.0 } else { 1.0 };
    let own = |whole: Stat, subtype: Stat| row.pct(if dot { subtype } else { whole });

    let amp = if tune { 1.0 } else { 1.0 + own(Stat::Amp, Stat::SubtypeAmp) };
    let bonus = if dot || tune { 1.0 } else { 1.0 + row.pct(Stat::DmgBonus) };
    let boost = if tune { 1.0 + row.pct(Stat::TBB) } else { 1.0 };
    let res = (0.0 - row.pct(Stat::ResIgnore) * pierce - row.pct(Stat::ResReduce)) * 100.0;
    let def = if scaling == Scaling::Concord {
        1.0
    } else {
        // The game floors the reduced DEF, then takes the pen (off base) unfloored.
        let left =
            (ENEMY_DEF * (1.0 - row.pct(Stat::DefReduce))).floor() - ENEMY_DEF * pierce * row.get(Stat::DefPen) / 100.0;
        let shred = 1.0 - ((1.0 - pierce * row.get(Stat::DefIgnore) / 100.0) * left) / ENEMY_DEF;
        OWN_DEF / (OWN_DEF + (1.0 - shred) * ENEMY_DEF)
    };
    let unique1 = 1.0 + own(Stat::UniqueAmp1, Stat::SubtypeUniqueAmp1);
    let unique2 = 1.0 + own(Stat::UniqueAmp2, Stat::SubtypeUniqueAmp2);
    let reduce = (1.0 - own(Stat::DamageReduce, Stat::SubtypeDamageReduce)).max(0.0);
    let matrix = 1.0 / (1.0 + pierce * row.get(Stat::MatrixEqualizer) / 100.0);
    let (rate, crit) = if dot || tune {
        let crit = row.pct(Stat::SubtypeCritDmg);
        (row.pct(Stat::SubtypeCritRate), if crit == 0.0 { 1.0 } else { crit })
    } else {
        (row.pct(Stat::CritRate), row.pct(Stat::CritDmg))
    };

    let final_mv = motion_value(mv, row) / 10000.0;
    let plain = final_mv
        * floored(stat)
        * amp
        * bonus
        * boost
        * res_factor(res / 100.0)
        * def
        * unique1
        * unique2
        * reduce
        * matrix;
    Dealt { plain, rate, crit }
}
