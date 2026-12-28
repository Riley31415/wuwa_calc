use std::hint::black_box;

use phrololab::engine::columns::{Added, Extra};
use phrololab::engine::gear::{CONVERT, Convert};
use phrololab::engine::stats::{Stat::*, *};
use phrololab::engine::totals::{Counts, Light, Stand, Together, Totals};

const ROUNDS: usize = 7;

pub struct Rng(pub u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mixed = (self.0 ^ self.0 >> 30).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        let mixed = (mixed ^ mixed >> 27).wrapping_mul(0x94D0_49BB_1331_11EB);
        mixed ^ mixed >> 31
    }
    pub fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
    fn eighths(&mut self, most: usize) -> f64 {
        self.below(most) as f64 / 8.0
    }
    fn pick<T: Copy>(&mut self, from: &[T]) -> T {
        from[self.below(from.len())]
    }
}
struct Digest(u64);
impl Digest {
    fn add(&mut self, value: f64) {
        self.0 = (self.0.rotate_left(5) ^ value.to_bits()).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    }
}

pub const SCALINGS: [Scaling; 8] = [
    Scaling::None,
    Scaling::Fixed,
    Scaling::Atk,
    Scaling::Hp,
    Scaling::Def,
    Scaling::Dot,
    Scaling::Tune,
    Scaling::Concord,
];
pub const TAGS: [Tag; 28] = [
    ANY,
    AERO,
    ELECTRO,
    FUSION,
    GLACIO,
    SPECTRO,
    HAVOC,
    PHYSICAL,
    BASIC,
    HEAVY,
    SKILL,
    LIBERATION,
    INTRO,
    OUTRO,
    ECHO,
    STATUS,
    BREAK,
    RUPTURE,
    CONCORD,
    HACK,
    UTILITY,
    COORDINATED,
    SPECTRO_FRAZZLE,
    AERO_EROSION,
    FUSION_BURST,
    GLACIO_CHAFE,
    ELECTRO_FLARE,
    NONE,
];
pub const ELEMENTS: [Tag; 3] = [AERO, FUSION, SPECTRO];
pub const KINDS: [Tag; 4] = [BASIC, HEAVY, SKILL, LIBERATION];
pub const SUBTYPES: [Tag; 4] = [ANY, NONE, COORDINATED, SPECTRO_FRAZZLE];
pub const PAID_TAGS: [Tag; 14] =
    [ANY, ANY, ANY, ANY, AERO, FUSION, SPECTRO, BASIC, HEAVY, SKILL, LIBERATION, NONE, COORDINATED, SPECTRO_FRAZZLE];
