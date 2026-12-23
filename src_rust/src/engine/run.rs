use super::action::{ACTION, Action, HOLD_BUFFER, INPUT_PRECISION, NEVER, P, Pace};
use super::fight::*;
use super::gear::NOTHING;
use super::rotation::is_swap;
use super::stats::*;
use super::steps::{By, Does, Found, NO_DODGE, NO_JUMP, STEP, Step};

const MAX_PASSES: usize = 200_000;
const SWAP_COOLDOWN: i32 = 60;
// Whichever Intro of theirs it will be.
static ANY_INTRO: Action = Action { cast: Cast::Intro, ..ACTION };

impl Fight {
    pub fn play(&mut self, chain: &'static [Step]) {
        self.steps.play(chain);
        self.run_while(None, |f| !f.steps.is_empty());
    }
    // Lands what is still on its way, up to a frame of the real clock.
    pub fn drain(&mut self, until: i32) {
        self.run_while(Some(until), |f| {
            f.timed.retain(|t| t.due <= until);
            f.behind.retain(|b| b.at <= until);
            if f.steps.is_empty() {
                f.take_behind(0);
            }
            !f.steps.is_empty() || !f.timed.is_empty()
        });
    }
    fn run_while(&mut self, until: Option<i32>, going: impl Fn(&mut Fight) -> bool) {
        for _ in 0..MAX_PASSES {
            if self.stop.is_some() || !going(self) {
                return;
            }
            self.pass(until);
        }
        self.fail(|_| "the presses never run out".into());
    }

    fn pass(&mut self, until: Option<i32>) {
        let hooked = self.steps.peek().is_some_and(|s| s.by == By::Hook);
        let walking = if hooked { self.clock.real < self.plays_to } else { self.walk() };
        self.land_due(until.is_some() && self.steps.is_empty(), walking);
        let Some(up) = self.steps.peek() else { return };
        if self.stop.is_some() || up.by != By::Hook && self.clock.real < self.plays_to {
            return;
        }
        let step = self.steps.take().unwrap();
        if until.is_some_and(|until| step.at.unwrap_or(self.clock.real) > until) {
            return;
        }
        if step.part == Part::End {
            return self.end(step);
        }
        let own = step.written();
        if own {
            self.trace_end(step.at.unwrap_or(self.clock.real));
        }
        if own && !self.takes_field(step) {
            return;
        }
        let before = self.active;
        self.active = step.who.unwrap_or(before);
        self.who = self.active;
        let mut p = match self.find(&step, self.view(self.active)) {
            Found::Press(p) => p,
            Found::Nothing => return,
            Found::Skip => {
                self.members[self.active].every_other += usize::from(step.every_other);
                while self.steps.peek().is_some_and(|s| s.joined) {
                    self.steps.take();
                }
                return;
            }
        };
        if p.is(&NO_DODGE) || p.is(&NO_JUMP) {
            return self.fail(|f| format!("{}: no dodge or jump of theirs is valid there", f.name(f.active)));
        }
        if own {
            if p.input == Input::SwapOut {
                p = self.outro_there(p);
            }
            if let Some((wait, at)) = self.wait_cut.take() {
                return self.wait_before(step, wait, Some(at));
            }
            if std::mem::take(&mut self.break_cut) && self.last_own.is_some_and(|r| self.rows[r].who == self.active) {
                return self.take_break(step, p);
            }
        }
        if step.who.is_none() && self.waits(step, p) {
            return;
        }
        self.members[self.active].every_other += usize::from(step.every_other);
        self.start(step, p);
        if step.who.is_some_and(|who| self.active == who) {
            self.active = before;
        }
        self.take_queued(step.at);
        if own && p.pace != Pace::Background && !self.behind.is_empty() {
            self.take_behind(self.shifted);
        }
    }
    fn take_behind(&mut self, shift: i32) {
        let behind = std::mem::take(&mut self.behind);
        self.steps
            .put_first(behind.iter().map(|b| Step { shift, ..Step::hooked(Does::Press(b.action), b.who, b.at, b.by) }));
    }

