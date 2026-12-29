use std::rc::Rc;

use super::cost::Cost;
use super::filters::{Axis, Compared, Filters};
use super::fought::Fought;
use super::loadout::{Loadout, Pick, total};
use super::team::{Build, Run, Scored};
use crate::echoes::mainstats::Main;
use crate::engine::rotation::{Rotation, playable};
use crate::engine::stats::{Rarity, Stat};

#[derive(Clone, Copy)]
pub struct Member {
    pub of: &'static Loadout,
    pub main_dps: bool,
}
impl PartialEq for Member {
    fn eq(&self, other: &Member) -> bool {
        std::ptr::eq(self.of, other.of) && self.main_dps == other.main_dps
    }
}
pub type Team = [Member];
pub type Picks = Vec<Pick>;

// Why a team can't be played, and on what.
pub struct Failed {
    pub why: String,
    pub on: Option<Picks>,
}
type Tried<T> = Result<T, Failed>;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Short {
    Energy,
    CritRate,
}

// What a build always has of the stats it is held to, but for its main stats and substats.
pub struct Bare {
    er: f64,
    crit_rate: f64,
}
impl Bare {
    pub fn new(of: &'static Loadout, pick: Pick) -> Bare {
        let bare = |stat| pick.bare(of, stat, |_| true);
        Bare { er: bare(Stat::ER), crit_rate: if of.min_crit_rate > 0.0 { bare(Stat::CritRate) } else { 0.0 } }
    }
    fn short(&self, of: &'static Loadout, pick: Pick, need: f64) -> Option<Short> {
        let (spread, rolls) = (pick.spread(of), pick.er_rolls_past(of, self.er, need));
        if rolls > spread.most() {
            return Some(Short::Energy);
        }
        let crit = || self.crit_rate + total(pick.echoes(of, spread.tier(rolls)), Stat::CritRate);
        (of.min_crit_rate > 0.0 && crit() < of.min_crit_rate).then_some(Short::CritRate)
    }
    // Which mainstats a member may take, and whether each leaves them short of nothing: those that give up a 3-cost to ER
    // only as far as the others fall short.
    pub fn offered(&self, of: &'static Loadout, pick: Pick, need: f64) -> Vec<(usize, bool)> {
        let kit = of.kit();
        let ers = |m: usize| kit.mainstats[m].iter().filter(|&&main| main == Main::ER3).count();
        let fitting = &kit.sets[pick.set].fitting_mainstats;
        let short = |mainstat: usize| self.short(of, Pick { mainstat, ..pick }, need);
        let falls_short = |&n: &usize| {
            let first = fitting.iter().find(|&&m| ers(m) == n);
            first.is_some_and(|&m| short(m) == Some(Short::Energy))
        };
        let allowed = if kit.fallbacks < kit.mainstats.len() { (0..2).take_while(falls_short).count() } else { 0 };
        let offered = fitting.iter().copied().filter(|&m| m < kit.fallbacks || ers(m) <= allowed);
        offered.map(|m| (m, short(m).is_none())).collect()
    }
    // The best of those that leave them short of nothing, or else the best there is.
    pub fn best(offered: &[(usize, bool)], dealt: impl Fn(usize) -> f64) -> Option<(usize, bool)> {
        let of = |fills: bool| {
            let own = offered.iter().copied().filter(move |on| on.1 || !fills);
            own.reduce(|best, on| if dealt(on.0) > dealt(best.0) { on } else { best })
        };
        of(true).or_else(|| of(false))
    }
}

// How far a rotation may trail on the first one's best builds and still be searched. Not exact: its own best build
// can be worth far more than the first one's (25% seen), so any share under 1.0 can drop the rotation that wins.
const ROTATION_MARGIN: f64 = 0.18;
// On a rotation after the first, gear predicted to trail the best so far by more than this share is not played.
// Not exact: a prediction can be wrong by any amount, so any share under 1.0 can pick a worse build. 1.0 skips nothing.
const SKIP_GEAR_PREDICTED_BEHIND_BY: f64 = 0.2;

// Everything one team was found to do.
pub struct Search<'a> {
    pub team: &'a Team,
    pub cost: &'static Cost,
    // What each member is compared by.
    pub compared: Vec<Compared>,
    pub fights: Fought,
}
struct Found {
    picks: Picks,
    dps: f64,
    fills: bool,
}
impl Found {
    fn beats(&self, other: Option<&Found>) -> bool {
        other.is_none_or(|o| self.fills && !o.fills || self.fills == o.fills && self.dps > o.dps)
    }
}

pub fn product<T: Clone>(lists: &[Vec<T>]) -> Vec<Vec<T>> {
    lists.iter().fold(vec![vec![]], |all, list| {
        all.iter().flat_map(|head| list.iter().map(|item| [&head[..], std::slice::from_ref(item)].concat())).collect()
    })
}
pub fn with_rotations(picks: &[Pick], rotations: &[usize]) -> Picks {
    picks.iter().zip(rotations).map(|(&p, &rotation)| Pick { rotation, ..p }).collect()
}
// On the first mainstats its set can go with, where its own can't.
pub fn fitted(of: &'static Loadout, pick: Pick) -> Pick {
    let fits = of.fitting(pick.set).any(|on| on == pick.mainstat);
    if fits { pick } else { Pick { mainstat: of.fitting(pick.set).next().unwrap_or(0), ..pick } }
}

