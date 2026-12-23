use super::breakplan::break_plan;
use super::loadout::{Loadout, Pick};
use crate::engine::fight::{Fight, Member, Successors};
use crate::engine::schedule::Sections;
use crate::engine::stats::{Cast, Row, Stat::ER, StatLine};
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
}
// What a member's own gear and echoes come to, whatever the fight.
struct Worn {
    tier: usize,
    echoes: Vec<StatLine>,
    er: f64,
    // How much of it no Liberation needs. A hair is left, so none finds a bar just under empty.
    spare: f64,
}
fn worn(&(of, pick): &Build, need: f64) -> Worn {
    let tier = pick.spread(of).tier(pick.er_rolls(of, need));
    let er = pick.constant(of, tier, ER);
    let spare = if need == 0.0 { 0.0 } else { (er - need.max(of.min_er) - 1e-6).max(0.0) };
    Worn { tier, echoes: pick.echoes(of, tier), er, spare }
}
impl Fights<'_> {
    // How a fight goes, no main stat or substat changes: one tells the ER each needs, and what every other build deals.
    pub fn run(self, team: &[Build]) -> Result<Run, String> {
        let mut successors = Successors::new();
        let (f, played) = self.fight(team, &mut successors, &[])?;
        let needs: Vec<f64> = f.members.iter().map(|m| m.regen.need(m.resonator.max_energy)).collect();
        let wears = |build: &Build, need: f64, rate: &[usize]| -> Vec<Worn> {
            let &(of, pick) = build;
            let others = rate.iter().map(|&mainstat| (of, Pick { mainstat, ..pick }));
            std::iter::once(*build).chain(others).map(|build| worn(&build, need)).collect()
        };
        let rate = |who: usize| self.rate.get(who).map_or(&[][..], |list| list);
        let worn: Vec<Vec<Worn>> =
            team.iter().zip(&needs).enumerate().map(|(who, (build, &need))| wears(build, need, rate(who))).collect();
        let mut run = tally(&f, &played, &worn);
        run.er = worn.iter().map(|w| w[0].er).zip(needs).collect();
        run.placed = f.placed;
        if self.logged || self.traced {
            let own: Vec<&Worn> = worn.iter().map(|w| &w[0]).collect();
            let (mut f, _) = self.fight(team, &mut successors, &own)?;
            run.log = f.log.take().unwrap_or_default();
            run.traced = self.traced.then_some(f);
        }
        Ok(run)
    }
    // Played again where a double Intro's visits went round in no way the last fight knew. `shown`: on what they wear.
    fn fight(self, team: &[Build], known: &mut Successors, shown: &[&Worn]) -> Result<(Fight, Sections), String> {
        let rotation = |(of, pick): &Build| &of.kit().sets[pick.set].rotations[pick.sequence][pick.rotation];
        let rotations: Vec<_> = team.iter().map(rotation).collect();
        loop {
            let mut f = self.set_up(team, shown);
            f.successors = Some(std::mem::take(known));
            let again = f.successors.as_ref().is_some_and(|known| !known.is_empty());
            let played = f.play_rotations(&rotations, SECTIONS);
            *known = f.successors.take().unwrap_or_default();
            match f.stop.take() {
                Some(why) => return Err(why),
                None if f.successor_missed && !again => {}
                None => return Ok((f, played)),
            }
        }
    }
    fn set_up(self, team: &[Build], shown: &[&Worn]) -> Fight {
        let member = |(who, &(of, pick)): (usize, &Build)| {
            let mut m = Member::new(of.resonator, &of.kit().sets[pick.set].moves, pick.base(of));
            m.worn_er = pick.bare(of, ER);
            if let Some(worn) = shown.get(who) {
                m.echoes.clone_from(&worn.echoes);
                m.er = worn.er - if self.traced { worn.spare } else { 0.0 };
            }
            m
        };
        let mut f = Fight::new(team.iter().enumerate().map(member).collect());
        f.log = (self.logged && !shown.is_empty()).then(Vec::new);
        f.placed = self.holds.map(Placed::new);
        if self.traced && !shown.is_empty() {
            let worn = team.iter().zip(shown).map(|(&(of, pick), worn)| pick.worn(of, worn.tier));
            f.trace = Some(Box::new(Trace::new(worn.collect())));
        }
        for (who, &(of, pick)) in team.iter().enumerate() {
            pick.gear(of).for_each(|gear| f.equip(who, gear));
        }
        f.equip(f.enemy(), &TUNE_BREAK_ENEMY);
        f.equip(f.enemy(), &BASE_RESISTANCE);
        f
    }
}

fn tally(f: &Fight, played: &Sections, worn: &[Vec<Worn>]) -> Run {
    let closes = played.starts.iter().skip(1).chain([&played.end]);
    let section = |(from, to): (&i32, &i32)| Section { seconds: (to - from) as f64 / 60.0, ..Section::default() };
    let mut sections: Vec<Section> = played.starts.iter().zip(closes).map(section).collect();
    let mut rated: Vec<Vec<f64>> = worn.iter().map(|w| vec![0.0; w.len() - 1]).collect();
    // What each wears comes to, by the tags of the hit.
    let mut by_word: Vec<Vec<(u32, Vec<Row>)>> = worn.iter().map(|_| Vec::new()).collect();
    for hit in &f.hits {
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
        let known = &mut by_word[hit.who];
        let word = hit.stats.word;
        let at = known.iter().position(|(of, _)| *of == word).unwrap_or_else(|| {
            known.push((word, worn[hit.who].iter().map(|w| Row::paid(word, &w.echoes)).collect()));
            known.len() - 1
        });
        let mut dealt = known[at].1.iter().map(|echoes| f.hit_with(hit, echoes).1.average());
        let own = dealt.next().unwrap();
        rated[hit.who].iter_mut().zip(dealt).for_each(|(sum, avg)| *sum += avg - own);
        let source = if row.press.is(&TUNE_BREAK) { f.members.len() } else { hit.who };
        sections[k].damage += own;
        add(&mut sections[k].by_source, source, own);
    }
    let damage: f64 = sections.iter().map(|s| s.damage).sum();
    rated.iter_mut().flatten().for_each(|n| *n += damage);
    let seconds = played.end as f64 / 60.0;
    Run { seconds, sections, er: vec![], rated, hits: f.hits.len(), placed: None, log: vec![], traced: None }
}
