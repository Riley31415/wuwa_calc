use super::stats::{Stat::*, *};
use super::totals::Together;
use crate::bench::{ELEMENTS, KINDS, PAID, PAID_TAGS, Rng, SUBTYPES, TAGS};

pub const FUSED: u32 = Tag::word(FUSION, BASIC, SPECTRO_FRAZZLE);
pub fn paid() -> Vec<StatLine> {
    vec![
        (BaseAtk, 1012.7, ANY),
        (BaseHp, 10825.0, ANY),
        (BaseDef, 1184.0, ANY),
        (BonusAtk, 46.6, ANY),
        (FlatAtk, 350.0, ANY),
        (CritRate, 62.3, ANY),
        (CritDmg, 251.4, ANY),
        (ER, 131.6, ANY),
        (OfftuneBuildup, 137.0, ANY),
        (DmgBonus, 30.0, FUSION),
        (DmgBonus, 22.5, BASIC),
        (DmgBonus, 99.0, HEAVY),
        (Amp, 15.0, ANY),
        (Amp, 38.0, SPECTRO_FRAZZLE),
        (CritRate, 5.5, SPECTRO_FRAZZLE),
        (UniqueAmp1, 12.0, ANY),
        (MatrixEqualizer, 7.0, ANY),
        (ResReduce, 11.0, ANY),
        (ResIgnore, 9.0, ANY),
        (DefReduce, 18.0, ANY),
        (DefIgnore, 13.0, ANY),
        (DefPen, 4.0, ANY),
        (TBB, 33.0, ANY),
        (AddMv, 21.0, ANY),
        (MulMv, 17.0, ANY),
    ]
}

#[test]
fn every_stat_has_a_place_in_a_row() {
    assert_eq!(STATS, Row::new(0).of.len());
}
#[test]
fn rounding() {
    assert_eq!(whole(-2.5), -3.0);
    assert_eq!(floored(2.99999999), 3.0);
    assert_eq!(fold(1012.7, 46.6, 350.0), 1833.0);
}
#[test]
fn a_row_reads_a_base_stat_folded_and_any_other_as_it_is() {
    let row = Row::paid(FUSED, &paid());
    assert_eq!(FUSED, 8259);
    assert_eq!(row.read(BaseAtk), 1833.0);
    assert_eq!(row.read(BaseHp), 10825.0);
    assert_eq!(row.read(ER), 131.6);
    assert_eq!(motion_value(123.4, &row), 168.948);
}
#[test]
fn lines_are_told_apart_by_tag_and_what_names_a_subtype_or_basic_counts_twice() {
    let want = [(18, 30.0), (18, 22.5), (32, 22.5), (19, 15.0), (19, 38.0), (31, 38.0), (9, 5.5), (33, 5.5)];
    assert_eq!(adds(FUSED, &paid()[9..15]), want);
}
#[test]
fn a_row_taken_apart_and_put_together_again_is_the_same() {
    let row = Row::paid(FUSED, &paid());
    let mut again = Row::new(FUSED);
    again.take(&row.adds());
    assert_eq!(again.of, row.of);
    assert_eq!(row.plus(&again).get(ER), 263.2);
}
#[test]
fn a_hit_at_every_scaling() {
    let want = [
        (Scaling::None, 0.0, 0.0, 0.0, 0.0),
        (Scaling::Fixed, 1.0, 1.0, 1.0, 5.277),
        (Scaling::Atk, 98.0, 48.0, 122.0, 600.0226960015895),
        (Scaling::Hp, 582.0, 287.0, 722.0, 3555.769604046485),
        (Scaling::Def, 63.0, 31.0, 78.0, 386.6908740130289),
        (Scaling::Dot, 48.0, 48.0, 48.0, 294.7314924300137),
        (Scaling::Tune, 151.0, 151.0, 151.0, 924.6018197353285),
        (Scaling::Concord, 259.0, 259.0, 259.0, 1583.3005874065498),
    ];
    let row = Row::paid(FUSED, &paid());
    for (scaling, average, plain, crit, total) in want {
        let hit = dealt(scaling, 123.4, &row);
        assert_eq!((hit.average(), hit.plain(), hit.crit()), (average, plain, crit));
        assert_eq!(Factors::new(scaling, &row).total(Together { mv: 777.7, hits: 5.0 }), total);
    }
}
#[test]
fn res_under_0_under_80_percent_and_past_it() {
    let want = [(20.0, 0.5372750642673523), (-50.0, 0.2442159383033419), (-90.0, 0.08880579574666979)];
    for (reduce, held) in want {
        assert_eq!(Factors::new(Scaling::Atk, &Row::paid(FUSED, &[(ResReduce, reduce, ANY)])).held(), held);
    }
}
#[test]
fn the_stats_that_count_for_a_hit() {
    assert_eq!(Factors::HELD, 244409962496);
    assert_eq!(Factors::OWN_MV, 196608);
    assert_eq!(Factors::OFF_STAT, 25770000384);
    assert_eq!(Factors::reads(Scaling::Hp), 244410422930);
    assert_eq!(Factors::reads(Scaling::Dot), 270179962880);
}

const NAMING: usize = 27;
pub fn property(seed: u64, trials: u64, mut holds: impl FnMut(&mut Rng) -> bool) {
    for trial in 0..trials {
        assert!(holds(&mut Rng(seed << 32 | trial)), "trial {trial}");
    }
}
pub fn drawn_word(rng: &mut Rng) -> u32 {
    let element = ELEMENTS[rng.below(ELEMENTS.len())];
    let kind = KINDS[rng.below(KINDS.len())];
    Tag::word(element, kind, SUBTYPES[rng.below(SUBTYPES.len())])
}
pub fn drawn_lines(rng: &mut Rng, from: &[(Stat, usize)], tags: &[Tag], most: usize) -> Vec<StatLine> {
    let mut lines = Vec::new();
    for _ in 0..rng.below(most + 1) {
        let (stat, eighths) = from[rng.below(from.len())];
        lines.push((stat, rng.below(eighths) as f64 / 8.0, tags[rng.below(tags.len())]));
    }
    lines
}

#[test]
fn whole_is_floor_for_all_it_is_said_to_be() {
    property(1, 4000, |rng| {
        let value = if rng.below(2) == 0 {
            f64::from_bits((rng.below(2) << 63 | rng.below(1074) << 52 | rng.below(1 << 52)) as u64)
        } else {
            rng.below(1 << 40) as f64 / 8.0 - 1e9
        };
        whole(value) == value.floor()
    });
}
#[test]
fn a_word_tagged_over_has_the_tag_once_and_for_all() {
    property(2, 1000, |rng| {
        let tag = TAGS[rng.below(NAMING)];
        let word = tag.over(rng.below(1 << 18) as u32);
        tag.tags(word) && tag.over(word) == word
    });
}
#[test]
fn any_row_taken_apart_and_put_together_again_is_the_same() {
    property(3, 1000, |rng| {
        let row = Row::paid(drawn_word(rng), &drawn_lines(rng, &PAID, &PAID_TAGS, 40));
        let mut again = Row::new(row.word);
        again.take(&row.adds());
        again.of == row.of
    });
}
