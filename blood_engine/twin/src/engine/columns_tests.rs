use super::columns::*;
use super::gear::*;
use super::gear_tests::BUILDUP;
use super::stats::{Stat::*, *};
use super::stats_tests::{FUSED, drawn_lines, drawn_word, property};
use super::totals::Together;
use crate::bench::{CONVERTS, PAID, PAID_TAGS, Rng, SCALINGS};

pub static CRIT_PAST_100: Convert =
    Convert { from: CritRate, over: 100.0, per: 2.0, to: (CritDmg, ANY), late: true, ..CONVERT };
pub static ER_CRIT_RATE: Convert = Convert { over: 100.0, per: 0.5, most: 80.0, to: (CritRate, ANY), ..CONVERT };
pub static ER_AMP: Convert = Convert { per: 0.25, to: (Amp, ANY), ..CONVERT };

pub fn mainstats() -> Vec<Adds> {
    vec![
        vec![(CritRate as usize, 22.0), (BonusAtk as usize, 33.0), (ER as usize, 9.2)],
        vec![(CritDmg as usize, 44.0), (BonusAtk as usize, 33.0), (FlatAtk as usize, 150.0)],
        vec![(CritRate as usize, 43.1), (DmgBonus as usize, 30.0)],
        vec![(ER as usize, 32.0), (BonusHp as usize, 22.8), (FlatAtk as usize, 100.0)],
        vec![(CritRate as usize, 22.0), (CritRate as usize, 8.1), (DmgBonus as usize, 60.0)],
    ]
}

#[test]
fn a_column_holds_a_stat_on_each_mainstat_with_room_for_whole_lanes() {
    let added = Added::new(&mainstats());
    assert_eq!((added.wide, added.stats), (5, 265928));
    assert_eq!(added.column(CritRate as usize), [22.0, 0.0, 43.1, 0.0, 30.1, 0.0, 0.0, 0.0]);
}
#[test]
fn each_bit_from_the_lowest() {
    assert_eq!(each_bit(265928).collect::<Vec<_>>(), [3, 6, 7, 9, 10, 11, 18]);
}
#[test]
fn converts_that_reach_a_hit_off_echoes_first_and_late_last() {
    let mut converts =
        vec![(&CRIT_PAST_100, 1.0, None), (&ER_AMP, 2.0, None), (&BUILDUP, 3.0, None), (&ER_CRIT_RATE, 4.0, None)];
    assert_eq!(reaching(&mut converts, FUSED, Factors::reads(Scaling::Atk)), 244410433097);
    assert_eq!(converts.iter().map(|one| one.1).collect::<Vec<_>>(), [3.0, 2.0, 4.0, 1.0]);
}

pub fn drawn_converts(rng: &mut Rng, most: usize) -> Converts {
    let mut converts = Vec::new();
    for _ in 0..rng.below(most + 1) {
        let convert = &CONVERTS[rng.below(CONVERTS.len())];
        converts.push((convert, (1 + rng.below(3)) as f64));
    }
    converts
}

#[test]
fn converts_left_out_change_no_hit_and_those_kept_stay_in_order() {
    property(4, 1000, |rng| {
        let word = drawn_word(rng);
        let scaling = SCALINGS[rng.below(SCALINGS.len())];
        let row = Row::paid(word, &drawn_lines(rng, &PAID, &PAID_TAGS, 30));
        let mut all = Vec::new();
        for (convert, stacks) in drawn_converts(rng, 8) {
            all.push((convert, stacks, Some(all.len())));
        }
        let mut kept = all.clone();
        let counts = reaching(&mut kept, word, Factors::reads(scaling));
        all.sort_by_key(|(convert, ..)| (!convert.from.off_echoes(), convert.late));
        let places: Vec<_> = kept.iter().map(|one| one.2).collect();
        let mut with_all = row.clone();
        for (convert, stacks, _) in &all {
            convert.pay(*stacks, &mut with_all);
        }
        let mut with_kept = row.clone();
        for (convert, stacks, _) in &kept {
            convert.pay(*stacks, &mut with_kept);
        }
        let gives = |(stat, tag): (Stat, Tag)| 1 << stat as u64 | split(stat, tag).map_or(0, |split| 1 << split as u64);
        let hits = Together { mv: 777.7, hits: 5.0 };
        all.iter().map(|one| one.2).filter(|place| places.contains(place)).collect::<Vec<_>>() == places
            && kept.iter().all(|one| one.0.to.1.tags(word) && gives(one.0.to) & counts != 0)
            && Factors::new(scaling, &with_all).total(hits) == Factors::new(scaling, &with_kept).total(hits)
    });
}
