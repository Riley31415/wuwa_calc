use super::action::P;
use super::fight::Fight;
use super::height::{NOWHERE, STANDING, Stance};
use super::rotation::{Chain, Chains, Does, Found, Rotation, Seat, Step, slot};
use super::rules;
use super::stats::*;
use super::valid::View;

pub struct Sections {
    // The game frame each opens on, then the one the fight ends on.
    pub starts: Vec<i32>,
    pub end: i32,
}
impl Fight {
    // An Outro's hits belong past its handoff; any other on the frame a section closes stays in it.
    pub fn counts(&self, hit: &Landed, end: i32) -> bool {
        hit.at < end || hit.at == end && self.rows[hit.row].press.cast != Cast::Outro
    }
}
// The fight stopped: why is on it.
struct Halt;
type Going<T = ()> = Result<T, Halt>;

// Who comes in: for the first visit of a double Intro or their main one, and whether a section closes as they leave.
#[derive(Clone, Copy)]
struct Turn {
    who: usize,
    early: bool,
    closes: bool,
}
// The visits every round of a fight goes by.
fn round(rotations: &[&'static Rotation]) -> Vec<Turn> {
    let n = rotations.len();
    let main = |who| Turn { who, early: false, closes: false };
    let double = |who: usize| rotations[who].doubles.first();
    let mut round: Vec<Turn> = (0..n).map(main).collect();
    // A leader's makes every first visit go ahead of every main one.
    if double(0).is_some() {
        round.iter_mut().for_each(|turn| turn.early = double(turn.who).is_some());
        round.extend((0..n).filter(|&who| double(who).is_some()).map(main));
    }
    round.last_mut().unwrap().closes = true;
    for who in (1..n).filter(|_| double(0).is_none()) {
        let Some(chain) = double(who) else { continue };
        // Ahead of the visit it was handed over by, but never of the leader's where it ends on an Outro.
        let giver = round.iter().position(|turn| turn.who == who - 1 && !turn.early).unwrap();
        round.insert(if chain.swaps { giver } else { giver.max(1) }, Turn { early: true, ..main(who) });
    }
    // Nobody hands over to themselves.
    if let Some(k) = (2..round.len()).find(|&k| round[k].who == round[k - 1].who) {
        round.swap(k, (k + 1) % n.max(k + 2));
    }
    round
}

#[derive(Clone, Default)]
pub struct Course {
    turn: usize,
    visited: Vec<bool>,
    // Whoever is next comes in by a swap, not on an Outro.
    swapped: bool,
    entered_at_row: usize,
    starts: Vec<i32>,
}
struct Schedule<'a> {
    f: &'a mut Fight,
    rotations: &'a [&'static Rotation],
    round: Vec<Turn>,
}

