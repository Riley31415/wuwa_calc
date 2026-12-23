use super::action::NEVER;

// The real clock and the game's, which a timestop holds: spans [start, end) on the real one, in order, merged; the
// last may lie ahead of it.
#[derive(Clone, Default)]
pub struct Clock {
    pub real: i32,
    pub game: i32,
    freezes: Vec<(i32, i32)>,
    frozen: i32,
    // The motion stop that holds what isn't the presser's.
    pub motion_from: i32,
    pub motion_until: i32,
}
impl Clock {
    pub fn set(&mut self, real: i32) {
        self.real = real;
        self.game = self.game_of(real);
    }
    fn live(&self, from: i32) -> impl Iterator<Item = &(i32, i32)> {
        self.freezes.iter().rev().take_while(move |(_, end)| *end > from)
    }
    pub fn game_of(&self, real: i32) -> i32 {
        real - self.frozen + self.live(real).map(|&(start, end)| end - start.max(real)).sum::<i32>()
    }
    pub fn real_of(&self, game: i32) -> i32 {
        if game <= self.game {
            return self.real;
        }
        let (mut real, mut at) = (self.real, self.game);
        for &(start, end) in &self.freezes {
            if end <= real {
                continue;
            }
            let run = start.max(real) - real;
            if at + run >= game {
                break;
            }
            at += run;
            real = end;
        }
        real + game - at
    }
    pub fn frozen_within(&self, from: i32, to: i32) -> i32 {
        self.live(from).map(|&(start, end)| (end.min(to) - start.max(from)).max(0)).sum()
    }
    pub fn frozen_from(&self, from: i32) -> i32 {
        self.live(from).find(|(start, _)| *start <= from).map_or(0, |(_, end)| end - from)
    }
    pub fn next_freeze_after(&self, from: i32) -> i32 {
        self.live(from).filter(|(start, _)| *start > from).last().map_or(NEVER, |(start, _)| *start)
    }
    // One stop at a time: a new one cuts what is left of the last.
    pub fn freeze(&mut self, from: i32, frames: i32) {
        self.frozen -= self.frozen_within(from, NEVER);
        while self.freezes.last().is_some_and(|(start, _)| *start >= from) {
            self.freezes.pop();
        }
        match self.freezes.last_mut() {
            Some((_, end)) if *end >= from => *end = from + frames,
            _ => self.freezes.push((from, from + frames)),
        }
        self.frozen += frames;
        self.game = self.game_of(self.real);
    }
    // How much later it leaves everybody off field.
    pub fn stop_motion(&mut self, from: i32, frames: i32) -> i32 {
        if self.motion_until < from {
            self.motion_from = from;
        }
        let was = self.motion_until.max(from);
        self.motion_until = from + frames;
        self.motion_until - was
    }
}
