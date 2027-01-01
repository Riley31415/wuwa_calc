use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

use serde_json::Value;

use super::super::kit::Join;
use super::super::pairs;
use super::Answer::{Asks, Known};
use super::{Answer, Asked, Maker, What, last_stage, millis, montage, unsaid, worded, world};

#[path = "holders.rs"]
mod holders;
pub use holders::Rows;
use holders::{Holders, Of};

// `buttons::Word` of the engine.
const WIDTH: usize = 64;
// The events a table is made for, as the engine names them.
const EVENTS: [(&str, &str); 14] = [
    ("Basic press", "BasicPress"),
    ("Basic hold", "BasicHold"),
    ("Basic release", "BasicRelease"),
    ("Skill press", "SkillPress"),
    ("Skill hold", "SkillHold"),
    ("Skill release", "SkillRelease"),
    ("Liberation press", "LiberationPress"),
    ("Liberation hold", "LiberationHold"),
    ("Liberation release", "LiberationRelease"),
    ("Jump press", "JumpPress"),
    ("Dodge press", "DodgePress"),
    ("Dodge hold", "DodgeHold"),
    ("Dodge release", "DodgeRelease"),
    ("Swap in", "SwapIn"),
];
// The skills the engine's own dodges stand for, by the first of each.
const DODGES: [(i64, &[i64]); 3] =
    [(100001, &[100001, 100002]), (100003, &[100003, 100004]), (100005, &[100005, 100006, 100007])];

// What a bit of the word says, by its code in the engine. Those the fight works out for nothing come first.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Debug)]
enum Bit {
    Ground,
    Window,
    Over,
    Held(i64),
    // By its name, for what the plays put up.
    Up(String),
}
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Debug)]
enum Giver {
    Held(String, i64),
    Bar(String, i64),
    // The stage behind this skill's is open, so long after its cast.
    Stage(i64, i64, i64, i64),
    Spent(String),
    // So many of a tag, by the buffs that hold it up.
    Kept(Of, i64),
    // The player's: where the stick is, whether they aim.
    Player,
    Unknown(String),
}
#[derive(Clone)]
struct Asking {
    bit: Bit,
    givers: Vec<Giver>,
}
enum Said {
    Always(bool),
    Asks(Asking, bool),
}
type Spans = Vec<(i64, i64)>;
struct Made {
    asks: Vec<Asking>,
    // Where each bit stands in each play, by the skill and the montage.
    plays: BTreeMap<String, Vec<(i64, i64, usize)>>,
}
pub struct Tables {
    pub code: String,
    // What the tables ask that nothing answers, with the branches that do.
    pub unknown: BTreeMap<String, Vec<String>>,
    pub bits: usize,
    pub rows: usize,
}
struct Row {
    event: &'static str,
    at: usize,
    need: Vec<usize>,
    not: Vec<usize>,
    gives: String,
}

impl Made {
    fn bit(&mut self, asking: Asking) -> usize {
        let known = self.asks.iter().position(|of| of.bit == asking.bit);
        known.unwrap_or_else(|| {
            self.asks.push(asking);
            self.asks.len() - 1
        })
    }
    fn stand(&mut self, bit: usize, up: BTreeMap<String, Spans>) {
        for (key, spans) in up {
            let of = self.plays.entry(key).or_default();
            let new = spans.into_iter().map(|(from, to)| (from, to, bit));
            new.for_each(|span| of.extend((!of.contains(&span)).then_some(span)));
        }
    }
}

const FOREVER: i64 = i64::MAX;