impl Search<'_> {
    pub fn new<'a>(team: &'a Team, filters: &Filters) -> Search<'a> {
        Search::after(team, filters, Fought::default())
    }
    // With what the team was already found to do.
    pub fn after<'a>(team: &'a Team, filters: &Filters, fights: Fought) -> Search<'a> {
        let compared = team.iter().map(|m| filters.of(m.of)).collect();
        Search { team, cost: filters.cost, compared, fights }
    }
    pub fn builds(&self, picks: &[Pick]) -> Vec<Build> {
        self.team.iter().zip(picks).map(|(m, &pick)| (m.of, pick)).collect()
    }
    pub fn sets(&self, who: usize) -> Vec<usize> {
        let (of, team) = (self.team[who].of, self.builds(&vec![Pick::default(); self.team.len()]));
        (0..of.sets.len()).filter(|&set| of.sets[set].fits(&team)).collect()
    }

    pub fn fought(&mut self, picks: &[Pick]) -> Tried<Rc<Scored>> {
        let team = self.builds(picks);
        self.fights.score(&team).map_err(|why| Failed { why, on: Some(picks.to_vec()) })
    }
    pub fn expect(&mut self, picks: &[Pick]) {
        let team = self.builds(picks);
        self.fights.expect(&team);
    }
    fn expect_trials(&mut self, trials: &[Picks]) {
        for rotations in self.rotations(&trials[0]) {
            trials.iter().for_each(|trial| self.expect(&with_rotations(trial, &rotations)));
        }
    }
    // Every build the search for the best one may ask for.
    pub fn expect_best(&mut self) {
        self.trials().iter().for_each(|trials| self.expect_trials(trials));
    }
    // A build as it is.
    pub fn played(&mut self, picks: &[Pick]) -> Result<Run, String> {
        self.fought(picks).map(|run| run.on(picks)).map_err(|failed| failed.why)
    }

    // What a build leaves its member short of, whatever its substats.
    pub fn short(&self, who: usize, pick: Pick, need: f64) -> Option<Short> {
        let of = self.team[who].of;
        Bare::new(of, pick).short(of, pick, need)
    }
    // The mainstats a member may take, the best for the team first: ER that lands a Liberation can pay off on others.
    pub fn ranked(&self, who: usize, pick: Pick, fought: &Scored) -> Vec<usize> {
        let of = self.team[who].of;
        let mut ranked: Vec<usize> = Bare::new(of, pick)
            .offered(of, pick, fought.needs[who])
            .into_iter()
            .map(|(mainstat, _)| mainstat)
            .collect();
        ranked.sort_by(|&a, &b| fought.dealt(who, b).total_cmp(&fought.dealt(who, a)));
        ranked
    }
    // On the best mainstats that fill their Energy: nothing in a fight stops a Liberation on an empty bar.
    pub fn settled(&mut self, picks: &[Pick], who: &[usize]) -> Tried<Picks> {
        let fought = self.fought(picks)?;
        let best = |(i, &pick): (usize, &Pick)| {
            if !who.contains(&i) {
                return pick;
            }
            let of = self.team[i].of;
            let offered = Bare::new(of, pick).offered(of, pick, fought.needs[i]);
            let best = Bare::best(&offered, |mainstat| fought.dealt(i, mainstat));
            Pick { mainstat: best.map_or(pick.mainstat, |(mainstat, _)| mainstat), ..pick }
        };
        Ok(picks.iter().enumerate().map(best).collect())
    }
    pub fn everybody(&self) -> Vec<usize> {
        (0..self.team.len()).collect()
    }
    fn found(&mut self, trial: &[Pick]) -> Tried<Found> {
        let picks = self.settled(trial, &self.everybody())?;
        let fought = self.fought(&picks)?;
        let fills = (0..picks.len()).all(|i| self.short(i, picks[i], fought.needs[i]).is_none());
        let dps = fought.dps_on(&picks);
        Ok(Found { picks, dps, fills })
    }

    pub fn goes_together(&self, team: &[Build]) -> bool {
        playable(
            &team.iter().map(|(of, p)| &of.kit().sets[p.set].rotations[p.sequence][p.rotation]).collect::<Vec<_>>(),
        )
    }
    // Every way to put the members' rotations together that can be played.
    pub fn rotations(&self, picks: &[Pick]) -> Vec<Vec<usize>> {
        let lists: Vec<&'static Vec<Rotation>> =
            self.team.iter().zip(picks).map(|(m, p)| &m.of.kit().sets[p.set].rotations[p.sequence]).collect();
        let mut all = product(&lists.iter().map(|list| (0..list.len()).collect()).collect::<Vec<_>>());
        all.retain(|one| playable(&one.iter().zip(&lists).map(|(&k, list)| &list[k]).collect::<Vec<_>>()));
        all
    }
    // Each rotation on the best gear of its own, then the best of those. Gear ranks nearly alike on every rotation, so the
    // others try it in the order of the first.
    pub fn best_gear(&mut self, trials: Vec<Picks>) -> Tried<Picks> {
        self.expect_trials(&trials);
        let mut best: Option<Found> = None;
        let mut ranked: Option<Vec<(Picks, f64)>> = None;
        let mut failed = None;
        for rotations in self.rotations(&trials[0]) {
            match self.best_on(&rotations, &trials, &mut ranked, best.as_ref()) {
                Ok(own) if own.beats(best.as_ref()) => best = Some(own),
                Ok(_) => {}
                Err(why) => failed = failed.or(Some(why)),
            }
        }
        best.map(|found| found.picks).ok_or_else(|| {
            failed.unwrap_or_else(|| Failed { why: "no rotations of theirs go together".into(), on: None })
        })
    }
    fn best_on(
        &mut self,
        rotations: &[usize],
        trials: &[Picks],
        ranked: &mut Option<Vec<(Picks, f64)>>,
        best: Option<&Found>,
    ) -> Tried<Found> {
        let Some(ranked) = ranked else {
            let mut tried = Vec::new();
            for trial in trials {
                tried.push((trial.clone(), self.found(&with_rotations(trial, rotations))?));
            }
            tried.sort_by(|(_, a), (_, b)| b.fills.cmp(&a.fills).then(b.dps.total_cmp(&a.dps)));
            *ranked = Some(tried.iter().map(|(trial, found)| (trial.clone(), found.dps)).collect());
            return Ok(tried.swap_remove(0).1);
        };
        let trails = |dps: f64, margin: f64| best.is_some_and(|best| best.fills && dps < best.dps * (1.0 - margin));
        let mut own: Option<Found> = None;
        let mut to_first_rotation = None;
        for (trial, on_first_rotation) in ranked {
            let predicted = to_first_rotation.map_or(f64::INFINITY, |ratio| *on_first_rotation * ratio);
            if trails(predicted, SKIP_GEAR_PREDICTED_BEHIND_BY) {
                continue;
            }
            let found = self.found(&with_rotations(trial, rotations))?;
            to_first_rotation.get_or_insert(found.dps / *on_first_rotation);
            if found.beats(own.as_ref()) {
                own = Some(found);
            }
            if trails(own.as_ref().map_or(0.0, |own| own.dps), ROTATION_MARGIN) {
                break;
            }
        }
        Ok(own.expect("a trial"))
    }

    // A member on what the cost buys them.
    pub(super) fn bought(&self, who: usize, weapon: usize, set: usize, holds: bool) -> Pick {
        let (of, asked) = (self.team[who].of, &self.compared[who]);
        let first = asked.sequences(of, self.cost, holds).first().copied().unwrap_or(0);
        let paid = if self.cost.main_only && holds { self.cost.sequence(of, true).unwrap_or(0) } else { 0 };
        let refinement = self.cost.refinement(of, weapon, holds);
        let matrix = asked.matrix && of.resonator.matrix.is_some();
        fitted(of, Pick { weapon, refinement, set, sequence: first.max(paid), matrix, ..Pick::default() })
    }
    // Every build of the first rotations the cost lets a team pick from, for each member it could all go to.
    fn trials(&self) -> Vec<Vec<Picks>> {
        let holders: Vec<Option<usize>> = match self.cost.main_only {
            true => (0..self.team.len()).filter(|&i| self.team[i].main_dps).map(Some).collect(),
            false => vec![None],
        };
        let on = |holder: Option<usize>| {
            let options = (0..self.team.len()).map(|i| {
                let (of, asked) = (self.team[i].of, &self.compared[i]);
                let holds = holder.is_none_or(|h| h == i);
                if asked.sequences(of, self.cost, holds).is_empty() {
                    return Vec::new();
                }
                let all = asked.open(Axis::Weapons);
                let weapons = if all { (0..of.weapons.len()).collect() } else { vec![self.cost.weapon(of, holds)] };
                let both = product(&[weapons, self.sets(i)]);
                both.iter().map(|on| self.bought(i, on[0], on[1], holds)).collect()
            });
            product(&options.collect::<Vec<Picks>>())
        };
        holders.into_iter().map(on).filter(|trials| !trials.is_empty()).collect()
    }
    // The best build at the cost, or none where a member can't be had at it.
    pub fn best(&mut self) -> Tried<Option<Picks>> {
        let mut best: Option<Found> = None;
        for trials in self.trials() {
            let picks = self.best_gear(trials)?;
            let found = self.found(&picks)?;
            if found.beats(best.as_ref()) {
                best = Some(found);
            }
        }
        Ok(best.map(|found| found.picks))
    }
}

// The one everybody without a signature is on.
pub fn standard_weapon(of: &Loadout) -> usize {
    of.weapons.iter().position(|ranks| ranks[0].tier != Rarity::Limited).unwrap_or(0)
}
