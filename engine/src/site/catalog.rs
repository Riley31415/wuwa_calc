use std::collections::BTreeSet;

use serde_json::{Value, json};

use crate::echoes::mainstats::Main;
use crate::echoes::substats::{ALL, Spread};
use crate::engine::action::Action;
use crate::engine::effect::{Change, E, Effect};
use crate::engine::levels::{DOT, ENEMY_DEF, OWN_DEF, RESONATOR_LEVEL, TUNE};
use crate::engine::mechanics::MAX_OFFTUNE;
use crate::engine::resonator::{INNATE, Resonator};
use crate::engine::stats::StatLine;
use crate::gear::{Weapons, echo_id, sonata_id};
use crate::resonators::LOADOUTS;
use crate::resonators::electro::{lumi::LUMI_RESONATOR, yuanwu::YUANWU_RESONATOR};
use crate::resonators::fusion::chixia::CHIXIA_RESONATOR;
use crate::resonators::glacio::youhu::YOUHU_RESONATOR;
use crate::resonators::teams::{TEAMS, Team};
use crate::solve::cost::{COSTS, DEFAULT_COST};
use crate::solve::loadout::{EchoSet, Loadout};

// Known, with no loadout to play.
static KITLESS: [&Resonator; 4] = [&CHIXIA_RESONATOR, &LUMI_RESONATOR, &YOUHU_RESONATOR, &YUANWU_RESONATOR];

fn lines(stats: &[StatLine]) -> Value {
    stats.iter().map(|(stat, value, tag)| json!([*stat as u8, value, tag.0])).collect()
}
// The names of every buff a piece of gear is written to give, and of those they give in turn.
#[derive(Default)]
struct Given {
    seen: Vec<*const Effect>,
    names: BTreeSet<&'static str>,
}
impl Given {
    fn by(effect: &'static Effect, actions: &[&'static Action]) -> BTreeSet<&'static str> {
        let mut all = Given::default();
        all.walk(effect);
        actions.iter().for_each(|a| all.walk(a.press().effect));
        all.names
    }
    fn walk(&mut self, effect: &'static Effect) {
        if self.seen.iter().any(|&seen| std::ptr::eq(seen, effect)) {
            return;
        }
        self.seen.push(effect);
        let ticks = match effect.tick.map(|tick| tick.fire) {
            Some(crate::engine::prelude::Fire::Change(changes)) => changes,
            _ => &[],
        };
        let hooks: [&'static [Change]; 9] = [
            effect.at_start,
            effect.at_cast,
            effect.grants,
            effect.at_hit,
            effect.after_hit,
            effect.at_end,
            effect.at_every_cast,
            effect.at_every_hit,
            ticks,
        ];
        for change in hooks.into_iter().flatten() {
            for given in change.gives {
                self.names.insert(given.effect.name);
                self.walk(given.effect);
            }
            change.plays.iter().for_each(|a| self.walk(a.press().effect));
        }
    }
}
// Its name, what it always gives, and the buffs that are its doing.
fn piece(id: Option<u32>, effect: &'static Effect, always: &[StatLine], actions: &[&'static Action]) -> Value {
    let own = if effect.constant() { effect.stats } else { &[] };
    let given = Given::by(effect, actions).into_iter().filter(|name| !name.is_empty()).collect::<Vec<_>>();
    json!({ "id": id, "name": effect.name, "stats": lines(&[always, own].concat()), "gives": given })
}
fn worn(effect: E) -> Value {
    piece(None, effect, &[], &[])
}

fn resonator(r: &'static Resonator) -> Value {
    let own = [r.talents(), r.inherents[0], r.inherents[1]];
    json!({
        "id": r.id, "name": r.name, "element": r.element().0, "weapon": r.weapon() as u8, "tier": r.tier as u8,
        "maxEnergy": r.max_energy(), "maxForte": r.max_forte(), "stats": lines(&[r.stats(), INNATE].concat()),
        "gear": own.into_iter().filter(|g| !g.name.is_empty()).map(worn).collect::<Value>(),
        "matrix": r.matrix.map(worn),
    })
}
// By how many ER rolls it has: its lines from the most wanted, each with how many rolls it is of.
fn spread(of: &Spread, high: bool) -> Value {
    let rolls = |&(stat, value, tag): &StatLine| {
        let one = ALL.into_iter().map(|sub| sub.line(high)).find(|line| (line.0, line.2) == (stat, tag)).unwrap();
        json!([stat as u8, one.1, tag.0, (value / one.1).round()])
    };
    of.tiers.iter().map(|t| json!({ "er": t.rolls, "rolls": t.lines.iter().map(rolls).collect::<Value>() })).collect()
}