pub const WORN_TAGS: [Tag; 6] = [ANY, ANY, ANY, AERO, FUSION, SPECTRO];
pub const PAID: [(Stat, usize); 31] = [
    (BaseAtk, 4000),
    (BaseHp, 80000),
    (BaseDef, 8000),
    (FlatAtk, 1200),
    (FlatHp, 18000),
    (FlatDef, 600),
    (BonusAtk, 240),
    (BonusHp, 240),
    (BonusDef, 240),
    (CritRate, 80),
    (CritDmg, 160),
    (ER, 200),
    (TBB, 200),
    (OfftuneBuildup, 400),
    (HitEnergyMult, 80),
    (OfftuneMult, 80),
    (AddMv, 200),
    (MulMv, 160),
    (DmgBonus, 240),
    (Amp, 160),
    (UniqueAmp1, 120),
    (DamageReduce, 80),
    (UniqueAmp2, 120),
    (MatrixEqualizer, 120),
    (ResIgnore, 80),
    (DefIgnore, 80),
    (DefPen, 80),
    (HealingBonus, 80),
    (HealingReceived, 80),
    (ResReduce, 80),
    (DefReduce, 80),
];
pub const WORN: [(Stat, usize); 9] = [
    (BonusAtk, 264),
    (BonusHp, 264),
    (BonusDef, 330),
    (FlatAtk, 1200),
    (FlatHp, 18000),
    (CritRate, 176),
    (CritDmg, 352),
    (ER, 256),
    (DmgBonus, 240),
];
pub const WORN_MV: [(Stat, usize); 2] = [(AddMv, 200), (MulMv, 160)];
pub static CONVERTS: [Convert; 14] = [
    Convert { over: 150.0, per: 12.0, most: 1560.0, to: (FlatAtk, ANY), ..CONVERT },
    Convert { over: 125.0, step: 1.0, per: 2.0, most: 50.0, ..CONVERT },
    Convert { over: 100.0, per: 0.5, most: 80.0, to: (CritRate, ANY), ..CONVERT },
    Convert { over: 100.0, per: 1.0, most: 160.0, to: (CritDmg, ANY), ..CONVERT },
    Convert { from: CritRate, over: 100.0, per: 2.0, to: (CritDmg, ANY), late: true, ..CONVERT },
    Convert { from: TBB, per: 0.3, most: 15.0, to: (BonusAtk, ANY), late: true, ..CONVERT },
    Convert { from: OfftuneBuildup, over: 100.0, step: 10.0, per: 8.0, most: 40.0, to: (TBB, ANY), ..CONVERT },
    Convert { from: BaseHp, step: 1000.0, per: 14.0, most: 700.0, to: (FlatAtk, ANY), ..CONVERT },
    Convert { from: BaseHp, over: 25000.0, step: 1000.0, per: 3.0, most: 75.0, to: (AddMv, ANY), ..CONVERT },
    Convert { from: BasicDmgBonus, per: 0.4, to: (DmgBonus, BASIC), late: true, ..CONVERT },
    Convert { from: BaseDef, per: -1.0, to: (FlatDef, ANY), ..CONVERT },
    Convert { per: 0.25, to: (Amp, ANY), ..CONVERT },
    Convert { from: OfftuneBuildup, per: 0.2, most: 25.0, to: (BonusAtk, ANY), ..CONVERT },
    Convert { over: 100.0, per: 0.1, most: 20.0, to: (MulMv, ANY), ..CONVERT },
];

fn lines(rng: &mut Rng, from: &[(Stat, usize)], tags: &[Tag], count: usize) -> Vec<StatLine> {
    let mut lines = Vec::new();
    for _ in 0..count {
        let (stat, most) = rng.pick(from);
        let value = rng.eighths(most);
        let value = if rng.below(8) == 0 { -value } else { value };
        lines.push((stat, value, rng.pick(tags)));
    }
    lines
}
fn word(rng: &mut Rng) -> u32 {
    let (element, kind) = (rng.pick(&ELEMENTS), rng.pick(&KINDS));
    Tag::word(element, kind, rng.pick(&SUBTYPES))
}
fn converts(rng: &mut Rng, count: usize) -> Converts {
    let mut converts = Vec::new();
    for _ in 0..count {
        let convert = &CONVERTS[rng.below(CONVERTS.len())];
        converts.push((convert, (1 + rng.below(3)) as f64));
    }
    converts
}

const SETS: usize = 64;
const HITS: usize = 8192;
const DEALT_PASSES: usize = 60;
struct Hit {
    set: usize,
    word: u32,
    scaling: Scaling,
    mv: f64,
}
struct Hits {
    sets: Vec<Vec<StatLine>>,
    hits: Vec<Hit>,
}
impl Hits {
    fn new(rng: &mut Rng) -> Hits {
        let mut sets = Vec::new();
        for _ in 0..SETS {
            let count = 24 + rng.below(17);
            sets.push(lines(rng, &PAID, &PAID_TAGS, count));
        }
        let mut hits = Vec::new();
        for _ in 0..HITS {
            let (set, word) = (rng.below(SETS), word(rng));
            hits.push(Hit { set, word, scaling: rng.pick(&SCALINGS), mv: rng.eighths(4000) });
        }
        Hits { sets, hits }
    }
    fn round(&self) -> f64 {
        let mut sum = 0.0;
        for _ in 0..DEALT_PASSES {
            for hit in &self.hits {
                let row = Row::paid(hit.word, &self.sets[hit.set]);
                sum += dealt(hit.scaling, black_box(hit.mv), &row).average();
            }
        }
        sum
    }
    fn digest(&self) -> u64 {
        let mut digest = Digest(0);
        for hit in &self.hits {
            let row = Row::paid(hit.word, &self.sets[hit.set]);
            for value in row.plus(&row).of {
                digest.add(value);
            }
            let factors = Factors::new(hit.scaling, &row);
            let dealt = factors.dealt(hit.mv);
            digest.add(factors.held());
            digest.add(factors.total(Together { mv: hit.mv, hits: 3.0 }));
            digest.add(motion_value(hit.mv, &row));
            digest.add(factors.average(factors.raised(hit.mv), 1833.0, 1.3, 1.6));
            digest.add(dealt.average());
            digest.add(dealt.plain());
            digest.add(dealt.crit());
        }
        digest.0
    }
}