    fn wait_before(&mut self, step: Step, wait: Wait, at: Option<i32>) {
        self.steps.put_back(step);
        self.steps.put_back(Step::wait(wait, at));
    }
    fn outro_there(&self, p: P) -> P {
        let view = self.view(self.active);
        if p.plain_swap || self.valid(p, self.active, view) {
            return p;
        }
        let outros = self.members[self.active].moves.on(Input::SwapOut).iter();
        outros.copied().find(|o| !o.plain_swap && self.valid(o, self.active, view)).unwrap_or(p)
    }
    // Hands the field over to a written step's member, or puts the step back behind what has to come first.
    fn takes_field(&mut self, step: Step) -> bool {
        let (who, now) = (self.active, self.clock.real);
        let cast = match step.does {
            Does::Press(a) => a.cast,
            Does::Intro => Cast::Intro,
            _ => Cast::None,
        };
        let presses = !matches!(step.does, Does::Wait(_)) && cast != Cast::Outro && !is_swap(&step);
        let still_there =
            presses && cast != Cast::Intro && self.last_actor != Some(who) && self.members[who].stands_at(now);
        if presses && !still_there && self.land_behind(step) {
            return false;
        }
        if self.presser.is_some_and(|p| p != who) {
            if let Does::Press(a) = step.does
                && let Some(wait) = self.hold_before(who, a.press())
            {
                self.steps.put_back(step);
                self.steps.put_back(Step { who: self.presser, ..Step::wait(wait, None) });
                return false;
            }
            self.presser = Some(who);
            if !std::mem::take(&mut self.swap_paid) {
                self.plays_to = now;
            }
            self.steps.put_back(step);
            return false;
        }
        if still_there {
            self.last_actor = Some(who);
            let held = matches!(step.does, Does::Press(a) if a.press().input.held());
            let frames = INPUT_PRECISION + if held { HOLD_BUFFER } else { 0 };
            self.drop_unspawned(self.members[who].playing, now + frames);
            self.wait_before(step, Wait::real(frames, Reason::Input), None);
            return false;
        }
        self.on_field = Some(who);
        self.presser = Some(who);
        true
    }
    // Whoever comes back ends their last press where it is: what of it has landed closes first.
    fn land_behind(&mut self, step: Step) -> bool {
        let (who, now) = (self.active, self.clock.real);
        let rows: Vec<Option<usize>> =
            self.timed.iter().filter(|t| t.behind && t.who == who && t.due > now).map(|t| t.row).collect();
        if rows.is_empty() {
            return false;
        }
        let landed = |t: &Timed| match t.does {
            Due::Play(p, Part::Hit(n)) => t.cast_at + p.shots[n].at <= now,
            _ => t.behind,
        };
        let mut open: Vec<Timed> = self.timed.extract_if(.., |t| rows.contains(&t.row) && landed(t)).collect();
        open.sort_by_key(|t| (matches!(t.does, Due::Play(_, Part::End)), t.due));
        self.steps.put_back(step);
        self.steps.put_first(open.iter().filter_map(|t| Self::landing(t, now)).collect::<Vec<_>>().into_iter());
        true
    }
    fn landing(t: &Timed, at: i32) -> Option<Step> {
        let Due::Play(p, part) = t.does else { return None };
        let does = Does::Press(p.action);
        let (who, at) = (Some(t.who), Some(at));
        let Timed { row, away, triggered, by: gear, .. } = *t;
        Some(Step { does, part, who, by: By::Hook, at, row, away, triggered, gear, ..STEP })
    }
    pub(super) fn drop_unspawned(&mut self, row: Option<usize>, now: i32) {
        let Some(row) = row else { return };
        self.drop_shots(row, |p, n, cast_at| cast_at + p.shots[n].commit > now);
    }
    pub(super) fn drop_shots(&mut self, row: usize, lost: impl Fn(P, usize, i32) -> bool) {
        let played = &mut self.rows[row];
        self.timed.retain(|t| match t.does {
            Due::Play(p, Part::Hit(n)) if t.row == Some(row) && lost(p, n, t.cast_at) => {
                played.pending -= 1;
                false
            }
            _ => true,
        });
    }

