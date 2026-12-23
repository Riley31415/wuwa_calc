use super::action::FULL_CONCERTO;
use super::fight::{Fight, Stop};
use super::gear::Gain;
use super::tunebreak::MAX_OFFTUNE;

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
// The constant ER a member needs for every Liberation of the fight to find its bar full.
#[derive(Default)]
pub struct Regen {
    pub constant: f64,
    pub worst: f64,
    // How much of the constant is over what it takes: the bar shown leaves it out.
    pub spare: f64,
    // Gives the run up as soon as it falls short.
    pub guard: bool,
    got: Energy,
    windows: Vec<Window>,
}
impl Regen {
    fn holds(&self, max: f64, er: f64) -> bool {
        let mut bar = max;
        self.windows.iter().all(|w| {
            bar = bank(bar, w.got.scaled * er / 100.0 + w.got.flat, max);
            bar = bank(bar, w.spent.scaled * er / 100.0 + w.spent.flat, max);
            bar >= -1e-9
        })
    }
    pub fn share(&mut self, scaled: f64) {
        self.got.scaled += scaled;
    }
    // The need, where this spends and the bar can't fall below empty from here back to the start.
    fn bank(&mut self, max: f64, scaled: f64, flat: f64) -> Option<f64> {
        if flat >= 0.0 {
            self.got.scaled += scaled;
            self.got.flat += flat;
            return None;
        }
        let spent = Energy { scaled, flat };
        self.windows.push(Window { got: std::mem::take(&mut self.got), spent });
        let want = if self.holds(max, self.worst) { 0.0 } else { self.least(max) };
        self.worst = self.worst.max(want);
        Some(want)
    }
    fn least(&self, max: f64) -> f64 {
        let scaled: f64 = self.windows.iter().map(|w| w.got.scaled + w.spent.scaled).sum();
        let (mut lo, mut hi) = (0.0, 1000.0);
        if scaled <= 0.0 {
            return 0.0;
        }
        if self.holds(max, hi) {
            for _ in 0..50 {
                let mid = (lo + hi) / 2.0;
                if self.holds(max, mid) { hi = mid } else { lo = mid }
            }
        }
        hi
    }
}

impl Fight {
    // `scaled` is the energy the constant ER multiplies.
    pub(super) fn bank_regen(&mut self, who: usize, scaled: f64, flat: f64) {
        let m = &mut self.members[who];
        if let Some(need) = m.er.bank(m.resonator.max_energy, scaled, flat)
            && m.er.guard
            && need > m.er.constant + 1e-9
            && self.stop.is_none()
        {
            self.stop = Some(Stop::Energy { who, need });
        }
    }
    // Inside a press it goes in with what the press gives; outside one, at once.
    // Banked now, where `add_gain` in a press's cast waits for the rest of it.
    pub fn bank_concerto(&mut self, n: f64) {
        let was = self.traced_bars();
        let m = &mut self.members[self.who];
        m.concerto = bank(m.concerto, n, FULL_CONCERTO);
        self.trace_loose(was);
    }
    pub fn add_gain(&mut self, gain: &Gain) {
        if self.gaining {
            self.gain.add(gain);
            self.trace_gain(gain);
            return;
        }
        let was = self.traced_bars();
        let m = &mut self.members[self.who];
        let r = m.resonator;
        if gain.energy != 0.0 {
            m.energy = bank(m.energy, gain.energy, r.max_energy);
        }
        m.concerto = bank(m.concerto, gain.concerto, FULL_CONCERTO);
        for i in 0..3 {
            m.forte[i] = bank(m.forte[i], gain.forte[i], r.max_forte[i]);
        }
        if gain.energy != 0.0 {
            self.bank_regen(self.who, 0.0, gain.energy);
        }
        self.offtune = bank(self.offtune, gain.direct_offtune, MAX_OFFTUNE);
        self.trace_loose(was);
    }
}
