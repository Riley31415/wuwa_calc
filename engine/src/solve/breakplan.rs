use std::collections::HashMap;
use std::sync::Mutex;

use super::fought::Fought;
use super::loadout::Pick;
use super::team::Build;
use crate::engine::mechanics::PlacedBreak;
use crate::engine::rules;

const MOST_HELD: usize = 12;
const LONGEST_HOLD: i32 = 60 * 20;

pub type Holds = Vec<usize>;
type Key = Vec<(u32, usize, usize, bool)>;
static PLANS: Mutex<Option<HashMap<Key, Holds>>> = Mutex::new(None);

pub fn is_planned(team: &[Build]) -> bool {
    rules::BREAK_PLAN && team.iter().any(|(of, pick)| pick.sequence < of.times_breaks_below)
}
// How long to hold each Tune Break off, where that gains the team anything: worked out on a plain build.
pub fn break_plan(team: &[Build], fought: &mut Fought) -> Holds {
    if !is_planned(team) {
        return Holds::new();
    }
    let key = team.iter().map(|(of, p)| (of.id, p.sequence, p.rotation, p.matrix)).collect::<Key>();
    let known = |plans: &Option<HashMap<_, _>>| plans.as_ref().and_then(|plans| plans.get(&key).cloned());
    if let Some(plan) = known(&PLANS.lock().unwrap()) {
        return plan;
    }
    let plan = search(&plain(team), fought);
    PLANS.lock().unwrap().get_or_insert_default().insert(key, plan.clone());
    plan
}

pub fn plain(team: &[Build]) -> Vec<Build> {
    let plain = |&(of, pick): &Build| {
        let set = of.sets.iter().position(|set| set.fits(team)).unwrap_or(0);
        let mainstat = of.fitting(set).next().unwrap_or(0);
        (of, Pick { weapon: 0, refinement: 0, set, mainstat, high_subs: false, ..pick })
    };
    team.iter().map(plain).collect()
}

// Greedy, a break at a time: longer holds and a second pass gained nothing.
fn search(team: &[Build], fought: &mut Fought) -> Holds {
    let mut holds = Holds::new();
    let Some(mut best) = fought.trial(team, &holds, None).filter(|t| t.placed.shifted) else { return holds };
    let mut k = 0;
    while let Some(&PlacedBreak { at: soonest, out_of, .. }) = best.placed.breaks.get(k) {
        let mut held = holds.clone();
        held.resize(k + 1, 0);
        let (mut presses, mut fork) = (out_of, best.fork(k));
        while presses <= MOST_HELD {
            held[k] = presses;
            presses += 1;
            let Some(tried) = fought.trial(team, &held, fork.as_ref()) else { continue };
            let Some(later) = tried.placed.breaks.get(k).filter(|b| b.at - soonest <= LONGEST_HOLD) else { break };
            presses = later.out_of;
            fork = tried.fork(k).or(fork);
            if tried.dps > best.dps {
                best = tried;
                holds.clone_from(&held);
            }
        }
        k += 1;
    }
    holds
}