fn loadout(of: &'static Loadout) -> Value {
    let kit = of.kit();
    let weapon = |(k, ranks): (usize, &&'static Weapons)| {
        let rank = |j: usize| {
            let mut one = piece(Some(ranks[j].id), &ranks[j].effect, &[], &[]);
            one["label"] = json!(of.weapon_name(k, j));
            one["rank"] = json!(ranks[j].rank);
            one
        };
        json!({
            "id": ranks[0].id, "name": ranks[0].effect.name, "tier": ranks[0].tier as u8,
            "ranks": (0..ranks.len()).map(rank).collect::<Value>(),
        })
    };
    let set = |(k, set): (usize, &'static EchoSet)| {
        let slot = &set.mainslot;
        let sonata = |g: E| {
            let named = g.name.rsplit_once(' ').map_or(g.name, |(name, _)| name);
            piece(sonata_id(named), g, &[], &[])
        };
        json!({
            "label": of.set_name(k),
            "mainslot": piece(echo_id(slot.effect.name), &slot.effect, slot.stats, slot.actions),
            // By how many pieces of each are worn, and what the first two of five give.
            "sonatas": set.worn.iter().filter_map(|&(s, n)| s.at(n)).map(sonata).collect::<Value>(),
            "two": set.worn.iter().find(|(_, n)| *n == 5).map(|(s, _)| sonata(&s.two)),
            "requires": set.requires.iter().map(|r| r.id).collect::<Vec<_>>(),
            "mainstats": of.fitting(k).collect::<Vec<_>>(),
        })
    };
    let slots = |mains: &Vec<Main>| mains.iter().map(|&m| m as u8).collect::<Vec<_>>();
    json!({
        "id": of.id,
        "resonator": resonator(of.resonator),
        "mode": of.mode.map(worn),
        "sequences": of.resonator.sequences.iter().map(|&g| worn(g)).collect::<Value>(),
        "weapons": of.weapons.iter().enumerate().map(weapon).collect::<Value>(),
        "sets": of.sets.iter().enumerate().map(set).collect::<Value>(),
        "mainstats": kit.mainstats.iter().map(slots).collect::<Value>(),
        // Where the mainstats begin that only who falls short of Energy is offered.
        "fallbacks": kit.fallbacks,
        "substats": [spread(&kit.substats, false), spread(&kit.high_substats, true)],
        // How many there are at each sequence.
        "rotations": kit.sets[0].rotations.iter().map(Vec::len).collect::<Vec<_>>(),
        "minEr": of.min_er,
        "minCritRate": of.min_crit_rate,
    })
}

// All there is to pick from.
pub fn catalog() -> Value {
    let team = |t: &Team| -> Value {
        let members: Value = t.members.iter().map(|m| json!([m.of.id, m.main_dps])).collect();
        json!({ "members": members, "shown": t.shown })
    };
    let main = |m: &Main| json!({ "name": m.name(), "cost": m.cost(), "stats": lines(&m.lines()) });
    json!({
        "loadouts": LOADOUTS.iter().map(|l| loadout(l)).collect::<Value>(),
        "kitless": KITLESS.iter().map(|r| resonator(r)).collect::<Value>(),
        "teams": TEAMS.iter().map(team).collect::<Value>(),
        "mains": Main::ALL.iter().map(main).collect::<Value>(),
        "costs": COSTS.iter().map(|c| json!({ "name": c.name, "mainOnly": c.main_only })).collect::<Value>(),
        "defaultCost": DEFAULT_COST.name,
        "fight": {
            "level": RESONATOR_LEVEL, "ownDef": OWN_DEF, "enemyDef": ENEMY_DEF, "maxOfftune": MAX_OFFTUNE, "dot": DOT, "tune": TUNE,
        },
    })
}
