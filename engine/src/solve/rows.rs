use std::collections::{HashMap, HashSet};

use super::filters::Axis;
use super::loadout::Pick;
use super::print::ByParts;
use super::search::{Failed, Picks, Search, Short, fitted, product, with_rotations};
use super::team::Run;
use crate::engine::stats::Rarity;

pub struct Row {
    pub picks: Picks,
    pub run: Result<Run, String>,
    // Who it leaves short, and of what.
    pub warning: Option<String>,
}
impl Row {
    pub fn new(search: &Search, picks: Picks, run: Result<Run, String>) -> Row {
        let warning = run.as_ref().ok().and_then(|run| warning(search, &picks, run));
        Row { picks, run, warning }
    }
}
#[derive(Default)]
pub struct Solved {
    pub best: Picks,
    pub rows: Vec<Row>,
    // Not listed: what the listed ones are measured against.
    pub hidden: Vec<Row>,
}
type Tried<T> = Result<T, Failed>;
// Two builds alike but for their mainstats, rotation and Matrix are one row.
type Listed = Vec<(usize, usize, usize, usize, bool)>;

fn listed(picks: &[Pick]) -> Listed {
    picks.iter().map(|p| (p.weapon, p.set, p.sequence, p.refinement, p.high_subs)).collect()
}
fn replaced(picks: &[Pick], who: usize, pick: Pick) -> Picks {
    picks.iter().enumerate().map(|(i, &p)| if i == who { pick } else { p }).collect()
}

// The most builds a request may come to, listed or not: some seconds of a page's worker. The pages' menus stop well below.
pub const MOST_BUILDS: f64 = 100_000.0;
// The most fights it may play: few builds at many sequences take one each, and every one is kept.
pub const MOST_FIGHTS: usize = 10_000;

struct Rows<'a, 'b> {
    search: &'a mut Search<'b>,
    best: Picks,
    // The rotations that suit the best build at other sequences.
    rotations: HashMap<Vec<usize>, Vec<usize>>,
    rows: Vec<Picks>,
    hidden: Vec<Picks>,
}

// A team's best build, unless it is known, and every other build it was asked to be compared with.
pub fn solve(search: &mut Search, known: Option<Picks>, listed: bool, progress: &mut dyn FnMut(f64)) -> Solved {
    let found = match known {
        Some(best) => Ok(Some(best)),
        None => search.best().and_then(|best| match best {
            Some(best) => refused(search, best, listed),
            None => Ok(None),
        }),
    };
    let rows = found.and_then(|best| match best {
        Some(best) => all_rows(search, best, &mut |share| progress(share / 2.0)).map(Some),
        None => Ok(None),
    });
    let (best, rows, hidden) = match rows {
        Ok(Some(rows)) => (rows.best, rows.rows, rows.hidden),
        Ok(None) => return Solved::default(),
        Err(failed) => {
            let best = failed.on.unwrap_or_else(|| search.first_builds());
            let row = Row { picks: best.clone(), run: Err(failed.why), warning: None };
            return Solved { best, rows: vec![row], hidden: Vec::new() };
        }
    };
    let all = rows.len() as f64;
    let mut played = |picks: Picks| {
        let run = search.played(&picks);
        Row::new(search, picks, run)
    };
    let rows = rows.into_iter().enumerate().map(|(i, picks)| {
        progress(0.5 + i as f64 / 2.0 / all);
        played(picks)
    });
    let rows = rows.collect();
    Solved { best, rows, hidden: hidden.into_iter().map(played).collect() }
}

