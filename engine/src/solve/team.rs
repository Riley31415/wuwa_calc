use std::rc::Rc;

use super::blow::Averages;
use super::breakplan::break_plan;
use super::fought::Fought;
use super::loadout::{Loadout, Pick, Slot, Worn, total};
use super::play::{Between, Play};
use crate::engine::fight::{Fight, Member};
use crate::engine::mechanics::{BASE_RESISTANCE, Placed, TUNE_BREAK_ENEMY};
use crate::engine::rotation::Rotation;
use crate::engine::schedule::Sections;
use crate::engine::stats::Stat::ER;
use crate::engine::stats::StatLine;
use crate::engine::trace::Trace;

pub const SECTIONS: usize = 4;

#[derive(Default, Clone)]
pub struct Section {
    pub seconds: f64,
    pub damage: f64,
    // Each member's, and the Tune Break's past the last of them, in the order they first dealt any.
    pub by_source: Vec<(usize, f64)>,
}
// One member on one mainstat.
#[derive(Default)]
pub struct Rated {
    // The constant ER they wear.
    pub er: f64,
    // In each section: their own damage, and the Tune Break's.
    pub dealt: [[f64; 2]; SECTIONS],
}
// A build on every mainstat: no two members' have to do with each other.
pub struct Scored {
    pub seconds: f64,
    // Nobody's damage is in them yet, only who dealt any.
    pub sections: Rc<[Section]>,
    // The least constant ER that fills every Liberation of each.
    pub needs: Vec<f64>,
    // Each member's, by mainstat.
    pub rated: Vec<Rc<[Rated]>>,
    pub hits: usize,
}
impl Scored {
    pub fn dealt(&self, who: usize, mainstat: usize) -> f64 {
        self.rated[who][mainstat].dealt.iter().flatten().sum()
    }
    pub fn dps_on(&self, picks: &[Pick]) -> f64 {
        let dealt = picks.iter().enumerate().map(|(who, pick)| self.dealt(who, pick.mainstat));
        dealt.sum::<f64>() / self.seconds
    }
    // Every hit deals a whole number, so the sums are exact.
    pub fn on(&self, picks: &[Pick]) -> Run {
        let (mut sections, mut er) = (self.sections.to_vec(), Vec::new());
        for (who, pick) in picks.iter().enumerate() {
            let on = &self.rated[who][pick.mainstat];
            er.push((on.er, self.needs[who]));
            for (section, [own, breaks]) in sections.iter_mut().zip(on.dealt) {
                section.damage += own + breaks;
                let dealt = [(who, own), (picks.len(), breaks)];
                dealt.into_iter().filter(|(_, n)| *n != 0.0).for_each(|(by, n)| add(&mut section.by_source, by, n));
            }
        }
        Run { seconds: self.seconds, sections, er, hits: self.hits, ..Run::default() }
    }
}
#[derive(Default)]
pub struct Run {
    pub seconds: f64,
    pub sections: Vec<Section>,
    // The constant ER each wore, and the least that fills every Liberation.
    pub er: Vec<(f64, f64)>,
    pub hits: usize,
    pub log: Vec<String>,
    // The fight it was, where it was traced.
    pub traced: Option<Box<Fight>>,
}
impl Run {
    pub fn damage(&self) -> f64 {
        self.sections.iter().map(|s| s.damage).sum()
    }
    pub fn dps(&self) -> f64 {
        self.damage() / self.seconds
    }
    pub fn by_source(&self) -> Vec<(usize, f64)> {
        let mut all = Vec::new();
        self.sections.iter().flat_map(|s| &s.by_source).for_each(|&(source, n)| add(&mut all, source, n));
        all
    }
}
pub fn add(by_source: &mut Vec<(usize, f64)>, source: usize, damage: f64) {
    match by_source.iter_mut().find(|(s, _)| *s == source) {
        Some((_, n)) => *n += damage,
        None => by_source.push((source, damage)),
    }
}

