use super::action::{Begun, Block, INPUT_PRECISION, NEVER, Need, P, Pace, Picked, Timing};
use super::clock::Clock;
use super::effect::NOTHING;
use super::facts::Facts;
use super::fight::*;
use super::frames::Kind;
use super::height::{Moving, STANDING, Stance};
use super::picks::Walks;
use super::resonator::STAMINA_TO_GLIDE;
use super::resonator::everybodys::LANDED;
use super::rotation::{Does, Found, NO_DODGE, NO_JUMP, STEP, Sight, Step, Until, is_swap};
use super::rules;
use super::stats::*;
use super::time::Time;
use super::valid::{Verdict, View};
use std::cell::OnceCell;

const MAX_PRESSES: usize = 100_000;
// A rotation that waits for something longer than this waits for what never comes.
const LONGEST_WAIT: i32 = 60 * 60;
const SWAP_COOLDOWN: Time = Time::frames(60);

impl Fight {
    pub fn play_steps(&mut self) {
        while !self.steps.is_empty() && self.stop.is_none() {
            self.pass(None);
        }
    }
    // Lands what is still on its way, up to a frame of the real clock.
    pub fn drain(&mut self, until: i32) {
        while self.stop.is_none() {
            for behind in std::mem::take(&mut self.behind) {
                self.insert(behind);
            }
            self.timed.retain(|t| t.due <= until);
            if self.steps.is_empty() && self.timed.is_empty() {
                return;
            }
            self.pass(Some(until));
        }
    }

    fn pass(&mut self, until: Option<i32>) {
        // Strides follow one another in here: entering it anew for each costs 1% of a fight.
        loop {
            self.walk();
            self.land(Vec::new(), until);
            if self.ends_wait() {
                self.land(Vec::new(), until);
            }
            if self.stop.is_some() {
                return;
            }
            if self.clock.real >= self.plays_to {
                break;
            }
            if until.is_some() || self.steps.is_empty() {
                return;
            }
        }
        if let Some(step) = self.steps.take() {
            self.take_step(step, until);
        }
    }
    fn take_step(&mut self, step: Step, until: Option<i32>) {
        let own = step.written();
        if own {
            self.trace_end(self.clock.real);
            if !self.takes_field(step) {
                return;
            }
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
            // Waited out by now: it goes where the last press ended.
            if let Some(wait) = self.wait_cut.take() {
                let now = self.clock.real;
                self.steps.put_back(step);
                self.clock.set(now - wait.frames);
                self.trace_end(self.clock.real);
                self.start(wait.press, &Step::wait(wait), None);
                return self.clock.set(now);
            }
            if std::mem::take(&mut self.break_cut) && self.last_own.is_some_and(|r| self.rows[r].who == self.active) {
                return self.take_break(step, p);
            }
        }
        if step.who.is_none() && self.waits(step, p) {
            return;
        }
        self.members[self.active].every_other += usize::from(step.every_other);
        self.start(p, &step, None);
        if step.who.is_some_and(|who| self.active == who) {
            self.active = before;
        }
        let mut asked = Vec::new();
        if own && p.pace != Pace::Background {
            asked.append(&mut self.behind);
        }
        asked.append(&mut self.queued);
        if !asked.is_empty() {
            self.land(asked, until);
        }
    }
    // Lands these and what is due, each with all it asks for before the next.
    fn land(&mut self, asked: Vec<Timed>, until: Option<i32>) {
        let mut left = std::mem::take(&mut self.landing);
        left.extend(asked.into_iter().rev());
        while self.stop.is_none() {
            let (real, first) = (self.clock.real, self.timed.first().map_or(NEVER, |t| t.due));
            let walking = real < self.plays_to;
            // Nothing else is left to play: on to the next one still on its way.
            let drains = left.is_empty() && self.steps.is_empty() && until.is_some_and(|until| first <= until);
            let limit = if drains { first } else { real };
            if first <= limit {
                // What an Outro lands on the frame it is cast on comes after the Intro, which the same input starts.
                let hands_over = |t: &Timed| t.away() && t.row.is_some_and(|row| self.rows[row].at == real);
                let lands = |t: &mut Timed| t.due <= limit && (drains || walking || !hands_over(t));
                let from = left.len();
                left.extend(self.timed.extract_if(.., lands));
                // What an Intro hands over is there for a hit on the same frame.
                left[from..].sort_by_key(|t| matches!(t.does, Due::Play(..)));
                left[from..].reverse();
            }
            let Some(next) = left.pop() else { break };
            if until.is_none_or(|until| next.due <= until) {
                self.land_one(next);
                left.extend(self.queued.drain(..).rev());
            }
        }
        left.clear();
        self.landing = left;
    }
    fn land_one(&mut self, t: Timed) {
        let (now, field, active) = (self.clock.real, self.on_field, self.active);
        self.set_clock(t.due);
        (self.who, self.effect) = (t.who, &NOTHING);
        match (t.does, t.row) {
            (Due::Do(hook), _) => self.give_apart(t.who, hook),
            (Due::Qte, _) => self.hand_over(true),
            (Due::Change(c, layer), _) => self.give_apart(t.who, |f| f.make_laid(c, layer, t.by)),
            (Due::Pick(p, nth), row) => self.pick_hits(p, nth, row.expect("a press's own")),
            (Due::Play(p, part), row) => {
                self.active = t.who;
                if let Some(row) = row {
                    self.land_part(p, part, row);
                } else {
                    self.start(p, &STEP, Some(&t));
                }
                self.active = active;
            }
        }
        self.set_clock(now.max(self.clock.real));
        self.set_field(field);
    }
    fn pick_hits(&mut self, p: P, nth: usize, row: usize) {
        let Picked { need, asks, .. } = p.picked.as_ref().expect("a press with questions");
        if self.bar_meets(self.who, *need) {
            self.rows[row].picked |= asks[nth].1;
        }
    }
    fn land_part(&mut self, p: P, part: Part, row: usize) {
        let played = &self.rows[row];
        let p = match (part, &p.picked) {
            (Part::Hit(n), Some(of)) if played.picked >> n & 1 != 0 => of.other,
            _ => p,
        };
        (self.press, self.triggered, self.row, self.cast_at) = (p, played.triggered, row, played.at);
        if p.cast == Cast::Outro {
            self.on_field = None;
        }
        if part == Part::End {
            return self.close_press();
        }
        self.evaluate(part, None, None);
        self.rows[row].pending -= 1;
    }