fn warning(search: &Search, picks: &[Pick], run: &Run) -> Option<String> {
    picks.iter().enumerate().find_map(|(i, &p)| {
        let of = search.team[i].of;
        let on = || format!("{} on {}", of.resonator.name, of.mainstat_name(p.mainstat));
        search.short(i, p, run.er[i].1).map(|short| match short {
            Short::CritRate => format!("{} shows under their {}% Crit Rate", on(), of.min_crit_rate),
            Short::Energy => format!("{} cannot fill their Energy bar using {} ER rolls.", on(), p.spread(of).most()),
        })
    })
}
// A best build that still leaves somebody short is an error, or no build where the team was never listed by name.
fn refused(search: &mut Search, best: Picks, listed: bool) -> Tried<Option<Picks>> {
    let run = search.fought(&best)?;
    let short = (0..best.len()).find_map(|i| search.short(i, best[i], run.needs[i]).map(|short| (i, short)));
    let Some((i, short)) = short else { return Ok(Some(best)) };
    let (of, pick) = (search.team[i].of, best[i]);
    let built = search.team.iter().zip(&best).map(|(m, p)| {
        let weapon = m.of.weapons[p.weapon][p.refinement].effect.name;
        format!("{} s{}r{} {weapon}", m.of.resonator.name, p.sequence, p.refinement + 1)
    });
    let built = built.collect::<Vec<_>>().join(", ");
    let name = of.resonator.name;
    let why = match short {
        Short::CritRate => format!(
            "{name} ({built}) cannot reach their {}% Crit Rate: no weapon, echo and main stat on their list shows that \
             much on the character screen",
            of.min_crit_rate
        ),
        Short::Energy if !listed => return Ok(None),
        Short::Energy => {
            let asked =
                if of.min_er > 0.0 { format!(" (their kit asks for {}% at least)", of.min_er) } else { String::new() };
            format!(
                "{name} ({built}) cannot fill their Energy bar{asked}: {} ER rolls wanted on {}, {} is all a spread \
                 carries",
                pick.er_rolls(of, run.needs[i]),
                of.mainstat_name(pick.mainstat),
                pick.spread(of).most()
            )
        }
    };
    Err(Failed { why, on: Some(best) })
}

// No fewer builds than a team's rows and all they are measured against come to.
pub fn at_most(search: &mut Search, best: Picks) -> f64 {
    let rows = Rows::new(search, best);
    let options: Vec<Picks> = (0..rows.best.len()).map(|i| rows.options(i)).collect();
    rows.at_most(&options)
}
fn all_rows<'a, 'b>(search: &'a mut Search<'b>, best: Picks, progress: &mut dyn FnMut(f64)) -> Tried<Rows<'a, 'b>> {
    let mut rows = Rows::new(search, best);
    let compared = rows.compared();
    let options: Vec<Picks> = (0..rows.best.len()).map(|i| rows.options(i)).collect();
    let all = rows.at_most(&options);
    if all > MOST_BUILDS {
        let why = format!(
            "comparing all of this takes up to {all} builds, and one team may take {MOST_BUILDS}. Try comparing less at once"
        );
        return Err(Failed { why, on: Some(rows.best) });
    }
    let mut builds: Vec<Picks> = Vec::new();
    let mut seen: HashSet<Listed, ByParts> = HashSet::default();
    for picks in product(&options) {
        let picks = rows.rerotated(&picks)?;
        rows.within_fights()?;
        if seen.insert(listed(&picks)) {
            builds.push(picks);
        }
    }
    rows.expect(&builds, compared);
    let mut twins: HashSet<Listed, ByParts> = HashSet::default();
    for (i, build) in builds.iter().enumerate() {
        progress(i as f64 / builds.len() as f64);
        let own = if compared { rows.own_echoes(build)? } else { build.clone() };
        let settled = rows.settled(&own)?;
        for twin in rows.twins(&settled) {
            let twin = rows.rerotated(&twin)?;
            if twins.insert(listed(&twin)) {
                let twin = rows.settled(&twin)?;
                rows.hidden.push(twin);
            }
        }
        rows.list(&settled)?;
        rows.within_fights()?;
    }
    Ok(rows)
}

impl<'a, 'b> Rows<'a, 'b> {
    fn new(search: &'a mut Search<'b>, best: Picks) -> Rows<'a, 'b> {
        Rows { search, best, rotations: HashMap::new(), rows: Vec::new(), hidden: Vec::new() }
    }
    fn compared(&self) -> bool {
        self.search.compared.iter().any(|c| c.any())
    }
    // Of every build of these: each on its main stats, on every set of who compares none, and its twins.
    fn at_most(&self, options: &[Picks]) -> f64 {
        let (mut builds, mut listed, mut beside) = (1.0, 1.0, 0.0);
        for (who, picks) in options.iter().enumerate() {
            let (of, asked) = (self.search.team[who].of, &self.search.compared[who]);
            let mainstats = if asked.uses(Axis::Mainstats) { of.kit().mainstats.len() } else { 1 };
            let sets = if self.compared() { self.search.sets(who).len() } else { 0 };
            let own = |pick| if self.compares(Axis::Echoes, who, pick) { 0 } else { sets };
            let each: usize = picks.iter().map(|&pick| own(pick) + self.twins_of(who, pick).len()).sum();
            let all = picks.len() as f64;
            beside = beside * all + builds * each as f64;
            builds *= all;
            listed *= all * mainstats as f64;
        }
        listed + beside
    }
    fn within_fights(&self) -> Tried<()> {
        if self.search.fights.played_fights() <= MOST_FIGHTS {
            return Ok(());
        }
        let why = format!(
            "comparing all of this takes more than the {MOST_FIGHTS} fights one team may take. Try comparing less at once"
        );
        Err(Failed { why, on: Some(self.best.clone()) })
    }
    fn compares(&self, axis: Axis, who: usize, pick: Pick) -> bool {
        self.search.compared[who].compares(axis, self.search.team[who].of, pick)
    }
    // Who the search picks an axis for, as nobody asked to compare it on their build.
    fn closed(&self, axis: Axis, picks: &[Pick]) -> Vec<usize> {
        (0..picks.len()).filter(|&i| !self.compares(axis, i, picks[i])).collect()
    }
    fn settled(&mut self, picks: &[Pick]) -> Tried<Picks> {
        let closed = self.closed(Axis::Mainstats, picks);
        if closed.is_empty() { Ok(picks.to_vec()) } else { self.search.settled(picks, &closed) }
    }

