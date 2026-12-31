use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use super::blow::Averages;
use super::breakplan::{Holds, break_plan, is_planned, plain};
use super::loadout::Pick;
use super::play::Play;
use super::print::ByParts;
use super::team::{Build, Choice, Fights, Scored, averages, choices};
use crate::engine::fight::Fight;
use crate::engine::mechanics::Placed;

// All that decides how a team's fight goes, but for what `Worn` says they have and when they Tune Break: each main echo
// by its place in memory, and each rotation by its number.
type Timeline = Vec<(usize, usize)>;
fn timeline(team: &[Build]) -> Timeline {
    let echo = |&(of, pick): &Build| std::ptr::from_ref(of.sets[pick.set].mainslot).addr();
    let rotation = |(of, pick): &Build| of.kit().written[pick.sequence][pick.rotation];
    team.iter().map(|build| (echo(build), rotation(build))).collect()
}

pub struct Fork {
    fight: Rc<Fight>,
    beside: Vec<Choice>,
}
pub struct Trial {
    pub dps: f64,
    pub placed: Placed,
    beside: Vec<Choice>,
}
impl Trial {
    pub fn fork(&self, nth_break: usize) -> Option<Fork> {
        let fight = self.placed.breaks.get(nth_break)?.fork.clone()?;
        Some(Fork { fight, beside: self.beside.clone() })
    }
}

// Every fight one team was played in, each for as many builds as go the same way.
#[derive(Default)]
pub struct Fought {
    // By the build, its mainstats left out: each is rated on all of them.
    scored: HashMap<Vec<Pick>, Rc<Scored>, ByParts>,
    plays: HashMap<(Timeline, Holds), Vec<Play>, ByParts>,
    // What the builds still to come wear.
    expected: HashMap<Timeline, HashSet<Vec<Choice>, ByParts>, ByParts>,
    steering: HashSet<Choice, ByParts>,
    // Each member's.
    averages: Vec<Averages>,
    last_fight: Fight,
}
impl Fought {
    pub fn played_fights(&self) -> usize {
        self.plays.values().map(Vec::len).sum()
    }
    // Builds that may be asked for: a fight is played with all of them in mind.
    pub fn expect(&mut self, team: &[Build]) {
        self.expected.entry(timeline(team)).or_default().insert(choices(team));
        if is_planned(team) {
            let plain = plain(team);
            self.expected.entry(timeline(&plain)).or_default().insert(choices(&plain));
        }
    }
    pub fn score(&mut self, team: &[Build]) -> Result<Rc<Scored>, String> {
        let bare: Vec<Pick> = team.iter().map(|&(_, pick)| Pick { mainstat: 0, ..pick }).collect();
        if let Some(known) = self.scored.get(&bare) {
            return Ok(known.clone());
        }
        let holds = break_plan(team, self);
        let scored = Rc::new(self.played(team, Fights { holds: &holds, ..Fights::default() }, None)?.0);
        self.expected.entry(timeline(team)).or_default().remove(&choices(team));
        self.scored.insert(bare, scored.clone());
        Ok(scored)
    }
    // Gone on with `from` a trial whose breaks were held off as long, but for the last.
    pub fn trial(&mut self, team: &[Build], holds: &[usize], from: Option<&Fork>) -> Option<Trial> {
        let fights = Fights { holds, keeps_forks: true, ..Fights::default() };
        let (scored, play) = self.played(team, fights, from).ok()?;
        let picks: Vec<Pick> = team.iter().map(|&(_, pick)| pick).collect();
        let trial = Trial { dps: scored.dps_on(&picks), placed: play.placed.clone(), beside: play.beside.clone() };
        play.placed.forget_forks();
        Some(trial)
    }
    fn played(&mut self, team: &[Build], fights: Fights, from: Option<&Fork>) -> Result<(Scored, &mut Play), String> {
        let (timeline, worn) = (timeline(team), choices(team));
        let expected = self.expected.entry(timeline.clone()).or_default();
        let is_new = expected.insert(worn.clone());
        if self.averages.is_empty() {
            self.averages = averages(team);
        }
        let plays = self.plays.entry((timeline, fights.holds.to_vec())).or_default();
        let (at, layers) = settle(plays, team, fights, &worn, expected, &mut self.steering, from, &mut self.last_fight);
        if is_new {
            expected.remove(&worn);
        }
        let play = &mut plays[at];
        Ok((play.scored(team, &layers, &mut self.averages)?, play))
    }
}
// The play that holds for a build, and its layers there. What can't be worn beside one goes into the next.
fn settle(
    plays: &mut Vec<Play>,
    team: &[Build],
    fights: Fights,
    worn: &[Choice],
    expected: &HashSet<Vec<Choice>, ByParts>,
    steering: &mut HashSet<Choice, ByParts>,
    mut from: Option<&Fork>,
    last: &mut Fight,
) -> (usize, Vec<usize>) {
    let mut core: Vec<Choice> = worn.iter().filter(|choice| steering.contains(choice)).copied().collect();
    loop {
        let mut stuck = None;
        for (at, play) in plays.iter().enumerate().filter(|(_, play)| core.iter().all(|c| play.core.contains(c))) {
            let Some(layers) = play.layers_of(worn).filter(|layers| play.agrees(layers)) else { continue };
            let own = play.stuck(&layers);
            if own.is_empty() {
                return (at, layers);
            }
            stuck = stuck.or(Some(own));
        }
        match stuck {
            Some(own) => core.extend(own),
            None => {
                let play = match from.take() {
                    Some(fork) => fights.go_on(team, &fork.beside, &fork.fight),
                    None => fights.play(team, &differing(worn, &core, expected, steering), last),
                };
                steering.extend(play.steering());
                plays.push(play);
            }
        }
    }
}
// What the builds with that core and nothing else that steers wear, where they don't all wear the same.
fn differing(
    worn: &[Choice],
    core: &[Choice],
    expected: &HashSet<Vec<Choice>, ByParts>,
    steering: &HashSet<Choice, ByParts>,
) -> Vec<Choice> {
    let steers_alike = |other: &&Vec<Choice>| {
        core.iter().all(|choice| other.contains(choice))
            && other.iter().all(|choice| core.contains(choice) || !steering.contains(choice))
    };
    let alike: Vec<&Vec<Choice>> = expected.iter().filter(steers_alike).collect();
    let mut out = Vec::new();
    for (slot, own) in worn.iter().enumerate() {
        let mut here: Vec<Choice> = alike.iter().map(|other| other[slot]).collect();
        here.sort_unstable();
        here.dedup();
        if here.iter().any(|choice| choice != own) {
            out.extend(here.into_iter().filter(|(_, worn)| !worn.is_nothing()));
        }
    }
    out
}
