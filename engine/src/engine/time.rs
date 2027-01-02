use super::action::NEVER;
use std::ops::{Add, AddAssign, Sub};

const TO_A_FRAME: i32 = 100;

// A time of the game's timers, exact: 1/6000 s, which every one in its data is a whole number of, as a frame is.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct Time(i32);

impl Time {
    pub const NONE: Time = Time(0);
    pub const NEVER: Time = Time(NEVER);
    pub const fn units(units: i32) -> Time {
        Time(units)
    }
    pub const fn frames(frames: i32) -> Time {
        Time(frames * TO_A_FRAME)
    }
    // The frame it acts on: the first at or past it.
    pub const fn due(self) -> i32 {
        if self.0 < NEVER { (self.0 + TO_A_FRAME - 1).div_euclid(TO_A_FRAME) } else { NEVER }
    }
    pub const fn in_units(self) -> i32 {
        self.0
    }
    pub const fn is_some(self) -> bool {
        self.0 > 0
    }
    pub const fn plus(self, other: Time) -> Time {
        Time(self.0 + other.0)
    }
    pub const fn times(self, rate: f64) -> Time {
        Time((self.0 as f64 * rate) as i32)
    }
}
impl Add for Time {
    type Output = Time;
    fn add(self, other: Time) -> Time {
        self.plus(other)
    }
}
impl Sub for Time {
    type Output = Time;
    fn sub(self, other: Time) -> Time {
        Time(self.0 - other.0)
    }
}
impl AddAssign for Time {
    fn add_assign(&mut self, other: Time) {
        *self = *self + other;
    }
}