    // Everything a member is listed on, their mainstats aside.
    fn options(&self, who: usize) -> Picks {
        let (of, home, asked) = (self.search.team[who].of, self.best[who], &self.search.compared[who]);
        let shown = asked.ranks(of);
        let weapons = if asked.open(Axis::Weapons) { (0..of.weapons.len()).collect() } else { vec![home.weapon] };
        let sequences =
            if asked.open(Axis::Sequences) { asked.sequences(of, self.search.cost, true) } else { vec![home.sequence] };
        let mut builds: Vec<Pick> = Vec::new();
        let mut others: Vec<usize> = Vec::new();
        for (w, ..) in &shown {
            if !weapons.contains(w) && !others.contains(w) {
                others.push(*w);
            }
        }
        for &weapon in weapons.iter().chain(&others) {
            let ranks = of.weapons[weapon].len();
            for &sequence in &sequences {
                let at = Pick { weapon, sequence, refinement: home.refinement.min(ranks - 1), ..home };
                let mut listed: Vec<usize> = if self.compares(Axis::Refinements, who, at) {
                    (0..ranks).collect()
                } else {
                    let own = weapons.contains(&weapon).then_some(at.refinement);
                    let named = shown.iter().filter(|(w, _, s)| (*w, *s) == (weapon, sequence)).map(|(_, r, _)| *r);
                    own.into_iter().chain(named).collect()
                };
                listed.sort_unstable();
                listed.dedup();
                builds.extend(listed.into_iter().map(|refinement| Pick { refinement, ..at }));
            }
        }
        if !asked.open(Axis::Sequences) {
            let playable =
                |s: usize| s != home.sequence && (of.min_sequence()..=of.resonator.sequences.len()).contains(&s);
            let named = shown.iter().filter(|(.., s)| playable(*s));
            builds.extend(named.map(|&(weapon, refinement, sequence)| Pick { weapon, refinement, sequence, ..home }));
        }
        let mut out = Vec::new();
        for at in builds {
            let sets = if self.compares(Axis::Echoes, who, at) { self.search.sets(who) } else { vec![home.set] };
            let high = if asked.open(Axis::Substats) { vec![false, true] } else { vec![home.high_subs] };
            for set in sets {
                out.extend(high.iter().map(|&high_subs| fitted(of, Pick { set, high_subs, ..at })));
            }
        }
        out
    }

    // What the builds to list ask for, and all they are measured against.
    fn expect(&mut self, builds: &[Picks], compared: bool) {
        for build in builds {
            self.search.expect(build);
            for who in if compared { self.closed(Axis::Echoes, build) } else { Vec::new() } {
                for set in self.search.sets(who) {
                    let pick = fitted(self.search.team[who].of, Pick { set, ..build[who] });
                    self.search.expect(&replaced(build, who, pick));
                }
            }
            for twin in self.twins(build) {
                if let Ok(twin) = self.rerotated(&twin) {
                    self.search.expect(&twin);
                }
            }
        }
    }

