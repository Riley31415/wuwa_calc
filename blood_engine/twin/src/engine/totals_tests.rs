use super::columns::*;
use super::columns_tests::{CRIT_PAST_100, ER_AMP, ER_CRIT_RATE, drawn_converts, mainstats};
use super::gear_tests::{BUILDUP, HP_FLAT_ATK};
use super::stats::{Stat::*, *};
use super::stats_tests::{FUSED, drawn_lines, drawn_word, paid, property};
use super::totals::*;
use crate::bench::{Lines, PAID, PAID_TAGS, SCALINGS, WORN, WORN_MV, WORN_TAGS};

struct Stood {
    heavy: (bool, bool),
    light: Light,
    kind: &'static str,
    sums: [f64; 8],
}
fn stood(scaling: Scaling, converts: Converts) -> Stood {
    let hits = Together { mv: 777.7, hits: 5.0 };
    let echoes = Added::new(&mainstats());
    let row = Row::paid(FUSED, &paid());
    let ignore = vec![(DefIgnore as usize, 10.0)];
    let bonus = vec![(BonusAtk as usize, 12.0), (AddMv as usize, 8.0), (BonusAtk as usize, 0.5)];
    let heavy = Lines { adds: ignore, converts: vec![(&BUILDUP, 1.0)] };
    let light = Lines { adds: bonus, converts: vec![] };
    let counts = Counts::new(scaling, FUSED, converts.iter().map(|one| one.0), echoes.stats);
    let lit = counts.light(&light.extra());
    let mut totals = Totals::default();
    let alone = Factors::new(scaling, &row);
    let stand = totals.stand((&row, &converts, &alone), [heavy.extra()].into_iter(), &echoes, hits);
    let kind = match stand {
        Stand::Same(_) => "Same",
        Stand::Each(_) => "Each",
        Stand::On { .. } => "On",
    };
    let mut sums = [0.0; 8];
    totals.add(&stand, &lit, &echoes, hits, &mut sums);
    Stood { heavy: (counts.is_heavy(&heavy.extra()), counts.is_heavy(&light.extra())), light: lit, kind, sums }
}

#[test]
fn hits_no_main_stat_changes_stand_the_same_on_all_of_them() {
    let stood = stood(Scaling::Fixed, vec![]);
    let light: Light = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
    let sums = [5.277, 5.277, 5.277, 5.277, 5.277, 5.277, 5.277, 5.277];
    assert_eq!(stood.heavy, (true, true));
    assert_eq!(stood.kind, "Same");
    assert_eq!(stood.light.map(f64::to_bits), light.map(f64::to_bits));
    assert_eq!(stood.sums, sums);
}
#[test]
fn a_turned_buildup_still_leaves_tune_the_same_on_every_mainstat() {
    let stood = stood(Scaling::Tune, vec![(&BUILDUP, 1.0)]);
    let light: Light = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
    let sums = [
        1322.4535735044722,
        1322.4535735044722,
        1322.4535735044722,
        1322.4535735044722,
        1322.4535735044722,
        1322.4535735044722,
        1322.4535735044722,
        1322.4535735044722,
    ];
    assert_eq!(stood.heavy, (true, true));
    assert_eq!(stood.kind, "Same");
    assert_eq!(stood.light.map(f64::to_bits), light.map(f64::to_bits));
    assert_eq!(stood.sums, sums);
}
#[test]
fn hits_on_atk_stand_on_their_stat_and_what_is_light_is_added() {
    let stood = stood(Scaling::Atk, vec![]);
    let light: Light = [12.5, -0.0, -0.0, -0.0, -0.0, 8.0, -0.0];
    let sums = [
        961.2988128918404,
        1009.1930808018075,
        1047.4632762395522,
        740.8132142075577,
        1204.5985344821072,
        704.7300484693267,
        704.7300484693267,
        704.7300484693267,
    ];
    assert_eq!(stood.heavy, (true, false));
    assert_eq!(stood.kind, "On");
    assert_eq!(stood.light.map(f64::to_bits), light.map(f64::to_bits));
    assert_eq!(stood.sums, sums);
}
#[test]
fn converts_from_what_mainstats_raise_turn_their_columns() {
    let stood = stood(Scaling::Atk, vec![(&ER_CRIT_RATE, 1.0), (&HP_FLAT_ATK, 2.0)]);
    let light: Light = [12.5, -0.0, -0.0, -0.0, -0.0, 8.0, -0.0];
    let sums = [
        1149.7150814612594,
        1274.8426740132015,
        1197.4580299880595,
        1079.9558451275673,
        1394.7114047806172,
        901.1722148349519,
        901.1722148349519,
        901.1722148349519,
    ];
    assert_eq!(stood.heavy, (true, false));
    assert_eq!(stood.kind, "On");
    assert_eq!(stood.light.map(f64::to_bits), light.map(f64::to_bits));
    assert_eq!(stood.sums, sums);
}
#[test]
fn a_convert_that_reads_what_another_gives_is_worked_out_one_by_one() {
    let stood = stood(Scaling::Atk, vec![(&ER_CRIT_RATE, 2.0), (&CRIT_PAST_100, 1.0)]);
    let light: Light = [12.5, -0.0, -0.0, -0.0, -0.0, 8.0, -0.0];
    let sums = [
        1151.3788964454702,
        1158.7394691585896,
        1254.466845728811,
        1032.0473682119207,
        1347.9720920018954,
        779.6102493911092,
        779.6102493911092,
        779.6102493911092,
    ];
    assert_eq!(stood.heavy, (true, true));
    assert_eq!(stood.kind, "Each");
    assert_eq!(stood.light.map(f64::to_bits), light.map(f64::to_bits));
    assert_eq!(stood.sums, sums);
}
#[test]
fn a_convert_into_what_all_is_multiplied_by_is_worked_out_one_by_one() {
    let stood = stood(Scaling::Hp, vec![(&ER_AMP, 1.0)]);
    let light: Light = [-0.0, -0.0, -0.0, -0.0, -0.0, 8.0, -0.0];
    let sums = [
        5349.322151091377,
        5206.040532392249,
        6737.913006466057,
        5812.726328625728,
        7746.66880050287,
        4537.680333105917,
        4537.680333105917,
        4537.680333105917,
    ];
    assert_eq!(stood.heavy, (true, true));
    assert_eq!(stood.kind, "Each");
    assert_eq!(stood.light.map(f64::to_bits), light.map(f64::to_bits));
    assert_eq!(stood.sums, sums);
}

