use crate::engine::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sub {
    CritRate,
    CritDmg,
    Er,
    AtkPct,
    FlatAtk,
    HpPct,
    FlatHp,
    DefPct,
    FlatDef,
    Basic,
    Heavy,
    Skill,
    Liberation,
}
use Sub::{AtkPct, DefPct, Er, HpPct};
pub const ALL: [Sub; 13] = [
    Sub::CritRate,
    Sub::CritDmg,
    Er,
    AtkPct,
    Sub::FlatAtk,
    HpPct,
    Sub::FlatHp,
    DefPct,
    Sub::FlatDef,
    Sub::Basic,
    Sub::Heavy,
    Sub::Skill,
    Sub::Liberation,
];
impl Sub {
    // A middling roll of it, and a high one: the highest percentile an ER roll still lands on 10% at.
    pub fn line(self, high: bool) -> StatLine {
        let (stat, middling, best, tag) = match self {
            Sub::CritRate => (CritRate, 7.5, 8.1, ANY),
            Sub::CritDmg => (CritDmg, 15.0, 16.2, ANY),
            Er => (ER, 9.2, 10.0, ANY),
            AtkPct => (BonusAtk, 8.6, 9.4, ANY),
            Sub::FlatAtk => (FlatAtk, 40.0, 50.0, ANY),
            HpPct => (BonusHp, 8.6, 9.4, ANY),
            Sub::FlatHp => (FlatHp, 430.0, 470.0, ANY),
            DefPct => (BonusDef, 10.9, 11.8, ANY),
            Sub::FlatDef => (FlatDef, 50.0, 60.0, ANY),
            Sub::Basic => (DmgBonus, 8.6, 9.4, BASIC),
            Sub::Heavy => (DmgBonus, 8.6, 9.4, HEAVY),
            Sub::Skill => (DmgBonus, 8.6, 9.4, SKILL),
            Sub::Liberation => (DmgBonus, 8.6, 9.4, LIBERATION),
        };
        (stat, if high { best } else { middling }, tag)
    }
}

// The rolls five echoes have between them, and how many of those are ER.
pub struct Tier {
    pub rolls: i32,
    pub lines: Vec<StatLine>,
}
pub struct Spread {
    // The fewest ER rolls first.
    pub tiers: Vec<Tier>,
    pub er_roll: f64,
    // Its rolls with no ER at all, for who has no Energy to fill.
    no_er: Option<Vec<StatLine>>,
}
impl Spread {
    pub fn none() -> Spread {
        Spread::new(false, vec![(0, vec![])], None)
    }
    pub fn worn_with(mut self, energy: bool) -> Spread {
        if let Some(lines) = self.no_er.take().filter(|_| !energy) {
            self.tiers.truncate(1);
            self.tiers[0].lines = lines;
        }
        self
    }
    // The one worn for this many ER rolls, the last where none has as many.
    pub fn tier(&self, rolls: i32) -> usize {
        self.tiers.iter().position(|t| t.rolls >= rolls).unwrap_or(self.tiers.len() - 1)
    }
    // The most ER rolls it can carry.
    pub fn most(&self) -> i32 {
        self.tiers.last().map_or(0, |t| t.rolls)
    }
    fn new(high: bool, tiers: Vec<(i32, Vec<(Sub, i32)>)>, no_er: Option<Vec<(Sub, i32)>>) -> Spread {
        let line = |&(sub, n): &(Sub, i32)| {
            let (stat, value, tag) = sub.line(high);
            (stat, value * n as f64, tag)
        };
        let tier = |(rolls, counts): (i32, Vec<(Sub, i32)>)| Tier { rolls, lines: counts.iter().map(line).collect() };
        let no_er = no_er.map(|counts| counts.iter().map(line).collect());
        Spread { tiers: tiers.into_iter().map(tier).collect(), er_roll: Er.line(high).1, no_er }
    }
}
fn with_er(named: &[Sub], place: usize) -> Vec<Sub> {
    let rest: Vec<Sub> = named.iter().copied().filter(|&s| s != Er).collect();
    [&rest[..place], &[Er], &rest[place..]].concat()
}

// Named from the most wanted, by how many rolls each gets; every other substat gets one.
pub fn substats(named: [Sub; 6]) -> Spread {
    const SHAPE: [i32; 5] = [5, 5, 2, 2, 2];
    let counts = |named: &[Sub], shape: [i32; 5]| {
        let mut out: Vec<(Sub, i32)> = named.iter().copied().zip(shape).collect();
        let rest: Vec<Sub> = ALL.into_iter().filter(|s| !out.iter().any(|(o, _)| o == s)).collect();
        out.extend(rest.into_iter().map(|s| (s, 1)));
        out
    };
    let held = named.iter().position(|&s| s == Er).map_or(1, |at| SHAPE.get(at).copied().unwrap_or(1));
    let mut tiers = vec![(held, counts(&named, SHAPE))];
    // The third ER roll is bought off the second-best stat; past three, an ER 3-cost does better.
    for (rolls, shape) in [(2, SHAPE), (3, [5, 4, 3, 2, 2])] {
        if rolls > held {
            tiers.push((rolls, counts(&with_er(&named, 2), shape)));
        }
    }
    Spread::new(false, tiers, None)
}
pub fn high_subs(named: [Sub; 7]) -> Spread {
    const SHAPE: [i32; 7] = [5, 5, 5, 4, 3, 2, 1];
    let counts = |named: &[Sub]| named.iter().copied().zip(SHAPE).collect::<Vec<_>>();
    let tiers = match named.iter().position(|&s| s == Er) {
        Some(own) => vec![(SHAPE[own], counts(&named))],
        None => [(1, 6), (2, 5), (3, 4), (4, 3)].map(|(rolls, at)| (rolls, counts(&with_er(&named[..6], at)))).into(),
    };
    let no_er = (!named.contains(&Er)).then(|| counts(&named));
    Spread::new(true, tiers, no_er)
}
