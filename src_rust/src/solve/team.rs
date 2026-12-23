use super::breakplan::break_plan;
use super::loadout::{Loadout, Pick};
use crate::engine::fight::{Fight, Member, Stop, Successors};
use crate::engine::schedule::Sections;
use crate::engine::stats::{Cast, Stat::ER};
use crate::engine::trace::Trace;
use crate::engine::tunebreak::{BASE_RESISTANCE, Placed, TUNE_BREAK, TUNE_BREAK_ENEMY};

pub const SECTIONS: usize = 4;

#[derive(Default, Clone)]
pub struct Section {
    pub seconds: f64,
    pub damage: f64,
    // Each member's, and the Tune Break's past the last of them, in the order they first dealt any.
    pub by_source: Vec<(usize, f64)>,
}
pub struct Run {
    pub seconds: f64,
    pub sections: Vec<Section>,
    // The constant ER each wore, and the least that fills every Liberation.
    pub er: Vec<(f64, f64)>,
    // The fight's damage with one member on each of the mainstats it was asked to rate, nothing else changed.
    pub rated: Vec<Vec<f64>>,
    pub hits: usize,
    pub placed: Option<Placed>,
    pub log: Vec<String>,
    // The fight it was, where it was traced.
    pub traced: Option<Fight>,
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
fn add(by_source: &mut Vec<(usize, f64)>, source: usize, damage: f64) {
    match by_source.iter_mut().find(|(s, _)| *s == source) {
        Some((_, n)) => *n += damage,
        None => by_source.push((source, damage)),
    }
}

pub type Build = (&'static Loadout, Pick);

struct Wearer<'a> {
    of: &'static Loadout,
    pick: Pick,
    rate: &'a [usize],
    need: f64,
    // Keeps a rerun from undoing what a Liberation that fell short asked for.
    least: i32,
}
impl Wearer<'_> {
    fn tier(&self) -> usize {
        self.pick.spread(self.of).tier(self.pick.er_rolls(self.of, self.need).max(self.least))
    }
    // How much of the ER worn no Liberation needs. A hair is left, so none finds a bar just under empty.
    fn spare(&self, worn: f64) -> f64 {
        if self.need == 0.0 { 0.0 } else { (worn - self.need.max(self.of.min_er) - 1e-6).max(0.0) }
    }
    fn rated(&self) -> impl Iterator<Item = (Pick, usize)> {
        self.rate.iter().map(|&mainstat| {
            let pick = Pick { mainstat, ..self.pick };
            (pick, pick.spread(self.of).tier(pick.er_rolls(self.of, self.need)))
        })
    }
}

