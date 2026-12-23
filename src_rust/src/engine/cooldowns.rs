use super::action::{Action, NEVER, P, Recharge};
use super::fight::{Fight, Member};

pub struct Spent {
    key: usize,
    pub charges: i32,
    // The game frame the next comes back.
    pub next: i32,
}

impl Member {
    fn spent(&self, of: Recharge, now: i32) -> Spent {
        let Some(cd) = self.cooldowns.iter().find(|c| c.key == of.key) else {
            return Spent { key: of.key, charges: of.charges, next: NEVER };
        };
        let mut spent = Spent { ..*cd };
        while spent.charges < of.charges && spent.next <= now {
            spent.charges += 1;
            spent.next = if spent.charges < of.charges { spent.next + of.frames } else { NEVER };
        }
        spent
    }
    fn set_spent(&mut self, spent: Spent) {
        self.cooldowns.retain(|c| c.key != spent.key);
        self.cooldowns.push(spent);
    }
    pub fn next_charge_after(&self, now: i32) -> i32 {
        self.cooldowns.iter().map(|c| c.next).filter(|&next| next > now).min().unwrap_or(NEVER)
    }
}

impl Fight {
    // A press's cooldown as this resonator has it.
    pub(super) fn recharge(&self, who: usize, p: P) -> Option<Recharge> {
        let of = p.cooldown?;
        Some(match of.upgrade.filter(|(held, ..)| self.pools[who].has(held)) {
            Some((_, frames, charges)) => Recharge { frames, charges, ..of },
            None => of,
        })
    }
    // Its charges ready and when the next comes back; none where it has no cooldown.
    pub fn spent(&self, who: usize, p: P, now: i32) -> Option<Spent> {
        Some(self.members[who].spent(self.recharge(who, p)?, now))
    }
    pub fn ready(&self, p: P, who: usize) -> bool {
        self.spent(who, p, self.clock.game).is_none_or(|cd| cd.charges > 0)
    }
    pub(super) fn spend(&mut self, who: usize, p: P, now: i32) {
        let Some(of) = self.recharge(who, p) else { return };
        let mut spent = self.members[who].spent(of, now);
        if spent.next == NEVER {
            spent.next = now + p.action.cooldown_frames.unwrap_or(of.frames);
        }
        spent.charges = (spent.charges - 1).max(0);
        self.members[who].set_spent(spent);
    }
    fn change_cooldown(&mut self, action: &'static Action, change: impl FnOnce(&mut Spent, Recharge)) {
        let (who, now) = (self.who, self.clock.game);
        let of = self.recharge(who, action.press()).expect("a press with a cooldown");
        let mut spent = self.members[who].spent(of, now);
        change(&mut spent, of);
        self.members[who].set_spent(spent);
    }
    // Gives back this many charges.
    pub fn reset_cooldown(&mut self, action: &'static Action, charges: i32) {
        self.change_cooldown(action, |cd, of| {
            cd.charges = of.charges.min(cd.charges + charges);
            if cd.charges == of.charges {
                cd.next = NEVER;
            }
        });
    }
    pub fn reduce_cooldown(&mut self, action: &'static Action, frames: i32) {
        self.change_cooldown(action, |cd, _| {
            if cd.next < NEVER {
                cd.next -= frames;
            }
        });
    }
}