    pub(super) fn sees(&self, sight: Sight, who: usize) -> bool {
        match sight {
            Sight::Bar(need) => self.bar_meets(who, need),
            Sight::Full(bar) => self.bar_meets(who, Need::Least(bar, self.members[who].caps[bar])),
            Sight::Held(effect) => self.holds(who, effect),
            Sight::Gone(effect) => !self.holds(who, effect),
            Sight::Back(action) => self.ready(action.press(), who),
        }
    }
    // Whether it has to wait for that: `who` presses on this input once it is there, `by` standing around until then.
    fn awaits(&mut self, step: Step, until: Until, (who, input, held): (usize, Input, i32), by: Option<usize>) -> bool {
        if self.sees(until.sight, who) {
            return false;
        }
        self.awaited = Some(Awaited { until, who, input, held, takes_early: self.takes(who, input), row: None });
        self.steps.put_back(step);
        self.steps.put_back(Step { who: by, ..Step::wait(Wait::real(LONGEST_WAIT, until.why)) });
        true
    }
    // Whether any press comes out of an input as things stand.
    fn takes(&self, who: usize, input: Input) -> bool {
        let view = if input == Input::SwapIn {
            View {
                after: None,
                position: self.arrival(who).position.or(Position::Grounded),
                opening: true,
                ..View::default()
            }
        } else {
            self.view(who)
        };
        let seen = Walks::default();
        self.members[who].moves.on(input).iter().any(|p| self.ready(p, who) && self.valid_by(p, who, view, &seen))
    }
    // Ends the wait being stood out where what it is for is seen.
    fn ends_wait(&mut self) -> bool {
        let Some((awaited, row)) = self.awaited.and_then(|a| Some((a, a.row?))) else { return false };
        let Awaited { until, who, input, held, takes_early, .. } = awaited;
        let now = self.clock.real;
        if !self.sees(until.sight, who) {
            if now >= self.plays_to {
                self.fail(|f| format!("{}: waits for {}, which never comes", f.name(who), until.why));
            }
            self.awaited = Some(Awaited { takes_early: self.takes(who, input), ..awaited });
            return false;
        }
        // Where a press before it would have come out, the player has to see it first. Else they mash.
        self.awaited = None;
        self.plays_to = now + if takes_early { INPUT_PRECISION + held } else { 0 };
        self.trace_waited(row, self.plays_to - self.rows[row].at);
        if let Some(end) = self.timed.iter_mut().find(|t| t.row == Some(row) && t.is_end()) {
            end.due = self.plays_to;
        }
        self.timed.sort_by_key(|t| t.due);
        true
    }
    fn wait_before(&mut self, step: Step, wait: Wait) {
        self.steps.put_back(step);
        self.steps.put_back(Step::wait(wait));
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
            Does::Press(a) => a.press().cast,
            Does::Intro => Cast::Intro,
            _ => Cast::None,
        };
        let presses = !matches!(step.does, Does::Wait(_)) && cast != Cast::Outro && !is_swap(&step);
        let still_there =
            presses && cast != Cast::Intro && self.last_actor != Some(who) && self.members[who].stands_at(now);
        if presses && !still_there {
            self.land_behind();
        }
        if self.presser.is_some_and(|p| p != who)
            && let Some(until) = step.wait_for.filter(|_| step.does != Does::Intro)
            && self.awaits(step, until, (who, Input::SwapIn, 0), self.presser)
        {
            return false;
        }
        self.presser = Some(who);
        if still_there {
            self.last_actor = Some(who);
            let held = if let Does::Press(a) = step.does { a.press().held_for() } else { 0 };
            let frames = INPUT_PRECISION + held;
            self.drop_unspawned(self.members[who].playing, now + frames);
            self.wait_before(step, Wait::real(frames, Reason::Input));
            return false;
        }
        self.set_field(Some(who));
        true
    }
    // Whoever comes back ends their last press where it is: what of it has landed closes first.
    fn land_behind(&mut self) {
        let (who, now, rows) = (self.active, self.clock.real, &self.rows);
        let ends = |t: &&Timed| t.is_end() && rows[t.row.unwrap()].behind && t.who == who && t.due > now;
        let of: Vec<Option<usize>> = self.timed.iter().filter(ends).map(|t| t.row).collect();
        let landed = |t: &Timed| match (t.does, t.row) {
            (Due::Play(p, Part::Hit(n)), Some(row)) => rows[row].at + p.shots[n].at <= now,
            _ => t.is_end(),
        };
        let mut open: Vec<Timed> = self.timed.extract_if(.., |t| of.contains(&t.row) && landed(t)).collect();
        open.sort_by_key(|t| (t.is_end(), t.due));
        open.iter_mut().for_each(|t| t.due = now);
        if !open.is_empty() {
            self.land(open, None);
        }
    }
    pub(super) fn drop_unspawned(&mut self, row: Option<usize>, now: i32) {
        let Some(row) = row else { return };
        self.drop_shots(row, now - self.rows[row].at);
    }
    // The bullets a press cut at that frame of its own never lets go.
    pub(super) fn drop_shots(&mut self, row: usize, cut: i32) {
        let played = &mut self.rows[row];
        self.timed.retain(|t| match t.does {
            Due::Play(p, Part::Hit(n)) if t.row == Some(row) && p.shots[n].commit > cut => {
                played.pending -= 1;
                false
            }
            Due::Pick(p, nth) if t.row == Some(row) => p.picked.as_ref().is_some_and(|of| of.asks[nth].0 <= cut),
            _ => true,
        });
        if played.later {
            let last = played.at + cut;
            self.timed.retain(|t| !matches!(t.does, Due::Change(..)) || t.row != Some(row) || t.due <= last);
        }
    }

    fn waits(&mut self, step: Step, p: P) -> bool {
        let now = self.clock.game;
        // An Intro has waited ahead of the Outro that hands to it.
        if let Some(until) = step.wait_for.filter(|_| step.does != Does::Intro)
            && self.awaits(step, until, (self.active, p.input, p.held_for()), None)
        {
            return true;
        }
        if p.swap_out
            && !p.plain_swap
            && self.free_at() >= self.no_swap_until
            && let Some(until) = self.next_waits_for()
            && self.awaits(step, until, (self.next, Input::Intro, 0), None)
        {
            return true;
        }
        let swap = if p.swap_out { self.swap_waits(p) } else { None };
        if let Some(wait) = swap.or_else(|| self.cooldown(self.active, p, now)) {
            self.wait_before(step, wait);
            return true;
        }
        if p.plain_swap {
            self.leave_field();
        }
        self.spend(self.active, p, now);
        false
    }
    // What the visit the next Outro opens is written to wait for.
    fn next_waits_for(&self) -> Option<Until> {
        let chains = self.next_chains.iter().flatten().flat_map(|list| list.iter());
        let waited = chains.clone().find_map(|chain| chain.steps[0].wait_for)?;
        let intro = self.intro(self.next, self.view(self.next))?;
        // Where no visit opens on the Intro there is now, it is the one waited for that is to come.
        let opened = chains.clone().find(|chain| chain.intros.iter().any(|i| std::ptr::eq(*i, intro)));
        opened.map_or(Some(waited), |chain| chain.steps[0].wait_for)
    }
    // What a press that hands the field over has to wait for.
    fn swap_waits(&self, p: P) -> Option<Wait> {
        let cast_at = self.free_at();
        if cast_at < self.no_swap_until {
            return Some(Wait::real(self.no_swap_until - cast_at, Reason::NoSwap));
        }
        let now = self.clock.game_of(cast_at);
        if p.plain_swap {
            let ready = self.members[self.next].swap_ready_at;
            if rules::SWAP_COOLDOWN && cast_at < ready {
                return Some(Wait::real(ready - cast_at, Reason::SwapCooldown));
            }
            let opens = self.swap_in_now(self.next).filter(|_| !self.members[self.next].stands_at(cast_at))?;
            return self.cooldown(self.next, opens.root.press(), now);
        }
        self.cooldown(self.next, self.intro(self.next, self.view(self.next))?, now)
    }
    fn leave_field(&mut self) {
        let real = self.free_at();
        if rules::STAMINA {
            self.stamina.leave(self.clock.game_of(real));
        }
        let own = self.last_own.map(|row| &self.rows[row]).filter(|row| row.who == self.active);
        let arrived = own.is_some_and(|row| row.press.root.press().cast == Cast::Intro);
        let m = &mut self.members[self.active];
        m.fades = m.ends_at > real;
        m.swap_ready_at = if arrived { -NEVER } else { real + SWAP_COOLDOWN.due() };
        // Whoever's skill is ready to end is gone at once, and it with them.
        if !m.fades {
            self.end_stops(self.active);
        }
    }
    fn cooldown(&self, who: usize, p: P, now: i32) -> Option<Wait> {
        let cd = self.spent(who, p, now).filter(|cd| cd.charges == 0)?;
        // A tap is mashed until it is back. A hold let out early is refused and spent, so it is aimed behind that.
        let frames = cd.next_at - now + if p.input.held() { INPUT_PRECISION } else { 0 };
        Some(Wait::game(frames, Reason::Cooldown(p)))
    }
    // Casts a press of the rotation's, or one played beside it.
    fn start(&mut self, p: P, step: &Step, beside: Option<&Timed>) {
        let (who, cast_at, row) = (self.active, self.clock.real, self.rows.len());
        self.who = who;
        let wait = if let Does::Wait(wait) = step.does { Some(wait) } else { p.action.waits.map(|waits| waits(self)) };
        let own = beside.is_none() && step.written();
        let mover = own && p.input != Input::None && (p.acts() || p.end_skill > 0);
        let arrives = self.last_actor != Some(who);
        let opens = mover && self.opens(p, cast_at);
        if row == MAX_PRESSES {
            self.fail(|_| "the presses never run out".into());
        }
        if self.stop.is_some() {
            return;
        }
        let p = if mover { self.members[who].touching(p) } else { p };
        if let Some(awaited) = self.awaited.as_mut().filter(|_| wait.is_some()) {
            awaited.row = Some(row);
        }
        if rules::STAMINA && (mover || p.gives[Kind::Stamina] != 0.0) {
            let at = self.members[who].moving(p, cast_at).stance(p.end_skill);
            self.stamina.press(self.clock.game, p, at.position == Position::Midair);
        }
        let by = beside.map_or(step.effect, |t| t.by);
        let triggered = p.pace == Pace::Background || beside.is_some();
        let splits = wait.is_some() || p.splits();
        if !triggered || p.cast == Cast::TuneBreak {
            self.changed |= Facts::ALWAYS;
        }
        self.rows.push(Played {
            press: p,
            who,
            at: cast_at,
            section: self.section,
            pending: if splits { p.shots.len() } else { 0 },
            picked: 0,
            queued: by.is_some(),
            triggered,
            behind: false,
            cut: false,
            later: false,
        });
        // The first frame of a swap-in runs whatever stands.
        let is_held = rules::HELD_SWAP_IN && mover;
        let since = if is_held { -(cast_at + i32::from(arrives)) } else { self.held_since(who) };
        let timed = |due, part| Timed { due, does: Due::Play(p, part), who, row: Some(row), since, by };
        if splits {
            for (n, shot) in p.shots.iter().enumerate() {
                self.insert(timed(self.held_to(who, since, cast_at + shot.at), Part::Hit(n)));
            }
            for (nth, &(at, _)) in p.picked.iter().flat_map(|of| &of.asks).enumerate() {
                let does = Due::Pick(p, nth);
                self.insert(Timed { does, ..timed(self.held_to(who, since, cast_at + at), Part::Cast) });
            }
        }
        if p.cast == Cast::Outro {
            self.set_field(Some(self.next));
            self.leave_field();
            self.members[self.next].swap_ready_at = -NEVER;
        }
        if own && mover && self.begins(who, p) {
            let let_go = p.target(step.timing) + INPUT_PRECISION;
            self.steps.put_back(Step { does: Does::Begun(let_go), ..STEP });
        }
        let watched = mover && splits && p.end_skill > 0 && p.pace != Pace::Summon && p.cast != Cast::Outro;
        let watch = if watched { self.open_watch(step, p, cast_at, row) } else { None };
        let held = match &watch {
            Some(w) => Some(w.held()),
            None if mover && splits && p.pace == Pace::Summon && p.end_skill > 0 => self.summon_cut(),
            None => None,
        };
        let swaps = watch.as_ref().is_some_and(|w| w.swaps);
        let watched = watch.is_some();

        (self.press, self.triggered, self.row, self.cast_at) = (p, triggered, row, cast_at);
        self.trace_press(wait, by, opens);
        // It takes the place of what they were playing: a summon plays beside that, and a swap out leaves it playing.
        if mover && p.pace != Pace::Summon && (!p.swap_out || p.end_skill > 0) {
            self.end_stops(who);
        }
        if mover && (p.cast != Cast::Outro || p.end_skill > 0) {
            self.members[who].since = since;
        }
        let out = self.evaluate(if splits { Part::Cast } else { Part::Whole }, held, wait);
        self.trace_length(row, out.frames, mover.then_some(step.timing));
        self.watch = watch.or(self.watch.take());
        if p.plain_swap {
            self.set_field(None);
        }
        if let (Some(cut), false) = (held, watched) {
            self.drop_shots(row, cut);
        }
        if splits {
            let shots = self.timed.iter().filter(|t| t.row == Some(row)).map(|t| t.due);
            let last = shots.fold(cast_at, i32::max);
            let stops = if p.casts_instantly() || watched { p.opens_at() } else { out.frames };
            self.rows[row].behind = swaps;
            self.insert(timed(last.max(self.held_to(who, since, cast_at + stops)), Part::End));
        }
        if p.cast == Cast::TuneBreak {
            let m = &mut self.members[who];
            m.set_stance(match p.end_position {
                Position::Grounded => STANDING,
                at => Stance { position: at.or(m.position), ..m.stance() },
            });
            m.moved_by = None;
            m.last_press = m.chain_kept.take().or(m.last_press);
            self.grounds();
        }
        if mover {
            self.settle_mover(who, p, row, cast_at, if swaps { p.field_frames } else { out.frames });
        }
        if own {
            self.trace_ending(row);
            if !triggered {
                self.last_own = Some(row);
                self.break_cut = false;
            }
        }
    }
    // Whether it is pressed for what it begins by itself, and the rotation does not write that. One that deals hits of its own goes on
    // to what the rotation writes: a player who keeps its button down presses on out of it.
    fn begins(&self, who: usize, p: P) -> bool {
        let written = self.steps.peek().and_then(|s| if let Does::Press(a) = s.does { Some(a.root()) } else { None });
        let of = self.members[who].moves.on(Input::Auto).iter();
        let mut of = of.filter(|a| a.action.begun != Begun::No && Self::follows(Some(p), a)).peekable();
        let is_for_it = p.shots.is_empty() && of.peek().is_some();
        is_for_it && !of.any(|a| written.is_some_and(|by| std::ptr::eq(by, a.root)))
    }
    #[inline(always)]
    fn set_clock(&mut self, real: i32) {
        self.clock.set(real);
        if real >= self.next_stand {
            self.stand();
        }
    }
    fn moves(&mut self, who: usize, p: P, cast_at: i32) {
        let m = &mut self.members[who];
        m.moved_by = Some(m.moving(p, cast_at));
        if self.lands_each && p.blocks.iter().any(|(block, _)| *block == Block::Morph) {
            self.clears(who);
        }
        self.stand();
    }
    #[cold]
    fn clears(&mut self, who: usize) {
        LANDED.iter().for_each(|of| self.revoke_on(who, of));
        self.lands_each = (0..self.team()).any(|on| LANDED.iter().any(|of| self.stacks_on(on, of) > 0));
    }
    // What goes from who is on the field and on the ground.
    #[inline]
    fn grounds(&mut self) {
        if self.lands_each
            && let Some(who) = self.on_field.filter(|who| self.members[*who].position != Position::Midair)
        {
            self.clears(who);
        }
    }
    #[inline(always)]
    #[inline(never)]
    fn stand(&mut self) {
        let now = self.clock.real;
        self.next_stand = NEVER;
        for m in &mut self.members {
            let Some(by) = m.moved_by else { continue };
            let position = by.stance(now - by.cast_at).position;
            if std::mem::replace(&mut m.position, position) != position {
                self.changed |= Facts::ALWAYS;
            }
            self.next_stand = self.next_stand.min(by.stands_until(now - by.cast_at).saturating_add(by.cast_at));
        }
        self.grounds();
    }
    fn settle_mover(&mut self, who: usize, p: P, row: usize, cast_at: i32, frames: i32) {
        let outro = p.cast == Cast::Outro;
        if p.cast == Cast::Intro {
            self.drop_unspawned(self.members[who].playing, cast_at);
        }
        let frame = |at| {
            if rules::HELD_SWAP_IN { self.held_to(who, self.members[who].since, cast_at + at) } else { cast_at + at }
        };
        let (ends_at, arrived_at) = (frame(if outro { p.field_frames } else { frames }), frame(p.arrival()));
        let m = &mut self.members[who];
        let kept = m.chain_kept.take();
        if !outro || p.end_skill > 0 {
            m.last_press = Some(kept.or(m.last_press.filter(|_| p.action.keeps_chain)).unwrap_or(p));
            m.playing = Some(row);
            m.ends_at = ends_at;
            m.fades = outro;
            m.transform_until = if p.arrival() > 0 { arrived_at } else { m.transform_until.min(cast_at) };
            self.moves(who, p, cast_at);
        }
        if p.no_swap_to() > 0 {
            self.no_swap_until = cast_at + p.no_swap_to();
        } else if p.pace != Pace::Summon {
            self.no_swap_until = self.no_swap_until.min(cast_at);
        }
    }
    // A summon goes straight into a swap out or a press that stops time as it starts.
    fn summon_cut(&self) -> Option<i32> {
        let (next, _) = self.next_written(self.view(self.active))?;
        (next.swap_out || next.timestop.1 > 0 && next.timestop.0 == 0).then_some(INPUT_PRECISION)
    }
    // Whether it opens a swap-in, stopping the fight where it isn't valid.
    fn opens(&mut self, p: P, at: i32) -> bool {
        let who = self.active;
        let arriving = self.last_actor != Some(who);
        if arriving {
            let from = self.arrival(who);
            let m = &mut self.members[who];
            m.last_press = None;
            if !m.stands_at(at) || m.position == Position::Any {
                m.set_stance(if from.position == Position::Any { STANDING } else { from });
                m.moved_by = None;
            }
            self.last_actor = Some(who);
            self.grounds();
        }
        let neutral = std::mem::take(&mut self.neutral);
        let mut view = self.view(who);
        if arriving && p.cast != Cast::Intro && !neutral {
            let stood = if self.in_start { Position::Grounded } else { view.position.or(Position::Grounded) };
            let wanted = self.swap_in(who, stood);
            if !wanted.is_some_and(|want| p.is(want.root)) {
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
        view.paid = true;
        if let Some(what) = self.unsaid(p, who, view) {
            self.fail(|f| {
                format!("{}: {} hangs on {what}, which neither the data nor the kit says", f.name(who), p.name)
            });
        }
        if !self.valid(p, who, view) {
            self.fail(|f| format!("{}: {} is cast where it isn't valid", f.name(who), p.name));
        }
        view.opening
    }

    fn end_stops(&mut self, who: usize) {
        self.clock.resume(who, &mut self.changed);
        if self.clock.has_motion_stop(who) {
            self.change_motion(|clock| clock.end_motion_stops(who));
        }
    }
    // What is on its way comes out once it has run as long as it had left, whatever holds it from now on.
    pub(super) fn change_motion(&mut self, change: impl FnOnce(&mut Clock)) {
        let was_held = self.clock.has_motion_stops() && self.move_held(Clock::unheld);
        change(&mut self.clock);
        let is_held = self.clock.has_motion_stops() && self.move_held(Clock::held);
        if was_held || is_held {
            self.clock.settle_stops(&mut self.changed);
        }
        self.timed.sort_by_key(|t| t.due);
        self.stand();
    }
    // Whether any time stop ends on another frame for it.
    fn move_held(&mut self, to: fn(&Clock, usize, i32, i32) -> i32) -> bool {
        let clock = &self.clock;
        self.timed.iter_mut().for_each(|t| t.due = to(clock, t.who, t.since, t.due));
        for (who, m) in self.members.iter_mut().enumerate() {
            let ends_at = to(clock, who, m.since, m.ends_at);
            if let Some(by) = &mut m.moved_by {
                by.cast_at += ends_at - m.ends_at;
            }
            (m.ends_at, m.transform_until) = (ends_at, to(clock, who, m.since, m.transform_until));
        }
        let members = &self.members;
        self.clock.move_stops(|clock, who, until| to(clock, who, members[who].since, until))
    }
    // Puts off what is left of the press on the field as another's stop starts to hold it: until when none does.
    fn stand_held(&mut self) -> i32 {
        let (now, Some(who)) = (self.clock.real, self.presser) else { return NEVER };
        let m = &self.members[who];
        if !self.clock.has_motion_stops() || m.ends_at <= now {
            return NEVER;
        }
        let Some((from, until)) = self.clock.next_hold(who, m.since, now.max(self.stood_until)) else { return NEVER };
        if from > now {
            return from;
        }
        let by = until - now;
        self.stood_until = until;
        self.plays_to += by;
        if self.no_swap_until > now {
            self.no_swap_until += by;
        }
        let m = &mut self.members[who];
        if let Some(moving) = &mut m.moved_by {
            moving.cast_at += by;
        }
        if let Some(row) = m.playing {
            self.rows[row].at += by;
        }
        if let Some(watch) = self.watch.as_mut().filter(|watch| watch.owner == who) {
            watch.put_off(by);
        }
        self.changed |= Facts::ALWAYS;
        self.stand();
        until
    }
    // Plays the clock on to where the last press ends, stopping early where anything is due.
    #[inline(always)]
    fn walk(&mut self) {
        while self.clock.real < self.plays_to && self.stop.is_none() {
            let held = if rules::HELD_SWAP_IN { self.stand_held() } else { NEVER };
            let ticks = self.ticks_in();
            self.settle_watch(ticks);
            let from = self.clock.real;
            if from >= self.plays_to {
                break;
            }
            let ticks = (ticks.max(1) + self.clock.frozen_from(from)).min(NEVER - from);
            let next = self.timed.first().map_or(NEVER, |t| t.due);
            let clock = &self.clock;
            let motion = clock.next_motion_after(from);
            let watched = self.watch.as_ref().map_or(NEVER, |w| w.strides_to(from));
            let to = if next < self.plays_to { from.max(next) } else { self.plays_to };
            let to = to.min(clock.next_freeze_after(from)).min(motion).min(watched).min(held).min(from + ticks);
            let to = self.awaited.map_or(to, |a| to.min(from + self.quiet_for(a.who, None, ticks).max(1)));
            let thaw = to.min(from + clock.frozen_from(from));
            let stop = clock.motion_within(thaw, to);
            self.who = self.active;
            self.run_ticks(clock.game, clock.game_of(to), stop, thaw);
            self.set_clock(to);
            self.expire(self.clock.game);
            self.trace_pools();
            if to < self.plays_to {
                return;
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
struct Cut {
    at: i32,
    // From the input to the press coming out.
    delay: i32,
    breaks: bool,
}
// The frames of a press that let another out, as far as they have been looked at.
#[derive(Clone, Copy, PartialEq)]
struct Open {
    // This stretch of them, and the last frame of the one before.
    since: i32,
    until: i32,
    // Where the game plays a buffered input: as the chaining window opens, on a BreakPoint, else as the skill ends.
    replay: i32,
    before_last_commit: bool,
}
impl Open {
    fn new(press: P) -> Open {
        Open { since: NEVER, until: -NEVER, replay: press.end_skill, before_last_commit: false }
    }
    fn before_last(press: P) -> i32 {
        (press.cut_frame - 1).max(0)
    }
    fn replays(press: P) -> [i32; 2] {
        [press.chain_frame, press.break_point]
    }
    fn look(&mut self, f: i32, open: bool, press: P) {
        if !open {
            self.until = if self.since < f { f - 1 } else { self.until };
            self.since = NEVER;
            return;
        }
        self.since = self.since.min(f);
        self.before_last_commit |= f == Open::before_last(press);
        if Open::replays(press).contains(&f) {
            self.replay = self.replay.min(f);
        }
    }
    fn within(&self, frames: i32, f: i32) -> bool {
        self.since < f || self.until >= f - frames
    }
}
// What the frames looked at so far have shown.
#[derive(Clone, Copy, PartialEq)]
struct Shown {
    next: Open,
    breaks: Open,
    // The last frame the input would have given another press on.
    misfired: i32,
}

// A press being played, looking for the frame the next one comes out of it.
#[derive(Clone)]
pub struct Watch {
    owner: usize,
    pub(super) press: P,
    next: P,
    step: Step,
    timing: Timing,
    start: i32,
    horizon: i32,
    pub swaps: bool,
    stood: Stance,
    row: usize,
    plays_to: i32,
    target: i32,
    first_hit: i32,
    pub(super) takes_break: bool,

    // What it was last asked, on `asked`: when the next press and a Tune Break stop being blocked.
    asked: i32,
    opens: i32,
    tune_break: Option<P>,
    breaks_from: i32,
    // The press the input gives in its place, ready to come out, and whether this press lets it out there.
    other: Option<P>,
    misfires: bool,
    // The next frame on which it may begin the next press by itself.
    begins_at: i32,
    // What that answer looked at: until one of those changes it holds up to `turns`, and is taken to up to `until`.
    looked_at: Facts,
    turns: i32,
    until: i32,
    // Of the frames before that.
    shown: Shown,
    // What the next press is written to wait for: none where it was there all along.
    seen_at: i32,
    // The cut found on the frames from there to `until`. Where there is none, that frame and what they showed.
    ahead: Option<Cut>,
    looked: Option<(i32, Shown)>,
    strides_to: i32,
}
// The press a watch is for as things stand, when it stops being blocked, and the one its input would give in its place.
struct Coming {
    next: P,
    opens: i32,
    other: Option<P>,
    misfires: bool,
}
impl Watch {
    // Whether either lets the same out on every frame from one to another. A tap into a swap goes by nothing before its
    // target, but that it could be made on it.
    fn takes_alike(&self, a: &Coming, b: &Coming, from: i32, to: i32) -> bool {
        let is_settled = self.swaps && self.hold_from().is_none();
        let from = if is_settled { from.max(self.target) } else { from };
        let is_shut = |f: i32| (f >= a.opens) == (f >= b.opens) || !self.press.gives_way_to(a.next, f);
        let misfires = |of: &Coming| of.misfires && !is_settled;
        std::ptr::eq(a.next, b.next)
            && misfires(a) == misfires(b)
            && (a.opens == b.opens || !misfires(a) && a.next.input != Input::Auto && (from..to).all(is_shut))
    }
    // The first frame from there on that `Open` tells apart from any other: one it notes by itself, or one an input on the
    // target may still be held back by.
    fn counts_from(&self, f: i32) -> i32 {
        let noted = Open::replays(self.press).into_iter().chain([Open::before_last(self.press)]);
        let near = if self.next.input == Input::Auto { 0 } else { self.target - INPUT_PRECISION };
        noted.filter(|&at| at >= f).fold(near.max(f), i32::min)
    }
    // One past the horizon, so the walk still reaches the horizon itself.
    pub fn held(&self) -> i32 {
        self.horizon + 1
    }
    pub fn strides_to(&self, from: i32) -> i32 {
        if self.strides_to > from { self.strides_to } else { from + 1 }
    }
    // Its press comes that much later, and nothing seen ahead of it holds.
    fn put_off(&mut self, by: i32) {
        self.start += by;
        (self.looked_at, self.ahead, self.looked, self.strides_to) = (Facts::UNTOLD, None, None, -1);
    }
    // The same watch, that asks before it goes on.
    pub(super) fn asking_afresh(&self) -> Watch {
        Watch { looked_at: Facts::UNTOLD, ..self.clone() }
    }
    // Takes in the frames since it asked, as its answer had them.
    fn look_back(&mut self, now: i32) {
        match self.looked.take().filter(|(to, _)| *to == now) {
            Some((_, shown)) => self.shown = shown,
            None if self.asked >= 0 => _ = self.look(self.asked, now),
            None => {}
        }
    }
    // Finds the cut on the frames its answer is taken to hold on, and the frame the clock may stride to.
    fn look_ahead(&mut self, now: i32, until: i32) {
        let shown = self.shown;
        self.until = until;
        self.ahead = self.look(now, until);
        self.looked = self.ahead.is_none().then_some((until, self.shown));
        self.shown = shown;
        self.strides_to = self.start + self.ahead.map_or(until, |cut| cut.at).min(self.begins_at);
    }
    // Goes through these frames as if nothing changed in them, up to one the next press comes out on.
    fn look(&mut self, f: i32, to: i32) -> Option<Cut> {
        #[cfg(debug_assertions)]
        let (mut each, next) = (self.clone(), self.next);
        let cut = self.look_by(f, to, Watch::next_turn);
        #[cfg(debug_assertions)]
        assert!(
            each.look_by(f, to, |_, f, _| f + 1) == cut && each.shown == self.shown,
            "{} into {}: frames {f} to {to} show something else one by one",
            self.press.name,
            next.name
        );
        cut
    }
    fn look_by(&mut self, mut f: i32, to: i32, next: impl Fn(&Watch, i32, bool) -> i32) -> Option<Cut> {
        let press = self.press;
        while f < to {
            let open = f >= self.opens && press.gives_way_to(self.next, f);
            let breaks = f >= self.breaks_from && self.tune_break.is_some_and(|tb| press.gives_way_to(tb, f));
            self.shown.next.look(f, open, press);
            self.shown.breaks.look(f, breaks, press);
            let cut = self.decide(f, open, breaks);
            if cut.is_some() {
                return cut;
            }
            f = next(self, f, open || breaks).min(to);
            if self.misfires {
                self.shown.misfired = f - 1;
            }
        }
        None
    }
    // The next frame that lets out or shuts, or that `decide` or `Open` tells from the one before it.
    #[inline]
    fn next_turn(&self, f: i32, is_open: bool) -> i32 {
        if self.next.input == Input::Auto {
            return f + 1;
        }
        let first = |of: &[i32], or: i32| of.iter().copied().filter(|&at| at > f).fold(or, i32::min);
        let shuts = first(&[self.opens, self.breaks_from], self.press.level_ends(f));
        if !is_open {
            return shuts;
        }
        let Watch { press, target, shown, .. } = self;
        let noted = [Open::before_last(press), press.break_point, *target, target + INPUT_PRECISION];
        // `NEVER` is far enough from the last number there is.
        let held = self.hold_from().map_or(NEVER, |from| from + INPUT_PRECISION + self.next.hold);
        let since = [1, INPUT_PRECISION].map(|by| shown.next.since + by);
        first(&[held, since[0], since[1], shown.breaks.since + INPUT_PRECISION], first(&noted, shuts))
    }
    #[inline]
    fn decide(&self, f: i32, open: bool, breaks: bool) -> Option<Cut> {
        if self.next.input == Input::Auto {
            let begun = self.next.action.begun;
            let is_there = begun == Begun::No || self.opens != NEVER;
            let at = if begun == Begun::No {
                self.press.replay_where(|at| self.press.opens_to(self.next, at))
            } else {
                begun.at(self.target + INPUT_PRECISION, self.press.end_skill)
            };
            return (f >= at && is_there).then_some(Cut { at: f, delay: 0, breaks: false });
        }
        let pressed = f - INPUT_PRECISION;
        if f < self.target {
            return None;
        }
        if breaks && pressed >= self.target.max(self.shown.breaks.since) {
            return Some(Cut { at: f, delay: INPUT_PRECISION, breaks: true });
        }
        if !open {
            return None;
        }
        let delay = if let Some(from) = self.hold_from() { self.held_out(f, from) } else { self.tapped_out(f) };
        Some(Cut { at: f, delay: delay?, breaks: false })
    }
    // The frames from the input to its coming out there, 0 where it was buffered.
    fn tapped_out(&self, f: i32) -> Option<i32> {
        let (x, was) = (self.press, &self.shown.next);
        let pressed = f - INPUT_PRECISION;
        if pressed >= self.target.max(was.since) {
            return Some(INPUT_PRECISION);
        }
        // Being shut on the frame before the last commit is enough for it to come out as the game replays it.
        let shut = if f == was.replay {
            if f > x.cut_frame { !was.before_last_commit } else { was.since == f }
        } else {
            f >= x.end_skill && !was.within(INPUT_PRECISION, f)
        };
        (!self.swaps && pressed >= 0 && shut && self.shown.misfired < pressed).then_some(0)
    }
    fn held_out(&self, f: i32, from: i32) -> Option<i32> {
        let hold = INPUT_PRECISION + self.next.hold;
        if f < self.target.max(from + hold) {
            return None;
        }
        // Refused, a hold asks again on every tick: one that was down in time is out on the first frame that takes it.
        let was_open = self.shown.next.within(INPUT_PRECISION, f);
        if !was_open && self.shown.misfired < f - INPUT_PRECISION {
            return Some(f.min(hold));
        }
        (was_open && f >= self.target + INPUT_PRECISION).then_some(hold)
    }
    // The first frame a hold can start on: its button may be down already.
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
    // What comes next and the first frame it may: later than timed where she, or a summon on the way to it, needs to
    // have left the ground or landed by then.
    fn next_standing(&self, by: Moving, first: i32) -> Option<((P, Step), i32)> {
        let press = by.press;
        let found = |frame| {
            let stance = by.stance(frame);
            let (position, height) = (stance.position, Some(stance.cm()));
            let view = View { after: Some(press), position, height, ..View::default() };
            let next = self.next_written(view)?;
            let summon = self.written(view).next().filter(|(p, _)| p.pace == Pace::Summon);
            let stands = |p: P| [Position::Any, position].contains(&p.action.cast_position);
            Some((next, frame, stands(next.0) && summon.is_none_or(|(p, _)| stands(p))))
        };
        let timed = found(first)?;
        let turns = std::iter::successors(Some(first), |&frame| {
            Some(by.stands_until(frame)).filter(|&until| until < press.end_skill)
        });
        let met = Some(timed).filter(|of| of.2).or_else(|| turns.skip(1).filter_map(found).find(|of| of.2));
        let (next, frame, _) = met.unwrap_or(timed);
        Some((next, frame))
    }
    pub(super) fn open_watch(&mut self, step: &Step, press: P, start: i32, row: usize) -> Option<Box<Watch>> {
        let owner = self.active;
        let m = &self.members[owner];
        let timing = if step.timing == Timing::Implied { Timing::Commit(0) } else { step.timing };
        let first = press.target(timing);
        self.who = owner;
        let ((next, written), target) = self.next_standing(m.moving(press, start), first)?;
        let mut last = press.end_skill.max(press.no_swap_to()).max(press.last_hit);
        let due = self.timed.iter().filter(|t| t.who == owner).map(|t| t.due - start);
        last = due.fold(last, i32::max);
        if next.swap_out {
            last = last.max(self.no_swap_until - start);
        }
        let swaps = if next.cast == Cast::Outro { next.end_skill == 0 } else { next.pace == Pace::Background };
        Some(Box::new(Watch {
            owner,
            press,
            next,
            step: written,
            timing,
            start,
            horizon: last + INPUT_PRECISION + next.hold + 1,
            swaps,
            stood: m.stance(),
            row,
            plays_to: self.plays_to,
            target,
            first_hit: if press.shots.is_empty() { 0 } else { press.target(Timing::Hit(1)) },
            takes_break: !(timing == Timing::Instant && swaps) && !step.no_break,
            asked: -1,
            opens: NEVER,
            tune_break: None,
            breaks_from: NEVER,
            other: None,
            misfires: false,
            begins_at: self.begins_after(owner, press, next, 0),
            looked_at: Facts::UNTOLD,
            turns: -1,
            until: -1,
            shown: Shown { next: Open::new(press), breaks: Open::new(press), misfired: -NEVER },
            seen_at: -NEVER,
            ahead: None,
            looked: None,
            strides_to: -1,
        }))
    }
    // The next frame on which a press that hits begins the one written behind it by itself, sooner than its button may.
    fn begins_after(&self, who: usize, p: P, next: P, frame: i32) -> i32 {
        if self.members[who].moves.begun.is_empty() || p.shots.is_empty() || next.input == Input::Auto {
            return NEVER;
        }
        self.begun_next(who, p, next, frame)
    }
    #[cold]
    #[inline(never)]
    fn begun_next(&self, who: usize, p: P, next: P, frame: i32) -> i32 {
        let of = self.members[who].moves.begun.iter().filter(|of| std::ptr::eq(of.root, next.root));
        let of = of.filter(|of| Self::follows(Some(p), of)).map(|of| of.action.begun.at(0, p.end_skill));
        of.filter(|&at| at > frame).fold(NEVER, i32::min)
    }
    #[cold]
    #[inline(never)]
    fn begin_by_itself(&mut self, mut w: Box<Watch>, now: i32) -> Option<Box<Watch>> {
        self.who = w.owner;
        let view = View { after: Some(w.press), ..self.view(w.owner) };
        let begun = self.members[w.owner].moves.begun.iter().copied();
        let mut begun = begun.filter(|p| std::ptr::eq(p.root, w.next.root));
        let begun = begun.find(|p| {
            let at = p.action.begun.at(0, w.press.end_skill);
            at == now && Self::follows(view.after, p) && self.conditions(p, w.owner, view) == Verdict::Met
        });
        let Some(p) = begun.filter(|_| self.steps.peek() == Some(&w.step)) else {
            w.begins_at = self.begins_after(w.owner, w.press, w.next, now);
            return Some(w);
        };
        self.steps.take();
        self.steps.put_back(Step { does: Does::Press(p.action), wait_for: None, ..w.step });
        (w.next, w.swaps) = (p, false);
        self.cut(w, Cut { at: now, delay: 0, breaks: false });
        None
    }
    pub(super) fn settle_watch(&mut self, ticks: i32) {
        let Some(mut w) = self.watch.take() else { return };
        let now = self.clock.real - w.start;
        if now == w.begins_at {
            let Some(left) = self.begin_by_itself(w, now) else { return };
            w = left;
        }
        let holds = w.looked_at.is_told() && !self.changed.facts.meets(w.looked_at | Facts::ALWAYS);
        #[cfg(debug_assertions)]
        if holds && now < w.turns {
            self.ask_again(&w, now);
        }
        if holds && self.goes_on(&mut w, now) {
            self.watch = Some(w);
            return;
        }
        if !holds && w.looked_at.is_told() {
            (w.ahead, w.looked) = (None, None);
        }
        self.who = w.owner;
        w.strides_to = -1;
        if let Some(until) = w.step.wait_for {
            let seen = self.sees(until.sight, w.owner);
            w.seen_at = if !seen { NEVER } else { w.seen_at.min(now) };
        }
        if let Some(cut) = w.ahead.take().filter(|cut| cut.at == now) {
            return self.cut(w, cut);
        }
        let every_frame_counts = w.step.varies() || w.takes_break && self.is_offtune_full();
        let counts = if every_frame_counts { now } else { w.counts_from(now) };
        if w.asked < now && now < counts {
            w.strides_to = w.start + counts.min(w.horizon).min(w.begins_at);
        } else if w.asked < now {
            self.keep_fork(&w);
            w.look_back(now);
            let next = w.next;
            if holds && now < w.turns {
                w.asked = now;
                w.misfires = self.misfires(&w, w.next, w.other, now);
            } else {
                self.ask(&mut w, now, ticks);
            }
            let until = self.holds_until(&w, now, || self.quiet_until(&w, next, ticks));
            w.look_ahead(now, until);
            if let Some(cut) = w.ahead.filter(|cut| cut.at == now) {
                return self.cut(w, cut);
            }
        }
        if now >= w.horizon
            && let Some(until) = w.step.wait_for
        {
            // What it waits for may be what the press itself asks: the rest is stood out.
            let late = w.seen_at + INPUT_PRECISION + w.next.held_for() - now;
            if w.seen_at != NEVER && late > 0 {
                self.steps.put_back(Step::wait(Wait::real(late, until.why)));
            }
            if late > 0 {
                return self.cut(w, Cut { at: now, delay: 0, breaks: false });
            }
        }
        if now >= w.horizon {
            return self.fail(|f| {
                let (who, press, next) = (f.name(w.owner), &w.press.name, &w.next.name);
                let hangs = f.hangs_on(w.next, w.owner);
                let why = hangs.map_or(String::new(), |of| format!(", which hangs on {of} that nobody says"));
                format!("{who}: {press}: {:?} timing into {next} found no frame to cut on{why}", w.timing)
            });
        }
        self.watch = Some(w);
    }
    // Whether the clock may go on by an answer that still holds. Not where the input gives another press, which turns by
    // the frame, nor where the step waits for something.
    fn goes_on(&self, w: &mut Watch, now: i32) -> bool {
        if w.other.is_some() || w.step.wait_for.is_some() {
            return false;
        }
        if now < w.until {
            return w.start + now < w.strides_to;
        }
        // Nothing it looked at ran out after all.
        if now >= w.turns.min(w.horizon) || w.looked.is_none_or(|(to, _)| to != now) {
            return false;
        }
        w.look_back(now);
        w.asked = now;
        let until = self.holds_until(w, now, || now + 1);
        w.look_ahead(now, until);
        w.start + now < w.strides_to
    }
    // Until when the last answer is taken to hold where nothing it looked at changes but by itself. `quiet`: until when
    // nothing at all does.
    fn holds_until(&self, w: &Watch, now: i32, quiet: impl FnOnce() -> i32) -> i32 {
        if !w.looked_at.is_told() || w.other.is_some() {
            return quiet().min(w.turns);
        }
        let expires = if w.looked_at.has_effects() { self.next_own_expiry } else { NEVER };
        let expires = if expires < NEVER { self.clock.real_of(expires) } else { NEVER };
        (expires.min(self.next_stand) - w.start).min(w.turns).min(w.horizon).max(now + 1)
    }
    // From when an answer may be another by itself, though nothing changes.
    fn turns(&self, w: &Watch) -> i32 {
        let (clock, now) = (&self.clock, self.clock.real);
        let looks_at_charges = w.looked_at.meets(Facts::CHARGES);
        let charge = if looks_at_charges { self.members[w.owner].next_charge_after(clock.game) } else { NEVER };
        let charge = if charge < NEVER { clock.real_of(charge) } else { NEVER };
        // No Tune Break comes out while a time stop stands.
        let stop = if self.is_offtune_full() {
            let frozen = clock.frozen_from(now);
            if frozen > 0 { now + frozen } else { clock.next_freeze_after(now) }
        } else {
            NEVER
        };
        charge.min(stop).min(self.left.turns_at.get()) - w.start
    }
    #[cfg(debug_assertions)]
    fn ask_again(&mut self, w: &Watch, now: i32) {
        let who = std::mem::replace(&mut self.who, w.owner);
        let is = self.coming(w, now);
        let breaks = if w.takes_break { self.break_for(w.press) } else { None };
        self.who = who;
        let same = |a: Option<P>, b: Option<P>| a.map(std::ptr::from_ref) == b.map(std::ptr::from_ref);
        assert!(
            same(Some(is.next), Some(w.next))
                && is.opens == w.opens
                && same(is.other, w.other)
                && same(breaks, w.tune_break),
            "{}: {} into {} at {now}, asked at {}: something it goes by changed untold",
            self.name(w.owner),
            w.press.name,
            w.next.name,
            w.asked
        );
    }
    // What the next press is there, and what lets it out as things stand, which they do until `quiet_until`.
    fn ask(&mut self, w: &mut Watch, now: i32, ticks: i32) {
        (self.asker, self.changed.facts) = (w.owner, Facts::NONE);
        self.left.turns_at.set(i32::MAX);
        let ((coming, tune_break), looked_at) = self.looking(|f| {
            let quiet = OnceCell::new();
            let quiet = || *quiet.get_or_init(|| f.quiet_until(w, w.next, ticks));
            let coming = f.hedged(w.owner, |f| f.coming(w, now), |a, b| w.takes_alike(a, b, now, quiet()));
            (coming, if w.takes_break { f.break_for(w.press) } else { None })
        });
        w.asked = now;
        (w.next, w.opens, w.other, w.misfires) = (coming.next, coming.opens, coming.other, coming.misfires);
        w.tune_break = tune_break;
        w.breaks_from = tune_break.map_or(NEVER, |tb| w.press.blocked_until(tb));
        w.looked_at = looked_at;
        w.turns = self.turns(w);
    }
    fn coming(&self, w: &Watch, now: i32) -> Coming {
        let owner = w.owner;
        let mut view = self.view(owner);
        view.after = view.after.or(Some(w.press));
        let seen = Walks::default();
        let written = w.step.varies().then(|| self.find_by(&w.step, self.view(owner), &seen));
        let next = match written {
            Some(Found::Press(next)) if next.input == w.next.input => next,
            _ => w.next,
        };
        let same = |p: P| std::ptr::eq(p.root, next.root);
        let given = if self.valid_by(next, owner, view, &seen) {
            Some(next)
        } else if self.members[owner].moves.on(next.input).iter().any(|p| same(p)) {
            self.pick_by(owner, next.input, view, &seen)
        } else {
            None
        };
        let opens =
            if given.is_some_and(same) { w.press.blocked_until(next).max(self.no_swap(w, next)) } else { NEVER };
        let other = given.filter(|p| !same(p) && self.ready(p, owner));
        Coming { next, opens, other, misfires: self.misfires(w, next, other, now) }
    }
    fn no_swap(&self, w: &Watch, next: P) -> i32 {
        if next.swap_out { self.no_swap_until - w.start } else { 0 }
    }
    fn misfires(&self, w: &Watch, next: P, other: Option<P>, now: i32) -> bool {
        other.is_some_and(|p| now >= self.no_swap(w, next) && w.press.opens_to(p, now))
    }
    // The frame of a watch up to which nothing at all changes, by what the press it was for asks.
    fn quiet_until(&self, w: &Watch, next: P, ticks: i32) -> i32 {
        let now = self.clock.real - w.start;
        (now + self.quiet_for(w.owner, Some(next), ticks)).min(w.horizon).max(now + 1)
    }
    // How long nothing a press is asked against can change.
    fn quiet_for(&self, owner: usize, next: Option<P>, ticks: i32) -> i32 {
        let (real, game) = (self.clock.real, self.clock.game);
        if rules::STAMINA && !self.stamina.steady_above(STAMINA_TO_GLIDE, game) {
            return 1;
        }
        let due = self.timed.first().map_or(NEVER, |t| t.due - real);
        let frozen = self.clock.frozen_from(real);
        let due = if due <= 1 || frozen == 1 { due } else { due.min(self.turns_in(owner, next)) };
        if due <= 1 || frozen > 0 {
            return if frozen > 0 { due.min(frozen) } else { due };
        }
        let motion = self.clock.next_motion_after(real) - real;
        let cooldown = self.members[owner].next_charge_after(game) - game;
        due.min(self.clock.next_freeze_after(real) - real)
            .min(motion)
            .min(self.next_own_expiry - game)
            .min(self.next_stand - real)
            .min(cooldown)
            .min(ticks)
    }
    fn cut(&mut self, w: Box<Watch>, cut: Cut) {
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
            self.drop_shots(w.row, cut.at);
            if let Some(end) = self.timed.iter_mut().find(|t| t.row == Some(w.row) && t.is_end()) {
                end.due = at;
            }
            self.timed.sort_by_key(|t| t.due);
        }
        let m = &mut self.members[w.owner];
        m.ends_at = w.start + if swaps { w.press.field_frames } else { stop };
        let is_said = w.press.end_position != Position::Any;
        if is_said && cut.at <= INPUT_PRECISION && w.press.cast != Cast::Jump {
            m.set_stance(w.stood);
            m.moved_by = None;
        }
        if !swaps {
            m.set_stance(m.stance_at(self.clock.real));
            m.moved_by = None;
        }
        if waited > 0 {
            self.wait_cut = Some(Wait::real(waited, Reason::Before(w.next)));
        }
        if cut.breaks {
            self.placed.cuts();
            self.break_cut |= self.last_own == Some(w.row);
        }
    }
}
