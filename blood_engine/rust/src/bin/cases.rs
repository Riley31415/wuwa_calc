use phrololab::engine::columns::{Added, Extra, each_bit, reaching};
use phrololab::engine::gear::{CONVERT, Convert};
use phrololab::engine::stats::{Stat::*, *};
use phrololab::engine::totals::{Counts, Stand, Together, Totals};

static CRIT_PAST_100: Convert =
    Convert { from: CritRate, over: 100.0, per: 2.0, to: (CritDmg, ANY), late: true, ..CONVERT };
static ER_CRIT_RATE: Convert = Convert { over: 100.0, per: 0.5, most: 80.0, to: (CritRate, ANY), ..CONVERT };
static ER_AMP: Convert = Convert { per: 0.25, to: (Amp, ANY), ..CONVERT };
static BUILDUP: Convert =
    Convert { from: OfftuneBuildup, over: 100.0, step: 10.0, per: 8.0, most: 40.0, to: (TBB, ANY), ..CONVERT };
static HP_FLAT_ATK: Convert =
    Convert { from: BaseHp, step: 1000.0, per: 14.0, most: 700.0, to: (FlatAtk, ANY), ..CONVERT };

fn paid() -> Vec<StatLine> {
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
fn stats(word: u32) {
    let row = Row::paid(word, &paid());
    println!("read {:?} {:?} {:?}", row.read(BaseAtk), row.read(BaseHp), row.read(ER));
    println!("motion_value {:?}", motion_value(123.4, &row));
    for scaling in [
        Scaling::None,
        Scaling::Fixed,
        Scaling::Atk,
        Scaling::Hp,
        Scaling::Def,
        Scaling::Dot,
        Scaling::Tune,
        Scaling::Concord,
    ] {
        let factors = Factors::new(scaling, &row);
        let (hit, total) = (dealt(scaling, 123.4, &row), factors.total(Together { mv: 777.7, hits: 5.0 }));
        println!("(.{scaling:?}, {:?}, {:?}, {:?}, {total:?}),", hit.average(), hit.plain(), hit.crit());
    }
    for reduce in [20.0, -50.0, -90.0] {
        let held = Factors::new(Scaling::Atk, &Row::paid(word, &[(ResReduce, reduce, ANY)])).held();
        println!("res {reduce:?} {held:?}");
    }
    println!("HELD {} OWN_MV {} OFF_STAT {}", Factors::HELD, Factors::OWN_MV, Factors::OFF_STAT);
    println!("reads {} {}", Factors::reads(Scaling::Hp), Factors::reads(Scaling::Dot));
    println!("adds {:?}", adds(word, &paid()[9..15]));
}
fn gear(word: u32) {
    println!("given {:?} {:?} {:?}", BUILDUP.given(99.0), BUILDUP.given(137.0), BUILDUP.given(1000.0));
    let mut row = Row::paid(word, &paid());
    HP_FLAT_ATK.pay(1.5, &mut row);
    println!("pay {:?}", row.get(FlatAtk));
}
fn mainstats() -> Vec<Adds> {
    let of = |lines: &[(Stat, f64)]| lines.iter().map(|&(stat, value)| (stat as usize, value)).collect();
    vec![
        of(&[(CritRate, 22.0), (BonusAtk, 33.0), (ER, 9.2)]),
        of(&[(CritDmg, 44.0), (BonusAtk, 33.0), (FlatAtk, 150.0)]),
        of(&[(CritRate, 43.1), (DmgBonus, 30.0)]),
        of(&[(ER, 32.0), (BonusHp, 22.8), (FlatAtk, 100.0)]),
        of(&[(CritRate, 22.0), (CritRate, 8.1), (DmgBonus, 60.0)]),
    ]
}
fn columns(word: u32) {
    let added = Added::new(&mainstats());
    println!("wide {} stats {} crit {:?}", added.wide, added.stats, added.column(CritRate as usize));
    println!("each_bit {:?}", each_bit(added.stats).collect::<Vec<_>>());
    let mut converts = vec![(&CRIT_PAST_100, 1.0, None), (&ER_AMP, 2.0, None), (&BUILDUP, 3.0, None)];
    converts.push((&ER_CRIT_RATE, 4.0, None));
    let counts = reaching(&mut converts, word, Factors::reads(Scaling::Atk));
    println!("reaching {counts} {:?}", converts.iter().map(|(_, stacks, _)| *stacks).collect::<Vec<_>>());
}
fn totals(word: u32) {
    let echoes = Added::new(&mainstats());
    let row = Row::paid(word, &paid());
    let (hits, mut totals) = (Together { mv: 777.7, hits: 5.0 }, Totals::default());
    let none = Vec::new();
    let heavy = (vec![(DefIgnore as usize, 10.0)], vec![(&BUILDUP, 1.0)]);
    let light = vec![(BonusAtk as usize, 12.0), (AddMv as usize, 8.0), (BonusAtk as usize, 0.5)];
    let cases: [(&str, Scaling, Converts); 6] = [
        ("fixed", Scaling::Fixed, vec![]),
        ("tune", Scaling::Tune, vec![(&BUILDUP, 1.0)]),
        ("atk", Scaling::Atk, vec![]),
        ("turned", Scaling::Atk, vec![(&ER_CRIT_RATE, 1.0), (&HP_FLAT_ATK, 2.0)]),
        ("chained", Scaling::Atk, vec![(&ER_CRIT_RATE, 2.0), (&CRIT_PAST_100, 1.0)]),
        ("amp", Scaling::Hp, vec![(&ER_AMP, 1.0)]),
    ];
    for (name, scaling, converts) in &cases {
        let reach = converts.iter().map(|&(convert, _)| convert);
        let counts = Counts::new(*scaling, word, reach, echoes.stats);
        let [heavy, light] = [(&heavy.0, &heavy.1), (&light, &none)].map(|(adds, converts)| Extra { adds, converts });
        println!("{name} heavy {} {}", counts.is_heavy(&heavy), counts.is_heavy(&light));
        let lit = counts.light(&light);
        println!("{name} light {lit:?}");
        let stand = totals.stand((&row, converts, &Factors::new(*scaling, &row)), [heavy].into_iter(), &echoes, hits);
        let kind = match stand {
            Stand::Same(_) => "Same",
            Stand::Each(_) => "Each",
            Stand::On { .. } => "On",
        };
        let mut sums = [0.0; 8];
        totals.add(&stand, &lit, &echoes, hits, &mut sums);
        println!("{name} {kind} {sums:?}");
    }
}
fn main() {
    let word = Tag::word(FUSION, BASIC, SPECTRO_FRAZZLE);
    println!("word {word} {:?} {:?} {:?}", whole(-2.5), floored(2.99999999), fold(1012.7, 46.6, 350.0));
    stats(word);
    gear(word);
    columns(word);
    totals(word);
}