    fn waits(&mut self, step: Step, p: P) -> bool {
        if p.swap_out {
            if let Some(wait) = self.swap_waits(&step, p) {
                self.wait_before(Step { waited: true, ..step }, wait, None);
                return true;
            }
            if p.plain_swap {
                self.swap_paid = true;
                self.leave_field();
            } else if !self.swap_paid {
                self.plays_to = self.free_at();
                self.swap_paid = true;
                self.steps.put_back(step);
                return true;
            }
        }
        let now = self.clock.game;
        if let Some(wait) = self.cooldown(self.active, p, now) {
            self.wait_before(step, wait, None);
            return true;
        }
        self.spend(self.active, p, now);
        false
    }
    // What a press that hands the field over has to wait for.
    fn swap_waits(&mut self, step: &Step, p: P) -> Option<Wait> {
        let cast_at = self.free_at();
        if cast_at < self.no_swap_until {
            return Some(Wait::real(self.no_swap_until - cast_at, Reason::NoSwap));
        }
        let now = self.clock.game_of(cast_at);
        if p.plain_swap {
            let ready = self.swap_to.map_or(-NEVER, |to| self.members[to].swap_ready_at);
            if cast_at < ready {
                return Some(Wait::real(ready - cast_at, Reason::SwapCooldown));
            }
            let to =
                self.swap_to.filter(|&to| (!self.in_start || self.to_opener) && !self.members[to].stands_at(cast_at));
            if let Some(wait) = to.and_then(|to| self.cooldown(to, self.swap_in_now(to)?.action.root().press(), now)) {
                return Some(wait);
            }
            return (!self.swap_paid && !step.waited).then(|| Wait::real(INPUT_PRECISION, Reason::Swap));
        }
        let next = if self.successors.is_some() { self.successor(self.active) } else { Some(self.next_out()) };
        if let Some(wait) = next.and_then(|next| self.hold_before(next, ANY_INTRO.press())) {
            return Some(wait);
        }
        if let Some(at) = self.concerto_filled_at(p).filter(|&at| at > cast_at) {
            return Some(Wait::real(at - cast_at, Reason::Concerto));
        }
        let next = next?;
        self.cooldown(next, self.intro(next, self.view(next))?, now)
    }
    // What this resonator holds whoever has the field for, ahead of a press of their own.
    fn hold_before(&self, who: usize, next: P) -> Option<Wait> {
        self.members[who].resonator.hold_before?(self, next)
    }
    fn cooldown(&self, who: usize, p: P, now: i32) -> Option<Wait> {
        let cd = self.spent(who, p, now).filter(|cd| cd.charges == 0)?;
        // Mashed early, the input would give another press: it goes in once this one is back.
        let view = self.view(who);
        let mut others = self.members[who].moves.on(p.input).iter().filter(|o| !std::ptr::eq(**o, p));
        let other = others.any(|o| self.ready(o, who) && self.valid(o, who, view));
        let frames = cd.next - now + if other { INPUT_PRECISION } else { 0 };
        Some(Wait::game(frames, Reason::Cooldown(p)))
    }
    // When what is still landing fills the bar the Outro takes, where it isn't full.
    fn concerto_filled_at(&self, outro: P) -> Option<i32> {
        let cost = -outro.gives[1];
        let mut concerto = self.members[self.active].concerto;
        if concerto >= cost {
            return None;
        }
        for t in self.timed.iter().filter(|t| t.who == self.active) {
            if let Due::Play(p, part) = t.does {
                concerto += match part {
                    Part::Hit(n) => p.shots[n].gives[1],
                    Part::Whole => p.shots.iter().map(|s| s.gives[1]).sum(),
                    _ => 0.0,
                };
                if concerto >= cost {
                    return Some(t.due);
                }
            }
        }
        None
    }

