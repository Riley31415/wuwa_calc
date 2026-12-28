use super::stats::*;

// What one stat gives another: `per` for every `step` it is past `over`, any part of one where that is 0.
pub struct Convert {
    // A base stat stands for its bonus and flat too.
    pub from: Stat,
    pub over: f64,
    pub step: f64,
    pub per: f64,
    pub most: f64,
    pub to: (Stat, Tag),
    // Reads what the others gave.
    pub late: bool,
}
pub const CONVERT: Convert = Convert {
    from: Stat::ER,
    over: 0.0,
    step: 0.0,
    per: 0.0,
    most: f64::INFINITY,
    to: (Stat::DmgBonus, ANY),
    late: false,
};
impl Convert {
    pub fn pay(&self, stacks: f64, row: &mut Row) {
        row.add(self.to.0, self.given(row.read(self.from)) * stacks, self.to.1);
    }
    // What one stack makes of so much of its stat.
    pub fn given(&self, from: f64) -> f64 {
        self.made(self.steps(from))
    }
    #[inline]
    pub fn steps(&self, from: f64) -> f64 {
        let past = (from - self.over).max(0.0);
        if self.step > 0.0 { floored(past / self.step) } else { past }
    }
    #[inline]
    pub fn made(&self, steps: f64) -> f64 {
        (self.per * steps).min(self.most)
    }
}
