use super::action::{HOLD_BUFFER, INPUT_PRECISION, NEVER, P, Pace, Timing};
use super::body::STAMINA_TO_GLIDE;
use super::fight::*;
use super::stats::*;
use super::steps::{Found, Step};
use super::valid::View;

// What each frame of a press lets out, a bit each.
const OPEN: u8 = 1;
const AVAILABLE: u8 = 2;
// Mashing the input there gives no other press.
const MASHES: u8 = 4;
const BREAKS: u8 = 8;

#[derive(Clone, Copy)]
struct Cut {
    at: i32,
    // From the input to the press coming out.
    delay: i32,
    breaks: bool,
}
// A press being played, looking for the frame the next one comes out of it.
pub struct Watch {
    owner: usize,
    press: P,
    next: P,
    step: Step,
    timing: Timing,
    start: i32,
    horizon: i32,
    pub swaps: bool,
    stood: Position,
    row: usize,
    plays_to: i32,
    target: i32,
    first_hit: i32,
    takes_break: bool,
    tune_break: Option<P>,
    frames: Vec<u8>,
    read: i32,
    given: bool,
    ahead: Option<Cut>,
    strides_to: i32,
}
impl Watch {
    // One past the horizon, so the walk still reaches the horizon itself.
    pub fn held(&self) -> i32 {
        self.horizon + 1
    }
    pub fn strides_to(&self, from: i32) -> i32 {
        if self.strides_to > from { self.strides_to } else { from + 1 }
    }
    fn swap_blocked(&self, frame: i32, no_swap_until: i32) -> bool {
        self.next.swap_out && self.start + frame < no_swap_until
    }
    fn has(&self, frame: i32, bit: u8) -> bool {
        self.frames.get(frame as usize).is_some_and(|f| f & bit != 0)
    }

    // The frames from the input to its coming out at `f`, which lets it out (0: buffered), none where it doesn't.
    fn cuts_at(&self, f: i32, open: u8, available: u8, held: Option<i32>, swaps: bool) -> Option<i32> {
        let (x, target) = (self.press, self.target);
        let total = x.end_skill;
        let replay = if swaps { total } else { x.replay_where(|at| self.has(at, open)) };
        let at_replay = f == replay;
        let input = f - INPUT_PRECISION;
        if let Some(held) = held {
            const HOLD: i32 = INPUT_PRECISION + HOLD_BUFFER;
            if f - HOLD < held.max(target - HOLD) {
                return None;
            }
            let was_open = (input.max(0)..f).any(|g| self.has(g, open));
            if at_replay || !was_open && f >= total {
                return Some(f.min(HOLD));
            }
            return (was_open && f >= target + INPUT_PRECISION).then_some(HOLD);
        }
        if input < 0 {
            return None;
        }
        // A buffer only comes out on `replay`, so being shut on the frame before the last commit is enough.
        let shut_at = (x.cut_frame.min(replay) - 1).max(0);
        let mut precise = input >= target;
        let mut buffered = !swaps && if at_replay { !self.has(shut_at, open) } else { f >= total };
        for g in input..f {
            if !precise && !buffered {
                break;
            }
            let instant = g == 0 && self.timing == Timing::Instant;
            precise &= self.has(g, if instant { available } else { open });
            let safe = open == BREAKS || self.has(g, MASHES);
            buffered &= safe && (at_replay || !self.has(g, open));
        }
        if precise { Some(INPUT_PRECISION) } else { buffered.then_some(0) }
    }
    fn hold_from(&self) -> Option<i32> {
        let tap = match self.next.input {
            Input::BasicHold => Input::Basic,
            Input::SkillHold => Input::Skill,
            Input::LiberationHold => Input::Liberation,
            _ => return None,
        };
        let same_button = self.press.input == tap || self.press.input == self.next.input;
        Some(if same_button { -INPUT_PRECISION } else { 0 })
    }
    fn decide(&self, f: i32) -> Option<Cut> {
        let next = self.next;
        if next.input == Input::Auto {
            let at = self.press.replay_where(|at| self.press.opens_to(next, at));
            return (f >= at).then_some(Cut { at: f, delay: 0, breaks: false });
        }
        let lets_out = |bit| f >= self.target && self.has(f, bit);
        if self.takes_break
            && lets_out(BREAKS)
            && let Some(delay) = self.cuts_at(f, BREAKS, BREAKS, None, true)
        {
            return Some(Cut { at: f, delay, breaks: true });
        }
        if !lets_out(OPEN) {
            return None;
        }
        let delay = self.cuts_at(f, OPEN, AVAILABLE, self.hold_from(), self.swaps)?;
        Some(Cut { at: f, delay, breaks: false })
    }
    // Why the rotation should have written another timing for a cut there.
    fn problem(&self, cut: Cut) -> Option<String> {
        if self.swaps || cut.breaks || self.next.input == Input::Auto {
            return None;
        }
        let (f, last, instant) = (cut.at, self.press.cut_frame, self.timing == Timing::Instant);
        let at_last = !instant && self.target >= last;
        if !at_last && f >= last && last > 0 && !(instant && last <= INPUT_PRECISION) {
            return Some(format!("cuts at frame {f}, at or past its last commit ({last}): leave it at commit()"));
        }
        (instant && self.first_hit > INPUT_PRECISION && f > self.first_hit)
            .then(|| format!("cuts at frame {f}, past its first hit ({}): write hit(1)", self.first_hit))
    }
}

