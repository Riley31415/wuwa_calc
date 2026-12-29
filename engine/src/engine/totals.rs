use super::columns::{Added, Extra, each_bit, reaching};
use super::effect::Convert;
use super::stats::{Factors, Row, Scaling, Stat, floored, fold, split, whole};

// Hits on the same stats: their motion values together, and how many they are.
#[derive(Clone, Copy)]
pub struct Together {
    pub mv: f64,
    pub hits: f64,
}
// What one stack of a convert makes of a stat on each of an outfit's mainstats, where the rest of it comes to `read`.
struct Made {
    convert: &'static Convert,
    read: [f64; 3],
    of: Vec<f64>,
}
// What only has to be added to where hits stand: the bonus and the flat of their stat, the damage bonus, the Crit Rate and
// Crit DMG, and what is added to a motion value and multiplies it.
pub type Light = [f64; 7];
fn lights(scaling: Scaling) -> Option<(Stat, [Stat; 7])> {
    let [base, bonus, flat] = scaling.echoed()?.folds()?;
    Some((base, [bonus, flat, Stat::DmgBonus, Stat::CritRate, Stat::CritDmg, Stat::AddMv, Stat::MulMv]))
}
// What of all that is worn beside the fight counts for hits, a bit for each stat: the light, and all.
pub struct Counts {
    scaling: Scaling,
    light: u64,
    all: u64,
}
impl Counts {
    // `converts`: all that may reach them. `echoed`: the stats some outfit adds to.
    pub fn new(scaling: Scaling, word: u32, converts: impl Iterator<Item = &'static Convert>, echoed: u64) -> Counts {
        let mut converts: Vec<_> = converts.map(|convert| (convert, 1.0, None)).collect();
        let all = reaching(&mut converts, word, Factors::reads(scaling));
        let given = converts.iter().fold(0, |bits, (convert, ..)| bits | gives(convert));
        let read = converts.iter().fold(0, |bits, (convert, ..)| bits | convert.from.bits());
        let light = match lights(scaling) {
            Some((base, stats))
                if read & given == 0 && (given | echoed) & all & (Factors::HELD | 1 << base as u64) == 0 =>
            {
                stats.iter().fold(0, |bits, &stat| bits | 1 << stat as u64) & !read
            }
            _ => 0,
        };
        Counts { scaling, light, all }
    }
    pub fn is_heavy(&self, extra: &Extra) -> bool {
        !extra.converts.is_empty() || extra.adds.iter().any(|(stat, _)| self.all & !self.light & 1 << stat != 0)
    }
    pub fn light(&self, extra: &Extra) -> Light {
        let stats = lights(self.scaling).map(|(_, stats)| stats.map(|stat| stat as usize));
        let sum = |stat| extra.adds.iter().filter(|(own, _)| *own == stat).map(|(_, n)| n).sum();
        stats.map_or([0.0; 7], |stats| stats.map(sum))
    }
}
// Where hits stand with all that isn't light. Each column is where it starts in `Totals::columns`.
pub enum Stand {
    // The same on every mainstat.
    Same(f64),
    // What they come to on each.
    Each(usize),
    On { stats: [Stat; 7], base: f64, own: Light, held: f64, turned: [Option<usize>; 7] },
}
// What hits come to on all of an outfit's mainstats, none of them floored by itself: each is taken to lose half a point.
pub struct Totals {
    row: Row,
    converts: Vec<(&'static Convert, f64, Option<usize>)>,
    made: Vec<Made>,
    columns: Vec<f64>,
}
impl Default for Totals {
    fn default() -> Totals {
        Totals { row: Row::new(0), converts: Vec::new(), made: Vec::new(), columns: Vec::new() }
    }
}
impl Totals {
    // Before anything stands on another outfit.
    pub fn dress(&mut self) {
        self.made.clear();
    }
    // Before other hits do.
    pub fn clear(&mut self) {
        self.columns.clear();
    }
    pub fn stand<'a>(
        &mut self,
        (row, converts, alone): (&Row, &[(&'static Convert, f64)], &Factors),
        extras: impl Iterator<Item = Extra<'a>>,
        echoes: &Added,
        hits: Together,
    ) -> Stand {
        let Totals { row: own, converts: all, made, columns } = self;
        let scaling = alone.scaling();
        (own.of, own.word) = (row.of, row.word);
        all.clear();
        all.extend(converts.iter().map(|&(convert, stacks)| (convert, stacks, None)));
        for extra in extras {
            extra.adds.iter().for_each(|&(stat, value)| own.of[stat] += value);
            all.extend(extra.converts.iter().map(|&(convert, stacks)| (convert, stacks, None)));
        }
        let counts = reaching(all, own.word, Factors::reads(scaling));
        let (first, last) = all.split_at(all.partition_point(|(convert, ..)| convert.from.off_echoes()));
        first.iter().for_each(|(convert, stacks, _)| convert.pay(*stacks, own));
        let factors = Factors::new(scaling, own);
        let given = last.iter().fold(0, |all, (convert, ..)| all | gives(convert));
        let changed = (given | echoes.stats) & counts;
        let is_read = last.iter().any(|(convert, ..)| convert.from.bits() & given != 0);
        let from = columns.len();
        let (base, stats) = match lights(scaling) {
            None if changed & (Factors::HELD | Factors::OFF_STAT) == 0 => return Stand::Same(factors.total(hits)),
            Some((base, stats)) if !is_read && changed & (Factors::HELD | 1 << base as u64) == 0 => (base, stats),
            _ => {
                columns.resize(from + echoes.column(0).len(), 0.0);
                one_by_one(scaling, own, last, echoes, hits, &mut columns[from..]);
                return Stand::Each(from);
            }
        };
        let mut turned = [None; 7];
        for &(convert, stacks, _) in last {
            let Some(k) = stats.iter().position(|&stat| stat == convert.to.0) else { continue };
            let from = *turned[k].get_or_insert_with(|| {
                columns.extend_from_slice(echoes.column(stats[k] as usize));
                columns.len() - echoes.column(0).len()
            });
            let made = made_of(made, convert, own, echoes);
            columns[from..].iter_mut().zip(made).for_each(|(sum, one)| *sum += one * stacks);
        }
        let (base, held) = (whole(own.get(base)), factors.held() / 10000.0);
        Stand::On { stats, base, own: stats.map(|stat| own.get(stat)), held, turned }
    }
    // `sums` is as long as a column of `echoes`.
    pub fn add(&self, stand: &Stand, light: &Light, echoes: &Added, hits: Together, sums: &mut [f64]) {
        match stand {
            Stand::Same(total) => sums.iter_mut().for_each(|sum| *sum += total),
            Stand::Each(from) => sums.iter_mut().zip(&self.columns[*from..]).for_each(|(sum, total)| *sum += total),
            Stand::On { stats, base, own, held, turned } => {
                let on =
                    |k: usize| turned[k].map_or_else(|| echoes.column(stats[k] as usize), |from| &self.columns[from..]);
                let own = std::array::from_fn(|k| own[k] + light[k]);
                let is_mv_alike = turned[5].or(turned[6]).is_none() && echoes.stats & Factors::OWN_MV == 0;
                let on_stat = if is_mv_alike { on_stat::<false> } else { on_stat::<true> };
                on_stat(*base, own, std::array::from_fn(on), *held, hits, sums);
            }
        }
    }
}
// A bit for each stat it adds to.
fn gives(convert: &Convert) -> u64 {
    let (stat, tag) = convert.to;
    [Some(stat), split(stat, tag)].into_iter().flatten().fold(0, |bits, stat| bits | 1 << stat as u64)
}
fn made_of<'a>(made: &'a mut Vec<Made>, convert: &'static Convert, row: &Row, echoes: &Added) -> &'a [f64] {
    let parts = convert.from.folds().unwrap_or([convert.from; 3]);
    let read = parts.map(|stat| row.get(stat));
    let known = made.iter().position(|one| std::ptr::eq(one.convert, convert) && one.read == read);
    let at = known.unwrap_or_else(|| {
        let [on_base, on_bonus, on_flat] = parts.map(|stat| echoes.column(stat as usize));
        let from = |on: usize| match convert.from.folds() {
            Some(_) => fold(read[0] + on_base[on], read[1] + on_bonus[on], read[2] + on_flat[on]),
            None => read[0] + on_base[on],
        };
        let of = (0..on_base.len()).map(|on| convert.given(from(on))).collect();
        made.push(Made { convert, read, of });
        made.len() - 1
    });
    &made[at].of
}
// Where a convert reads what another gives, or gives what all of a hit is multiplied by.
fn one_by_one(
    scaling: Scaling,
    row: &Row,
    converts: &[(&'static Convert, f64, Option<usize>)],
    echoes: &Added,
    hits: Together,
    sums: &mut [f64],
) {
    for (on, sum) in sums.iter_mut().enumerate() {
        let mut row = Row { of: row.of, ..Row::new(row.word) };
        each_bit(echoes.stats).for_each(|stat| row.of[stat] += echoes.column(stat)[on]);
        converts.iter().for_each(|(convert, stacks, _)| convert.pay(*stacks, &mut row));
        *sum += Factors::new(scaling, &row).total(hits);
    }
}
// `own`: with none of the mainstats. `on`: what each of them adds, to a motion value only where `MV`.
fn on_stat<const MV: bool>(
    base: f64,
    own: Light,
    on: [&[f64]; 7],
    held: f64,
    Together { mv, hits }: Together,
    sums: &mut [f64],
) {
    // Cut to one length each, or the loop is not made into vector instructions.
    let n = sums.len();
    let (on_bonus, on_flat, on_dmg, on_rate) = (&on[0][..n], &on[1][..n], &on[2][..n], &on[3][..n]);
    let (on_crit, on_add, on_mul) = (&on[4][..n], &on[5][..n], &on[6][..n]);
    let ([bonus, flat, dmg, rate, crit, add, mul], half) = (own, hits / 2.0);
    let alike = (mv + add * hits) * (1.0 + mul * 0.01) * held;
    for on in 0..n {
        let stat = floored(base + floored(base * (bonus + on_bonus[on]) * 0.01) + flat + on_flat[on]);
        let rate = (rate + on_rate[on]) * 0.01;
        let rate = if rate < 1.0 { rate } else { 1.0 };
        let crit = 1.0 - rate + (crit + on_crit[on]) * 0.01 * rate;
        let mv = if MV { (mv + (add + on_add[on]) * hits) * (1.0 + (mul + on_mul[on]) * 0.01) * held } else { alike };
        sums[on] += mv * stat * (1.0 + (dmg + on_dmg[on]) * 0.01) * crit - half;
    }
}
