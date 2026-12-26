use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use super::breakplan::break_plan;
use super::loadout::Pick;
use super::play::Play;
use super::team::{Build, Choice, Fights, Scored, choices};

// All that decides how a team's fight goes, but for the gear it takes into it: a main echo by its place in memory.
type Timeline = Vec<(usize, usize, usize, bool)>;
fn timeline(team: &[Build]) -> Timeline {
    let echo = |&(of, pick): &Build| std::ptr::from_ref(of.sets[pick.set].mainslot).addr();
    team.iter().map(|build| (echo(build), build.1.sequence, build.1.rotation, build.1.matrix)).collect()
}

// Every fight one team was played in, each for as many builds as go the same way.
#[derive(Default)]
pub struct Fought {
    // By the build, its mainstats left out: each is rated on all of them.
    scored: HashMap<Vec<Pick>, Rc<Scored>>,
    plays: HashMap<Timeline, Vec<Play>>,
    // What the builds still to come wear.
    expected: HashMap<Timeline, HashSet<Vec<Choice>>>,
}
impl Fought {
    // Builds that may be asked for: a fight is played with all of them in mind.
    pub fn expect(&mut self, team: &[Build]) {
        self.expected.entry(timeline(team)).or_default().insert(choices(team));
    }
    pub fn score(&mut self, team: &[Build]) -> Result<Rc<Scored>, String> {
        let bare: Vec<Pick> = team.iter().map(|&(_, pick)| Pick { mainstat: 0, ..pick }).collect();
        if let Some(known) = self.scored.get(&bare) {
            return Ok(known.clone());
        }
        let (timeline, worn) = (timeline(team), choices(team));
        let expected = self.expected.entry(timeline.clone()).or_default();
        expected.insert(worn.clone());
        let plays = self.plays.entry(timeline).or_default();
        let (at, layers) = settle(plays, team, &worn, expected);
        expected.remove(&worn);
        let scored = Rc::new(plays[at].scored(team, &layers)?);
        self.scored.insert(bare, scored.clone());
        Ok(scored)
    }
}
// The play that holds for a build, and its layers there. What can't be worn beside one goes into the next.
fn settle(
    plays: &mut Vec<Play>,
    team: &[Build],
    worn: &[Choice],
    expected: &HashSet<Vec<Choice>>,
) -> (usize, Vec<usize>) {
    let mut core: Vec<Choice> = Vec::new();
    loop {
        let mut stuck = None;
        for (at, play) in plays.iter().enumerate().filter(|(_, play)| core.iter().all(|c| play.core.contains(c))) {
            let Some(layers) = play.layers_of(worn) else { continue };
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
                plays.push(Fights { holds: break_plan(team).as_deref(), ..Fights::default() }.play(team, &beside));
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
            out.extend(here);
        }
    }
    out
}