    fn start(&mut self, step: Step, p: P) {
        let who = self.active;
        self.who = who;
        let wait = if let Does::Wait(wait) = step.does { Some(wait) } else { p.action.waits.map(|waits| waits(self)) };
        let landing = step.row.is_some();
        let own = step.written();
        let triggered = if landing { step.triggered } else { p.pace == Pace::Background || step.by == By::Hook };
        let cast_at = step.at.unwrap_or(self.clock.real);
        let mover = own && p.input != Input::None && p.acts() && !landing;
        let opens = mover && self.opens(p, cast_at);
        if self.stop.is_some() {
            return;
        }
        if !landing && (mover || p.stamina != 0.0) {
            let at = p.end_position.or(self.members[who].position);
            self.stamina.press(self.clock.game_of(cast_at), p, at == Some(Position::Midair));
        }
        let splits = !landing && (wait.is_some() || p.splits());
        let part = if splits { Part::Cast } else { step.part };
        let away = p.cast == Cast::Outro;
        let row = step.row.unwrap_or(self.rows.len());
        if !landing {
            let (pending, queued) = (if splits { p.shots.len() } else { 0 }, step.by != By::Rotation);
            self.rows.push(Played { press: p, who, at: cast_at, section: self.section, pending, queued, cut: false });
        }
        if splits {
            for (n, shot) in p.shots.iter().enumerate() {
                let does = Due::Play(p, Part::Hit(n));
                let due = cast_at + shot.at;
                let (row, by) = (Some(row), step.gear);
                self.insert(Timed { due, does, who, row, away, triggered, behind: false, cast_at, by });
            }
            if step.shift != 0 {
                self.timed.iter_mut().filter(|t| t.row == Some(row)).for_each(|t| t.due += step.shift);
                self.timed.sort_by_key(|t| t.due);
            }
        }
        if p.cast == Cast::Outro && !landing {
            let next = self.next_out();
            self.on_field = Some(next);
            self.leave_field();
            let real = self.free_at();
            let game = self.clock.game_of(real);
            (self.members[next].handoff_at, self.members[next].swap_ready_at) = (game, -NEVER);
            self.handoff = Some(Handoff { from: self.members[who].visit, real, game });
        }
        let (now, field) = (self.clock.real, self.on_field);
        if let Some(at) = step.at {
            self.clock.set(at);
        }
        if step.away {
            self.on_field = None;
        }
        let watched = mover && splits && p.end_skill > 0 && p.pace != Pace::Summon && p.cast != Cast::Outro;
        let watch = if watched { self.open_watch(&step, p, cast_at, row) } else { None };
        let held = match &watch {
            Some(w) => Some(w.held()),
            None if mover && splits && p.pace == Pace::Summon => self.cut_by_stop(),
            None => None,
        };
        let swaps = watch.as_ref().is_some_and(|w| w.swaps);
        let watched = watch.is_some();

        self.press = p;
        self.triggered = triggered;
        (self.row, self.cast_at) = (row, if landing { self.rows[row].at } else { self.clock.real });
        if !landing {
            self.trace_press(wait, &step, opens);
        }
        let out = self.evaluate(part, held, wait);
        if !landing {
            self.trace_length(row, out.frames, mover.then_some(step.timing));
        }
        self.watch = watch.or(self.watch.take());
        self.shifted = out.shift;
        if let (true, Part::Hit(_)) = (landing, step.part) {
            self.rows[row].pending -= 1;
        }
        if p.plain_swap {
            self.on_field = None;
        }
        if out.avg != 0.0 {
            self.damage.push(Damage { at: out.at, row, who, avg: out.avg, rated: out.rated });
        }
        if let (Some(cut), false) = (held, watched) {
            self.drop_shots(row, |p, n, _| p.shots[n].commit > cut);
        }
        if out.shift != 0 {
            self.shift_off_field(out.shift, now.max(out.shift_from));
        }
        if splits {
            let shots = self.timed.iter().filter(|t| t.row == Some(row)).map(|t| t.due);
            let last = shots.fold(cast_at, i32::max);
            let stops = if p.casts_instantly() || watched { p.opens_at() } else { out.frames };
            let (due, does) = (last.max(cast_at + stops + step.shift), Due::Play(p, Part::End));
            let (row, by) = (Some(row), step.gear);
            self.insert(Timed { due, does, who, row, away, triggered, behind: swaps, cast_at, by });
        }
        if p.cast == Cast::TuneBreak && !landing {
            let m = &mut self.members[who];
            m.position = p.end_position.or(m.position);
            m.last_press = m.chain_kept.take().or(m.last_press);
        }
        if mover {
            self.settle_mover(who, p, row, cast_at, if swaps { p.field_frames } else { out.frames });
        }
        if step.at.is_some() {
            self.clock.set(now.max(self.clock.real));
            self.on_field = field;
        }
        if !landing {
            self.swap_paid |= swaps;
            if own {
                self.trace_ending(row);
            }
            if own && !triggered {
                self.last_own = Some(row);
                self.break_cut = false;
            }
        }
    }
    fn settle_mover(&mut self, who: usize, p: P, row: usize, cast_at: i32, frames: i32) {
        let outro = p.cast == Cast::Outro;
        if p.cast == Cast::Intro {
            self.drop_unspawned(self.members[who].playing, cast_at);
        }
        let m = &mut self.members[who];
        m.position = p.end_position.or(m.position);
        let kept = m.chain_kept.take();
        if !outro || p.end_skill > 0 {
            m.last_press = Some(kept.or(m.last_press.filter(|_| p.action.keeps_chain)).unwrap_or(p));
            m.playing = Some(row);
            m.ends_at = cast_at + if outro { p.field_frames } else { frames };
            m.fades = outro;
            m.transform_until = if p.arrival > 0 { cast_at + p.arrival } else { m.transform_until.min(cast_at) };
        }
        if p.swap > 0 {
            self.no_swap_until = cast_at + p.swap;
        }
    }
    // A summon goes straight into a press that stops time as it starts.
    fn cut_by_stop(&self) -> Option<i32> {
        let (next, _) = self.next_written(self.view(self.active))?;
        (next.timestop.1 > 0 && next.timestop.0 == 0).then_some(INPUT_PRECISION)
    }
    // Whether it opens a swap-in, stopping the fight where it isn't valid.
    fn opens(&mut self, p: P, at: i32) -> bool {
        let who = self.active;
        let arriving = self.last_actor != Some(who);
        if arriving {
            let from = self.last_actor.filter(|_| !self.in_start).and_then(|from| self.members[from].position);
            let m = &mut self.members[who];
            m.last_press = None;
            m.position = m.position.filter(|_| m.stands_at(at)).or(from).or(Some(Position::Grounded));
            self.last_actor = Some(who);
        }
        let neutral = std::mem::take(&mut self.neutral);
        let mut view = self.view(who);
        if arriving && p.cast != Cast::Intro && !neutral {
            let stood = view.position.filter(|_| !self.in_start).unwrap_or(Position::Grounded);
            let wanted = self.swap_in(who, stood);
            if !wanted.is_some_and(|want| p.is(want.action.root())) {
                self.fail(|f| format!("{}: {} opens no swap-in there", f.name(who), p.name));
                return false;
            }
            view.opening = true;
        }
        self.members[who].chain_kept = None;
        let visit = self.members[who].visit;
        if p.input == Input::Intro && visit.is_some_and(|c| !c.intros.iter().any(|i| std::ptr::eq(*i, p))) {
            self.fail(|f| format!("{}: the chain doesn't open on {}", f.name(who), p.name));
        }
        if !self.valid(p, who, view) {
            self.fail(|f| format!("{}: {} is cast where it isn't valid", f.name(who), p.name));
        }
        view.opening
    }

