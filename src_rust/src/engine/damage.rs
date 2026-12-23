use super::stats::{Row, Scaling, Stat};

const DOT: f64 = 3674.0;
const TUNE: f64 = 10027.0;
const OWN_DEF: f64 = 1520.0;
const ENEMY_DEF: f64 = 1592.0;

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

// The order of every product is the TypeScript engine's, so both round alike.
pub fn average(scaling: Scaling, mv: f64, row: &Row) -> f64 {
    let stat = match scaling {
        Scaling::None => return 0.0,
        Scaling::Fixed => return (mv / 100.0).floor(),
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
    let crit = if rate >= 1.0 { crit } else { (1.0 - rate) + crit * rate };

    let final_mv = (mv + row.get(Stat::AddMv)) * (1.0 + row.pct(Stat::MulMv)) / 10000.0;
    let plain = final_mv
        * stat.floor()
        * amp
        * bonus
        * boost
        * res_factor(res / 100.0)
        * def
        * unique1
        * unique2
        * reduce
        * matrix;
    (plain * crit).floor()
}