const WIDES: [usize; 8] = [12, 24, 36, 50, 64, 98, 130, 240];
const OUTFITS: usize = 32;
const BLOWS: usize = 512;
const EXTRAS: usize = 6;
const WAYS: usize = 4;
const TOTALS_PASSES: usize = 40;
struct Outfit {
    word: u32,
    echoes: Added,
}
pub struct Lines {
    pub adds: Adds,
    pub converts: Converts,
}
impl Lines {
    pub fn extra(&self) -> Extra<'_> {
        Extra { adds: &self.adds, converts: &self.converts }
    }
}
struct Blow {
    outfit: usize,
    row: Row,
    converts: Converts,
    alone: Factors,
    added: Vec<Lines>,
    hits: Together,
    ways: [usize; WAYS],
}
struct Blows {
    outfits: Vec<Outfit>,
    blows: Vec<Blow>,
}
impl Blows {
    fn new(rng: &mut Rng) -> Blows {
        let mut outfits = Vec::new();
        for on in 0..OUTFITS {
            let word = word(rng);
            let mut mainstats = Vec::new();
            for _ in 0..WIDES[on % WIDES.len()] {
                let mut worn = lines(rng, &WORN, &WORN_TAGS, 12);
                if on % 4 == 3 {
                    worn.extend(lines(rng, &WORN_MV, &WORN_TAGS, 1));
                }
                mainstats.push(Row::paid(word, &worn).adds());
            }
            outfits.push(Outfit { word, echoes: Added::new(&mainstats) });
        }
        let mut blows = Vec::new();
        for _ in 0..BLOWS {
            let outfit = rng.below(OUTFITS);
            let word = outfits[outfit].word;
            let mut paid = vec![(ER, 100.0, ANY), (BaseHp, 9000.0, ANY), (OfftuneBuildup, 100.0, ANY)];
            let count = 20 + rng.below(11);
            paid.extend(lines(rng, &PAID, &PAID_TAGS, count));
            let row = Row::paid(word, &paid);
            let alone = Factors::new(rng.pick(&SCALINGS), &row);
            let count = rng.below(3);
            let own = converts(rng, count);
            let mut added = Vec::new();
            for _ in 0..EXTRAS {
                let count = 1 + rng.below(4);
                let adds = adds(word, &lines(rng, &PAID, &PAID_TAGS, count));
                let count = rng.below(4) / 3;
                added.push(Lines { adds, converts: converts(rng, count) });
            }
            let hits = Together { mv: rng.eighths(16000), hits: (1 + rng.below(40)) as f64 };
            let ways = std::array::from_fn(|_| rng.below(1 << EXTRAS));
            blows.push(Blow { outfit, row, converts: own, alone, added, hits, ways });
        }
        Blows { outfits, blows }
    }
    fn play(&self, totals: &mut Totals, sums: &mut [f64], mut seen: impl FnMut(&Stand, &Added, &[f64])) {
        for blow in &self.blows {
            let Outfit { word, echoes } = &self.outfits[blow.outfit];
            let sums = &mut sums[..echoes.column(0).len()];
            let layers = blow.added.iter().flat_map(|lines| &lines.converts);
            let reach = blow.converts.iter().chain(layers).map(|&(convert, _)| convert);
            let counts = Counts::new(blow.alone.scaling(), *word, reach, echoes.stats);
            let heavy: Vec<bool> = blow.added.iter().map(|lines| counts.is_heavy(&lines.extra())).collect();
            let own: Vec<Light> = blow.added.iter().map(|lines| counts.light(&lines.extra())).collect();
            totals.dress();
            totals.clear();
            for way in blow.ways {
                let worn = (0..EXTRAS).filter(|&at| heavy[at] && way >> at & 1 != 0).map(|at| blow.added[at].extra());
                let hits = Together { mv: black_box(blow.hits.mv), hits: blow.hits.hits };
                let stand = totals.stand((&blow.row, &blow.converts, &blow.alone), worn, echoes, hits);
                sums.fill(0.0);
                for lit in blow.ways {
                    let mut light = [0.0; 7];
                    for at in (0..EXTRAS).filter(|&at| !heavy[at] && lit >> at & 1 != 0) {
                        light.iter_mut().zip(own[at]).for_each(|(sum, own)| *sum += own);
                    }
                    totals.add(&stand, &light, echoes, hits, sums);
                }
                seen(&stand, echoes, sums);
            }
        }
    }
    fn round(&self, totals: &mut Totals, sums: &mut [f64]) -> f64 {
        let mut sum = 0.0;
        for _ in 0..TOTALS_PASSES {
            self.play(totals, sums, |_, _, sums| sums.iter().for_each(|one| sum += one));
        }
        sum
    }
    fn digest(&self, totals: &mut Totals, sums: &mut [f64]) -> (u64, [usize; 5]) {
        let (mut digest, mut stands) = (Digest(0), [0; 5]);
        self.play(totals, sums, |stand, echoes, sums| {
            sums.iter().for_each(|&sum| digest.add(sum));
            match stand {
                Stand::Same(_) => stands[0] += 1,
                Stand::Each(_) => stands[1] += 1,
                Stand::On { turned, .. } => {
                    let is_mv = turned[5].or(turned[6]).is_some() || echoes.stats & Factors::OWN_MV != 0;
                    stands[if is_mv { 3 } else { 2 }] += 1;
                    stands[4] += usize::from(turned.iter().any(Option::is_some));
                }
            }
        });
        (digest.0, stands)
    }
}

