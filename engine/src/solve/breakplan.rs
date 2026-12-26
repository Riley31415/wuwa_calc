use std::collections::HashMap;
use std::sync::Mutex;

use super::fought::Fought;
use super::loadout::Pick;
use super::team::Build;
use crate::engine::mechanics::Placed;

const MOST_HELD: usize = 12;
const LONGEST_HOLD: i32 = 60 * 20;

pub type Holds = Vec<usize>;
type Key = Vec<(u32, usize, usize, bool)>;
static PLANS: Mutex<Option<HashMap<Key, Option<Holds>>>> = Mutex::new(None);

pub fn is_planned(team: &[Build]) -> bool {
    team.iter().any(|(of, pick)| pick.sequence < of.times_breaks_below)
}
// How long to hold each Tune Break off, where that gains the team anything: worked out on a plain build.
pub fn break_plan(team: &[Build], fought: &mut Fought) -> Option<Holds> {
    if !is_planned(team) {
        return None;
    }
    let key = team.iter().map(|(of, p)| (of.id, p.sequence, p.rotation, p.matrix)).collect::<Key>();
    let known = |plans: &Option<HashMap<_, _>>| plans.as_ref().and_then(|plans| plans.get(&key).cloned());
    if let Some(plan) = known(&PLANS.lock().unwrap()) {
        return plan;
    }
    let plan = Some(search(&plain(team), fought)).filter(|holds| !holds.is_empty());
    PLANS.lock().unwrap().get_or_insert_default().insert(key, plan.clone());
    plan
}

pub fn plain(team: &[Build]) -> Vec<Build> {
    let plain = |&(of, pick): &Build| {
        let set = of.sets.iter().position(|set| set.fits(team)).unwrap_or(0);
        let mainstat = of.kit().mainstats.iter().position(|mains| of.sets[set].takes(mains)).unwrap_or(0);
        (of, Pick { weapon: 0, refinement: 0, set, mainstat, high_subs: false, ..pick })
    };
    team.iter().map(plain).collect()
}

struct Trial {
    dps: f64,
    placed: Placed,
}
fn trial(team: &[Build], holds: &Holds, fought: &mut Fought) -> Option<Trial> {
    let (scored, placed) = fought.score_holding(team, Some(holds.clone())).ok()?;
    let picks: Vec<Pick> = team.iter().map(|&(_, pick)| pick).collect();
    Some(Trial { dps: scored.dps_on(&picks), placed: placed? })
}
// Greedy, a break at a time: longer holds and a second pass gained nothing.
fn search(team: &[Build], fought: &mut Fought) -> Holds {
    let mut holds = Holds::new();
    let Some(mut best) = trial(team, &holds, fought).filter(|t| t.placed.shifted) else { return holds };
    let mut k = 0;
    while k < best.placed.at.len() {
        let mut held = holds.clone();
        held.resize(k + 1, 0);
        let soonest = best.placed.at[k];
        for presses in 1..=MOST_HELD {
            held[k] = presses;
            let Some(tried) = trial(team, &held, fought) else { continue };
            if tried.placed.at.get(k).is_none_or(|at| at - soonest > LONGEST_HOLD) {
                break;
            }
            if tried.dps > best.dps {
                best = tried;
                holds.clone_from(&held);
            }
        }
        k += 1;
    }
    holds
}