    // On the best build's rotations, or at other sequences on those that suit it there.
    fn rerotated(&mut self, picks: &[Pick]) -> Tried<Picks> {
        let levels = |picks: &[Pick]| picks.iter().map(|p| p.sequence).collect::<Vec<_>>();
        let rotations = |picks: &[Pick]| picks.iter().map(|p| p.rotation).collect::<Vec<_>>();
        let at = levels(picks);
        if at == levels(&self.best) {
            return Ok(with_rotations(picks, &rotations(&self.best)));
        }
        if !self.rotations.contains_key(&at) {
            let mut options = self.search.rotations(picks);
            let suited = if options.len() > 1 {
                let on_sets = |i: usize| {
                    let (of, pick) = (self.search.team[i].of, Pick { sequence: at[i], ..self.best[i] });
                    self.search.sets(i).into_iter().map(|set| fitted(of, Pick { set, ..pick })).collect()
                };
                let trials = product(&(0..picks.len()).map(on_sets).collect::<Vec<Picks>>());
                rotations(&self.search.best_gear(trials)?)
            } else {
                options.pop().unwrap_or_else(|| rotations(picks))
            };
            self.rotations.insert(at.clone(), suited);
        }
        Ok(with_rotations(picks, &self.rotations[&at]))
    }

    // Each member who doesn't compare echoes on the set that suits this very build.
    fn own_echoes(&mut self, picks: &[Pick]) -> Tried<Picks> {
        let mut out = picks.to_vec();
        for who in self.closed(Axis::Echoes, picks) {
            let sets = self.search.sets(who);
            if sets.len() < 2 {
                continue;
            }
            let home = out[who];
            let incumbent = self.settled(&out)?;
            let mut most = self.search.fought(&incumbent)?.dps_on(&incumbent);
            let mut winner = home;
            for set in sets.into_iter().filter(|&set| set != home.set) {
                let trial = replaced(&out, who, fitted(self.search.team[who].of, Pick { set, ..home }));
                let trial = self.settled(&trial)?;
                let dps = self.search.fought(&trial)?.dps_on(&trial);
                if dps > most {
                    (most, winner) = (dps, trial[who]);
                }
                self.hidden.push(trial);
            }
            self.hidden.push(incumbent);
            out[who] = winner;
        }
        Ok(out)
    }

    // What each compared axis is measured from, in this build's own sets.
    fn twins(&self, picks: &[Pick]) -> Vec<Picks> {
        let of = |who: usize| self.twins_of(who, picks[who]).into_iter().map(move |pick| replaced(picks, who, pick));
        (0..picks.len()).flat_map(of).collect()
    }
    fn twins_of(&self, who: usize, p: Pick) -> Picks {
        let (of, asked) = (self.search.team[who].of, &self.search.compared[who]);
        let mut out = Vec::new();
        let ranked = asked.uses(Axis::Refinements);
        if asked.open(Axis::Sequences) {
            let first = asked.sequences(of, self.search.cost, true)[0];
            if p.sequence != first {
                out.push(Pick { sequence: first, ..p });
            }
        }
        if ranked && p.refinement != 0 {
            out.push(Pick { refinement: 0, ..p });
        }
        if asked.open(Axis::Weapons) {
            let free = |&w: &usize| w != p.weapon && of.weapons[w][0].tier != Rarity::Limited;
            for weapon in (0..of.weapons.len()).filter(free) {
                let refinement = if ranked { 0 } else { p.refinement.min(of.weapons[weapon].len() - 1) };
                out.push(Pick { weapon, refinement, ..p });
            }
        }
        if asked.open(Axis::Substats) && p.high_subs {
            out.push(Pick { high_subs: false, ..p });
        }
        out
    }

    // A build, on each of the mainstats that are compared, the best first.
    fn list(&mut self, picks: &[Pick]) -> Tried<()> {
        let compared: Vec<usize> = (0..picks.len()).filter(|&i| self.compares(Axis::Mainstats, i, picks[i])).collect();
        if compared.is_empty() {
            self.rows.push(picks.to_vec());
            return Ok(());
        }
        let fought = self.search.fought(picks)?;
        let on = |(i, &p): (usize, &Pick)| match compared.contains(&i) {
            true => self.search.ranked(i, p, &fought).into_iter().map(|mainstat| Pick { mainstat, ..p }).collect(),
            false => vec![p],
        };
        self.rows.extend(product(&picks.iter().enumerate().map(on).collect::<Vec<Picks>>()));
        Ok(())
    }
}
impl Search<'_> {
    // What the cost buys everybody, on their first set.
    fn first_builds(&self) -> Picks {
        let first = |i: usize| {
            let of = self.team[i].of;
            let holds = !self.cost.main_only || self.team[i].main_dps;
            self.bought(i, self.cost.weapon(of, holds), self.sets(i).first().copied().unwrap_or(0), holds)
        };
        (0..self.team.len()).map(first).collect()
    }
}