impl Fight {
    pub(super) fn open_watch(&mut self, step: &Step, press: P, start: i32, row: usize) -> Option<Box<Watch>> {
        let owner = self.active;
        let m = &self.members[owner];
        let after = View { after: Some(press), position: press.end_position.or(m.position), opening: false };
        self.who = owner;
        let (next, written) = self.next_written(after)?;
        let mut last = press.end_skill.max(press.swap).max(press.last_hit);
        let due = self.timed.iter().filter(|t| t.who == owner).map(|t| t.due - start);
        last = due.fold(last, i32::max);
        if next.swap_out {
            last = last.max(self.no_swap_until - start);
        }
        let swaps = if next.cast == Cast::Outro { next.end_skill == 0 } else { next.pace == Pace::Background };
        let timing = if step.timing == Timing::Implied { Timing::Commit(0) } else { step.timing };
        let first_hit = if press.shots.is_empty() { 0 } else { press.target(Timing::Hit(1)) };
        Some(Box::new(Watch {
            owner,
            press,
            next,
            step: written,
            timing,
            start,
            horizon: last + INPUT_PRECISION + HOLD_BUFFER + 1,
            swaps,
            stood: m.position,
            row,
            plays_to: self.plays_to,
            target: press.target(timing),
            first_hit,
            takes_break: !(timing == Timing::Instant && swaps) && !step.no_break,
            tune_break: None,
            frames: std::mem::take(&mut self.scratch.frames),
            read: 0,
            given: false,
            ahead: None,
            strides_to: -1,
        }))
    }
    pub(super) fn settle_watch(&mut self) {
        let Some(mut w) = self.watch.take() else { return };
        let now = self.clock.real - w.start;
        self.who = w.owner;
        w.strides_to = -1;
        if let Some(cut) = w.ahead.take().filter(|cut| cut.at == now) {
            return self.cut(w, cut);
        }
        w.frames.truncate(w.read.max(now) as usize);
        let from = w.frames.len() as i32;
        for f in from..=now {
            self.record(&mut w, f);
            if let Some(cut) = w.decide(f) {
                return self.cut(w, cut);
            }
        }
        w.read = w.frames.len() as i32;
        if now >= w.horizon {
            return self.fail(|f| {
                let (who, press, next) = (f.name(w.owner), &w.press.name, &w.next.name);
                format!("{who}: {press}: {:?} timing into {next} found no frame to cut on", w.timing)
            });
        }
        if from <= now {
            self.read_ahead(&mut w, now);
        }
        self.watch = Some(w);
    }
    fn record(&mut self, w: &mut Watch, f: i32) {
        let owner = w.owner;
        let mut view = self.view(owner);
        view.after = view.after.or(Some(w.press));
        if w.step.varies()
            && let Found::Press(now) = self.find(&w.step, self.view(owner))
            && now.input == w.next.input
        {
            w.next = now;
        }
        let next = w.next;
        let same = |p: P| std::ptr::eq(p.action.root(), next.action.root());
        let available = self.valid(next, owner, view);
        let given = if available {
            Some(next)
        } else if self.members[owner].moves.on(next.input).iter().any(|p| same(p)) {
            self.pick(owner, next.input, view)
        } else {
            None
        };
        w.given = given.is_some_and(same);
        let blocked = w.swap_blocked(f, self.no_swap_until);
        let open = w.given && !blocked && w.press.opens_to(next, f);
        let mashes =
            w.given || blocked || given.is_none_or(|other| !self.ready(other, owner) || !w.press.opens_to(other, f));
        w.tune_break = if w.takes_break { self.break_for(w.press) } else { None };
        let breaks = w.tune_break.is_some_and(|tb| w.press.opens_to(tb, f));
        let bits = [(open, OPEN), (available, AVAILABLE), (mashes, MASHES), (breaks, BREAKS)];
        w.frames.push(bits.iter().filter(|(on, _)| *on).map(|(_, bit)| bit).sum());
    }
    // How long nothing a press is asked against can change.
    fn quiet_for(&mut self, owner: usize) -> i32 {
        let (real, game) = (self.clock.real, self.clock.game);
        if !self.stamina.steady_above(STAMINA_TO_GLIDE, game) {
            return 1;
        }
        let due = self.timed.first().map_or(NEVER, |t| t.due - real);
        let frozen = self.clock.frozen_from(real);
        if due <= 1 || frozen > 0 {
            return if frozen > 0 { due.min(frozen) } else { due };
        }
        let motion = if self.clock.motion_from > real { self.clock.motion_from - real } else { NEVER };
        let cooldown = self.members[owner].next_charge_after(game) - game;
        let ticks = self.ticks_in();
        due.min(self.clock.next_freeze_after(real) - real)
            .min(motion)
            .min(self.next_expiry - game)
            .min(cooldown)
            .min(ticks)
    }
    // Plays the watch on through frames that are all like this one, so the clock can go straight to the last.
    fn read_ahead(&mut self, w: &mut Watch, now: i32) {
        let end = (now + self.quiet_for(w.owner)).min(w.horizon);
        if end <= now + 1 {
            return;
        }
        let same = w.frames[now as usize] & (AVAILABLE | MASHES);
        let no_swap = if w.next.swap_out { self.no_swap_until - w.start } else { 0 };
        let shut_until = if w.given { w.press.blocked_until(w.next).max(no_swap) } else { NEVER };
        let no_break_until = w.tune_break.map_or(NEVER, |tb| w.press.blocked_until(tb));
        let mut f = now + 1;
        while f < end {
            let open = f >= shut_until && w.press.gives_way_to(w.next, f);
            let breaks = f >= no_break_until && w.tune_break.is_some_and(|tb| w.press.gives_way_to(tb, f));
            let shut = !open && !breaks && w.next.input != Input::Auto;
            let turns = [shut_until, no_break_until, if shut { w.press.level_ends(f) } else { f + 1 }];
            let to = turns.into_iter().filter(|&at| at > f).fold(end, i32::min);
            w.frames.resize(to as usize, same | if open { OPEN } else { 0 } | if breaks { BREAKS } else { 0 });
            w.ahead = if shut { None } else { w.decide(f) };
            if w.ahead.is_some() {
                break;
            }
            f = to;
        }
        w.strides_to = w.start + f;
    }
    fn cut(&mut self, mut w: Box<Watch>, cut: Cut) {
        w.frames.clear();
        self.scratch.frames = std::mem::take(&mut w.frames);
        if let Some(why) = w.problem(cut) {
            return self.fail(|f| format!("{}: {} into {} {why}", f.name(w.owner), w.press.name, w.next.name));
        }
        self.rows[w.row].cut = true;
        let swaps = w.swaps && !cut.breaks;
        let total = w.press.end_skill;
        let waited = if !swaps && !cut.breaks && cut.at > total + cut.delay { cut.at - total } else { 0 };
        let stop = cut.at - waited;
        let into = if cut.breaks { Input::TuneBreak } else { w.next.input };
        self.trace_cut(w.row, stop, cut.delay, into);
        let (at, held) = (w.start + stop, w.start + w.held());
        if self.plays_to == held {
            self.plays_to = at.max(if w.plays_to == held { w.start } else { w.plays_to });
        }
        if !swaps {
            self.drop_shots(w.row, |p, n, _| p.shots[n].commit > cut.at);
            let of_row = |t: &&mut Timed| t.row == Some(w.row);
            let last = self.timed.iter_mut().filter(of_row).filter(|t| !matches!(t.does, Due::Play(_, Part::End)));
            let last = last.fold(at, |last, t| last.max(t.due));
            for t in self.timed.iter_mut().filter(of_row) {
                if matches!(t.does, Due::Play(_, Part::End)) {
                    t.due = last;
                }
            }
            self.timed.sort_by_key(|t| t.due);
        }
        let m = &mut self.members[w.owner];
        m.ends_at = w.start + if swaps { w.press.field_frames } else { stop };
        if cut.at <= INPUT_PRECISION && w.press.cast != Cast::Jump {
            m.position = w.stood;
        }
        if waited > 0 {
            self.wait_cut = Some((Wait::real(waited, Reason::Before(w.next)), at));
        }
        if cut.breaks && self.last_own == Some(w.row) {
            self.break_cut = true;
        }
    }
}