pub type Build = (&'static Loadout, Pick);
// Who wears it.
pub type Choice = (usize, Worn);
pub fn choices(team: &[Build]) -> Vec<Choice> {
    let worn = |(who, &(of, pick)): (usize, &Build)| pick.choices(of).map(move |worn| (who, worn));
    team.iter().enumerate().flat_map(worn).collect()
}

pub fn averages(team: &[Build]) -> Vec<Averages> {
    team.iter().map(|_| Averages::default()).collect()
}

// Plays a team's rotations, on the fewest ER substats that keep every Liberation on time.
pub fn run_team(team: &[Build], logged: bool) -> Result<Run, String> {
    Fights { holds: &break_plan(team, &mut Fought::default()), logged, ..Fights::default() }.run(team)
}
#[derive(Default, Clone, Copy)]
pub struct Fights<'a> {
    // How many presses that could have cut into a Tune Break to let pass before each.
    pub holds: &'a [usize],
    pub logged: bool,
    pub traced: bool,
    pub keeps_forks: bool,
    // Whether a weapon's refinements between two others are worked out from those: every number of theirs grows evenly.
    pub by_ends: bool,
}
// What a member's main stats and substats come to, whatever the fight.
pub struct Echoes {
    pub tier: usize,
    pub lines: Vec<StatLine>,
    // All their constant ER.
    pub er: f64,
    // How much of it no Liberation needs. A hair is left, so none finds a bar just under empty.
    spare: f64,
}
pub fn echoes(&(of, pick): &Build, need: f64) -> Echoes {
    echoes_past(&(of, pick), pick.bare(of, ER, |_| true), need)
}
// `bare`: their ER without these.
pub fn tier_past(&(of, pick): &Build, bare: f64, need: f64) -> (usize, f64) {
    let tier = pick.spread(of).tier(pick.er_rolls_past(of, bare, need));
    (tier, bare + total(pick.echoes(of, tier), ER))
}
fn echoes_past(&(of, pick): &Build, bare: f64, need: f64) -> Echoes {
    let (tier, er) = tier_past(&(of, pick), bare, need);
    let lines = pick.echoes(of, tier).collect();
    let spare = if need == 0.0 { 0.0 } else { (er - need.max(of.min_er) - 1e-6).max(0.0) };
    Echoes { tier, lines, er, spare }
}
// Those a fight has to be played beside, and those between them: no refinement of a weapon but its lowest and its highest,
// and the one that is `worn`.
fn ends(worn: &[Choice], beside: &[Choice]) -> (Vec<Choice>, Vec<Between>) {
    let end = |&(who, own): &Choice, is_past: fn(usize, usize) -> bool| {
        let Worn::Weapon(weapon, of) = own else { return None };
        let rank = |&(on, other): &Choice| match other {
            Worn::Weapon(known, rank) if (on, known) == (who, weapon) => Some(rank),
            _ => None,
        };
        let far = beside.iter().filter_map(rank).reduce(|a, b| if is_past(a, b) { a } else { b })?;
        (far != of).then_some((far, of, (who, Worn::Weapon(weapon, far))))
    };
    let both = |own: &Choice| Some((end(own, |a, b| a < b)?, end(own, |a, b| a > b)?)).filter(|_| !worn.contains(own));
    let played: Vec<Choice> = beside.iter().filter(|own| both(own).is_none()).copied().collect();
    let between = beside.iter().filter_map(|own| {
        let ((low, of, from), (high, _, to)) = both(own)?;
        let layer = |end| played.iter().position(|own| *own == end).map(|at| at + 1);
        let share = (of - low) as f64 / (high - low) as f64;
        Some(Between { of: *own, ends: [layer(from)?, layer(to)?], share })
    });
    let between = between.collect();
    (played, between)
}
fn rotations(team: &[Build]) -> Vec<&'static Rotation> {
    team.iter().map(|(of, pick)| &of.kit().sets[pick.set].rotations[pick.sequence][pick.rotation]).collect()
}
impl Fights<'_> {
    pub fn run(self, team: &[Build]) -> Result<Run, String> {
        let scored = self.play(team, &[], &mut Fight::default()).scored(team, &[], &mut averages(team))?;
        self.replayed(team, &scored)
    }
    pub fn replayed(self, team: &[Build], scored: &Scored) -> Result<Run, String> {
        let mut run = scored.on(&team.iter().map(|(_, pick)| *pick).collect::<Vec<_>>());
        if self.logged || self.traced {
            let shown: Vec<Echoes> = team.iter().zip(&scored.needs).map(|(build, &need)| echoes(build, need)).collect();
            let (mut f, played) = self.fight(team, &[], &shown, Fight::default());
            played?;
            run.log = f.log.take().unwrap_or_default();
            run.traced = self.traced.then(|| Box::new(f));
        }
        Ok(run)
    }
    // How a fight goes, no main stat or substat changes, nor what is worn beside it, as far as `Play` can tell.
    pub fn play(self, team: &[Build], beside: &[Choice], last: &mut Fight) -> Play {
        let worn = choices(team);
        let (played, between) = if self.by_ends { ends(&worn, beside) } else { (beside.to_vec(), Vec::new()) };
        let (f, sections) = self.fight(team, &played, &[], std::mem::take(last));
        *last = f;
        Play::new(last, sections, worn, played, &between)
    }
    // Where a slot has any of `beside`, those are all worn beside the fight, and nothing in it.
    fn fight(
        self,
        team: &[Build],
        beside: &[Choice],
        shown: &[Echoes],
        last: Fight,
    ) -> (Fight, Result<Sections, String>) {
        let mut f = self.set_up(team, beside, shown, last);
        let sections = f.play_rotations(&rotations(team), SECTIONS);
        let played = f.stop.take().map_or(Ok(sections), Err);
        (f, played)
    }
    pub fn go_on(self, team: &[Build], beside: &[Choice], fork: &Fight) -> Play {
        let mut f = fork.clone();
        f.placed.holds = self.holds.to_vec();
        let sections = f.go_on(&rotations(team), SECTIONS);
        let played = f.stop.take().map_or(Ok(sections), Err);
        Play::new(&mut f, played, choices(team), beside.to_vec(), &[])
    }
    fn set_up(self, team: &[Build], beside: &[Choice], shown: &[Echoes], last: Fight) -> Fight {
        let is_beside = |who: usize, slot: Slot| beside.iter().any(|&(on, worn)| on == who && worn.slot() == slot);
        let member = |(who, &(of, pick)): (usize, &Build)| {
            let mut m = Member::new(of.resonator, &of.kit().sets[pick.set].moves, pick.base(of).copied().collect());
            m.worn_er = pick.bare(of, ER, |slot| !is_beside(who, slot));
            if let Some(worn) = shown.get(who) {
                m.echoes.clone_from(&worn.lines);
                m.er = worn.er - if self.traced { worn.spare } else { 0.0 };
            }
            m
        };
        let mut f = Fight::new(team.iter().enumerate().map(member).collect(), beside.len(), last);
        f.log = (self.logged && !shown.is_empty()).then(Vec::new);
        f.placed = Placed::new(self.holds, self.keeps_forks);
        if self.traced && !shown.is_empty() {
            let worn = team.iter().zip(shown).map(|(&(of, pick), worn)| pick.worn(of, worn.tier));
            f.trace = Some(Box::new(Trace::new(worn.collect())));
        }
        for (who, &(of, pick)) in team.iter().enumerate() {
            for (slot, effect) in pick.slots(of) {
                if !is_beside(who, slot) {
                    effect.for_each(|effect| f.equip(who, effect));
                    continue;
                }
                let here = |(_, (on, worn)): &(usize, &Choice)| *on == who && worn.slot() == slot;
                for (at, (_, worn)) in beside.iter().enumerate().filter(here) {
                    worn.effect(of).for_each(|effect| f.equip_beside(at + 1, who, effect));
                }
            }
        }
        let worn = choices(team);
        f.layers.lead = (1..=beside.len()).filter(|&l| worn.contains(&beside[l - 1])).collect();
        f.equip(f.enemy(), &TUNE_BREAK_ENEMY);
        f.equip(f.enemy(), &BASE_RESISTANCE);
        f
    }
}