fn declared() -> u64 {
    let mut digest = Digest(0);
    for tag in TAGS {
        for word in [0, 65, 8259] {
            digest.add(f64::from(tag.over(word)));
            digest.add(f64::from(tag.or(BASIC).over(word)));
            digest.add(if Tag::is_whole(tag.over(word)) { 1.0 } else { 0.0 });
        }
    }
    for (stat, _) in PAID {
        digest.add(stat.bits() as f64);
        digest.add(if stat.steers() { 1.0 } else { 0.0 });
    }
    for scaling in SCALINGS {
        digest.add(Factors::reads(scaling.or(Scaling::Hp)) as f64);
    }
    digest.0
}
fn timed(name: &str, digest: u64, now: impl Fn() -> u64, mut round: impl FnMut() -> f64) -> String {
    let mut sums = Vec::new();
    let mut ns = Vec::new();
    for _ in 0..ROUNDS {
        let start = now();
        sums.push(black_box(round()).to_bits());
        ns.push((now() - start).to_string());
    }
    assert!(sums.iter().all(|sum| *sum == sums[0]), "{name}: rounds differ");
    format!("{name} checksum={:016x} digest={digest:016x} ns={}\n", sums[0], ns.join(","))
}
pub fn report(now: impl Fn() -> u64) -> String {
    let mut rng = Rng(black_box(20_260_101));
    let hits = Hits::new(&mut rng);
    let blows = Blows::new(&mut rng);
    let dealt = timed("dealt", hits.digest(), &now, || hits.round());
    let (mut totals, mut sums) = (Totals::default(), vec![0.0; 240]);
    let (digest, [same, each, on, on_mv, turned]) = blows.digest(&mut totals, &mut sums);
    let totals = timed("totals", digest, &now, || blows.round(&mut totals, &mut sums));
    let stands = format!("stands same={same} each={each} on={on} on_mv={on_mv} turned={turned}\n");
    format!("{dealt}{totals}{stands}declared digest={:016x}\n", declared())
}
