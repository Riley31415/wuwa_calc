use std::ops::Range;

use super::fight::{Fight, Handoff};
use super::rotation::{Chain, Chains, Rotation, Seat, slot};
use super::stats::*;
use super::steps::{Does, Found, Step};
use super::valid::View;

const MAX_TRIPS: usize = 1000;

pub struct Sections {
    // The game frame each opens on, then the one the fight ends on.
    pub starts: Vec<i32>,
    pub end: i32,
}
// The fight stopped: why is on it.
struct Halt;
type Going<T = ()> = Result<T, Halt>;

// Who plays which chain when: the presses before the first visit, the leader's swap-in, then Intros round the team.
// A double Intro's first visit goes ahead of its giver's own, the main one after.
struct Schedule<'a> {
    f: &'a mut Fight,
    rotations: &'a [&'static Rotation],
    sections: usize,
    starts: Vec<i32>,
    opens_at: i32,
    // The last visit of the section has been played: the next one opens another.
    closing: bool,
    closer: usize,
    // A closing visit inside somebody's wait for their main visit closes the section only as that wait ends.
    awaiting: usize,
    close_pending: Option<Option<i32>>,
    final_from: Option<usize>,
    fight_end: Option<usize>,
    visited: Vec<bool>,
    // First visit of a double Intro played, main one still owed; main one played this time round.
    doubled: Vec<bool>,
    mained: Vec<bool>,
    cycle_start: usize,
    swapped: bool,
    fresh: bool,
    handed_back: Option<usize>,
}

impl Fight {
    // Until every section has closed, each as its last member leaves the field.
    pub fn play_rotations(&mut self, rotations: &[&'static Rotation], sections: usize) -> Sections {
        for (m, r) in self.members.iter_mut().zip(rotations) {
            m.intros = r.intros();
        }
        let doubles = rotations.iter().any(|r| !r.doubles.is_empty());
        self.successors = doubles.then(|| self.successors.take().unwrap_or_default());
        let n = rotations.len();
        let mut s = Schedule {
            f: self,
            rotations,
            sections,
            starts: vec![0],
            opens_at: 0,
            closing: false,
            closer: n - 1,
            awaiting: 0,
            close_pending: None,
            final_from: None,
            fight_end: None,
            visited: vec![false; n],
            doubled: vec![false; n],
            mained: vec![false; n],
            cycle_start: 0,
            swapped: false,
            fresh: true,
            handed_back: None,
        };
        let end = s.play().map_or(0, |()| s.finish());
        Sections { starts: s.starts, end }
    }
}

impl Schedule<'_> {
    fn halt<T>(&mut self, why: impl FnOnce(&Fight) -> String) -> Going<T> {
        self.f.fail(why);
        Err(Halt)
    }
    fn going(&self) -> bool {
        self.f.section + usize::from(self.closing) < self.sections
    }
    fn first_mained(&self) -> bool {
        self.mained.iter().any(|&m| m)
    }

