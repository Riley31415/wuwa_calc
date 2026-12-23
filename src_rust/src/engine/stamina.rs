use super::action::{NEVER, P};
use super::frames::Kind;

pub const STAMINA_MAX: f64 = 14000.0;
const REGEN: f64 = 40.0;
const SKILL_HOLD: i32 = 60;
const EMPTY_HOLD: f64 = 120.0;

#[derive(Clone, Copy)]
pub struct Rate {
    pub from: i32,
    pub to: i32,
    pub per_second: f64,
    pub midair: bool,
}

pub const NO_REGEN: &[Rate] = &[Rate { from: 0, to: NEVER, per_second: 0.0, midair: false }];

#[derive(Clone)]
pub struct Stamina {
    value: f64,
    read: f64,
    skill_until: f64,
    empty_until: f64,
    pressed_at: i32,
    press: Option<P>,
    midair: bool,
}
impl Default for Stamina {
    fn default() -> Stamina {
        Stamina {
            value: STAMINA_MAX,
            read: 0.0,
            skill_until: 0.0,
            empty_until: 0.0,
            pressed_at: 0,
            press: None,
            midair: false,
        }
    }
}
impl Stamina {
    pub fn at(&self, frame: i32) -> f64 {
        self.played_to(frame as f64).0
    }
    fn rates(&self) -> impl Iterator<Item = &Rate> {
        self.press.into_iter().flat_map(|p| &p.stamina_rate).filter(|r| self.midair || !r.midair)
    }
    fn gains(&self) -> impl Iterator<Item = &(i32, f64)> {
        self.press.into_iter().flat_map(|p| &p.stamina_gains)
    }
    // Whether nothing can take the bar across `floor` before the next press or gain.
    pub fn steady_above(&self, floor: f64, frame: i32) -> bool {
        let f = frame - self.pressed_at;
        self.at(frame) >= floor
            && !self.rates().any(|r| r.per_second < 0.0 && r.to > f)
            && !self.gains().any(|&(on, n)| n < 0.0 && on > f)
    }
    pub fn add(&mut self, frame: i32, n: f64) {
        let (value, empty_until) = self.played_to(frame as f64);
        self.value = (value + n).clamp(0.0, STAMINA_MAX);
        self.read = self.read.max(frame as f64);
        self.empty_until = if value > 0.0 && self.value == 0.0 { self.read + EMPTY_HOLD } else { empty_until };
    }
    pub fn press(&mut self, frame: i32, press: P, midair: bool) {
        self.add(frame, press.gives[Kind::Stamina]);
        self.pressed_at = frame;
        self.press = Some(press);
        self.midair = midair;
        self.skill_until =
            if press.gives[Kind::Stamina] < 0.0 { (frame + press.end_skill.min(SKILL_HOLD)) as f64 } else { 0.0 };
    }
    pub fn leave(&mut self, frame: i32) {
        self.add(frame, 0.0);
        self.press = None;
        self.skill_until = 0.0;
        self.empty_until = 0.0;
    }
    // The bar in stretches of one rate each: the lowest of those on, over the regen, which a hold stops.
    fn played_to(&self, frame: f64) -> (f64, f64) {
        let (mut value, mut empty_until, mut at) = (self.value, self.empty_until, self.read);
        let on = |frame: i32| (self.pressed_at + frame) as f64;
        while at < frame {
            let held = self.skill_until.max(empty_until);
            let (mut rate, mut next) = if held > at { (0.0, frame.min(held)) } else { (REGEN, frame) };
            for r in self.rates() {
                if on(r.from) > at {
                    next = next.min(on(r.from));
                } else if on(r.to) > at {
                    next = next.min(on(r.to));
                    rate = f64::min(rate, r.per_second / 60.0);
                }
            }
            for &(frame, _) in self.gains() {
                if on(frame) > at {
                    next = next.min(on(frame));
                }
            }
            let gained: f64 = self.gains().filter(|&&(frame, _)| on(frame) == next).map(|g| g.1).sum();
            let was = value;
            let dry = if rate < 0.0 { at - was / rate } else { f64::INFINITY };
            value = ((was + rate * (next - at)).clamp(0.0, STAMINA_MAX) + gained).clamp(0.0, STAMINA_MAX);
            if was > 0.0 && (dry <= next || value == 0.0) {
                empty_until = dry.min(next) + EMPTY_HOLD;
            }
            at = next;
        }
        (value, empty_until)
    }
}