impl Fight {
    // Until every section has closed, each as its last member leaves the field.
    pub fn play_rotations(&mut self, rotations: &[&'static Rotation], sections: usize) -> Sections {
        for (m, r) in self.members.iter_mut().zip(rotations) {
            m.intros = r.intros();
        }
        self.course =
            Course { visited: vec![false; rotations.len()], swapped: true, starts: vec![0], ..Course::default() };
        let end = Schedule::new(self, rotations).play(sections);
        self.closed(end)
    }
    pub fn go_on(&mut self, rotations: &[&'static Rotation], sections: usize) -> Sections {
        let end = Schedule::new(self, rotations).go_on(sections);
        self.closed(end)
    }
    fn closed(&mut self, end: Going<i32>) -> Sections {
        // Where that stopped the fight, why is on it.
        Sections { starts: std::mem::take(&mut self.course.starts), end: end.unwrap_or(0) }
    }
}

impl<'a> Schedule<'a> {
    fn new(f: &'a mut Fight, rotations: &'a [&'static Rotation]) -> Schedule<'a> {
        Schedule { f, rotations, round: round(rotations) }
    }
    fn halt<T>(&mut self, why: impl FnOnce(&Fight) -> String) -> Going<T> {
        self.f.fail(why);
        Err(Halt)
    }

    fn play(&mut self, sections: usize) -> Going<i32> {
        self.open()?;
        self.enter()?;
        self.go_on(sections)
    }
    fn go_on(&mut self, sections: usize) -> Going<i32> {
        loop {
            self.play_steps()?;
            let outro = self.leave()?;
            if self.turn(0).closes {
                if self.f.course.starts.len() == sections {
                    return Ok(self.finish(outro));
                }
                self.f.section += 1;
                let start = self.f.clock.game_of(self.f.free_at());
                self.f.course.starts.push(start);
            }
            self.f.course.turn += 1;
            self.enter()?;
        }
    }
    fn turn(&self, ahead: usize) -> Turn {
        let at = self.f.course.turn + ahead;
        let opening = usize::from(self.round[0].who != 0);
        if at < opening {
            return Turn { who: 0, early: false, closes: false };
        }
        self.round[(at - opening) % self.round.len()]
    }
    fn play_steps(&mut self) -> Going {
        self.f.play_steps();
        if self.f.stop.is_some() { Err(Halt) } else { Ok(()) }
    }
    // The presses before the first visit, each member's up to their swap.
    fn open(&mut self) -> Going {
        let start = |i: usize| {
            let r = self.rotations[i];
            let last = if slot(self.rotations, i) == Seat::Last { r.start_last.as_deref() } else { None };
            last.or(r.start.as_deref())
        };
        let starts: Vec<(usize, &'static [Step])> =
            (0..self.rotations.len()).filter_map(|i| Some((i, start(i)?))).collect();
        self.f.in_start = true;
        for (k, &(who, steps)) in starts.iter().enumerate() {
            let next = starts.get(k + 1).map_or(0, |s| s.0);
            let stays = next == who;
            self.take_steps(who, if stays { &steps[..steps.len() - 1] } else { steps }, next);
            self.play_steps()?;
            if !stays {
                self.swap_into(next)?;
            }
        }
        self.f.in_start = false;
        Ok(())
    }
    fn enter(&mut self) -> Going {
        let (turn, next) = (self.turn(0), self.turn(1).who);
        let who = turn.who;
        let chain = self.chain(turn)?;
        if !chain.intros.is_empty() {
            self.arrive(who)?;
        }
        self.f.members[who].visit = Some(chain);
        self.f.course.entered_at_row = self.f.rows.len();
        self.f.next_chains = self.lists(self.turn(1), false);
        self.take_steps(who, &chain.steps, next);
        Ok(())
    }
    // The Outro a visit ends on, where it ends on one.
    fn leave(&mut self) -> Going<Option<usize>> {
        let (who, next, f) = (self.turn(0).who, self.turn(1).who, &*self.f);
        let ends = |on: fn(P) -> bool| {
            let mut rows = f.course.entered_at_row..f.rows.len();
            rows.rfind(|&row| f.rows[row].who == who && !f.rows[row].queued && on(f.rows[row].press))
        };
        // An Outro written as one or a swap can come to either.
        let (swap, outro) = (ends(|p| p.plain_swap), ends(|p| p.casts(Cast::Outro)));
        let swapped = f.members[who].visit.is_some_and(|chain| chain.swaps) || swap.is_some();
        self.f.course.swapped = swapped;
        if swapped {
            self.swap_into(next)?;
            return Ok(None);
        }
        Ok(outro)
    }
    fn take_steps(&mut self, who: usize, steps: &'static [Step], next: usize) {
        (self.f.active, self.f.next) = (who, next);
        let opens_fight = self.f.rows.is_empty() && !matches!(steps[0].does, Does::Intro);
        let steps = if opens_fight { self.rested(steps) } else { steps };
        self.f.steps.play(steps);
    }
    // A fight starts from rest: a first press written only to lead into the next is left out where that one can open.
    fn rested(&mut self, steps: &'static [Step]) -> &'static [Step] {
        let f = &mut *self.f;
        f.who = f.active;
        let press = |s: &Step| if let Found::Press(p) = f.find(s, f.view(f.active)) { Some(p) } else { None };
        if steps[0].no_skip || press(&steps[0]).is_none() {
            return steps;
        }
        let rides = steps.get(1).is_some_and(|s| s.rides.is_some());
        let rest = &steps[if rides { 2 } else { 1 }..];
        let rested = View { position: Position::Grounded, ..View::default() };
        if !rest.iter().find_map(press).is_some_and(|p| f.valid(p, f.active, rested)) {
            return steps;
        }
        f.neutral = true;
        f.members[f.active].every_other += usize::from(steps[0].every_other);
        rest
    }
    fn swap_into(&mut self, who: usize) -> Going {
        let (at, ready) = (self.f.free_at(), self.f.members[who].swap_ready_at);
        if rules::SWAP_COOLDOWN && at < ready {
            return self.halt(|f| format!("{}: swapped back into at frame {at}, before {ready}", f.name(who)));
        }
        self.f.active = who;
        self.arrive(who)
    }
    fn arrive(&mut self, who: usize) -> Going {
        let (at, until) = (self.f.free_at(), self.f.members[who].transform_until);
        if at < until {
            return self.halt(|f| format!("{}: comes in at frame {at}, while they transform to {until}", f.name(who)));
        }
        Ok(())
    }

    // Where the chain of a visit is looked for, the first of them first.
    fn lists(&self, Turn { who, early, .. }: Turn, swapped: bool) -> [Option<&'static Chains>; 3] {
        let r = self.rotations[who];
        let first = |list| (!self.f.course.visited[who]).then_some(list);
        let last = |list| (slot(self.rotations, who) == Seat::Last).then_some(list);
        let openers = if r.openers.is_empty() { &r.first_openers } else { &r.openers };
        match (swapped, early) {
            (true, true) if !r.early_openers.is_empty() => [Some(&r.early_openers), None, None],
            (true, _) => [first(&r.first_openers), Some(openers), None],
            (_, true) => [first(&r.first_doubles), Some(&r.doubles), None],
            _ => [first(&r.first_intros), last(&r.last_intros), Some(&r.mains)],
        }
    }
    fn chain(&mut self, turn: Turn) -> Going<&'static Chain> {
        let who = turn.who;
        let of: Vec<&'static Chains> = self.lists(turn, self.f.course.swapped).into_iter().flatten().collect();
        self.f.course.visited[who] = true;
        if self.f.course.swapped { self.opening_on(who, &of) } else { self.opening_intro(who, &of) }
    }
    // The first of them that opens there, or the only one they could play.
    fn choose(
        &mut self,
        who: usize,
        lists: &[&'static Chains],
        opens: impl Fn(&Chain) -> bool,
        on: &str,
    ) -> Going<&'static Chain> {
        let fitting = lists.iter().find_map(|list| list.iter().find(|c| opens(c)));
        let only = || lists.iter().find(|l| !l.is_empty()).filter(|l| l.len() == 1).map(|l| &l[0]);
        match fitting.or_else(only) {
            Some(chain) => Ok(chain),
            None => self.halt(|f| format!("{}: no chain opens on {on}", f.name(who))),
        }
    }
    // What a chain opening after a swap would start on, where the resonator isn't still on the field.
    fn opening_on(&mut self, who: usize, lists: &[&'static Chains]) -> Going<&'static Chain> {
        if self.f.members[who].stands_at(self.f.free_at()) {
            return self.over_last_press(who, lists);
        }
        let want = self.f.swap_in_now(who).map(|p| p.root);
        let opens = |c: &Chain| c.opens.is_some_and(|a| want.is_some_and(|w| std::ptr::eq(a, w)));
        self.choose(who, lists, opens, "the press they swap in on")
    }
    // Back while their last press plays on: a chain whose press can end it.
    fn over_last_press(&mut self, who: usize, lists: &[&'static Chains]) -> Going<&'static Chain> {
        let usual = self.f.swap_in_now(who).map(|p| p.root);
        let chains = || lists.iter().flat_map(|list| list.iter().copied());
        let f = &mut *self.f;
        let acting = std::mem::replace(&mut f.active, who);
        f.who = who;
        let open = |c: &&'static Chain| {
            let found = f.find(&c.steps[0], f.view(who));
            matches!(found, Found::Press(p) if f.valid(p, who, f.view(who)))
        };
        let open: Vec<&'static Chain> = chains().filter(open).collect();
        let swap_ins = f.members[who].moves.on(Input::SwapIn);
        let is = |c: &&&'static Chain, root| c.opens.is_some_and(|a| std::ptr::eq(a, root));
        let other = open.iter().find(|c| !swap_ins.iter().any(|p| is(c, p.root)));
        let chosen = other.or_else(|| open.iter().find(|c| usual.is_some_and(|root| is(c, root)))).or(open.first());
        let chosen = chosen.copied().or(if chains().count() == 1 { chains().next() } else { None });
        f.active = acting;
        match chosen {
            Some(chain) => Ok(chain),
            None => self.halt(|f| format!("{}: no chain opens on a press that can end their last", f.name(who))),
        }
    }
    fn opening_intro(&mut self, who: usize, lists: &[&'static Chains]) -> Going<&'static Chain> {
        self.f.who = who;
        let intro = self.f.intro(who, self.f.view(who));
        let opens = |c: &Chain| c.intros.iter().any(|p| intro.is_some_and(|i| std::ptr::eq(i, *p)));
        self.choose(who, lists, opens, "the Intro they arrive on")
    }

    // Lands what is still on its way as the last member leaves; the fight's last game frame.
    fn finish(&mut self, outro: Option<usize>) -> i32 {
        let played = self.f.rows.len();
        let cutoff = outro.map_or_else(|| self.f.free_at(), |r| self.f.rows[r].at);
        let end = self.f.clock.game_of(cutoff);
        self.f.past_end = outro.map_or(played, |r| r + 1)..played;
        self.f.drain(cutoff);
        end
    }
}

impl Fight {
    // The press a swap in would open on, or none where they are still on the field.
    pub(super) fn swap_in_now(&self, who: usize) -> Option<P> {
        self.swap_in(who, self.arrival(who).position.or(Position::Grounded))
    }
    // How someone stands as they come in: as whoever left does, or as they are placed beside one whose skill plays on.
    pub(super) fn arrival(&self, who: usize) -> Stance {
        let at = self.free_at();
        let Some(from) = self.last_actor.filter(|_| !self.in_start) else { return NOWHERE };
        let left = &self.members[from];
        let press = left.playing.map(|row| self.rows[row].press);
        let plays_on = !press.is_some_and(|p| p.cast == Cast::Jump) && (left.fades || left.ends_at > at);
        if plays_on && press.is_some_and(|p| p.grounds_arriver) {
            return STANDING;
        }
        let (stance, builds) = (left.stance_at(at), [from, who].map(|m| self.members[m].resonator.build()));
        if plays_on { stance.beside(builds[0], builds[1]) } else { stance.handed(builds[0], builds[1]) }
    }
}