const ROUNDINGS: f64 = 97.0;
const LEAST: [StatLine; 7] = [
    (BaseAtk, 1000.0, ANY),
    (BaseHp, 9000.0, ANY),
    (BaseDef, 1000.0, ANY),
    (CritRate, 60.0, ANY),
    (CritDmg, 150.0, ANY),
    (ER, 100.0, ANY),
    (OfftuneBuildup, 100.0, ANY),
];

#[test]
fn wherever_hits_stand_they_come_to_what_each_mainstat_does_by_itself() {
    let mut stands = [0; 3];
    property(5, 4000, |rng| {
        let word = drawn_word(rng);
        let scaling = SCALINGS[rng.below(SCALINGS.len())];
        let mut row = Row::paid(word, &LEAST);
        row.pay(&drawn_lines(rng, &PAID, &PAID_TAGS, 20), 1.0);
        let mut mainstats = Vec::new();
        for _ in 0..1 + rng.below(9) {
            let from = if rng.below(4) == 0 { &WORN_MV[..] } else { &WORN[..] };
            mainstats.push(Row::paid(word, &drawn_lines(rng, from, &WORN_TAGS, 5)).adds());
        }
        let echoes = Added::new(&mainstats);
        let converts = drawn_converts(rng, 2);
        let mut layers = Vec::new();
        for _ in 0..rng.below(4) {
            let adds = adds(word, &drawn_lines(rng, &PAID, &PAID_TAGS, 3));
            layers.push(Lines { adds, converts: if rng.below(6) == 0 { drawn_converts(rng, 1) } else { vec![] } });
        }
        let hits = Together { mv: rng.below(16000) as f64 / 8.0, hits: (1 + rng.below(40)) as f64 };

        let reach = converts.iter().chain(layers.iter().flat_map(|layer| &layer.converts)).map(|one| one.0);
        let counts = Counts::new(scaling, word, reach, echoes.stats);
        let mut light = [0.0; 7];
        for layer in layers.iter().filter(|layer| !counts.is_heavy(&layer.extra())) {
            light.iter_mut().zip(counts.light(&layer.extra())).for_each(|(sum, own)| *sum += own);
        }
        let heavy = layers.iter().map(Lines::extra).filter(|extra| counts.is_heavy(extra));
        let mut totals = Totals::default();
        let stand = totals.stand((&row, &converts, &Factors::new(scaling, &row)), heavy, &echoes, hits);
        stands[match stand {
            Stand::Same(_) => 0,
            Stand::Each(_) => 1,
            Stand::On { .. } => 2,
        }] += 1;
        let mut sums = vec![0.0; echoes.column(0).len()];
        totals.add(&stand, &light, &echoes, hits, &mut sums);

        (0..echoes.wide).all(|on| {
            let mut own = row.clone();
            let mut all: Vec<_> = converts.iter().map(|&(convert, stacks)| (convert, stacks, None)).collect();
            own.take(&mainstats[on]);
            for layer in &layers {
                own.take(&layer.adds);
                all.extend(layer.converts.iter().map(|&(convert, stacks)| (convert, stacks, None)));
            }
            reaching(&mut all, word, Factors::reads(scaling));
            for (convert, stacks, _) in all {
                convert.pay(stacks, &mut own);
            }
            let total = Factors::new(scaling, &own).total(hits);
            let bound = ROUNDINGS * f64::EPSILON / 2.0 * (total.abs() + hits.hits / 2.0);
            (sums[on] - total).abs() <= bound
        })
    });
    assert!(stands.iter().all(|&count| count > 0));
}