impl<'a> Maker<'a> {
    pub fn tables(&self, shared: &Value, presses: &[String]) -> Tables {
        let mut made = Made { asks: Vec::new(), plays: BTreeMap::new() };
        for bit in [Bit::Ground, Bit::Window, Bit::Over] {
            made.bit(Asking { bit, givers: vec![] });
        }
        let mut rows: Vec<Row> = Vec::new();
        let blueprints: Vec<_> = pairs(self.of.inputs).filter(|(name, _)| *name != "tags").collect();
        for (event, named) in EVENTS {
            for (nth, (name, blueprint)) in blueprints.iter().enumerate().rev() {
                let form = (nth > 0).then(|| {
                    let said = self.said(&format!("form({name})")).unwrap_or_else(|| unsaid(format!("form({name})")));
                    self.said_by(said, name)
                });
                if form.is_some() && event == "Swap in" && blueprint[event].is_null() {
                    continue;
                }
                let list =
                    if blueprint[event].is_null() { &shared["BP_InputComponent"][event] } else { &blueprint[event] };
                let before = rows.len();
                for (at, way) in list.as_array().into_iter().flatten().enumerate() {
                    self.rows(&mut made, &mut rows, (event, named), at, way, form.as_ref());
                }
                if form.is_some() && (rows.len() > before || !blueprints[0].1[event].is_null()) {
                    let nothing = serde_json::json!({ "command": "nothing" });
                    self.rows(&mut made, &mut rows, (event, named), usize::MAX, &nothing, form.as_ref());
                }
            }
        }
        self.windows(&mut made);
        self.fill_forms(&mut made);
        // What the kit has no press for is never cast, and never on cooldown.
        for of in &mut made.asks {
            of.givers.retain(|giver| !matches!(giver, Giver::Spent(press) if !presses.contains(press)));
        }
        self.written(made, rows)
    }
    // A branch as rows: one for each way its conditions are met, and for each stage it can give.
    fn rows(
        &self,
        made: &mut Made,
        rows: &mut Vec<Row>,
        (event, named): (&str, &'static str),
        at: usize,
        way: &Value,
        form: Option<&Said>,
    ) {
        let when = way["when"].as_array().map(Vec::as_slice).unwrap_or_default();
        for (gives, stage) in self.gives(way) {
            'ways: for when in self.either(when) {
                let mut row = Row { event: named, at, need: vec![], not: vec![], gives: gives.clone() };
                let asked =
                    when.iter().map(|of| self.asking(of, event)).chain(stage.as_ref().map(|s| self.asking(s, event)));
                let form = form.map(|of| match of {
                    Said::Always(yes) => Said::Always(*yes),
                    Said::Asks(of, stands) => Said::Asks(of.clone(), *stands),
                });
                for said in form.into_iter().chain(asked) {
                    match said {
                        Said::Always(true) => (),
                        Said::Always(false) => continue 'ways,
                        Said::Asks(asking, stands) => {
                            let bit = made.bit(asking);
                            if let Bit::Up(name) = made.asks[bit].bit.clone() {
                                let up = self.up(&name);
                                made.stand(bit, up);
                            }
                            let (to, other) =
                                if stands { (&mut row.need, &row.not) } else { (&mut row.not, &row.need) };
                            if other.contains(&bit) {
                                continue 'ways;
                            }
                            to.push(bit);
                        }
                    }
                }
                rows.push(row);
            }
        }
    }
    // What it gives, the furthest stage first, each with what that one asks.
    fn gives(&self, way: &Value) -> Vec<(String, Option<Vec<Value>>)> {
        let skill = |id: i64| match self.kit.joins.get(&format!("skill({id})")) {
            Some(Join::Skill(twin)) => format!("Gives::Skill({twin})"),
            _ => format!("Gives::Skill({id})"),
        };
        if let Some(first) = way["nextStageOf"].as_i64() {
            let mut stages = vec![(first, None)];
            while let Some(next) = self.stage_after(stages[0].0).filter(|next| stages.iter().all(|(of, _)| of != next))
            {
                let open = vec!["stage".into(), stages[0].0.into()];
                stages.insert(0, (next, Some(open)));
            }
            return stages.into_iter().map(|(id, open)| (skill(id), open)).collect();
        }
        if let (Some(tag), Some(first)) = (way["plusCount"].as_i64(), way["skill"].as_i64()) {
            let later = (first + 1..=last_stage(way)).rev().filter(|stage| self.skills.contains_key(stage));
            let least = |stage: i64| vec!["count".into(), tag.into(), ">=".into(), (stage - first).into()];
            let stages = later.map(|stage| (skill(stage), Some(least(stage))));
            return stages.chain([(skill(first), None)]).collect();
        }
        let command =
            way["command"].as_str().map(|of| if of == "nothing" { "Gives::Nothing" } else { "Gives::Command" });
        vec![(way["skill"].as_i64().map_or(command.unwrap_or("Gives::Unread").into(), skill), None)]
    }
    fn asking(&self, asked: &[Value], event: &str) -> Said {
        let word = asked[0].as_str().unwrap();
        let id = || asked[1].as_i64().unwrap();
        let plain = |bit: Bit| Said::Asks(Asking { bit, givers: vec![] }, true);
        let named = |name: String| self.asks_up(name);
        match word {
            "not" => self.asking(&asked[1..], event).turned(),
            "ground" => plain(Bit::Ground),
            "tag" if self.kit.joins.get(&format!("tag({})", id())) == Some(&Join::Grounded) => plain(Bit::Ground),
            "air" => plain(Bit::Ground).turned(),
            "window" => plain(Bit::Window),
            "ended" => plain(Bit::Over),
            "held" => {
                let n = millis(&asked[2]).unwrap();
                match asked[1].as_str().unwrap() {
                    ">=" => plain(Bit::Held(n)),
                    ">" => plain(Bit::Held(n + 1)),
                    "<" => plain(Bit::Held(n)).turned(),
                    _ => plain(Bit::Held(n + 1)).turned(),
                }
            }
            "tag" => named(format!("tag({})", id())),
            "count" | "buff" => {
                let n = asked[3].as_i64().unwrap();
                let (least, stands) = match asked[2].as_str().unwrap() {
                    ">=" => (n, true),
                    ">" => (n + 1, true),
                    "<" => (n, false),
                    _ => (n + 1, false),
                };
                if least <= 0 { Said::Always(stands) } else { named(format!("{word}({}, {least})", id())).when(stands) }
            }
            "stage" => named(format!("stage({})", id())),
            "next stage" => {
                let next = self.stage_after(id()).map_or(-1.0, |next| next as f64);
                let is = |has: f64| super::is_met(has, asked[2].as_str().unwrap(), asked[3].as_f64().unwrap());
                match (is(next), is(0.0)) {
                    (true, false) => named(format!("stage({})", id())),
                    (false, true) => named(format!("stages({})", id())).turned(),
                    (is_met, _) => Said::Always(is_met),
                }
            }
            "playing" => named(format!("playing({})", id())),
            // Asked by the fight, as the presses have it.
            "stamina" => Said::Always(asked[1].as_str().unwrap().starts_with('>')),
            "energy" if event.starts_with("Liberation") => {
                Said::Always(asked[asked.len() - 2].as_str().unwrap().starts_with('>'))
            }
            "every" => {
                self.said_by(self.join(&self.every(id()).unwrap()[asked[2].as_u64().unwrap() as usize]).unwrap(), "")
            }
            of if of.starts_with("forte") => self.said_by(self.bar(of, &asked[1..]), ""),
            "moving" | "aiming" | "stick" if !self.kit.joins.contains_key(word) => {
                let name = asked.iter().map(|of| of.to_string().replace('"', "")).collect::<Vec<_>>().join(" ");
                Said::Asks(Asking { bit: Bit::Up(name), givers: vec![Giver::Player] }, true)
            }
            _ => {
                let said = worded(asked);
                let of = self.said(&said).or_else(|| world(asked, None).map(Known));
                self.said_by(of.unwrap_or_else(|| unsaid(&*said)), "")
            }
        }
    }
    // An answer of the presses' as a bit: a state of the kit's, a bar, or what nobody says.
    fn said_by(&self, of: Answer, whose: &str) -> Said {
        match of {
            Known(yes) => Said::Always(yes),
            Asks(Asked { what, stands }) => {
                let (name, giver) = match what {
                    What::Held(effect, n) => (format!("{effect} {n}"), Giver::Held(effect, n)),
                    What::Least(bar, n) => (format!("{bar} {n}"), Giver::Bar(bar, n)),
                    What::Unsaid(why) => (format!("{why}{whose}"), Giver::Unknown(why)),
                };
                Said::Asks(Asking { bit: Bit::Up(name), givers: vec![giver] }, stands)
            }
        }
    }
    // What opens the stage behind this skill's: the kit's state for it, or its window.
    fn stage_giver(&self, id: i64) -> Option<Giver> {
        let of = format!("skill({id})");
        let is_no = self.said(&of).is_some_and(|of| matches!(of, Known(false)));
        let state = self.effect(&[of]).map(|of| Giver::Held(of, 1));
        state.filter(|_| !is_no).or_else(|| {
            let mut windows = self.skills.get(&id)?.iter().map(|key| &self.play(key)["nextWindow"]);
            let window = windows.find(|of| of.is_array())?;
            Some(Giver::Stage(id, self.stage_after(id)?, window[0].as_i64()?, window[1].as_i64()?))
        })
    }
    // A tag, a count of it, a buff, a skill or a stage: who puts it up beside the plays.
    fn asks_up(&self, name: String) -> Said {
        let (word, of) = name.trim_end_matches(')').split_once('(').unwrap();
        let numbers: Vec<i64> = of.split(", ").map(|n| n.parse().unwrap()).collect();
        let (id, least) = (numbers[0], numbers.get(1).copied().unwrap_or(1));
        let asks = |givers: Vec<Giver>| Said::Asks(Asking { bit: Bit::Up(name.clone()), givers }, true);
        let effect = |rows: &[String]| self.effect(rows).map(|of| Giver::Held(of, least));
        match word {
            "playing" => return asks(vec![]),
            "stage" => return asks(vec![self.stage_giver(id).unwrap_or(Giver::Unknown(name.clone()))]),
            // Any stage of the chain that starts there.
            "stages" => {
                let mut chain = vec![id];
                while let Some(next) = self.stage_after(chain[chain.len() - 1]).filter(|next| !chain.contains(next)) {
                    chain.push(next);
                }
                chain.pop();
                let opens = chain.into_iter().map(|id| self.stage_giver(id).unwrap_or(Giver::Unknown(name.clone())));
                return asks(opens.collect());
            }
            "buff" => {
                if let Some(answer) = self.said(&format!("buff({id})")) {
                    return self.said_by(answer, "");
                }
                let given = effect(&[format!("buff({id})")]).map(|of| vec![of]);
                return asks(given.unwrap_or_else(|| Self::held_by(self.holders(Of::Buff(id)), &name, least)));
            }
            _ => (),
        }
        let joins = [format!("tag({id})"), format!("count({id})")];
        let join = joins.iter().find_map(|of| self.kit.joins.get(of));
        let is_own = join == Some(&Join::Own);
        let by = &self.of.tags[id.to_string()];
        if let Some(is) = by["fight"].as_bool() {
            return Said::Always(is);
        }
        // A kit writes a press by hand where its plays give the tag: they still do.
        let is_given = self.buffs_of(id).iter().any(|buff| self.is_given(&buff.to_string()));
        let is_played = is_given || ["skills", "plays", "added"].iter().any(|kind| !by[*kind].is_null());
        let is_no = join.is_some_and(|join| matches!(self.join(join), Some(Known(false))));
        if let Some(join) = join.filter(|_| !is_own && !(is_no && is_played)) {
            return match self.join(join) {
                Some(Asks(Asked { what: What::Held(of, _), stands })) => {
                    self.said_by(Asks(Asked { what: What::Held(of, least), stands }), "")
                }
                Some(Asks(Asked { what: What::Least(bar, one), stands })) => {
                    let of = What::Least(bar, if word == "count" { one * least } else { one });
                    self.said_by(Asks(Asked { what: of, stands }), "")
                }
                Some(answer) => self.said_by(answer, ""),
                None => asks(vec![Giver::Unknown(joins[0].clone())]),
            };
        }
        let ids = |kind: &str| by[kind].as_array().into_iter().flatten().filter_map(Value::as_i64).collect::<Vec<_>>();
        let rows: Vec<String> =
            self.buffs_of(id).iter().map(|id| format!("buff({id})")).chain([format!("tag({id})")]).collect();
        let mut givers: Vec<Giver> = Vec::new();
        if let Some(of) = effect(&rows).filter(|_| !is_own && !self.is_shared(id)) {
            givers.push(of);
        } else {
            let holders = self.holders(Of::Tag(id));
            let is_read = holders.is_some() || is_no && !is_given;
            if holders.is_some() {
                let held = Self::held_by(holders, &format!("tag({id})"), least);
                let is_said = is_own || is_no;
                givers.extend(held.into_iter().filter(|of| !is_said || !matches!(of, Giver::Unknown(_))));
            }
            if by["player"] == true {
                givers.push(Giver::Player);
            } else if !is_read && ["abilities", "blueprints", "code"].iter().any(|kind| !by[*kind].is_null()) {
                givers.push(Giver::Unknown(format!("tag({id})")));
            }
            for skill in ids("cooldowns") {
                let press = self.items(skill).into_iter().next();
                givers.push(press.map_or(Giver::Unknown(format!("tag({id})")), Giver::Spent));
            }
        }
        if givers.is_empty() && self.up(&name).is_empty() { Said::Always(false) } else { asks(givers) }
    }
    // Whether a play leaves it behind for the ones after it, until its buff ends. One that a bar holds up is the kit's to say.
    fn is_kept(&self, id: i64) -> bool {
        let buffs = self.of.tags[id.to_string()]["buffs"].as_array().into_iter().flatten();
        if buffs.into_iter().any(|buff| self.of.buffs[buff.to_string()]["on"] == "bar") {
            return false;
        }
        let mut added = pairs(&self.of.tags[id.to_string()]["added"]).filter_map(|(_, spans)| spans.as_array());
        added.any(|spans| spans.iter().any(|span| span[1].is_null()))
    }
    fn is_given(&self, buff: &str) -> bool {
        pairs(self.of.plays).any(|(_, play)| {
            let kinds = ["start", "while", "at", "end", "held"].iter();
            let mut ids = kinds.flat_map(|kind| play["gives"][*kind].as_array().into_iter().flatten());
            ids.any(|of| {
                of.to_string() == buff || of.as_array().is_some_and(|of| of.iter().any(|n| n.to_string() == buff))
            })
        })
    }
    // Whether the kit has one state for this tag and for others that plays leave behind: it says of none which it is.
    fn is_shared(&self, id: i64) -> bool {
        let state = |id: &str| {
            let buffs = self.of.tags[id]["buffs"].as_array().into_iter().flatten();
            self.effect(&buffs.map(|id| format!("buff({id})")).chain([format!("tag({id})")]).collect::<Vec<_>>())
        };
        let mut tags = pairs(self.of.tags).map(|(other, _)| other).filter(|other| **other != id.to_string());
        self.is_kept(id)
            && state(&id.to_string()).is_some_and(|own| {
                tags.any(|other| self.is_kept(other.parse().unwrap()) && state(other).as_ref() == Some(&own))
            })
    }
    fn held_by(of: Option<Holders>, why: &str, least: i64) -> Vec<Giver> {
        let unknown = Giver::Unknown(why.to_string());
        match of {
            None => vec![unknown],
            Some(of) if of.is_whole => vec![Giver::Kept(of.of, least)],
            Some(of) => vec![Giver::Kept(of.of, least), unknown],
        }
    }
    // Where the plays put it up: by the skill and the montage, or by the skill alone where it has none.
    fn up(&self, name: &str) -> BTreeMap<String, Spans> {
        let mut out: BTreeMap<String, Spans> = BTreeMap::new();
        let Some((word, of)) = name.strip_suffix(')').and_then(|of| of.split_once('(')) else { return out };
        let numbers: Vec<i64> = of.split(", ").filter_map(|n| n.parse().ok()).collect();
        let Some(&id) = numbers.first() else { return out };
        let least = numbers.get(1).copied().unwrap_or(1);
        if word == "playing" {
            out.extend(self.whole(id));
        }
        if !matches!(word, "tag" | "count") {
            return out;
        }
        let by = &self.of.tags[id.to_string()];
        if least == 1 {
            for skill in by["skills"].as_array().into_iter().flatten().filter_map(Value::as_i64) {
                out.extend(self.whole(skill));
            }
            for (key, spans) in pairs(&by["plays"]) {
                out.entry(key.clone()).or_default().extend(spans.as_array().into_iter().flatten().map(span));
            }
        }
        let rows: Vec<String> = self.buffs_of(id).iter().map(|id| format!("buff({id})")).collect();
        let is_own = self.kit.joins.get(&format!("tag({id})")) == Some(&Join::Own);
        if !is_own && !self.is_shared(id) && self.effect(&[rows, vec![format!("tag({id})")]].concat()).is_some() {
            // The kit's state comes with the press: until it is let go of, what the hold itself plays has it.
            let skill = |key: &str| key.split(' ').next().and_then(|of| of.parse::<i64>().ok());
            let charging = self.charging();
            let is_charge = |key: &str| skill(key).is_some_and(|of| charging.contains(&of));
            for (key, spans) in pairs(&by["added"]).filter(|(key, _)| least == 1 && is_charge(key)) {
                out.entry(self.key_of(key)).or_default().extend(spans.as_array().into_iter().flatten().map(span));
            }
            return out;
        }
        for (key, spans) in pairs(&by["added"]) {
            let mut starts: Spans =
                spans.as_array().into_iter().flatten().filter(|of| !of[1].is_null()).map(span).collect();
            starts.sort_unstable();
            // The export has them by the frames of the last form.
            let forms = self.forms(key);
            let last = forms.last().map_or(0, |of| of.1);
            if let Some(&(from, to)) = starts.get(least as usize - 1) {
                for (name, begins) in if forms.is_empty() { vec![(key.clone(), 0)] } else { forms } {
                    let on = |frame: i64| if frame == FOREVER { frame } else { frame + begins - last };
                    let of = out.entry(name).or_default();
                    of.extend((!of.contains(&(on(from), on(to)))).then_some((on(from), on(to))));
                }
            }
        }
        out
    }
    // The skills a held button plays that deal nothing, or that the data has no play of.
    fn charging(&self) -> BTreeSet<i64> {
        let blueprints = pairs(self.of.inputs).filter(|(name, _)| *name != "tags");
        let of_hold = blueprints.flat_map(|(_, of)| pairs(of)).filter(|(event, _)| event.ends_with("hold"));
        let given = of_hold.flat_map(|(_, rows)| rows.as_array().into_iter().flatten());
        let given = given.filter_map(|row| row["skill"].as_i64());
        let deals = |key: &&str| self.play(key)["hits"].is_array();
        given.filter(|skill| self.skills.get(skill).is_none_or(|keys| !keys.iter().any(deals))).collect()
    }
    // All of a skill, montage by montage, to where its last one stops.
    fn whole(&self, skill: i64) -> BTreeMap<String, Spans> {
        let mut out: BTreeMap<String, Spans> = BTreeMap::new();
        let keys = self.skills.get(&skill).map(Vec::as_slice).unwrap_or_default();
        for key in keys {
            let play = self.play(key);
            let ends =
                play["then"].as_i64().or(play["montageEnd"].as_i64()).unwrap_or(play["endSkill"].as_i64().unwrap_or(0));
            let ends = if montage(key).is_empty() { FOREVER } else { ends };
            out.entry(self.key_of(key)).or_default().push((0, ends));
            if play["input"] == "TuneBreak" {
                out.entry("break".into()).or_default().push((0, ends));
            }
        }
        for (first, all) in DODGES {
            if all.contains(&skill) {
                out.insert(first.to_string(), vec![(0, FOREVER)]);
            }
        }
        out
    }
    // Where each play's window stands: from its start where the engine has the frame it opens on, or from the end of the
    // play, for one that opens no sooner.
    fn windows(&self, made: &mut Made) {
        for (key, play) in pairs(self.of.plays) {
            let shuts = play["chainEnd"].as_i64();
            let Some(until) = shuts.or(play["montageEnd"].as_i64()) else { continue };
            let is_break = play["input"] == "TuneBreak";
            let opens = match (play["chainFrame"].as_i64(), shuts) {
                // The engine plays a break of its own.
                (Some(opens), _) => {
                    if is_break {
                        opens
                    } else {
                        0
                    }
                }
                (None, Some(_)) => play["endSkill"].as_i64().unwrap_or(0),
                (None, None) => until,
            };
            let breaks = is_break.then(|| "break".to_string());
            for name in [self.key_of(key)].into_iter().chain(breaks) {
                let of = made.plays.entry(name).or_default();
                of.retain(|(_, _, bit)| *bit != 1);
                of.push((opens, until, 1));
            }
        }
    }
    // The forms of a montage, each with the frame it starts on.
    fn forms(&self, name: &str) -> Vec<(String, i64)> {
        let of = pairs(self.of.plays).filter(|(key, _)| two_words(key) == name);
        of.map(|(key, play)| (self.key_of(key), play["starts"].as_i64().unwrap_or(0))).collect()
    }
    // What a play goes by: its skill and montage, or all of its key where that form starts on another frame.
    fn key_of(&self, key: &str) -> String {
        let name = two_words(key);
        let first = pairs(self.of.plays).find(|(of, _)| two_words(of) == name);
        if first.is_none_or(|(_, first)| first["starts"] == self.play(key)["starts"]) { name } else { key.into() }
    }
    // A form that goes by all of its key has what its montage has, but for the bits it has frames of its own for.
    fn fill_forms(&self, made: &mut Made) {
        let of_montage = made.plays.clone();
        for (key, spans) in &mut made.plays {
            let name = two_words(key);
            if name != *key {
                let own: Vec<usize> = spans.iter().map(|of| of.2).collect();
                spans.extend(of_montage.get(&name).into_iter().flatten().filter(|of| !own.contains(&of.2)));
            }
        }
    }
    fn written(&self, made: Made, rows: Vec<Row>) -> Tables {
        // Those the fight has to look for in its pools come last, bars behind effects.
        let cost = |of: &Asking| match of.givers.iter().max() {
            None => 0,
            Some(Giver::Bar(..)) => 2,
            Some(Giver::Player | Giver::Unknown(_)) => 3,
            Some(_) => 1,
        };
        let used = |bit: usize| rows.iter().any(|row| row.need.contains(&bit) || row.not.contains(&bit));
        let mut order: Vec<usize> = (0..made.asks.len()).filter(|&bit| bit < 3 || used(bit)).collect();
        order.sort_by_key(|&bit| (bit > 2, cost(&made.asks[bit])));
        assert!(order.len() <= WIDTH, "{}: {} conditions, and a word has {WIDTH} bits", self.of.id, order.len());
        let place = |bit: &usize| order.iter().position(|of| of == bit).unwrap();
        let word = |bits: &[usize]| format!("{:#x}", bits.iter().fold(0u64, |word, bit| word | 1 << place(bit)));
        let mut unknown: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for row in &rows {
            for bit in row.need.iter().chain(&row.not) {
                for giver in &made.asks[*bit].givers {
                    if let Giver::Unknown(why) = giver {
                        let of = unknown.entry(why.clone()).or_default();
                        let at = format!("{} {}", row.event, row.at);
                        of.extend((!of.contains(&at)).then_some(at));
                    }
                }
            }
        }
        let of_all = made.asks.iter().enumerate().filter(|(bit, _)| order.contains(bit)).flat_map(|(_, of)| &of.givers);
        let grouped =
            self.grouped(&of_all.filter_map(|of| if let Giver::Kept(of, _) = of { Some(*of) } else { None }).collect());
        let mut out = String::from("asks: &[");
        for bit in &order {
            let of = &made.asks[*bit];
            let bit = match &of.bit {
                Bit::Ground => "Bit::Ground".into(),
                Bit::Window => "Bit::Window".into(),
                Bit::Over => "Bit::Over".into(),
                Bit::Held(n) => format!("Bit::Held({n})"),
                Bit::Up(_) => "Bit::Up".to_string(),
            };
            let name = match &of.bit {
                Bit::Up(name) => name.clone(),
                other => format!("{other:?}").to_lowercase(),
            };
            let givers = of.givers.iter().map(|of| match of {
                Giver::Held(effect, n) => format!("Giver::Held(&{effect}, {n})"),
                Giver::Bar(bar, n) => format!("Giver::Bar(Kind::{bar}, {n}.0)"),
                Giver::Stage(skill, next, from, to) => format!("Giver::Stage({skill}, {next}, {from}, {to})"),
                Giver::Spent(press) => format!("Giver::Spent(&{press})"),
                Giver::Kept(of, n) => {
                    let (nth, counts) = grouped.places[of];
                    format!("Giver::Kept({nth}, {counts:#x}, {n})")
                }
                Giver::Player => "Giver::Player".into(),
                Giver::Unknown(why) => format!("Giver::Unknown({why:?})"),
            });
            let givers: Vec<String> = givers.collect();
            write!(out, "Ask {{ bit: {bit}, name: {name:?}, by: &[{}] }}, ", givers.join(", ")).unwrap();
        }
        out.push_str("], lists: &[");
        for (_, event) in EVENTS {
            let of: Vec<&Row> = rows.iter().filter(|row| row.event == event).collect();
            if of.is_empty() {
                continue;
            }
            write!(out, "(Event::{event}, &[").unwrap();
            for row in of {
                let at = if row.at == usize::MAX { "u16::MAX".into() } else { row.at.to_string() };
                write!(
                    out,
                    "Row {{ need: {}, not: {}, gives: {}, at: {at} }}, ",
                    word(&row.need),
                    word(&row.not),
                    row.gives
                )
                .unwrap();
            }
            out.push_str("]), ");
        }
        write!(out, "], kept: &[{}], plays: &[", grouped.kept.join(", ")).unwrap();
        for (key, spans) in &made.plays {
            let mut by: BTreeMap<(i64, i64), Vec<usize>> = BTreeMap::new();
            // One that ends as it starts is never up, but for a window: from its end on it is shut.
            let spans = spans.iter().filter(|(from, to, bit)| order.contains(bit) && (from < to || *bit == 1));
            spans.for_each(|&(from, to, bit)| by.entry((from, to)).or_default().push(bit));
            let to = |to: i64| if to == FOREVER { "i32::MAX".into() } else { to.to_string() };
            let spans: Vec<String> =
                by.iter().map(|((from, until), bits)| format!("({from}, {}, {})", to(*until), word(bits))).collect();
            write!(out, "({key:?}, &[{}]), ", spans.join(", ")).unwrap();
        }
        let charges: Vec<String> = self.charging().iter().map(i64::to_string).collect();
        let holds = ["Basic", "Skill", "Liberation"].map(|button| {
            let blueprint = pairs(self.of.inputs).find(|(name, _)| *name != "tags").map_or(&Value::Null, |(_, of)| of);
            super::holds_after(blueprint, button).to_string()
        });
        write!(out, "], charges: &[{}], holds_after: [{}]", charges.join(", "), holds.join(", ")).unwrap();
        Tables { code: out, unknown, bits: order.len(), rows: rows.len() }
    }
}
fn two_words(key: &str) -> String {
    key.split(' ').take(2).collect::<Vec<_>>().join(" ")
}
fn span(of: &Value) -> (i64, i64) {
    (of[0].as_i64().unwrap_or(0), of[1].as_i64().unwrap_or(FOREVER))
}
impl Said {
    fn turned(self) -> Said {
        self.when(false)
    }
    fn when(self, stands: bool) -> Said {
        match self {
            Said::Always(yes) => Said::Always(yes == stands),
            Said::Asks(of, was) => Said::Asks(of, was == stands),
        }
    }
}
