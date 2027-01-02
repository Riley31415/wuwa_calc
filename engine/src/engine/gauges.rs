use super::facts::Facts;
use super::fight::Fight;
use super::frames::Kind;
use super::layers::{Extra, FIGHT};
use super::mechanics::MAX_OFFTUNE;
use std::ops::{Add, AddAssign, Index, IndexMut, Sub};

const KINDS: usize = Kind::None as usize + 1;
// A member's own: up to its last Forte bar.
const OWN: usize = Kind::Forte3 as usize + 1;

#[derive(Clone, Copy, Default)]
pub struct Bars(pub [f64; KINDS]);
impl Bars {
    pub const NONE: Bars = Bars([0.0; KINDS]);
    pub fn of(gains: &[(Kind, f64)]) -> Bars {
        let mut out = Bars::NONE;
        gains.iter().for_each(|&(kind, n)| out[kind] += n);
        out
    }
}
impl Index<Kind> for Bars {
    type Output = f64;
    fn index(&self, kind: Kind) -> &f64 {
        &self.0[kind as usize]
    }
}
impl IndexMut<Kind> for Bars {
    fn index_mut(&mut self, kind: Kind) -> &mut f64 {
        &mut self.0[kind as usize]
    }
}
impl Add for Bars {
    type Output = Bars;
    fn add(mut self, by: Bars) -> Bars {
        self += by;
        self
    }
}
impl AddAssign for Bars {
    fn add_assign(&mut self, by: Bars) {
        self.0.iter_mut().zip(by.0).for_each(|(n, by)| *n += by);
    }
}
impl Sub for Bars {
    type Output = Bars;
    fn sub(mut self, by: Bars) -> Bars {
        self.0.iter_mut().zip(by.0).for_each(|(n, by)| *n -= by);
        self
    }
}

// Fills past `cap` freely (0: no cap), but a spend starts from the cap, and a gain on a bar below 0 starts from 0: a
// shortfall is never paid off.
pub fn bank(bar: f64, delta: f64, cap: f64) -> f64 {
    let from = if delta > 0.0 && bar < 0.0 {
        0.0
    } else if delta < 0.0 && cap > 0.0 && bar > cap {
        cap
    } else {
        bar
    };
    from + delta
}

#[derive(Clone, Copy, Default)]
struct Energy {
    // At 100% ER, and what no ER scales.
    scaled: f64,
    flat: f64,
}
#[derive(Clone, Copy)]
struct Window {
    got: Energy,
    spent: Energy,
}
// What a member's bar took and gave, for the constant ER that fills it for every Liberation of the fight.
#[derive(Clone, Default)]
pub struct Regen {
    got: Energy,
    windows: Vec<Window>,
}
impl Regen {
    // How many spends it has seen.
    pub fn closed(&self) -> usize {
        self.windows.len()
    }
    // What the effects the fight was played beside add.
    pub fn with<'a>(&self, extras: impl Iterator<Item = &'a Extra>) -> Regen {
        let mut windows = self.windows.clone();
        for extra in extras.filter(|extra| extra.window < self.windows.len()) {
            let window = &mut windows[extra.window];
            let of = if extra.spent { &mut window.spent } else { &mut window.got };
            of.flat += extra.flat;
        }
        Regen { got: self.got, windows }
    }
    // `scaled` is what the constant ER multiplies. Whether that spent the bar.
    pub fn bank(&mut self, scaled: f64, flat: f64) -> bool {
        let spends = flat < 0.0;
        if spends {
            self.windows.push(Window { got: std::mem::take(&mut self.got), spent: Energy { scaled, flat } });
        } else {
            self.got.scaled += scaled;
            self.got.flat += flat;
        }
        spends
    }
    fn holds(windows: &[Window], max: f64, er: f64) -> bool {
        let mut bar = max;
        windows.iter().all(|w| {
            bar = bank(bar, w.got.scaled * er / 100.0 + w.got.flat, max);
            bar = bank(bar, w.spent.scaled * er / 100.0 + w.spent.flat, max);
            bar >= -1e-9
        })
    }
    pub fn need(&self, max: f64) -> f64 {
        Regen::need_of(&self.windows, max)
    }
    // The first spend that asks for all of `need`.
    pub fn tightest(&self, max: f64) -> Option<usize> {
        let need = self.need(max);
        (0..self.windows.len()).find(|&at| need > 0.0 && Regen::need_of(&self.windows[..=at], max) == need)
    }
    fn need_of(windows: &[Window], max: f64) -> f64 {
        let scaled: f64 = windows.iter().map(|w| w.got.scaled + w.spent.scaled).sum();
        let (mut lo, mut hi) = (0.0, 1000.0);
        if scaled <= 0.0 || Regen::holds(windows, max, lo) {
            return 0.0;
        }
        if Regen::holds(windows, max, hi) {
            for _ in 0..50 {
                let mid = (lo + hi) / 2.0;
                if Regen::holds(windows, max, mid) { hi = mid } else { lo = mid }
            }
        }
        hi
    }
}

impl Fight {
    pub(super) fn bank(&mut self, moved: &Bars) {
        let told = if self.who == self.asker { Facts::moved(moved) } else { Facts::NONE };
        let m = &mut self.members[self.who];
        let bars = m.bars.change(&mut self.changed, told);
        for k in 0..OWN {
            bars.0[k] = bank(bars.0[k], moved.0[k], m.caps.0[k]);
        }
    }
    pub(super) fn is_offtune_full(&self) -> bool {
        *self.offtune >= MAX_OFFTUNE
    }
    // Only whether it is full is told of.
    pub(super) fn fill_offtune(&mut self, by: f64) {
        let now = bank(*self.offtune, by, MAX_OFFTUNE);
        let turns = (now >= MAX_OFFTUNE) != self.is_offtune_full();
        *self.offtune.change(&mut self.changed, if turns { Facts::ALWAYS } else { Facts::NONE }) = now;
    }
    // Inside a press it goes in with what the press gives; outside one, at once.
    pub fn gain(&mut self, gains: &[(Kind, f64)]) {
        // The player's one bar, and no member's.
        gains.iter().filter(|of| of.0 == Kind::Stamina).for_each(|of| self.add_stamina(of.1));
        if gains.iter().all(|of| of.0 == Kind::Stamina) {
            return;
        }
        if self.layer != FIGHT {
            self.gain_beside(gains);
        } else if self.gaining {
            let gains = Bars::of(gains);
            self.gained += gains;
            self.trace_gain(gains);
        } else {
            self.bank_now(gains);
        }
    }
    pub fn bank_now(&mut self, gains: &[(Kind, f64)]) {
        let (was, gains) = (self.traced_bars(), Bars::of(gains));
        let concerto = self.members[self.who].bars[Kind::Concerto];
        self.bank(&gains);
        if gains[Kind::Energy] != 0.0 {
            let spends = self.members[self.who].regen.bank(0.0, gains[Kind::Energy]);
            self.trace_energy(self.who, 0.0, gains[Kind::Energy], spends);
        }
        self.fill_offtune(gains[Kind::DirectOfftune]);
        self.bank_beside(concerto, gains[Kind::Concerto]);
        self.trace_loose(was);
    }
}
