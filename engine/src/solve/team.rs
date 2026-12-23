use super::breakplan::break_plan;
use super::loadout::{Loadout, Pick};
use crate::engine::fight::{Fight, Member};
use crate::engine::mechanics::{BASE_RESISTANCE, Placed, TUNE_BREAK, TUNE_BREAK_ENEMY};
use crate::engine::schedule::Sections;
use crate::engine::stats::{Cast, Row, Stat::ER, StatLine};
use crate::engine::trace::Trace;

pub const SECTIONS: usize = 4;

#[derive(Default, Clone)]
pub struct Section {
    pub seconds: f64,
    pub damage: f64,
    // Each member's, and the Tune Break's past the last of them, in the order they first dealt any.
    pub by_source: Vec<(usize, f64)>,
}
// One member on another mainstat, nothing else changed.
pub struct Rated {
    // The constant ER they wear.
    er: f64,
    // What each section gains: by their own damage, and by the Tune Break's.
    gains: [[f64; 2]; SECTIONS],
}
impl Rated {
    pub fn gain(&self) -> f64 {
        self.gains.iter().flatten().sum()
    }
}
#[derive(Default)]
pub struct Run {
    pub seconds: f64,
    pub sections: Vec<Section>,
    // The constant ER each wore, and the least that fills every Liberation.
    pub er: Vec<(f64, f64)>,
    // Each member on each of their mainstats, where it was asked to rate them.
    pub rated: Vec<Vec<Rated>>,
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
    pub fn damage_on(&self, picks: &[Pick]) -> f64 {
        self.damage() + picks.iter().zip(&self.rated).map(|(p, rated)| rated[p.mainstat].gain()).sum::<f64>()
    }
    // The same fight on other mainstats. Every hit deals a whole number, so the sums are exact.
    pub fn on(&self, picks: &[Pick]) -> Run {
        let (mut sections, mut er) = (self.sections.clone(), self.er.clone());
        for (who, pick) in picks.iter().enumerate() {
            let rated = &self.rated[who][pick.mainstat];
            er[who].0 = rated.er;
            for (section, [own, breaks]) in sections.iter_mut().zip(rated.gains) {
                section.damage += own + breaks;
                let gains = [(who, own), (self.rated.len(), breaks)];
                gains.into_iter().filter(|(_, n)| *n != 0.0).for_each(|(by, n)| add(&mut section.by_source, by, n));
            }
        }
        Run { seconds: self.seconds, sections, er, hits: self.hits, ..Run::default() }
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
    pub rated: bool,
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
        let (f, played) = self.fight(team, &[])?;
        let needs: Vec<f64> = f.members.iter().map(|m| m.regen.need(m.resonator.max_energy())).collect();
        // On their own mainstat, then on each of those to rate.
        let wears = |(&(of, pick), &need): (&Build, &f64)| -> Vec<Worn> {
            let others = 0..if self.rated { of.kit().mainstats.len() } else { 0 };
            let mainstats = std::iter::once(pick.mainstat).chain(others);
            mainstats.map(|mainstat| worn(&(of, Pick { mainstat, ..pick }), need)).collect()
        };
        let worn: Vec<Vec<Worn>> = team.iter().zip(&needs).map(wears).collect();
        let mut run = tally(&f, &played, &worn);
        run.er = worn.iter().map(|w| w[0].er).zip(needs).collect();
        run.placed = f.placed;
        if self.logged || self.traced {
            let own: Vec<&Worn> = worn.iter().map(|w| &w[0]).collect();
            let (mut f, _) = self.fight(team, &own)?;
            run.log = f.log.take().unwrap_or_default();
            run.traced = self.traced.then_some(f);
        }
        Ok(run)
    }
    // `shown`: on what they wear.
    fn fight(self, team: &[Build], shown: &[&Worn]) -> Result<(Fight, Sections), String> {
        let rotation = |(of, pick): &Build| &of.kit().sets[pick.set].rotations[pick.sequence][pick.rotation];
        let rotations: Vec<_> = team.iter().map(rotation).collect();
        let mut f = self.set_up(team, shown);
        let played = f.play_rotations(&rotations, SECTIONS);
        f.stop.take().map_or(Ok((f, played)), Err)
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
    let unrated = |w: &Worn| Rated { er: w.er, gains: Default::default() };
    let mut rated: Vec<Vec<Rated>> = worn.iter().map(|w| w[1..].iter().map(unrated).collect()).collect();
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
        let breaks = row.press.is(&TUNE_BREAK);
        rated[hit.who].iter_mut().zip(dealt).for_each(|(on, avg)| on.gains[k][usize::from(breaks)] += avg - own);
        let source = if breaks { f.members.len() } else { hit.who };
        sections[k].damage += own;
        add(&mut sections[k].by_source, source, own);
    }
    let seconds = played.end as f64 / 60.0;
    Run { seconds, sections, rated, hits: f.hits.len(), ..Run::default() }
}