// Plays a team's rotations, on the fewest ER substats that keep every Liberation on time.
pub fn run_team(team: &[Build], logged: bool) -> Result<Run, String> {
    Fights { holds: break_plan(team).as_deref(), logged, ..Fights::default() }.run(team)
}
#[derive(Default, Clone, Copy)]
pub struct Fights<'a> {
    // How many presses that could have cut into a Tune Break to let pass before each.
    pub holds: Option<&'a [usize]>,
    pub logged: bool,
    pub traced: bool,
    // The mainstats to rate for each member.
    pub rate: &'a [Vec<usize>],
    // The ER each is likely to need: a good guess saves fights.
    pub needs: &'a [f64],
}
impl Fights<'_> {
    pub fn run(self, team: &[Build]) -> Result<Run, String> {
        let mut successors = Successors::new();
        let wearer = |(who, &(of, pick)): (usize, &Build)| Wearer {
            of,
            pick,
            rate: self.rate.get(who).map_or(&[], |list| list),
            need: self.needs.get(who).copied().unwrap_or(0.0),
            least: 0,
        };
        let mut wearers: Vec<Wearer> = team.iter().enumerate().map(wearer).collect();
        let (mut measured, mut traces) = (false, false);
        loop {
            let worn: Vec<Vec<usize>> = wearers.iter().map(tiers).collect();
            match self.fight(&wearers, &mut successors, traces) {
                Err(Stop::Energy { who, need }) => {
                    let w = &mut wearers[who];
                    w.need = w.need.max(need);
                    w.least = w.pick.er_rolls(w.of, w.need);
                }
                Err(Stop::Invalid(why)) => return Err(why),
                Ok(run) => {
                    if !measured {
                        measured = true;
                        wearers.iter_mut().zip(&run.er).for_each(|(w, er)| w.need = er.1);
                    }
                    if wearers.iter().zip(&worn).all(|(w, worn)| tiers(w) == *worn) {
                        if self.traced && run.traced.is_none() {
                            traces = true;
                            continue;
                        }
                        return Ok(run);
                    }
                }
            }
        }
    }

    fn fight(self, wearers: &[Wearer], successors: &mut Successors, traces: bool) -> Result<Run, Stop> {
        let rotation = |w: &Wearer| &w.of.kit().sets[w.pick.set].rotations[w.pick.sequence][w.pick.rotation];
        let rotations: Vec<_> = wearers.iter().map(rotation).collect();
        let mut play = || {
            let mut f = set_up(wearers, traces);
            f.log = self.logged.then(Vec::new);
            f.placed = self.holds.map(Placed::new);
            f.successors = Some(std::mem::take(successors));
            let played = f.play_rotations(&rotations, SECTIONS);
            *successors = f.successors.take().unwrap_or_default();
            f.stop.take().map_or(Ok((f, played)), Err)
        };
        let (mut f, mut played) = play()?;
        if f.successor_missed {
            (f, played) = play()?;
        }
        Ok(tally(f, &played))
    }
}
fn tiers(w: &Wearer) -> Vec<usize> {
    std::iter::once(w.tier()).chain(w.rated().map(|(_, tier)| tier)).collect()
}
fn set_up(wearers: &[Wearer], traces: bool) -> Fight {
    let member = |w: &Wearer| {
        let (tier, moves) = (w.tier(), &w.of.kit().sets[w.pick.set].moves);
        let mut m = Member::new(w.of.resonator, moves, w.pick.stats(w.of, tier));
        m.er.constant = w.pick.constant(w.of, tier, ER);
        m.er.guard = tier + 1 < w.pick.spread(w.of).tiers.len();
        m.others = w.rated().map(|(pick, tier)| pick.stats(w.of, tier)).collect();
        m
    };
    let mut f = Fight::new(wearers.iter().map(member).collect());
    if traces {
        f.trace = Some(Box::new(Trace::new(wearers.iter().map(|w| w.pick.worn(w.of, w.tier())).collect())));
        for (m, w) in f.members.iter_mut().zip(wearers) {
            m.er.spare = w.spare(m.er.constant);
        }
    }
    for (who, w) in wearers.iter().enumerate() {
        w.pick.gear(w.of).for_each(|gear| f.equip(who, gear));
    }
    f.equip(f.enemy(), &TUNE_BREAK_ENEMY);
    f.equip(f.enemy(), &BASE_RESISTANCE);
    f
}

fn tally(mut f: Fight, played: &Sections) -> Run {
    let closes = played.starts.iter().skip(1).chain([&played.end]);
    let section = |(from, to): (&i32, &i32)| Section { seconds: (to - from) as f64 / 60.0, ..Section::default() };
    let mut sections: Vec<Section> = played.starts.iter().zip(closes).map(section).collect();
    let mut rated: Vec<Vec<f64>> = f.members.iter().map(|m| vec![0.0; m.others.len()]).collect();
    for hit in &f.damage {
        let row = &f.rows[hit.row];
        // An Outro's hits belong past its handoff; any other on the frame a section closes stays in it.
        let outro = row.press.cast == Cast::Outro;
        if hit.at > played.end || outro && hit.at == played.end {
            continue;
        }
        let mut k = played.starts.partition_point(|&start| start <= hit.at) - 1;
        if k > 0 && hit.at == played.starts[k] && !outro && row.section == k - 1 {
            k -= 1;
        }
        let source = if row.press.is(&TUNE_BREAK) { f.members.len() } else { hit.who };
        sections[k].damage += hit.avg;
        add(&mut sections[k].by_source, source, hit.avg);
        rated[hit.who].iter_mut().zip(&f.rated[hit.rated..]).for_each(|(sum, avg)| *sum += avg - hit.avg);
    }
    let damage: f64 = sections.iter().map(|s| s.damage).sum();
    rated.iter_mut().flatten().for_each(|n| *n += damage);
    Run {
        seconds: played.end as f64 / 60.0,
        sections,
        er: f.members.iter().map(|m| (m.er.constant, m.er.worst)).collect(),
        rated,
        hits: f.damage.len(),
        placed: f.placed.take(),
        log: f.log.take().unwrap_or_default(),
        traced: f.trace.is_some().then_some(f),
    }
}