    fn leave_field(&mut self) {
        let real = self.free_at();
        self.stamina.leave(self.clock.game_of(real));
        let own = self.last_own.map(|row| &self.rows[row]).filter(|row| row.who == self.active);
        let arrived = own.is_some_and(|row| row.press.action.root().cast == Cast::Intro);
        let m = &mut self.members[self.active];
        m.fades = m.ends_at > real;
        m.swap_ready_at = if arrived { -NEVER } else { real + SWAP_COOLDOWN };
    }
    fn shift_off_field(&mut self, shift: i32, from: i32) {
        let shifted = |at: &mut i32| {
            if *at > from {
                *at = from.max(*at + shift);
            }
        };
        self.timed.iter_mut().filter(|t| Some(t.who) != self.presser).for_each(|t| shifted(&mut t.due));
        for (i, m) in self.members.iter_mut().enumerate() {
            if Some(i) != self.presser {
                shifted(&mut m.ends_at);
                shifted(&mut m.transform_until);
            }
        }
        self.timed.sort_by_key(|t| t.due);
    }
    fn end(&mut self, step: Step) {
        let (now, field, before) = (self.clock.real, self.on_field, self.active);
        let Does::Press(action) = step.does else { return };
        self.active = step.who.unwrap();
        self.clock.set(step.at.unwrap());
        if step.away {
            self.on_field = None;
        }
        self.press = action.press();
        self.triggered = step.triggered;
        (self.row, self.cast_at) = (step.row.unwrap(), self.rows[step.row.unwrap()].at);
        self.close_press();
        self.clock.set(now.max(self.clock.real));
        (self.on_field, self.active) = (field, before);
        self.take_queued(step.at);
    }
    pub(super) fn take_queued(&mut self, at: Option<i32>) {
        self.steps.put_first(self.queued.drain(..).map(|(does, who, gear)| match who {
            Some(_) => Step { does, who, by: By::Hook, at, gear, ..STEP },
            None => Step { does, by: By::Event, gear, ..STEP },
        }));
    }

