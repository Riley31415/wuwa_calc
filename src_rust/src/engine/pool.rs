use super::action::NEVER;
use super::gear::{G, phase};

#[derive(Clone, Copy)]
pub struct Held {
    pub gear: G,
    pub stacks: i32,
    pub expires: i32,
    pub progress: f64,
    pub ticks: i32,
    pub phases: u32,
    // Which put-up of the pool's it was.
    pub nth: u32,
}

#[derive(Clone, Default)]
struct List {
    held: Vec<Held>,
    // Position in `held` plus one, by gear index; 0 where not held.
    at: Vec<u16>,
    // Every phase something held runs in.
    phases: u32,
}

// What one member, the team or the enemy holds, in the order it was put up.
#[derive(Clone)]
pub struct Pool {
    now: List,
    // As it stood when the hit landed: what the hit's own hooks change, its stats don't read.
    before: List,
    kept: bool,
    reading: bool,
    puts: u32,
    pub next_expiry: i32,
}
impl Pool {
    pub fn new() -> Pool {
        Pool { now: List::default(), before: List::default(), kept: false, reading: false, puts: 0, next_expiry: NEVER }
    }
    fn list(&self) -> &List {
        if self.reading { &self.before } else { &self.now }
    }
    pub fn held(&self) -> &[Held] {
        &self.list().held
    }
    pub fn phases(&self) -> u32 {
        self.list().phases
    }
    pub fn held_mut(&mut self) -> &mut [Held] {
        &mut self.now.held
    }
    fn find(&self, gear: G) -> Option<&Held> {
        let list = self.list();
        match list.at.get(gear.index()) {
            Some(&at) if at > 0 => Some(&list.held[at as usize - 1]),
            _ => None,
        }
    }
    pub fn stacks(&self, gear: G) -> i32 {
        self.find(gear).map_or(0, |h| h.stacks)
    }
    pub fn get(&self, gear: G) -> Option<Held> {
        self.find(gear).copied()
    }
    // The first put up after the `nth` that runs in one of these phases.
    pub fn next_in(&self, nth: u32, phases: u32) -> Option<Held> {
        if self.now.phases & phases == 0 {
            return None;
        }
        let from = self.now.held.partition_point(|h| h.nth <= nth);
        self.now.held[from..].iter().find(|h| h.phases & phases != 0).copied()
    }
    pub fn has(&self, gear: G) -> bool {
        self.find(gear).is_some()
    }

    pub fn keep(&mut self) {
        if !self.kept {
            self.before.held.clone_from(&self.now.held);
            self.before.at.clone_from(&self.now.at);
            self.before.phases = self.now.phases;
            self.kept = true;
        }
    }
    pub fn read_before(&mut self) {
        self.reading = self.kept;
    }
    pub fn close_hit(&mut self) {
        self.reading = false;
        self.kept = false;
    }

    // `expires`: none leaves its time as it was.
    pub fn set(&mut self, gear: G, stacks: i32, expires: Option<i32>) {
        gear.register();
        let k = gear.index();
        if k >= self.now.at.len() {
            self.now.at.resize(k + 128, 0);
        }
        if self.now.at[k] == 0 {
            let phases = gear.phases();
            self.puts += 1;
            self.now.held.push(Held { gear, stacks, expires: NEVER, progress: 0.0, ticks: 0, phases, nth: self.puts });
            self.now.at[k] = self.now.held.len() as u16;
            self.now.phases |= phases;
        }
        let held = &mut self.now.held[self.now.at[k] as usize - 1];
        held.stacks = stacks;
        if let Some(expires) = expires {
            held.expires = expires;
            self.next_expiry = self.next_expiry.min(expires);
        }
    }
    pub fn extend(&mut self, gear: G, frames: i32) {
        if let Some(h) = self.now.held.iter_mut().find(|h| std::ptr::eq(h.gear, gear) && h.expires < NEVER) {
            h.expires += frames;
        }
    }
    pub fn remove(&mut self, gear: G) {
        let k = gear.index();
        let at = std::mem::take(&mut self.now.at[k]) as usize - 1;
        self.now.held.remove(at);
        for h in &self.now.held[at..] {
            self.now.at[h.gear.index()] -= 1;
        }
        self.now.phases = self.now.held.iter().fold(0, |all, h| all | h.phases);
    }
    pub fn expired(&mut self, now: i32, gone: &mut Vec<G>) {
        if self.next_expiry > now {
            return;
        }
        self.next_expiry = NEVER;
        for h in &self.now.held {
            if h.expires <= now {
                gone.push(h.gear);
            } else {
                self.next_expiry = self.next_expiry.min(h.expires);
            }
        }
    }
    pub fn ticking(&self) -> bool {
        self.now.phases & phase::TICK != 0
    }
}
