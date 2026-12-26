use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use super::blow::Averages;
use super::breakplan::{Holds, break_plan, is_planned, plain};
use super::loadout::Pick;
use super::play::Play;
use super::team::{Build, Choice, Fights, Scored, averages, choices};
use crate::engine::mechanics::Placed;

// All that decides how a team's fight goes, but for what `Worn` says they have and when they Tune Break: each main echo
// by its place in memory, and each rotation by its number.
type Timeline = Vec<(usize, usize)>;
fn timeline(team: &[Build]) -> Timeline {
    let echo = |&(of, pick): &Build| std::ptr::from_ref(of.sets[pick.set].mainslot).addr();
    let rotation = |(of, pick): &Build| of.kit().written[pick.sequence][pick.rotation];
    team.iter().map(|build| (echo(build), rotation(build))).collect()
}

// Every fight one team was played in, each for as many builds as go the same way.
#[derive(Default)]
pub struct Fought {
    // By the build, its mainstats left out: each is rated on all of them.
    scored: HashMap<Vec<Pick>, Rc<Scored>>,
    plays: HashMap<(Timeline, Option<Holds>), Vec<Play>>,
    // What the builds still to come wear.
    expected: HashMap<Timeline, HashSet<Vec<Choice>>>,
    // Each member's.
    averages: Vec<Averages>,
}
impl Fought {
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
        let scored = Rc::new(self.score_holding(team, holds)?.0);
        self.expected.entry(timeline(team)).or_default().remove(&choices(team));
        self.scored.insert(bare, scored.clone());
        Ok(scored)
    }
    // With its Tune Breaks held off that long, and where they came.
    pub fn score_holding(&mut self, team: &[Build], holds: Option<Holds>) -> Result<(Scored, Option<Placed>), String> {
        let (timeline, worn) = (timeline(team), choices(team));
        let expected = self.expected.entry(timeline.clone()).or_default();
        let is_new = expected.insert(worn.clone());
        if self.averages.is_empty() {
            self.averages = averages(team);
        }
        let plays = self.plays.entry((timeline, holds.clone())).or_default();
        let (at, layers) = settle(plays, team, holds.as_deref(), &worn, expected);
        if is_new {
            expected.remove(&worn);
        }
        let play = &mut plays[at];
        Ok((play.scored(team, &layers, &mut self.averages)?, play.placed.clone()))
    }
}
// The play that holds for a build, and its layers there. What can't be worn beside one goes into the next.
fn settle(
    plays: &mut Vec<Play>,
    team: &[Build],
    holds: Option<&[usize]>,
    worn: &[Choice],
    expected: &HashSet<Vec<Choice>>,
) -> (usize, Vec<usize>) {
    let mut core: Vec<Choice> = Vec::new();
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
                let beside = differing(worn, &core, expected);
                plays.push(Fights { holds, ..Fights::default() }.play(team, &beside));
            }
        }
    }
}
// What the builds with that core wear, where they don't all wear the same.
fn differing(worn: &[Choice], core: &[Choice], expected: &HashSet<Vec<Choice>>) -> Vec<Choice> {
    let alike = || expected.iter().filter(|other| core.iter().all(|choice| other.contains(choice)));
    let mut out = Vec::new();
    for (slot, own) in worn.iter().enumerate() {
        let mut here: Vec<Choice> = alike().map(|other| other[slot]).collect();
        here.sort_unstable();
        here.dedup();
        if here.iter().any(|choice| choice != own) {
            out.extend(here.into_iter().filter(|(_, worn)| !worn.is_nothing()));
        }
    }
    out
}