    // One due on the very frame the next press starts lands after it, off field: the Intro goes first.
    fn land_due(&mut self, draining: bool, walking: bool) {
        let real = self.clock.real;
        let first = self.timed.first().map_or(NEVER, |t| t.due);
        if first > real && !draining {
            return;
        }
        let limit = if draining { first } else { real };
        let lands = |t: &mut Timed| t.due <= limit && (draining || t.due < real || walking || !t.away);
        let mut due = std::mem::take(&mut self.scratch.due);
        due.extend(self.timed.extract_if(.., lands));
        let ahead = self.steps.ahead();
        for t in due.drain(..) {
            if let Some(step) = Self::landing(&t, t.due) {
                self.steps.put_back(step);
                continue;
            }
            let now = self.clock.real;
            self.clock.set(t.due);
            (self.who, self.gear) = (t.who, &NOTHING);
            match t.does {
                Due::Do(hook) => hook(self),
                _ => self.hand_over(true),
            }
            self.clock.set(now.max(t.due));
            let at = Some(t.due);
            for (does, who, gear) in self.queued.drain(..) {
                self.steps.put_back(Step { does, who, by: By::Hook, at, gear, ..STEP });
            }
        }
        self.steps.turn(ahead);
        self.scratch.due = due;
    }
    // Plays the clock on to where the last press ends, stopping early where anything is due.
    fn walk(&mut self) -> bool {
        while self.clock.real < self.plays_to && self.stop.is_none() {
            self.settle_watch();
            let from = self.clock.real;
            if from >= self.plays_to {
                break;
            }
            let ticks = self.ticks_in().clamp(1, NEVER - from);
            let next = self.timed.first().map_or(NEVER, |t| t.due);
            let clock = &self.clock;
            let motion = if clock.motion_from > from { clock.motion_from } else { NEVER };
            let watched = self.watch.as_ref().map_or(NEVER, |w| w.strides_to(from));
            let to = if next < self.plays_to { from.max(next) } else { self.plays_to };
            let to = to.min(clock.next_freeze_after(from)).min(motion).min(watched).min(from + ticks);
            let thaw = to.min(from + clock.frozen_from(from));
            let stop = (to.min(clock.motion_until) - thaw.max(clock.motion_from)).max(0);
            self.who = self.active;
            self.run_ticks(clock.game, clock.game_of(to), stop, thaw);
            self.clock.set(to);
            self.expire(self.clock.game);
            self.trace_pools();
            self.take_queued(None);
            if to < self.plays_to {
                return true;
            }
        }
        false
    }
}