    fn play(&mut self) -> Going {
        self.open()?;
        let leader = self.rotations[0];
        let early = !leader.doubles.is_empty() && !leader.early_openers.is_empty();
        let opener = if early { self.early_opener(0)? } else { self.opener(0)? };
        self.run_chain(0, opener)?;
        if !leader.doubles.is_empty() {
            return self.play_led_by_double();
        }
        for _ in 0..MAX_TRIPS {
            if !self.going() {
                return Ok(());
            }
            self.visit(self.f.active)?;
        }
        self.halt(|_| "the rotations never close their sections".into())
    }
    // Every first visit in team order, then every main one.
    fn play_led_by_double(&mut self) -> Going {
        let n = self.rotations.len();
        self.closer = (0..n).rfind(|&i| !self.rotations[i].doubles.is_empty()).unwrap();
        let mut from = 1;
        while self.going() {
            for i in std::mem::take(&mut from)..n {
                if !self.going() {
                    break;
                }
                let chain = if self.rotations[i].doubles.is_empty() {
                    self.arrival(i)?
                } else if std::mem::take(&mut self.swapped) {
                    self.early_opener(i)?
                } else {
                    self.double(i)?.unwrap()
                };
                self.run_chain(i, chain)?;
            }
            for i in 0..n {
                if self.going() && !self.rotations[i].doubles.is_empty() {
                    let chain = self.arrival(i)?;
                    self.run_chain(i, chain)?;
                }
            }
        }
        Ok(())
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
            self.f.active = who;
            self.f.to_opener = k + 1 == starts.len();
            let stays = next == who;
            let steps = if stays { &steps[..steps.len() - 1] } else { steps };
            self.run(steps, (!stays).then_some(next))?;
            if !stays {
                self.swap_into(next)?;
            }
            self.f.active = next;
        }
        (self.f.in_start, self.f.to_opener) = (false, false);
        Ok(())
    }
    // Which of the fight's presses it played.
    fn run(&mut self, steps: &'static [Step], swap_to: Option<usize>) -> Going<Range<usize>> {
        let from = self.f.rows.len();
        let opens_fight = std::mem::take(&mut self.fresh) && !matches!(steps[0].does, Does::Intro);
        let steps = if opens_fight { self.rested(steps) } else { steps };
        self.f.swap_to = swap_to;
        self.f.play(steps);
        self.f.swap_to = None;
        if self.f.stop.is_some() { Err(Halt) } else { Ok(from..self.f.rows.len()) }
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
        let rested = View { after: None, position: Position::Grounded, opening: false };
        if !rest.iter().find_map(press).is_some_and(|p| f.valid(p, f.active, rested)) {
            return steps;
        }
        f.neutral = true;
        f.members[f.active].every_other += usize::from(steps[0].every_other);
        rest
    }
    fn swap_into(&mut self, who: usize) -> Going {
        let (at, ready) = (self.f.free_at(), self.f.members[who].swap_ready_at);
        if at < ready {
            return self.halt(|f| format!("{}: swapped back into at frame {at}, before {ready}", f.name(who)));
        }
        self.arrive(who, at)
    }
    fn arrive(&mut self, who: usize, at: i32) -> Going {
        let until = self.f.members[who].transform_until;
        if at < until {
            return self.halt(|f| format!("{}: comes in at frame {at}, while they transform to {until}", f.name(who)));
        }
        Ok(())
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
        let want = self.f.swap_in_now(who).map(|p| p.action.root());
        let opens = |c: &Chain| c.opens.is_some_and(|a| want.is_some_and(|w| std::ptr::eq(a, w)));
        self.choose(who, lists, opens, "the press they swap in on")
    }
    // Back while their last press plays on: a chain whose press can end it.
    fn over_last_press(&mut self, who: usize, lists: &[&'static Chains]) -> Going<&'static Chain> {
        let usual = self.f.swap_in_now(who).map(|p| p.action.root());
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
        let other = open.iter().find(|c| !swap_ins.iter().any(|p| is(c, p.action.root())));
        let chosen = other.or_else(|| open.iter().find(|c| usual.is_some_and(|root| is(c, root)))).or(open.first());
        let chosen = chosen.copied().or(if chains().count() == 1 { chains().next() } else { None });
        f.active = acting;
        match chosen {
            Some(chain) => Ok(chain),
            None => self.halt(|f| format!("{}: no chain opens on a press that can end their last", f.name(who))),
        }
    }
    fn opener(&mut self, who: usize) -> Going<&'static Chain> {
        const NONE: &Chains = &Chains::new();
        let r = self.rotations[who];
        let first = if self.visited[who] { NONE } else { &r.first_openers };
        self.opening_on(who, &[first, if r.openers.is_empty() { &r.first_openers } else { &r.openers }])
    }
    fn early_opener(&mut self, who: usize) -> Going<&'static Chain> {
        self.opening_on(who, &[&self.rotations[who].early_openers])
    }
    fn opening_intro(&mut self, who: usize, lists: &[&'static Chains]) -> Going<&'static Chain> {
        self.f.who = who;
        let intro = self.f.intro(who, self.f.view(who));
        let opens = |c: &Chain| c.intros.iter().any(|p| intro.is_some_and(|i| std::ptr::eq(i, *p)));
        self.choose(who, lists, opens, "the Intro they arrive on")
    }
    // The first visit of a double Intro, where they have one.
    fn double(&mut self, who: usize) -> Going<Option<&'static Chain>> {
        let r = self.rotations[who];
        if r.doubles.is_empty() {
            return Ok(None);
        }
        let lists: &[&Chains] = if self.visited[who] { &[&r.doubles] } else { &[&r.first_doubles, &r.doubles] };
        self.opening_intro(who, lists).map(Some)
    }
    fn arrival(&mut self, who: usize) -> Going<&'static Chain> {
        if std::mem::take(&mut self.swapped) {
            return self.opener(who);
        }
        let r = self.rotations[who];
        let mut lists: Vec<&'static Chains> = Vec::new();
        if !self.visited[who] {
            lists.push(&r.first_intros);
        }
        if slot(self.rotations, who) == Seat::Last {
            lists.push(&r.last_intros);
        }
        lists.push(&r.mains);
        self.opening_intro(who, &lists)
    }

    // The Outro this member wrote among those presses.
    fn outro_in(&self, rows: Range<usize>, who: usize) -> Option<usize> {
        rows.rev().find(|&r| {
            let row = &self.f.rows[r];
            row.who == who && row.press.casts(Cast::Outro) && !row.queued
        })
    }
    fn place(&mut self, rows: Range<usize>) {
        if std::mem::take(&mut self.closing) {
            self.f.section += 1;
            self.starts.push(self.opens_at);
        }
        let section = self.f.section;
        self.f.rows[rows].iter_mut().for_each(|row| row.section = section);
    }
    fn run_chain(&mut self, who: usize, chain: &'static Chain) -> Going {
        let n = self.rotations.len();
        self.f.active = who;
        if let Some(Handoff { from, real, game }) = self.f.handoff.take() {
            if let (Some(known), Some(from)) = (&mut self.f.successors, from) {
                known.retain(|(of, _)| !std::ptr::eq(*of, from));
                known.push((from, who));
            }
            if !chain.intros.is_empty() {
                self.arrive(who, real)?;
            }
            self.f.members[who].handoff_at = game;
        }
        self.f.hands_back = chain.early;
        self.visited[who] = true;
        if !chain.early {
            if !self.first_mained() {
                self.cycle_start = who;
            }
            self.mained[who] = true;
        }
        self.swapped = chain.swaps;
        let closes = who == self.closer && !chain.early && self.awaiting == 0;
        let last = closes && self.f.section + 1 >= self.sections;
        self.f.members[who].visit = Some(chain);
        let everybody = self.mained.iter().all(|&m| m);
        let mut to = (who + 1) % n;
        for _ in 0..n {
            if !self.mained[to] || to == self.cycle_start && everybody || to == who {
                break;
            }
            to = (to + 1) % n;
        }
        let rows = self.run(&chain.steps, Some(to))?;
        self.f.hands_back = false;
        // An Outro written as one or a swap can come to either.
        let swapped = |r: usize| {
            let row = &self.f.rows[r];
            row.who == who && row.press.plain_swap && !row.queued
        };
        self.swapped |= rows.clone().any(swapped);
        if last && !self.swapped {
            let known = self.f.successors.is_none() || self.f.successor(who).is_some();
            self.final_from = known.then_some(who);
        }
        if self.swapped {
            let real = self.f.free_at();
            let game = self.f.clock.game_of(real);
            self.swap_into(to)?;
            self.f.active = to;
            self.f.members[to].handoff_at = game;
            self.f.handoff = Some(Handoff { from: Some(chain), real, game });
        }
        let outro = self.outro_in(rows.clone(), who);
        self.place(rows);
        let handed = self.f.members[self.f.active].handoff_at;
        if closes && !self.swapped && !last && outro.is_some() {
            self.closing = true;
            self.opens_at = handed;
        } else if who == self.closer && !chain.early {
            if self.f.section + 1 >= self.sections && !last && !self.swapped {
                self.fight_end = self.fight_end.or(outro);
            }
            self.opens_at = self.f.clock.game_of(self.f.free_at());
            if self.awaiting > 0 {
                self.close_pending = Some(outro.map(|_| handed));
            } else {
                self.closing = true;
            }
        }
        Ok(())
    }
    fn close_if_pending(&mut self) {
        if self.awaiting > 0 {
            return;
        }
        if let Some(opens) = self.close_pending.take() {
            self.closing = true;
            self.opens_at = opens.unwrap_or(self.opens_at);
        }
    }

    // A first visit that ends on a swap back to whoever gave the Intro, who then plays on.
    fn swap_back(&mut self, who: usize, chain: &'static Chain, giver: usize) -> Going {
        self.doubled[who] = true;
        self.f.active = who;
        self.f.members[who].visit = Some(chain);
        self.f.hands_back = true;
        if let Some(handoff) = self.f.handoff {
            self.arrive(who, handoff.real)?;
        }
        let rows = self.run(&chain.steps, Some(giver))?;
        self.place(rows);
        self.f.hands_back = false;
        self.swap_into(giver)?;
        self.f.active = giver;
        let opener = self.opener(giver)?;
        self.run_chain(giver, opener)
    }
    fn visit(&mut self, who: usize) -> Going {
        let n = self.rotations.len();
        let from = self.handed_back.take();
        let next = (who + 1) % n;
        if self.mained[who] {
            if who != self.cycle_start || !self.mained.iter().all(|&m| m) {
                self.f.active = next;
                return Ok(());
            }
            self.mained.fill(false);
        }
        let mut giver = from.unwrap_or((who + n - 1) % n);
        let owes = |i: usize| {
            let leaves = |c: &&'static Chain| !c.swaps;
            !self.mained[i] && !self.doubled[i] && self.rotations[i].doubles.first().is_some_and(leaves)
        };
        let paired = self.first_mained() && owes(who) && owes(next);
        // A first visit that ends on an Outro waits for the round's opening visit; one that swaps may go before it.
        let ahead = if !self.mained[next] && !paired { self.double(next)? } else { None };
        if let Some(chain) = ahead.filter(|c| (self.first_mained() || c.swaps) && !self.doubled[next]) {
            if chain.swaps {
                return self.swap_back(next, chain, who);
            }
            self.doubled[next] = true;
            self.run_chain(next, chain)?;
            giver = next;
        }
        if let Some(chain) = self.double(who)?.filter(|c| c.swaps && !self.doubled[who] && !self.mained[who]) {
            self.swap_back(who, chain, giver)?;
        }
        let own = if self.first_mained() { self.double(who)? } else { None };
        let mut waited = false;
        if let Some(chain) = own.filter(|c| !c.swaps && !self.doubled[who]) {
            self.doubled[who] = true;
            self.run_chain(who, chain)?;
            self.handed_back = Some(who);
            self.f.active = if paired || self.mained[giver] && giver != next { next } else { giver };
            self.mained[who] = false;
            self.awaiting += 1;
            waited = true;
            while self.f.active != who && !self.mained[who] && self.going() {
                self.visit(self.f.active)?;
            }
            self.awaiting -= 1;
            if self.mained[who] {
                self.close_if_pending();
                return Ok(());
            }
        }
        self.doubled[who] = false;
        let chain = self.arrival(who)?;
        self.run_chain(who, chain)?;
        if waited {
            self.close_if_pending();
        }
        Ok(())
    }

    // Lands what is still on its way as the last member leaves; the fight's last game frame.
    fn finish(&mut self) -> i32 {
        let section = self.f.section;
        let from = self.f.rows.iter().position(|row| row.section == section).unwrap_or(0);
        let all = from..self.f.rows.len();
        let outro = self.fight_end.or_else(|| self.outro_in(all, self.final_from?));
        let played = self.f.rows.len();
        let cutoff = outro.map_or_else(|| self.f.free_at(), |r| self.f.rows[r].at);
        let end = self.f.clock.game_of(cutoff);
        self.f.past_end = outro.map_or(played, |r| r + 1)..played;
        self.f.drain(cutoff);
        end
    }
}

impl Fight {
    // Who comes in after this member's visit, as the last fight had it.
    pub(super) fn successor(&mut self, who: usize) -> Option<usize> {
        let visit = self.members[who].visit?;
        let next = self.successors.as_ref()?.iter().find(|(of, _)| std::ptr::eq(*of, visit)).map(|(_, next)| *next);
        self.successor_missed |= next.is_none();
        next
    }
    // The press a swap in would open on, or none where they are still on the field.
    pub(super) fn swap_in_now(&self, who: usize) -> Option<super::action::P> {
        self.swap_in(who, self.stand_left().or(Position::Grounded))
    }
    // How whoever acted last stands, for who comes in.
    pub(super) fn stand_left(&self) -> Position {
        self.last_actor.filter(|_| !self.in_start).map_or(Position::Any, |from| self.members[from].position)
    }
}
