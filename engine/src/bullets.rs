use crate::engine::prelude::*;

// The times of one of a resonator's bullets, as the data export writes them to `data/`.
#[derive(Clone, Copy)]
pub struct Flight {
    frames: i32,
    delay: i32,
    // In frames, whole or not.
    interval: f64,
    fires: &'static [Fired],
}
// What it launches by itself: the first so long after it, or as it ends.
#[derive(Clone, Copy)]
pub struct Fired {
    bullet: u64,
    after: i32,
    // None where the plays that launch it don't hold it alike.
    hitlag: Option<i32>,
    every: f64,
    at_end: bool,
}
#[derive(Clone, Copy)]
pub struct Bullets(&'static [(u64, Flight)]);

const fn whole(frames: f64) -> i32 {
    assert!(frames > 0.0, "a bullet with no such time");
    assert!((frames - frames.round()).abs() < 1e-6, "no whole frames");
    frames.round() as i32
}

impl Bullets {
    const fn at(self, id: u64) -> Flight {
        let mut i = 0;
        while i < self.0.len() {
            if self.0[i].0 == id {
                return self.0[i].1;
            }
            i += 1;
        }
        panic!("data/ has no such bullet")
    }
    pub const fn lasts(self, id: u64) -> Duration {
        Duration::Frames(self.frames(id))
    }
    pub const fn frames(self, id: u64) -> i32 {
        let frames = self.at(id).frames;
        assert!(frames > 0, "a bullet that only something else ends");
        frames
    }
    // Until it can hit.
    pub const fn delay(self, id: u64) -> i32 {
        let delay = self.at(id).delay;
        assert!(delay > 0, "a bullet that hits at once");
        delay
    }
    // Between its hits on one target.
    pub const fn interval(self, id: u64) -> i32 {
        whole(self.at(id).interval)
    }
    const fn fired(self, id: u64, child: u64) -> Fired {
        let fires = self.at(id).fires;
        let mut found: Option<Fired> = None;
        let mut i = 0;
        while i < fires.len() {
            if fires[i].bullet == child {
                assert!(found.is_none(), "it fires that bullet in two ways");
                found = Some(fires[i]);
            }
            i += 1;
        }
        found.expect("it fires no such bullet")
    }
    // From its launch to that of the first it fires of another. It asks its age as of the last tick, so a shot is a tick late.
    pub const fn after(self, id: u64, child: u64) -> i32 {
        let fired = self.fired(id, child);
        if fired.at_end {
            return self.frames(id);
        }
        fired.after + 1 + fired.hitlag.expect("the hitlag of its launch goes by the play")
    }
    pub const fn every(self, id: u64, child: u64) -> i32 {
        whole(self.fired(id, child).every)
    }
}

include!(concat!(env!("OUT_DIR"), "/bullets.rs"));
