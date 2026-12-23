use std::collections::HashMap;
use std::rc::Rc;

use super::breakplan::break_plan;
use super::cost::Cost;
use super::filters::{Axis, Compared, Filters};
use super::loadout::{Loadout, Pick};
use super::team::{Build, Fights, Run};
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

// How far a build may trail on the first rotation, and a rotation on that one's best builds, and still be searched.
const GEAR_MARGIN: f64 = 0.03;
const ROTATION_MARGIN: f64 = 0.05;

// Everything one team was found to do.
pub struct Search<'a> {
    pub team: &'a Team,
    pub cost: &'static Cost,
    // What each member is compared by.
    pub compared: Vec<Compared>,
    // By the build, its mainstats left out: one fight rates them all.
    fights: HashMap<Picks, Rc<Fought>>,
    needs: Vec<f64>,
}
pub struct Fought {
    pub run: Run,
    // The team's damage with a member on each of their mainstats.
    rated: Vec<Vec<f64>>,
}
impl Fought {
    pub fn damage(&self, picks: &[Pick]) -> f64 {
        let all = self.run.damage();
        picks.iter().zip(&self.rated).fold(all, |sum, (p, rated)| sum + rated[p.mainstat] - all)
    }
}
struct Found {
    picks: Picks,
    damage: f64,
    dps: f64,
    fills: bool,
}
impl Found {
    fn beats(&self, other: Option<&Found>, by: fn(&Found) -> f64) -> bool {
        other.is_none_or(|o| self.fills && !o.fills || self.fills == o.fills && by(self) > by(o))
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
    let fits = of.sets[pick.set].takes(&of.kit().mainstats[pick.mainstat]);
    if fits { pick } else { Pick { mainstat: of.fitting(pick.set).next().unwrap_or(0), ..pick } }
}

impl Search<'_> {
    pub fn new<'a>(team: &'a Team, filters: &Filters) -> Search<'a> {
        let compared = team.iter().map(|m| filters.of(m.of)).collect();
        Search { team, cost: filters.cost, compared, fights: HashMap::new(), needs: vec![0.0; team.len()] }
    }
    pub fn builds(&self, picks: &[Pick]) -> Vec<Build> {
        self.team.iter().zip(picks).map(|(m, &pick)| (m.of, pick)).collect()
    }
    pub fn sets(&self, who: usize) -> Vec<usize> {
        let (of, team) = (self.team[who].of, self.builds(&vec![Pick::default(); self.team.len()]));
        (0..of.sets.len()).filter(|&set| of.sets[set].fits(&team)).collect()
    }

    pub fn fought(&mut self, picks: &[Pick]) -> Tried<Rc<Fought>> {
        let bare: Picks = picks.iter().map(|&p| Pick { mainstat: 0, ..p }).collect();
        if let Some(known) = self.fights.get(&bare) {
            return Ok(known.clone());
        }
        let worn: Picks = self.team.iter().zip(&bare).map(|(m, &p)| fitted(m.of, p)).collect();
        let team = self.builds(&worn);
        let rate: Vec<Vec<usize>> = team.iter().map(|&(of, p)| of.fitting(p.set).collect()).collect();
        let holds = break_plan(&team);
        let fights = Fights { holds: holds.as_deref(), rate: &rate, needs: &self.needs, ..Fights::default() };
        let run = fights.run(&team).map_err(|why| Failed { why, on: Some(picks.to_vec()) })?;
        self.needs = run.er.iter().map(|er| er.1).collect();
        let by_mainstat = |((of, _), (rate, rated)): (&Build, (&Vec<usize>, &Vec<f64>))| {
            let mut all = vec![f64::NAN; of.kit().mainstats.len()];
            rate.iter().zip(rated).for_each(|(&m, &damage)| all[m] = damage);
            all
        };
        let rated = team.iter().zip(rate.iter().zip(&run.rated)).map(by_mainstat).collect();
        let fought = Rc::new(Fought { run, rated });
        self.fights.insert(bare, fought.clone());
        Ok(fought)
    }

    // What a build leaves its member short of, whatever its substats.
    pub fn short(&self, who: usize, pick: Pick, need: f64) -> Option<Short> {
        let of = self.team[who].of;
        let (spread, rolls) = (pick.spread(of), pick.er_rolls(of, need));
        if rolls > spread.most() {
            return Some(Short::Energy);
        }
        let crit = || pick.constant(of, spread.tier(rolls), Stat::CritRate);
        (of.min_crit_rate > 0.0 && crit() < of.min_crit_rate).then_some(Short::CritRate)
    }
    // Which mainstats a member may take: those that give up a 3-cost to ER only as far as the others fall short.
    pub fn offered(&self, who: usize, pick: Pick, need: f64) -> Vec<usize> {
        let of = self.team[who].of;
        let kit = of.kit();
        let ers = |m: usize| kit.mainstats[m].iter().filter(|&&main| main == Main::ER3).count();
        let fitting: Vec<usize> = of.fitting(pick.set).collect();
        let falls_short = |&n: &usize| {
            let first = fitting.iter().find(|&&m| ers(m) == n);
            first.is_some_and(|&mainstat| self.short(who, Pick { mainstat, ..pick }, need) == Some(Short::Energy))
        };
        let allowed = if kit.fallbacks < kit.mainstats.len() { (0..2).take_while(falls_short).count() } else { 0 };
        fitting.iter().copied().filter(|&m| m < kit.fallbacks || ers(m) <= allowed).collect()
    }
    // The mainstats a member may take, the best for the team first: ER that lands a Liberation can pay off on others.
    pub fn ranked(&self, who: usize, pick: Pick, fought: &Fought) -> Vec<usize> {
        let mut ranked = self.offered(who, pick, fought.run.er[who].1);
        ranked.sort_by(|&a, &b| fought.rated[who][b].total_cmp(&fought.rated[who][a]));
        ranked
    }
    // On the best mainstats that fill their Energy: nothing in a fight stops a Liberation on an empty bar.
    pub fn settled(&mut self, picks: &[Pick], who: &[usize]) -> Tried<Picks> {
        let fought = self.fought(picks)?;
        let best = |(i, &pick): (usize, &Pick)| {
            if !who.contains(&i) {
                return pick;
            }
            let ranked = self.ranked(i, pick, &fought);
            let fills = |&&mainstat: &&usize| self.short(i, Pick { mainstat, ..pick }, fought.run.er[i].1).is_none();
            let mainstat = ranked.iter().find(fills).or(ranked.first()).copied().unwrap_or(pick.mainstat);
            Pick { mainstat, ..pick }
        };
        Ok(picks.iter().enumerate().map(best).collect())
    }
    pub fn everybody(&self) -> Vec<usize> {
        (0..self.team.len()).collect()
    }
    fn found(&mut self, trial: &[Pick]) -> Tried<Found> {
        let picks = self.settled(trial, &self.everybody())?;
        let fought = self.fought(&picks)?;
        let fills = (0..picks.len()).all(|i| self.short(i, picks[i], fought.run.er[i].1).is_none());
        let damage = fought.damage(&picks);
        Ok(Found { picks, damage, dps: damage / fought.run.seconds, fills })
    }

    // Every way to put the members' rotations together that can be played.
    pub fn rotations(&self, picks: &[Pick]) -> Vec<Vec<usize>> {
        let lists: Vec<&'static Vec<Rotation>> =
            self.team.iter().zip(picks).map(|(m, p)| &m.of.kit().sets[p.set].rotations[p.sequence]).collect();
        let mut all = product(&lists.iter().map(|list| (0..list.len()).collect()).collect::<Vec<_>>());
        if all.len() > 1 {
            all.retain(|one| playable(&one.iter().zip(&lists).map(|(&k, list)| &list[k]).collect::<Vec<_>>()));
        }
        all
    }
    // Each rotation on the best gear of its own, then the best of those by DPS, as damage a rotation only favours the
    // longer one. Gear ranks nearly alike on every rotation: the first tries it all, the others what came close on it.
    pub fn best_gear(&mut self, trials: Vec<Picks>) -> Tried<Picks> {
        let mut best: Option<Found> = None;
        let mut ranked: Option<Vec<(Picks, f64)>> = None;
        let mut failed = None;
        for rotations in self.rotations(&trials[0]) {
            match self.best_on(&rotations, &trials, &mut ranked, best.as_ref()) {
                Ok(own) if own.beats(best.as_ref(), |f| f.dps) => best = Some(own),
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
            tried.sort_by(|(_, a), (_, b)| b.fills.cmp(&a.fills).then(b.damage.total_cmp(&a.damage)));
            *ranked = Some(tried.iter().map(|(trial, found)| (trial.clone(), found.damage)).collect());
            return Ok(tried.swap_remove(0).1);
        };
        let enough = ranked[0].1 * (1.0 - GEAR_MARGIN);
        let mut own: Option<Found> = None;
        for (trial, first) in ranked {
            if *first < enough && own.as_ref().is_some_and(|own| own.fills) {
                continue;
            }
            let found = self.found(&with_rotations(trial, rotations))?;
            if found.beats(own.as_ref(), |f| f.damage) {
                own = Some(found);
            }
            let dps = own.as_ref().map_or(0.0, |own| own.dps);
            if best.is_some_and(|best| best.fills && dps < best.dps * (1.0 - ROTATION_MARGIN)) {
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
    // The best build at the cost, or none where a member can't be had at it.
    pub fn best(&mut self) -> Tried<Option<Picks>> {
        let holders: Vec<Option<usize>> = match self.cost.main_only {
            true => (0..self.team.len()).filter(|&i| self.team[i].main_dps).map(Some).collect(),
            false => vec![None],
        };
        let mut best: Option<Found> = None;
        for holder in holders {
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
            let trials = product(&options.collect::<Vec<Picks>>());
            if trials.is_empty() {
                continue;
            }
            let picks = self.best_gear(trials)?;
            let found = self.found(&picks)?;
            if found.beats(best.as_ref(), |f| f.damage) {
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
