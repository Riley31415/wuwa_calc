use super::loadout::{Loadout, Pick};
use crate::engine::fight::{Fight, Member, Stop};
use crate::engine::stats::Cast;
use crate::engine::tunebreak::{BASE_RESISTANCE, TUNE_BREAK, TUNE_BREAK_ENEMY};

const SECTIONS: usize = 4;

pub struct Run {
    pub seconds: f64,
    pub dps: f64,
    // Each member's, then the Tune Break's.
    pub by_source: Vec<f64>,
    pub sections: Vec<f64>,
    // The constant ER each wore, and the least that fills every Liberation.
    pub er: Vec<(f64, f64)>,
    pub hits: usize,
    pub log: Vec<String>,
}

struct Wearer {
    of: &'static Loadout,
    pick: Pick,
    need: f64,
    // Keeps a rerun from undoing what a Liberation that fell short asked for.
    least: i32,
}
impl Wearer {
    fn rolls(&self) -> i32 {
        let spread = self.pick.spread(self.of);
        let (base, need) = (spread.tiers[0].rolls, self.need.max(self.of.min_er));
        if need == 0.0 {
            return base;
        }
        let missing = need - self.pick.constant_er(self.of, 0);
        base + ((missing / spread.er_roll).ceil() as i32).max(0)
    }
    fn tier(&self) -> usize {
        self.pick.spread(self.of).tier(self.rolls().max(self.least))
    }
}

// Plays a team's rotations, on the fewest ER substats that keep every Liberation on time.
pub fn run_team(team: &[(&'static Loadout, Pick)], logged: bool) -> Result<Run, String> {
    let mut wearers: Vec<Wearer> = team.iter().map(|&(of, pick)| Wearer { of, pick, need: 0.0, least: 0 }).collect();
    let mut measured = false;
    loop {
        let tiers: Vec<usize> = wearers.iter().map(Wearer::tier).collect();
        match fight(&wearers, &tiers, logged) {
            Err(Stop::Energy { who, need }) => {
                let w = &mut wearers[who];
                w.need = w.need.max(need);
                w.least = w.rolls();
            }
            Err(Stop::Invalid(why)) => return Err(why),
            Ok(run) => {
                if !measured {
                    measured = true;
                    wearers.iter_mut().zip(&run.er).for_each(|(w, er)| w.need = er.1);
                }
                if wearers.iter().zip(&tiers).all(|(w, &tier)| w.tier() == tier) {
                    return Ok(run);
                }
            }
        }
    }
}

fn fight(wearers: &[Wearer], tiers: &[usize], logged: bool) -> Result<Run, Stop> {
    let member = |(w, &tier): (&Wearer, &usize)| {
        let moves = &w.of.kit().sets[w.pick.set].moves;
        let mut m = Member::new(w.of.resonator, moves, w.pick.stats(w.of, tier));
        m.er.constant = w.pick.constant_er(w.of, tier);
        m.er.guard = tier + 1 < w.pick.spread(w.of).tiers.len();
        m
    };
    let mut f = Fight::new(wearers.iter().zip(tiers).map(member).collect());
    f.log = logged.then(Vec::new);
    for (who, w) in wearers.iter().enumerate() {
        w.pick.gear(w.of).for_each(|gear| f.equip(who, gear));
    }
    f.equip(f.enemy(), &TUNE_BREAK_ENEMY);
    f.equip(f.enemy(), &BASE_RESISTANCE);
    let rotation = |w: &Wearer| &w.of.kit().sets[w.pick.set].rotations[w.pick.sequence][w.pick.rotation];
    let rotations: Vec<_> = wearers.iter().map(rotation).collect();
    let played = f.play_rotations(&rotations, SECTIONS);
    if let Some(stop) = f.stop {
        return Err(stop);
    }

    let mut by_source = vec![0.0; wearers.len() + 1];
    let mut sections = vec![0.0; played.starts.len()];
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
        let source = if row.press.is(&TUNE_BREAK) { wearers.len() } else { hit.who };
        by_source[source] += hit.avg;
        sections[k] += hit.avg;
    }
    let seconds = played.end as f64 / 60.0;
    by_source.iter_mut().for_each(|n| *n /= seconds);
    Ok(Run {
        seconds,
        dps: by_source.iter().sum(),
        by_source,
        sections,
        er: f.members.iter().map(|m| (m.er.constant, m.er.worst)).collect(),
        hits: f.damage.len(),
        log: f.log.unwrap_or_default(),
    })
}
