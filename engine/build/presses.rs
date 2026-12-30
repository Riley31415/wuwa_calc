use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use serde_json::Value;

use super::kit::{Join, Kit};
use super::{kind, pairs};

// What the data has of a resonator, by the files of `extract/data/`.
pub struct Data<'a> {
    pub id: &'a str,
    pub plays: &'a Value,
    pub inputs: &'a Value,
    pub names: &'a Value,
    pub tags: &'a Value,
    pub buffs: &'a Value,
    pub caps: &'a Value,
}
// A press of the data, as an item of `presses`.
pub struct Made {
    pub handle: String,
    pub skill: i64,
    pub code: String,
    // Another way to a press, or another input of it: it takes the rest from the static, as no const can.
    pub is_form: bool,
    // What the data asks for it that has no word here: such a press is the kit's to finish.
    pub unsaid: Vec<String>,
}

// The game's rows of the plain dodges and the perfect ones.
const DODGES: [(i64, &str); 3] = [(100001, "GROUND_DODGE"), (100003, "AIR_DODGE"), (PERFECT, "")];
const PERFECT: i64 = 100005;
// Each input of a kit's, and the events that give it in the order they are asked.
const BUTTONS: [On; 7] = [
    ("Basic", &["Basic press", "Basic release"]),
    ("BasicHold", &["Basic hold", "Basic release"]),
    ("Skill", &["Skill press", "Skill release"]),
    ("SkillHold", &["Skill hold", "Skill release"]),
    ("Liberation", &["Liberation press", "Liberation release"]),
    ("LiberationHold", &["Liberation hold", "Liberation release"]),
    ("Jump", &["Jump press"]),
];
const ARRIVAL: On = ("SwapIn", &["Swap in"]);
// `HOLD_BUFFER` of the engine.
const USUAL_HOLD: i64 = 12;

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
enum What {
    // An effect with so many stacks or more.
    Held(String, i64),
    // A bar with so much or more.
    Least(String, i64),
    Unsaid(String),
}
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
struct Asked {
    what: What,
    stands: bool,
}
type All = BTreeSet<Asked>;
#[derive(Clone)]
enum Answer {
    Known(bool),
    Asks(Asked),
}
use Answer::{Asks, Known};
impl Answer {
    fn turned(self) -> Answer {
        match self {
            Known(yes) => Known(!yes),
            Asks(of) => Asks(Asked { stands: !of.stands, ..of }),
        }
    }
}
fn asks(what: What) -> Answer {
    Asks(Asked { what, stands: true })
}
fn unsaid(what: impl Into<String>) -> Answer {
    asks(What::Unsaid(what.into()))
}
fn is_met(has: f64, sign: &str, n: f64) -> bool {
    match sign {
        ">=" => has >= n,
        ">" => has > n,
        "<" => has < n,
        "<=" => has <= n,
        "==" => has == n,
        _ => has != n,
    }
}

// Where an input is pressed: in or out of the window of a skill, or with nothing playing.
#[derive(Clone, Copy)]
struct Moment {
    skill: Option<i64>,
    window: bool,
    air: bool,
    held: i64,
}
// A skill, by the state that picks other montages of it: the end of their keys, none for the plain ones.
type Press<'a> = (i64, &'a str);
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Gives<'a> {
    Press(Press<'a>),
    Nothing,
    // A skill or a command that is no press here.
    Other,
}
// What an input gives where its conditions are met, and no entry before it is.
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
struct Entry<'a> {
    gives: Gives<'a>,
    asks: All,
}
// What is given with one skill playing or none, on the ground or in the air.
struct At<'a> {
    after: Option<i64>,
    air: bool,
    // How long the button was held, in milliseconds.
    held: i64,
    // Whether that skill lets the next one in before its end.
    opens: bool,
    entries: Vec<Entry<'a>>,
}
// The branches of one event in one blueprint; a form's last keeps the plain one's from being asked.
struct List<'a> {
    event: &'static str,
    ways: Vec<&'a Value>,
    form: Option<Asked>,
    is_last: bool,
}
impl List<'_> {
    // What letting go of a hold is, once its own skill plays.
    fn release(&self) -> Option<&'static str> {
        BUTTONS.iter().find(|(_, events)| events[0] == self.event && self.event.ends_with(" hold")).map(|of| of.1[1])
    }
}
type On = (&'static str, &'static [&'static str]);
// One way to a press: on the ground or in the air or either, after one of these skills (none: anything).
#[derive(Clone, PartialEq)]
struct Way {
    air: Option<bool>,
    after: BTreeSet<i64>,
    asks: All,
    // At the least, in milliseconds.
    held: i64,
}
impl Way {
    fn is_at(&self, after: Option<i64>, air: bool, held: i64) -> bool {
        self.air != Some(!air)
            && self.held == held
            && if let Some(after) = after { self.after.contains(&after) } else { self.after.is_empty() }
    }
}
struct Pressed<'a> {
    input: &'static str,
    press: Press<'a>,
    way: Way,
    level: i32,
    in_window: bool,
    unsaid: Vec<String>,
}

// The last skill a branch's count goes on to.
fn last_stage(way: &Value) -> i64 {
    let first = way["skill"].as_i64().unwrap();
    let below = |of: &&Value| of[0] == "count" && of[1] == way["plusCount"] && of[2] == "<";
    let most = way["when"].as_array().into_iter().flatten().find(below).and_then(|of| of[3].as_i64());
    way["upTo"].as_i64().unwrap_or(first + most.map_or(4, |n| n - 1))
}
// The end of a play's key, behind its skill and its montage.
fn tail(key: &str) -> &str {
    key.splitn(3, ' ').nth(2).unwrap_or_default()
}

pub struct Maker<'a> {
    of: Data<'a>,
    kit: &'a Kit,
    // The plays of each skill, by their keys.
    skills: HashMap<i64, Vec<&'a str>>,
    // The kit's presses that play each skill, in place of the data's.
    own: HashMap<i64, Vec<String>>,
    // Those it builds on the data's.
    built: HashMap<String, Vec<String>>,
    // The skills a count goes through, by its tag: the first and the last.
    stages: Vec<(i64, i64, i64)>,
    // What letting go of a hold gives while the hold's own skill plays, by its skill: that one, which deals nothing.
    charges: HashMap<i64, i64>,
    known: RefCell<HashMap<Vec<Entry<'a>>, Vec<Entry<'a>>>>,
    effects: RefCell<HashMap<String, Option<String>>>,
}

impl<'a> Maker<'a> {
    pub fn new(of: Data<'a>, kit: &'a Kit) -> Maker<'a> {
        let (mut skills, mut own, mut built) = (HashMap::new(), HashMap::new(), HashMap::new());
        for (key, _) in pairs(of.plays) {
            if let Ok(skill) = key.split(' ').next().unwrap().parse() {
                skills.entry(skill).or_insert_with(Vec::new).push(key.as_str());
            }
        }
        for (skill, name) in kit.plays() {
            own.entry(skill).or_insert_with(Vec::new).push(name.to_string());
        }
        for (handle, name) in kit.built_on() {
            built.entry(handle).or_insert_with(Vec::new).push(name.to_string());
        }
        let lists = pairs(of.inputs).filter(|(name, _)| *name != "tags").flat_map(|(_, events)| pairs(events));
        let ways = lists.filter_map(|(_, ways)| ways.as_array()).flatten();
        let stages = ways.filter_map(|way| {
            let first = way["skill"].as_i64()?;
            Some((way["plusCount"].as_i64()?, first, last_stage(way)))
        });
        let stages = stages.collect();
        let charges = charges(&of);
        Maker { stages, charges, of, kit, skills, own, built, known: RefCell::default(), effects: RefCell::default() }
    }
    fn play(&self, key: &str) -> &Value {
        &self.of.plays[key]
    }
    fn handle(&self, skill: i64) -> Option<&str> {
        self.of.names[skill.to_string()]["handle"].as_str()
    }
    // What the press of a skill goes by in the kit.
    fn items(&self, skill: i64) -> Vec<String> {
        // One names all its forms.
        let firsts = |of: &Vec<String>| of.iter().filter(|name| !self.kit.is_form(name, of)).cloned().collect();
        if let Some(own) = self.own.get(&skill) {
            return firsts(own);
        }
        let Some(handle) = self.handle(skill) else { return vec![] };
        if let Some(built) = self.built.get(handle) {
            return firsts(built);
        }
        if self.kit.has(handle) { vec![] } else { vec![handle.into()] }
    }
    // The states that pick other montages of a skill, each with what it asks.
    fn states(&self, skill: i64) -> Vec<(&'a str, &'a Value)> {
        let mut out: Vec<(&str, &Value)> = Vec::new();
        for &key in self.skills.get(&skill).into_iter().flatten() {
            let when = &self.of.plays[key]["when"];
            if !when.is_null() && !out.iter().any(|(_, of)| *of == when) {
                out.push((tail(key), when));
            }
        }
        out
    }
    // The montages one press of a skill runs through, less a run-up that is no more than its frames.
    fn chain(&self, (skill, state): Press, air: bool) -> (Vec<&'a str>, bool) {
        let all = self.skills.get(&skill).map(Vec::as_slice).unwrap_or_default();
        let montage = |key: &str| key.split(' ').nth(1).map(String::from);
        let midair = |key: &str| tail(key).split(' ').next() == Some("midair");
        let is_midair = air && all.iter().any(|key| tail(key) == "midair");
        let when =
            self.states(skill).into_iter().find(|(of, _)| *of == state && !state.is_empty()).map(|(_, when)| when);
        let is_of = |key: &&&str| when.is_some_and(|when| self.play(key)["when"] == *when);
        let of_state: Vec<&str> = all.iter().filter(is_of).copied().collect();
        let is_otherwise = |key: &&str| self.play(key)["otherwise"] == true;
        let of_state: Vec<&str> = if of_state.iter().all(is_otherwise) {
            of_state
        } else {
            of_state.into_iter().filter(|key| !is_otherwise(key)).collect()
        };
        let of_state: Vec<&str> = if of_state.iter().any(|key| midair(key) == air) {
            of_state.into_iter().filter(|key| midair(key) == air).collect()
        } else {
            of_state
        };
        let plain = |key: &&&str| {
            of_state.contains(key)
                || tail(key) == if is_midair { "midair" } else { "" }
                    && self.play(key)["otherwise"] != true
                    && self.play(key)["when"].is_null()
                    && !of_state.iter().any(|of| montage(of) == montage(key))
        };
        let plain: Vec<&str> = all.iter().filter(plain).copied().collect();
        let mut chain: Vec<&str> = Vec::new();
        // A montage that goes on behind the skill's end is a stand: no part of the press, and no other way to play it.
        let (mut at, mut has_ended, mut stands) = (None, false, 0);
        for &key in &plain {
            let play = self.play(key);
            if !chain.is_empty() && (at.is_none() || play["starts"].as_i64() != at) {
                continue;
            }
            if has_ended {
                stands += 1;
            } else {
                chain.push(key);
            }
            at = play["then"].as_i64();
            has_ended |= at > play["endSkill"].as_i64().or(at);
        }
        let is_whole = !chain.is_empty() && chain.len() + stands == plain.len();
        let runs_up = |key: &str| {
            const FRAMES: [&str; 11] = [
                "cast",
                "input",
                "starts",
                "then",
                "castPriority",
                "endSkill",
                "animPriority",
                "air",
                "lands",
                "onCast",
                "cooldownSeconds",
            ];
            let play = self.play(key);
            pairs(play).all(|(field, _)| FRAMES.contains(&field.as_str()))
                && pairs(&play["animPriority"]).all(|(_, level)| *level == play["castPriority"])
        };
        while chain.len() > 1
            && runs_up(chain[0])
            && ["castPriority", "onCast"].iter().all(|of| self.play(chain[0])[*of] == self.play(chain[1])[*of])
        {
            chain.remove(0);
        }
        (chain, is_whole)
    }

    // Whether a tag stands there, or what of the kit's says so.
    fn tag(&self, id: i64, at: Moment, gives: Option<i64>) -> Answer {
        if let Some(said) = self.said(&format!("tag({id})")) {
            return said;
        }
        let by = &self.of.tags[id.to_string()];
        let of = |kind: &str| by[kind].as_array().into_iter().flatten().filter_map(Value::as_i64).collect::<Vec<_>>();
        if at.skill.is_some_and(|skill| of("skills").contains(&skill) || self.holds_as_it_opens(skill, &by["plays"])) {
            return Known(true);
        }
        let rows: Vec<String> =
            of("buffs").iter().map(|id| format!("buff({id})")).chain([format!("tag({id})")]).collect();
        if let Some(effect) = self.effect(&rows) {
            return asks(What::Held(effect, 1));
        }
        if at.skill.is_some_and(|skill| self.adds(skill, by) > 0) {
            return Known(true);
        }
        // Its own cooldown is asked by the fight.
        if gives.is_some_and(|skill| of("cooldowns").contains(&skill)) {
            return Known(false);
        }
        let others = ["buffs", "cooldowns", "abilities", "blueprints", "code"];
        if others.iter().all(|kind| by[*kind].is_null()) { Known(false) } else { unsaid(format!("tag({id})")) }
    }
    // How many of a tag's buffs a skill leaves up as the next press comes on.
    fn adds(&self, skill: i64, by: &Value) -> usize {
        let Some(opens) = self.opens(skill).or_else(|| Some(self.last(skill, false)?.1)) else {
            // One with no montage has no end to come on behind.
            return by["added"][skill.to_string()].as_array().map_or(0, Vec::len);
        };
        let spans =
            self.chain((skill, ""), false).0.into_iter().filter_map(|key| by["added"][key].as_array()).flatten();
        spans.filter(|span| span[0].as_i64() <= Some(opens) && span[1].as_i64().is_none_or(|end| opens < end)).count()
    }
    // How often a tag is counted there, where the data says: a skill of several stages comes out at its own count.
    fn counted(&self, id: i64, at: Moment) -> Option<i64> {
        let Some(skill) = at.skill else { return Some(0) };
        let adds = self.adds(skill, &self.of.tags[id.to_string()]) as i64;
        let stages = self.stages.iter().find(|(tag, first, last)| *tag == id && (*first..=*last).contains(&skill));
        (adds > 0).then(|| stages.map_or(0, |(_, first, _)| skill - first) + adds)
    }
    fn holds_as_it_opens(&self, skill: i64, spans: &Value) -> bool {
        self.skills.get(&skill).into_iter().flatten().any(|key| {
            let opens = self.play(key)["chainFrame"].as_i64().or(self.play(key)["endSkill"].as_i64());
            let mut held = spans[*key].as_array().into_iter().flatten();
            held.any(|span| span[0].as_i64() <= opens && opens <= span[1].as_i64())
        })
    }
    // The kit's effect that stands for one of these rows.
    fn effect(&self, rows: &[String]) -> Option<String> {
        let mut known = self.effects.borrow_mut();
        known.entry(rows.join(",")).or_insert_with(|| self.kit.stands_for(rows).map(String::from)).clone()
    }
    // How many stacks of it there can be.
    fn most(&self, effect: &str) -> i64 {
        let of_row = |row: &str| self.of.buffs[row.strip_prefix("buff(")?.strip_suffix(')')?]["stacks"].as_i64();
        self.kit.max_stacks(effect, &of_row)
    }
    fn said(&self, what: &str) -> Option<Answer> {
        Some(match self.kit.joins.get(what)? {
            Join::Never => Known(false),
            Join::Always => Known(true),
            Join::Effect(name) => asks(What::Held(name.clone(), 1)),
            Join::Need(bar, least) => asks(What::Least(bar.clone(), *least as i64)),
        })
    }
    fn bar(&self, gauge: &str, of: &[Value]) -> Answer {
        let nth = gauge.trim_start_matches("forte").parse::<usize>().unwrap_or(1) - 1;
        let cap = self.of.caps[nth].as_f64().unwrap_or(0.0);
        let is_share = of[0] == "of its most";
        let (sign, n) =
            if is_share { (&of[1], of[2].as_f64().unwrap() * cap) } else { (&of[0], of[1].as_f64().unwrap()) };
        let bar = self.kit.bar(kind(gauge).unwrap());
        if is_share && cap == 0.0 || bar == "None" {
            return unsaid(gauge);
        }
        let least = |n: f64| asks(What::Least(bar.clone(), n as i64));
        match sign.as_str().unwrap() {
            "<=" if cap > 0.0 && n >= cap => Known(true),
            ">=" => least(n.ceil()),
            ">" => least(n.floor() + 1.0),
            "<" => least(n.ceil()).turned(),
            "<=" => least(n.floor() + 1.0).turned(),
            _ => unsaid(gauge),
        }
    }
    fn ask(&self, asked: &[Value], at: Moment, gives: Option<i64>, event: &str) -> Answer {
        let word = asked[0].as_str().unwrap();
        let id = || asked[1].as_i64().unwrap();
        let sign = |nth: usize| asked[nth].as_str().unwrap();
        let count = |nth: usize| asked[nth].as_f64().unwrap();
        let one = |of: Answer, has: &str, nth: usize| match of {
            Known(false) => Known(is_met(0.0, sign(nth), count(nth + 1))),
            Asks(Asked { what: What::Held(effect, _), stands: true }) => {
                let n = count(nth + 1) as i64;
                let (least, stands) = match sign(nth) {
                    ">=" => (n, true),
                    ">" => (n + 1, true),
                    "<" => (n, false),
                    "<=" => (n + 1, false),
                    sign => unreachable!("{sign} is parted by `bounds`"),
                };
                match self.most(&effect) {
                    _ if least <= 0 => Known(stands),
                    most if least > most && !stands => Known(true),
                    most if least > most => unsaid(format!("{has}({})", asked[1])),
                    _ => Asks(Asked { what: What::Held(effect, least), stands }),
                }
            }
            // One or more, or none.
            of if !is_met(0.0, sign(nth), count(nth + 1))
                && is_met(1.0, sign(nth), count(nth + 1))
                && is_met(99.0, sign(nth), count(nth + 1)) =>
            {
                of
            }
            of if is_met(0.0, sign(nth), count(nth + 1)) && !is_met(1.0, sign(nth), count(nth + 1)) => of.turned(),
            _ => unsaid(format!("{has}({})", asked[1])),
        };
        match word {
            "not" => self.ask(&asked[1..], at, gives, event).turned(),
            "any" => {
                let mut left = Vec::new();
                for of in &asked[1..] {
                    match self.ask(of.as_array().unwrap(), at, gives, event) {
                        Known(true) => return Known(true),
                        Known(false) => (),
                        Asks(of) => left.push(of),
                    }
                }
                match left.len() {
                    0 => Known(false),
                    1 => Asks(left.remove(0)),
                    _ => unsaid("one of several states"),
                }
            }
            "ground" => Known(!at.air),
            "air" => Known(at.air),
            "window" => Known(at.window),
            "ended" => Known(at.skill.is_none()),
            "held" => Known(is_met(at.held as f64, sign(1), (count(2) * 1000.0).round())),
            "tag" => self.tag(id(), at, gives),
            "count" => match self.counted(id(), at) {
                Some(n) if self.stages.iter().any(|(tag, ..)| *tag == id()) => {
                    Known(is_met(n as f64, sign(2), count(3)))
                }
                _ => one(self.tag(id(), at, gives), "count", 2),
            },
            "buff" => {
                let effect = self.effect(&[format!("buff({})", id())]);
                one(effect.map_or_else(|| unsaid(format!("buff({})", id())), |of| asks(What::Held(of, 1))), "buff", 2)
            }
            "playing" => Known(at.skill == Some(id())),
            "next stage" => match self.next_stage(id()) {
                open if is_met(0.0, sign(2), count(3)) => open.turned(),
                open => open,
            },
            // What a cast costs is asked by the fight.
            "stamina" => Known(sign(1).starts_with('>')),
            "energy" if event.starts_with("Liberation") => Known(sign(asked.len() - 2).starts_with('>')),
            forte if forte.starts_with("forte") => self.bar(forte, &asked[1..]),
            word => {
                let said = asked.get(1).map_or(word.to_string(), |of| format!("{word}({of})").replace(' ', ""));
                self.said(&said).unwrap_or_else(|| unsaid(said))
            }
        }
    }
    // Whether the stage after this skill's is open.
    fn next_stage(&self, skill: i64) -> Answer {
        let of = format!("skill({skill})");
        match self.effect(std::slice::from_ref(&of)) {
            Some(effect) => asks(What::Held(effect, 1)),
            None => unsaid(of),
        }
    }

    // What a branch gives, a skill of several stages by those that are open.
    fn given(&self, way: &Value, at: Option<Moment>) -> Vec<(Option<i64>, Option<Answer>)> {
        if let Some(first) = way["nextStageOf"].as_i64() {
            let mut stages = vec![(Some(first), None)];
            let next = |skill: i64| {
                let mut plays = self.skills.get(&skill)?.iter();
                plays.find_map(|key| self.play(key)["nextSkill"].as_i64())
            };
            while let Some(stage) =
                next(stages[0].0.unwrap()).filter(|stage| stages.iter().all(|of| of.0 != Some(*stage)))
            {
                stages.insert(0, (Some(stage), Some(self.next_stage(stages[0].0.unwrap()))));
            }
            return stages;
        }
        let skill = way["skill"].as_i64();
        if let (Some(tag), Some(first)) = (way["plusCount"].as_i64(), skill) {
            let last = last_stage(way);
            if let Some(n) = at.and_then(|at| self.counted(tag, at)) {
                return vec![(Some((first + n).min(last)), None)];
            }
            let later = (first + 1..=last).rev().filter(|stage| self.skills.contains_key(stage));
            let stages = later.map(|stage| (Some(stage), Some(unsaid(format!("count({tag})")))));
            return stages.chain([(skill, None)]).collect();
        }
        vec![(skill, None)]
    }
    fn entries(&self, lists: &[List<'a>], at: Moment) -> Vec<Entry<'a>> {
        let mut out: Vec<Entry> = Vec::new();
        for list in lists.iter().rev() {
            let form: All = list.form.iter().cloned().collect();
            if list.is_last {
                out.insert(0, Entry { gives: Gives::Nothing, asks: form.clone() });
            }
            let own = self.given_by(list, at, form);
            // Where an event gives nothing, the next one is asked.
            let next = std::mem::take(&mut out);
            let mut ends = false;
            for entry in own {
                ends = entry.asks.is_empty();
                if entry.gives == Gives::Nothing {
                    let there = next
                        .iter()
                        .filter_map(|of| both(&of.asks, &entry.asks).map(|asks| Entry { asks, ..of.clone() }));
                    out.extend(there);
                }
                out.push(entry);
            }
            if !ends {
                out.extend(next);
            }
        }
        let mut known = self.known.borrow_mut();
        known.entry(out.clone()).or_insert_with(|| short(out)).clone()
    }
    fn given_by(&self, list: &List<'a>, at: Moment, form: All) -> Vec<Entry<'a>> {
        let mut out = Vec::new();
        for way in &list.ways {
            let when = way["when"].as_array().map(Vec::as_slice).unwrap_or_default();
            let ways = self
                .given(way, Some(at))
                .into_iter()
                .flat_map(|of| either(when).into_iter().map(move |when| (of.clone(), when)));
            for ((skill, stage), when) in ways {
                let ask = |of: &Vec<Value>| self.ask(of, at, skill, list.event);
                let Some(asks) = met(form.clone(), when.iter().map(ask).chain(stage)) else { continue };
                let is_here = |skill: &i64| {
                    self.skills.contains_key(skill)
                        && self.handle(*skill).is_some()
                        && !self.is_never(*skill)
                        && !self.is_charge(*skill)
                };
                let ends = asks.is_empty();
                let gives = match skill.filter(is_here) {
                    Some(skill) => Gives::Press((skill, "")),
                    None if way["command"] == "nothing" => Gives::Nothing,
                    None => Gives::Other,
                };
                if let Gives::Press((skill, _)) = gives {
                    for (state, when) in self.states(skill) {
                        for when in either(when.as_array().unwrap()) {
                            let Some(asks) = met(asks.clone(), when.iter().map(ask)) else { continue };
                            let ends = asks.is_empty();
                            out.push(Entry { gives: Gives::Press((skill, state)), asks });
                            if ends {
                                return out;
                            }
                        }
                    }
                }
                if let (Gives::Other, Some(charge), Some(release)) = (gives, skill, list.release()) {
                    let lists = self.asked(&[release]);
                    let there = Moment { skill, window: self.opens(charge).is_some(), ..at };
                    let goes_on = self.entries(&lists, there).into_iter().filter(|of| of.gives != Gives::Nothing);
                    out.extend(goes_on.filter_map(|of| both(&of.asks, &asks).map(|asks| Entry { asks, ..of })));
                }
                match gives {
                    Gives::Other if ends => out.push(Entry { gives: Gives::Nothing, asks }),
                    Gives::Other => (),
                    _ => out.push(Entry { gives, asks }),
                }
                if ends {
                    return out;
                }
            }
        }
        out
    }

    // Whether an input gives each skill on the ground, and in the air.
    fn stances(&self) -> HashMap<i64, [bool; 2]> {
        let mut out = HashMap::new();
        let blueprints = || pairs(self.of.inputs).filter(|(name, _)| *name != "tags").map(|(_, events)| events);
        for list in blueprints().flat_map(pairs).filter_map(|(_, ways)| ways.as_array()) {
            for air in [false, true] {
                for way in list {
                    let asked: Vec<&str> =
                        way["when"].as_array().into_iter().flatten().filter_map(|of| of[0].as_str()).collect();
                    let (stance, other) = if air { ("air", "ground") } else { ("ground", "air") };
                    if asked.contains(&other) {
                        continue;
                    }
                    for (skill, _) in self.given(way, None) {
                        out.entry(skill.unwrap_or(0)).or_insert([false; 2])[air as usize] = true;
                    }
                    if asked.iter().all(|of| *of == stance) {
                        break;
                    }
                }
            }
        }
        out
    }
    // Where the next press comes on.
    fn last(&self, skill: i64, air: bool) -> Option<(&Value, i64)> {
        let play = self.play(self.chain((skill, ""), air).0.last()?);
        Some((play, play["chainFrame"].as_i64().or(play["endSkill"].as_i64())?))
    }
    fn ends_in_air(&self, skill: i64, air: bool) -> bool {
        let Some((last, next)) = self.last(skill, air) else { return air };
        if air {
            return last["lands"].as_i64().is_none_or(|lands| lands > next);
        }
        let mut spans =
            self.chain((skill, ""), air).0.into_iter().filter_map(|key| self.play(key)["air"].as_array()).flatten();
        spans.any(|span| span[0].as_i64() <= Some(next) && Some(next) <= span[1].as_i64())
    }
    fn opens(&self, skill: i64) -> Option<i64> {
        if DODGES.iter().any(|(dodge, _)| *dodge == skill) {
            return Some(0);
        }
        self.last(skill, false)?.0["chainFrame"].as_i64()
    }
    // The first frame of a play that a skill comes out of.
    fn lets_out(&self, play: &Value, skill: i64) -> Option<i64> {
        let cast = self.play(self.chain((skill, ""), false).0.first()?)["castPriority"].as_i64()?;
        let drops = pairs(&play["animPriority"]).filter(|(_, level)| level.as_i64() < Some(cast));
        drops.filter_map(|(frame, _)| frame.parse().ok()).chain(play["chainFrame"].as_i64()).min()
    }
    fn cuts_before(&self, skill: i64, after: i64, opens: i64) -> bool {
        let first = |skill: i64| self.chain((skill, ""), false).0;
        let Some(cast) = first(skill).first().and_then(|key| self.play(key)["castPriority"].as_i64()) else {
            return false;
        };
        let levels = first(after).into_iter().flat_map(|key| pairs(&self.play(key)["animPriority"]));
        let mut levels: Vec<(i64, i64)> =
            levels.filter_map(|(frame, level)| Some((frame.parse().ok()?, level.as_i64()?))).collect();
        levels.sort_by_key(|(frame, _)| *frame);
        levels.iter().any(|&(frame, level)| frame < opens && level < cast)
    }
    // What a press can come after there.
    fn contexts(&self, air: bool) -> Vec<i64> {
        let stances = self.stances();
        let intros = || self.skills.keys().copied().filter(|skill| self.is_intro(*skill));
        let mut all: BTreeSet<i64> = stances.keys().chain(self.own.keys()).copied().chain(intros()).collect();
        all.retain(|skill| {
            self.skills.contains_key(skill) && !self.items(*skill).is_empty() && !self.is_charge(*skill)
        });
        all.extend(DODGES.iter().map(|(skill, _)| *skill));
        let ends_here = |skill: &i64| {
            let from = if self.is_intro(*skill) { [true, false] } else { *stances.get(skill).unwrap_or(&[true; 2]) };
            match *skill {
                100003 => air,
                100001 => !air,
                _ => [false, true].iter().any(|&of| from[of as usize] && self.ends_in_air(*skill, of) == air),
            }
        };
        all.into_iter().filter(ends_here).collect()
    }
    fn is_charge(&self, skill: i64) -> bool {
        self.charges.values().any(|charge| *charge == skill)
    }
    // How long a button can be held to give something else, shortest first. A tap is not.
    fn lengths(&self, (input, events): On) -> Vec<i64> {
        let Some(button) = input.strip_suffix("Hold") else { return vec![0] };
        let millis = |of: &Value| of.as_f64().map(|seconds| (seconds * 1000.0).round() as i64);
        let blueprints = || pairs(self.of.inputs).filter(|(name, _)| *name != "tags").map(|(_, events)| events);
        let least =
            blueprints().filter_map(|of| millis(&of["holdAfter"][button])).min().unwrap_or(USUAL_HOLD * 1000 / 60);
        let ways = blueprints().filter_map(|of| of[events[1]].as_array()).flatten();
        let asked = ways.filter_map(|way| way["when"].as_array()).flat_map(|when| either(when)).flatten();
        let asked = asked.filter(|of| of[0] == "held");
        let turns = asked.filter_map(|of| Some(millis(&of[2])? + i64::from(matches!(of[1].as_str()?, "<=" | ">"))));
        turns.filter(|&turn| turn > least).chain([least]).collect::<BTreeSet<_>>().into_iter().collect()
    }
    fn is_never(&self, skill: i64) -> bool {
        self.kit.joins.get(&format!("skill({skill})")) == Some(&Join::Never)
    }
    fn is_intro(&self, skill: i64) -> bool {
        let first = self.skills.get(&skill).and_then(|keys| keys.first());
        first.is_some_and(|key| self.play(key)["input"] == "Intro")
    }

    // The lists of a button as they are asked: a form's blueprint before the plain one, and an event after another.
    fn asked(&self, events: &[&'static str]) -> Vec<List<'a>> {
        let mut out = Vec::new();
        let blueprints: Vec<_> = pairs(self.of.inputs).filter(|(name, _)| *name != "tags").collect();
        for (nth, (name, blueprint)) in blueprints.iter().enumerate().rev() {
            let form = (nth > 0).then(|| match self.said(&format!("form({name})")) {
                Some(Asks(of)) => of,
                _ => Asked { what: What::Unsaid(format!("form({name})")), stands: true },
            });
            for event in events {
                let ways = blueprint[*event].as_array().into_iter().flatten().collect();
                out.push(List { event, ways, form: form.clone(), is_last: false });
            }
            if let (Some(form), Some(last)) = (form, out.last_mut()) {
                last.is_last = true;
                last.form = Some(form);
            }
        }
        out
    }
    // A button's lists with one skill playing. What is let go of after the hold's own skill goes on from it.
    fn in_turn(&self, (input, events): On, given: &[HashSet<i64>], after: Option<i64>) -> Vec<List<'a>> {
        let goes_on = input.ends_with("Hold") && after.is_some_and(|skill| given[0].contains(&skill));
        let events: Vec<&'static str> = if goes_on { events.iter().rev().copied().collect() } else { events.to_vec() };
        self.asked(&events)
    }
    fn pressed(&self, on: On) -> Vec<Pressed<'a>> {
        let (input, events) = on;
        let lengths = self.lengths(on);
        let given: Vec<HashSet<i64>> = events
            .iter()
            .map(|event| {
                self.asked(&[event])
                    .iter()
                    .flat_map(|of| of.ways.clone())
                    .filter_map(|way| way["skill"].as_i64())
                    .collect()
            })
            .collect();
        let entries = |skill: Option<i64>, air: bool, window: bool, held: i64| {
            self.entries(&self.in_turn(on, &given, skill), Moment { skill, window, air, held })
        };
        let taps: HashSet<Gives> = BUTTONS
            .iter()
            .filter(|(tap, _)| lengths.len() > 1 && input.strip_suffix("Hold") == Some(*tap))
            .flat_map(|(_, events)| [false, true].map(|air| (events, air)))
            .flat_map(|(events, air)| {
                let lists = self.asked(events);
                let after = self.contexts(air).into_iter().map(|skill| (Some(skill), self.opens(skill).is_some()));
                let moments = after.chain([(None, false)]).collect::<Vec<_>>().into_iter();
                let there = move |(skill, window)| Moment { skill, window, air, held: 0 };
                moments.flat_map(move |at| self.entries(&lists, there(at))).map(|of| of.gives).collect::<Vec<_>>()
            })
            .collect();
        let mut moments: Vec<At> = Vec::new();
        for (&held, air) in lengths.iter().flat_map(|held| [(held, false), (held, true)]) {
            moments.push(At { after: None, air, held, opens: true, entries: entries(None, air, false, held) });
            let after = if input == ARRIVAL.0 { vec![] } else { self.contexts(air) };
            let there = |skill: i64| {
                let opens = self.opens(skill).is_some();
                At { after: Some(skill), air, held, opens, entries: entries(Some(skill), air, opens, held) }
            };
            moments.extend(after.into_iter().map(there));
        }
        // What a shorter hold gives there, or a tap, needs no longer one.
        for nth in 0..moments.len() {
            let is_last = Some(&moments[nth].held) == lengths.last();
            let is_shorter =
                |of: &&At| of.held < moments[nth].held && of.after == moments[nth].after && of.air == moments[nth].air;
            let shorter: Vec<Entry> =
                moments.iter().filter(is_shorter).flat_map(|of| of.entries.iter().cloned()).collect();
            let is_given = |of: &Entry| {
                !is_last && taps.contains(&of.gives)
                    || shorter.iter().any(|less| less.gives == of.gives && less.asks.is_subset(&of.asks))
            };
            moments[nth].entries.retain(|of| !is_given(of));
        }
        let mut found: Vec<(Press, Vec<Way>)> = Vec::new();
        for At { after, air, held, entries, .. } in &moments {
            for entry in entries {
                let Gives::Press(press) = entry.gives else { continue };
                let fresh = moments.iter().find(|of| of.after.is_none() && of.air == *air && of.held == *held).unwrap();
                let is_plain = |of: &Entry| of.gives == entry.gives && of.asks.is_subset(&entry.asks);
                if after.is_some() && fresh.entries.iter().any(is_plain) {
                    continue;
                }
                let nth = found.iter().position(|(of, _)| *of == press).unwrap_or_else(|| {
                    found.push((press, vec![]));
                    found.len() - 1
                });
                let after = after.iter().copied().collect();
                let way = Way { air: Some(*air), after, asks: entry.asks.clone(), held: *held };
                found[nth].1.push(way);
            }
        }
        let of_press = |(press, ways): (Press<'a>, Vec<Way>)| joined(ways).into_iter().map(move |way| (press, way));
        let (ways, levels, circles) = placed(found.into_iter().flat_map(of_press).collect(), &moments);
        let mut made = Vec::new();
        for (nth, (press, way)) in ways.into_iter().enumerate() {
            let mut unsaid: Vec<String> = Vec::new();
            if circles.contains(&nth) {
                unsaid.push("its place among the others of its input".into());
            }
            for of in &way.asks {
                if let What::Unsaid(what) = &of.what {
                    unsaid.push(if of.stands { what.clone() } else { format!("no {what}") });
                }
            }
            let asks_window = |after: i64| {
                let gives_early = |opens: i64| {
                    let early = entries(Some(after), way.air == Some(true), false, way.held);
                    early.iter().any(|entry| entry.gives == Gives::Press(press))
                        || !self.cuts_before(press.0, after, opens)
                };
                self.opens(after).is_some_and(|opens| !gives_early(opens))
            };
            let in_window = way.after.iter().any(|&after| asks_window(after));
            made.push(Pressed { input, press, level: levels[nth], in_window, unsaid, way });
        }
        made
    }

    pub fn made(&self) -> Vec<Made> {
        let pressed: Vec<Pressed> = BUTTONS.iter().chain([&ARRIVAL]).flat_map(|on| self.pressed(*on)).collect();
        let mut presses: Vec<Press> = Vec::new();
        pressed.iter().for_each(|of| presses.extend((!presses.contains(&of.press)).then_some(of.press)));
        let intros = self.skills.keys().copied().filter(|skill| self.is_intro(*skill) && self.handle(*skill).is_some());
        let mut intros: Vec<i64> = intros.filter(|skill| !self.is_never(*skill)).collect();
        intros.sort();

        let title = |skill: i64| {
            let name = &self.of.names[skill.to_string()];
            (name["group"].as_str(), name["stage"].as_i64())
        };
        let cast = |skill: i64| self.play(self.skills[&skill][0])["cast"].as_str();
        let on_a_button = |skill: i64| pressed.iter().any(|of| of.press.0 == skill && of.input != ARRIVAL.0);
        // An arrival's own skill, by the press it is the same move as.
        let arrivals: HashMap<i64, i64> = presses
            .iter()
            .map(|(skill, _)| *skill)
            .filter(|skill| !on_a_button(*skill))
            .filter_map(|skill| {
                let same = |of: &i64| on_a_button(*of) && title(*of) == title(skill) && cast(*of) == cast(skill);
                Some((skill, presses.iter().map(|(of, _)| *of).find(same)?))
            })
            .collect();

        let mut out: Vec<(Made, BTreeSet<i64>)> = Vec::new();
        let mut handles: HashSet<String> = HashSet::new();
        let mut numbered = |named: String| {
            let others = (2..).map(|nth| format!("{named}_{nth}"));
            let named = [named.clone()].into_iter().chain(others).find(|named| !handles.contains(named)).unwrap();
            handles.insert(named.clone());
            named
        };
        for &press in &presses {
            let (skill, _) = press;
            let mut ways: Vec<&Pressed> = pressed.iter().filter(|of| of.press == press).collect();
            let data = self.play(self.skills[&skill][0])["input"].as_str();
            ways.sort_by_key(|of| (Some(of.input) != data, -of.way.held));
            let (first, others) = ways.split_first().unwrap();
            let is_alike = |of: &&&Pressed| {
                let alone = |on: &str| pressed.iter().filter(|of| of.input == on).all(|of| of.level == 0);
                of.input != first.input
                    && of.way.air == first.way.air
                    && of.way.asks == first.way.asks
                    && self.hold(of) == self.hold(first)
                    && (of.input == ARRIVAL.0 || of.way.after == first.way.after && of.in_window == first.in_window)
                    && (of.level == first.level || alone(of.input))
            };
            let (alike, forms): (Vec<&&Pressed>, Vec<&&Pressed>) = others.iter().partition(is_alike);
            let plain = self.handle(skill).unwrap();
            let mut of_skill = presses.iter().filter(|(of, _)| *of == skill);
            let plainest = of_skill.clone().find(|(_, state)| state.is_empty()).or_else(|| of_skill.next());
            let is_state = plainest != Some(&press);
            let handle =
                if is_state { numbered(format!("{plain}_{}", self.apart(first, None))) } else { plain.to_string() };
            let also: Vec<&str> = alike.iter().map(|of| of.input).collect();
            let same = if is_state { Some(&skill) } else { arrivals.get(&skill) };
            let mut inputs: HashSet<&str> = HashSet::from([first.input]);
            out.push((self.press(&handle, first, &also, same), first.way.after.clone()));
            for form in forms {
                let on = form.input.strip_prefix(first.input).unwrap_or(form.input);
                let on = match on {
                    "" => self.apart(form, Some(first)),
                    "Hold" => "HOLD".into(),
                    "SwapIn" => "SWAP_IN".into(),
                    other => other.to_uppercase(),
                };
                let mut named = format!("{handle}_{on}");
                if !inputs.insert(form.input) && form.input != first.input {
                    named = format!("{named}_{}", self.apart(form, Some(first)));
                }
                let named = numbered(named);
                let air = |of: &Pressed| of.way.air == Some(true);
                let plays_alike = self.chain(press, air(form)) == self.chain(press, air(first))
                    && self.ends_in_air(skill, air(form)) == self.ends_in_air(skill, air(first));
                let of = if plays_alike {
                    self.form(&handle, named, form)
                } else {
                    self.press(&named, form, &[], Some(&skill))
                };
                out.push((of, form.way.after.clone()));
            }
        }
        for &skill in &intros {
            let way = Way { air: None, after: BTreeSet::new(), asks: All::new(), held: 0 };
            let which = (intros.len() > 1).then(|| "which Intro the game casts".into());
            let unsaid = which.into_iter().collect();
            let intro = Pressed { input: "Intro", press: (skill, ""), way, level: 0, in_window: false, unsaid };
            out.push((self.press(self.handle(skill).unwrap(), &intro, &[], None), BTreeSet::new()));
        }
        self.settled(out, &arrivals)
    }
    // What tells a way to a press from its first, or a state's press from the plain one.
    fn apart(&self, of: &Pressed, first: Option<&Pressed>) -> String {
        let handle = |skill: &i64| match DODGES.iter().find(|(dodge, _)| dodge == skill) {
            Some(_) => "DODGE".to_string(),
            None => self.handle(*skill).unwrap_or("OTHER").to_string(),
        };
        let is_new = |asked: &&Asked| !first.is_some_and(|first| first.way.asks.contains(asked));
        let asked = of.way.asks.iter().filter(is_new).find_map(|asked| {
            let word = if asked.stands { "WITH" } else { "WITHOUT" };
            match &asked.what {
                What::Held(name, 1) => Some(format!("{word}_{name}")),
                What::Held(name, n) => Some(format!("{word}_{n}_{name}")),
                What::Least(bar, _) => Some(format!("{word}_{}", bar.to_uppercase())),
                What::Unsaid(_) => None,
            }
        });
        match (of.way.after.len(), asked) {
            (1, _) if first.is_some_and(|first| first.way.after != of.way.after) => {
                format!("AFTER_{}", handle(of.way.after.first().unwrap()))
            }
            (_, Some(asked)) => asked,
            _ if first.is_some_and(|first| first.way.air != of.way.air) => {
                if of.way.air == Some(true) { "MID_AIR" } else { "GROUNDED" }.into()
            }
            _ if first.is_none() => "IN_STATE".into(),
            _ => "OTHERWISE".into(),
        }
    }
    // With what each comes after by its name in the kit, of those the kit has.
    fn settled(&self, mut out: Vec<(Made, BTreeSet<i64>)>, arrivals: &HashMap<i64, i64>) -> Vec<Made> {
        loop {
            let there: HashSet<i64> = out
                .iter()
                .filter(|(of, _)| of.unsaid.is_empty() || self.is_built(&of.handle))
                .map(|(of, _)| of.skill)
                .collect();
            let is_there = |skill: &i64| {
                there.contains(skill) || self.own.contains_key(skill) || DODGES.iter().any(|(dodge, _)| dodge == skill)
            };
            let mut is_settled = true;
            for (made, after) in &mut out {
                if !after.is_empty() && !after.iter().any(is_there) && made.unsaid.is_empty() {
                    made.unsaid.push("comes after what is no press of the kit's".into());
                    is_settled = false;
                }
            }
            if !is_settled {
                continue;
            }
            for (made, after) in &mut out {
                let is_form = |skill: &&i64| arrivals.get(*skill).is_some_and(|of| after.contains(of));
                let after: Vec<i64> =
                    after.iter().filter(|skill| is_there(skill) && !is_form(skill)).copied().collect();
                made.code.insert_str(0, &self.after(&after, made.skill));
            }
            return out.into_iter().map(|(made, _)| made).collect();
        }
    }
    pub fn is_built(&self, handle: &str) -> bool {
        self.built.contains_key(handle)
    }
    fn after(&self, after: &[i64], skill: i64) -> String {
        let is_counter = self.play(self.skills[&skill][0])["cast"] == "DodgeCounter";
        if is_counter && after == [PERFECT] {
            return String::new();
        }
        let dodge = |skill: i64| DODGES.iter().find(|(dodge, _)| *dodge == skill).map(|(_, name)| *name);
        let mut names: Vec<String> = Vec::new();
        for &skill in after.iter().filter(|skill| **skill != PERFECT) {
            match dodge(skill) {
                Some(name) => names.push(format!("&{name}")),
                None => names.extend(self.items(skill).iter().map(|name| format!("&super::{name}"))),
            }
        }
        let mut out = String::new();
        if !names.is_empty() {
            out += &format!("after: &[{}], ", names.join(", "));
        }
        if after.contains(&PERFECT) {
            out += "after_casts: &[Cast::PerfectDodge], ";
        }
        out
    }
    fn conditions(&self, of: &Pressed, usual: i32) -> String {
        let mut out = String::new();
        if of.level != usual {
            out += &format!("input_priority: {}, ", of.level);
        }
        match of.way.air {
            Some(true) => out += "cast_position: Midair, ",
            Some(false) => out += "cast_position: Grounded, ",
            None => (),
        }
        let held = |stands: bool| -> Vec<String> {
            let of = of.way.asks.iter().filter(|of| of.stands == stands);
            of.filter_map(|of| if let What::Held(name, 1) = &of.what { Some(format!("&super::{name}")) } else { None })
                .collect()
        };
        let stacks = of.way.asks.iter().filter_map(|of| match &of.what {
            What::Held(name, n) if *n > 1 && of.stands => Some(format!("StackNeed::Least(&super::{name}, {n})")),
            What::Held(name, n) if *n > 1 => Some(format!("StackNeed::Most(&super::{name}, {})", n - 1)),
            _ => None,
        });
        let needs = of.way.asks.iter().filter_map(|of| match &of.what {
            What::Least(bar, n) if of.stands => Some(format!("Need::Least({bar}, {n}.0)")),
            What::Least(bar, n) => Some(format!("Need::Most({bar}, {}.0)", n - 1)),
            _ => None,
        });
        let fields =
            [("holds", held(true)), ("lacks", held(false)), ("stacks", stacks.collect()), ("needs", needs.collect())];
        for (field, names) in fields {
            if !names.is_empty() {
                out += &format!("{field}: &[{}], ", names.join(", "));
            }
        }
        if of.in_window {
            out += "in_window: true, ";
        }
        if self.hold(of) != USUAL_HOLD {
            out += &format!("hold: {}, ", self.hold(of));
        }
        out
    }
    // In whole frames, as the first of them on which it is long enough lets it out.
    fn hold(&self, of: &Pressed) -> i64 {
        if of.input.ends_with("Hold") { (of.way.held * 60 + 999) / 1000 } else { USUAL_HOLD }
    }
    fn press(&self, handle: &str, of: &Pressed, also: &[&str], same: Option<&i64>) -> Made {
        let air = of.way.air == Some(true);
        let mut unsaid = of.unsaid.clone();
        let (skill, _) = of.press;
        let (chain, is_whole) = self.chain(of.press, air);
        if !is_whole {
            unsaid.push("which of its montages it plays".into());
        }
        unsaid.extend(self.is_another(skill));
        let first = self.play(self.skills[&skill][0]);
        if first["cast"].is_null() {
            unsaid.push("its cast".into());
        }
        let is_counter = first["cast"] == "DodgeCounter";
        // A counter's usual place is 10 (`Press::new`).
        let level = if is_counter && of.level > 0 { of.level + 9 } else { of.level };
        let mut code = self.conditions(
            &Pressed { level, way: of.way.clone(), unsaid: vec![], ..*of },
            if is_counter { 10 } else { 0 },
        );
        let charge = self.charges.get(&skill).and_then(|charge| {
            let key = *self.skills[charge].first()?;
            Some((key, self.lets_out(self.play(key), skill)?))
        });
        let play = |key: &str| format!("play(M{}, {key:?})", self.of.id);
        let plays: Vec<String> = match charge {
            Some((charge, to)) => [format!("{}.during(0, {to})", play(charge))]
                .into_iter()
                .chain(chain.iter().map(|key| format!("{}.later({to})", play(key))))
                .collect(),
            None => chain.iter().map(|key| play(key)).collect(),
        };
        code.insert_str(0, &format!("plays: &[{}], ", plays.join(", ")));
        if first["input"] != of.input {
            code += &format!("input: Input::{}, ", of.input);
        }
        if !also.is_empty() {
            let also: Vec<String> = also.iter().map(|input| format!("Input::{input}")).collect();
            code += &format!("also: &[{}], ", also.join(", "));
        }
        match (air, self.ends_in_air(skill, air)) {
            (false, true) => code += "end_position: Midair, ",
            (true, false) => code += "end_position: Grounded, ",
            _ => (),
        }
        let own = |key: &str| self.of.names[key]["talent"].as_str();
        let usual = match first["cast"].as_str() {
            Some("Basic" | "Heavy" | "DodgeCounter") => Some("Normal"),
            cast => cast,
        };
        let talent = chain.last().and_then(|key| own(key)).or(own(&skill.to_string()));
        if let Some(talent) = talent.filter(|_| talent != usual) {
            code += &format!("node: Node::{talent}, ");
        }
        if let Some(charges) = first["charges"].as_i64() {
            code += &format!("charges: {charges}, ");
        }
        if let Some(group) = first["cooldownGroup"].as_i64()
            && self.shared().iter().any(|(of, _)| *of == group)
        {
            code += &format!("shared_cooldown: Some(&COOLDOWN_{group}), ");
        }
        if let Some(name) = same.and_then(|same| self.items(*same).first().cloned()) {
            code += &format!("form_of: Some(&super::{name}), ");
        }
        code += &match &self.kit.base {
            Some(base) => format!("..super::{base}"),
            None => "..ACTION".into(),
        };
        Made { handle: handle.into(), skill, code, is_form: false, unsaid }
    }
    fn is_another(&self, skill: i64) -> Option<String> {
        self.items(skill).is_empty().then(|| "its handle, which the kit has for another press".into())
    }
    fn form(&self, root: &str, handle: String, of: &Pressed) -> Made {
        let (skill, _) = of.press;
        let own = self.items(skill).into_iter().next().filter(|_| self.handle(skill) == Some(root));
        let root = own.unwrap_or(root.into());
        let conditions = self.conditions(of, -1);
        let code = format!("{conditions}..on_input(&super::{root}, Input::{})", of.input);
        let mut unsaid = of.unsaid.clone();
        unsaid.extend(self.is_another(skill));
        Made { handle, skill, code, is_form: true, unsaid }
    }
    // The cooldowns several of its presses spend together, each with a skill that has it.
    pub fn shared(&self) -> Vec<(i64, i64)> {
        let mut groups: Vec<(i64, BTreeSet<i64>)> = Vec::new();
        for (skill, keys) in &self.skills {
            let play = self.play(keys[0]);
            let has_time = play["cooldownSeconds"].as_f64().is_some_and(|time| time > 0.0);
            let Some(group) = play["cooldownGroup"].as_i64().filter(|_| has_time && !self.items(*skill).is_empty())
            else {
                continue;
            };
            match groups.iter_mut().find(|(of, _)| *of == group) {
                Some((_, skills)) => _ = skills.insert(*skill),
                None => groups.push((group, [*skill].into())),
            }
        }
        groups.sort();
        groups
            .into_iter()
            .filter(|(_, skills)| skills.len() > 1)
            .map(|(group, skills)| (group, *skills.first().unwrap()))
            .collect()
    }
    // The kit's own items that write what is whole here: its plays, or all of it as it is.
    pub fn by_hand(&self, made: &Made) -> Vec<String> {
        if !made.unsaid.is_empty() {
            return vec![];
        }
        let own = self.own.get(&made.skill).into_iter().flatten().cloned();
        own.chain(self.kit.taken_whole(&made.handle).map(String::from)).collect()
    }
    // Whether the kit has the press by another item, or an item of its own by this name.
    pub fn is_the_kits(&self, made: &Made) -> bool {
        self.own.contains_key(&made.skill) || self.kit.has(&made.handle)
    }
}

// All that is asked, or none where one is not met or two rule each other out.
fn met(mut asks: All, answers: impl Iterator<Item = Answer>) -> Option<All> {
    for answer in answers {
        match answer {
            Known(true) => (),
            Known(false) => return None,
            Asks(of) => _ = asks.insert(of),
        }
    }
    (!excludes(&asks, &asks)).then_some(asks)
}
// The holds that deal nothing and that letting go of goes on from, each by the skill that gives.
fn charges(of: &Data) -> HashMap<i64, i64> {
    let mut out = HashMap::new();
    for (_, events) in pairs(of.inputs).filter(|(name, _)| *name != "tags") {
        for (_, on) in BUTTONS.iter().filter(|(input, _)| input.ends_with("Hold")) {
            let ways = |event: &str| events[event].as_array().into_iter().flatten();
            let deals_nothing = |skill: &i64| {
                let mut plays = pairs(of.plays).filter(|(key, _)| key.starts_with(&format!("{skill} "))).peekable();
                plays.peek().is_some() && plays.all(|(_, play)| play["hits"].is_null())
            };
            let holds: Vec<i64> = ways(on[0]).filter_map(|way| way["skill"].as_i64()).filter(deals_nothing).collect();
            for way in ways(on[1]) {
                let tags = way["when"].as_array().into_iter().flatten().filter(|of| of[0] == "tag");
                let mut holders = tags.filter_map(|tag| of.tags[tag[1].to_string()]["skills"].as_array()).flatten();
                let hold = holders.find_map(|skill| holds.iter().find(|hold| skill.as_i64() == Some(**hold)));
                if let (Some(hold), Some(skill)) = (hold, way["skill"].as_i64()) {
                    out.insert(skill, *hold);
                }
            }
        }
    }
    out
}
// An exact number as what a press can ask: no more and no less, or either where it is another.
fn bounds(of: &Value) -> Vec<Vec<Vec<Value>>> {
    let of = of.as_array().unwrap().clone();
    let Some(at) = of.len().checked_sub(2) else { return vec![vec![of]] };
    let with = |sign: &str| {
        let mut of = of.clone();
        of[at] = sign.into();
        of
    };
    let is_amount = |word: &str| matches!(word, "buff" | "count") || word.starts_with("forte");
    match of[at].as_str().filter(|_| of[0].as_str().is_some_and(is_amount)) {
        Some("==") if of[at + 1] == 0 => vec![vec![with("<=")]],
        Some("==") => vec![vec![with(">="), with("<=")]],
        Some("!=") if of[at + 1] == 0 => vec![vec![with(">")]],
        Some("!=") => vec![vec![with("<")], vec![with(">")]],
        _ => vec![vec![of]],
    }
}
// Conditions with each of its `any`s as one of what they name, by every pick of them.
fn either(when: &[Value]) -> Vec<Vec<Vec<Value>>> {
    let mut out = vec![vec![]];
    for of in when.iter().map(|of| of.as_array().unwrap()) {
        let picks: Vec<Vec<Vec<Value>>> = match (of[0].as_str(), of.get(1).and_then(Value::as_str)) {
            (Some("any"), _) => of[1..].iter().flat_map(bounds).collect(),
            _ => bounds(&Value::Array(of.clone())),
        };
        out = out.iter().flat_map(|so_far| picks.iter().map(|pick| [so_far.clone(), pick.clone()].concat())).collect();
    }
    out
}
fn both(a: &All, b: &All) -> Option<All> {
    met(a.clone(), b.iter().cloned().map(Asks))
}
fn turned(of: &Asked) -> Asked {
    Asked { stands: !of.stands, ..of.clone() }
}
// Whether the two can't be met at once.
fn excludes(a: &All, b: &All) -> bool {
    let is_against = |x: &Asked, y: &Asked| match (&x.what, &y.what) {
        (What::Least(bar, n), What::Least(of, most)) | (What::Held(bar, n), What::Held(of, most)) => {
            bar == of && x.stands && !y.stands && n >= most
        }
        _ => x.what == y.what && x.stands != y.stands,
    };
    a.iter().any(|x| b.iter().any(|y| is_against(x, y) || is_against(y, x)))
}
// Which entry comes first for every mix of the states a list asks, a bit each.
struct Mixes {
    whats: Vec<What>,
    is_met: Vec<Vec<u64>>,
    can_be: Vec<u64>,
}
impl Mixes {
    const MOST: usize = 16;
    fn of(list: &[Entry]) -> Option<Mixes> {
        let whats: BTreeSet<&What> = list.iter().flat_map(|of| &of.asks).map(|of| &of.what).collect();
        let whats: Vec<What> = whats.into_iter().cloned().collect();
        if whats.len() > Mixes::MOST {
            return None;
        }
        let words = (1usize << whats.len()).div_ceil(64);
        let word = |nth: usize, word: usize| match nth {
            0..6 => [
                0xAAAAAAAAAAAAAAAA,
                0xCCCCCCCCCCCCCCCC,
                0xF0F0F0F0F0F0F0F0,
                0xFF00FF00FF00FF00,
                0xFFFF0000FFFF0000,
                0xFFFFFFFF00000000,
            ][nth],
            _ if word >> (nth - 6) & 1 == 1 => u64::MAX,
            _ => 0,
        };
        let is_met: Vec<Vec<u64>> = (0..whats.len()).map(|nth| (0..words).map(|of| word(nth, of)).collect()).collect();
        let mut can_be = vec![u64::MAX; words];
        for (a, more) in whats.iter().enumerate() {
            for (b, less) in whats.iter().enumerate() {
                if let (What::Least(bar, more), What::Least(of, less)) | (What::Held(bar, more), What::Held(of, less)) =
                    (more, less)
                    && bar == of
                    && more > less
                {
                    can_be.iter_mut().enumerate().for_each(|(at, can)| *can &= !is_met[a][at] | is_met[b][at]);
                }
            }
        }
        Some(Mixes { whats, is_met, can_be })
    }
    fn first<'a>(&self, list: &[Entry<'a>]) -> Vec<(Gives<'a>, Vec<u64>)> {
        let mut left = self.can_be.clone();
        let mut out: Vec<(Gives, Vec<u64>)> = Vec::new();
        for entry in list {
            let mut here = left.clone();
            for asked in &entry.asks {
                let of = &self.is_met[self.whats.binary_search(&asked.what).unwrap()];
                here.iter_mut().zip(of).for_each(|(here, met)| *here &= if asked.stands { *met } else { !met });
            }
            if here.iter().all(|word| *word == 0) {
                continue;
            }
            left.iter_mut().zip(&here).for_each(|(left, here)| *left &= !here);
            match out.iter_mut().find(|(of, _)| *of == entry.gives) {
                Some((_, met)) => met.iter_mut().zip(&here).for_each(|(met, here)| *met |= here),
                None => out.push((entry.gives, here)),
            }
        }
        out.retain(|(gives, _)| *gives != Gives::Nothing);
        out.sort_by_key(|(gives, _)| format!("{gives:?}"));
        out
    }
}
// The shortest list that gives the same: no condition an entry above has settled already, and a state asked for by the press
// that needs it, not kept from the one it replaces.
fn short(mut of: Vec<Entry>) -> Vec<Entry> {
    let Some(mixes) = Mixes::of(&of) else { return unbarred(of) };
    let whole = mixes.first(&of);
    let is_same = |of: &[Entry]| mixes.first(of) == whole;
    'again: loop {
        if let Some(less) =
            (0..of.len()).rev().map(|nth| [&of[..nth], &of[nth + 1..]].concat()).find(|less| is_same(less))
        {
            of = less;
            continue;
        }
        for nth in 0..of.len() {
            let mut asks: Vec<Asked> = of[nth].asks.iter().cloned().collect();
            asks.sort_by_key(|of| (!matches!(of.what, What::Unsaid(_)), of.stands));
            for asked in asks {
                let mut less = of.clone();
                less[nth].asks.remove(&asked);
                if is_same(&less) {
                    of = less;
                    continue 'again;
                }
                if asked.stands || of[nth].gives == Gives::Nothing {
                    continue;
                }
                let below: Vec<usize> =
                    (nth + 1..of.len()).filter(|below| of[*below].gives != Gives::Nothing).collect();
                let skill = |at: usize| if let Gives::Press((skill, _)) = of[at].gives { Some(skill) } else { None };
                let of_its_skill = |at: usize| below.iter().copied().filter(|of| skill(*of) == skill(at)).collect();
                let alone = below.iter().map(|&at| vec![at]);
                let lifted: Vec<Vec<usize>> = alone.chain(below.iter().map(|&at| of_its_skill(at))).collect();
                for those in lifted {
                    let mut above: Vec<Entry> = those.iter().map(|&at| of[at].clone()).collect();
                    above.iter_mut().for_each(|of| {
                        of.asks.insert(turned(&asked));
                    });
                    let rest = |from: usize, to: usize| {
                        let left = (from..to).filter(|at| !those.contains(at));
                        left.map(|at| less[at].clone()).collect::<Vec<Entry>>()
                    };
                    let lifted = [rest(0, nth), above, rest(nth, less.len())].concat();
                    if is_same(&lifted) {
                        of = lifted;
                        continue 'again;
                    }
                }
            }
        }
        return unbarred(of);
    }
}
// Without the entries that give nothing: what stands below one is kept from where it is met.
fn unbarred(of: Vec<Entry>) -> Vec<Entry> {
    let mut out: Vec<Entry> = Vec::new();
    let mut barred: Vec<All> = Vec::new();
    for entry in of {
        if entry.gives == Gives::Nothing {
            barred.push(entry.asks);
            continue;
        }
        let mut kept = vec![entry];
        for bar in &barred {
            kept = kept.into_iter().flat_map(|entry| beside(bar, entry)).collect();
        }
        out.extend(kept);
    }
    out
}
// The entry where the bar is not met: once for each of the bar's states that may be what is missing, those before it standing.
fn beside<'a>(bar: &All, entry: Entry<'a>) -> Vec<Entry<'a>> {
    if excludes(bar, &entry.asks) {
        return vec![entry];
    }
    let left: Vec<Asked> = bar.difference(&entry.asks).cloned().collect();
    let without = |nth: usize| {
        let mut entry = entry.clone();
        entry.asks.extend(left[..nth].iter().cloned());
        entry.asks.insert(turned(&left[nth]));
        entry
    };
    (0..left.len()).map(without).collect()
}
// Ways that differ only in what they come after, or in where she stands, are one.
fn joined(ways: Vec<Way>) -> Vec<Way> {
    let mut out: Vec<Way> = Vec::new();
    for way in ways {
        let is_after = !way.after.is_empty();
        let is_same = |of: &&mut Way| {
            of.air == way.air && of.held == way.held && of.asks == way.asks && of.after.is_empty() != is_after
        };
        match out.iter_mut().find(is_same) {
            Some(same) => same.after.extend(way.after),
            None => out.push(way),
        }
    }
    let mut both: Vec<Way> = Vec::new();
    for way in out {
        let is_same =
            |of: &&mut Way| of.held == way.held && of.asks == way.asks && of.after.is_empty() == way.after.is_empty();
        match both.iter_mut().find(is_same) {
            Some(same) => {
                same.after.extend(way.after);
                same.air = None;
            }
            None => both.push(way),
        }
    }
    both
}
// How high each way to a press stands on its input, by which the game asks first. One asked both before and after another is
// parted by where it is; those that can't be are the last.
fn placed<'a>(
    mut ways: Vec<(Press<'a>, Way)>,
    moments: &[At<'a>],
) -> (Vec<(Press<'a>, Way)>, Vec<i32>, HashSet<usize>) {
    loop {
        let orders: Vec<Vec<usize>> = moments.iter().map(|at| order(&ways, at)).collect();
        let mut above: HashSet<(usize, usize)> = HashSet::new();
        for (at, order) in moments.iter().zip(&orders) {
            let is_plain = |(of, _): &(&At, _)| of.after.is_none() && of.air == at.air && of.held == at.held;
            let plain = moments.iter().zip(&orders).find(is_plain).unwrap().1;
            // Where nothing comes on before the end, what is not given there comes behind it.
            let below = plain.iter().filter(|way| at.opens && !order.contains(way));
            for (nth, &upper) in order.iter().enumerate() {
                // What another already stands above whenever it is met needs no more above it.
                let is_kept =
                    |way: &&usize| order[..nth].iter().any(|over| ways[*over].1.asks.is_subset(&ways[**way].1.asks));
                let lower = order[nth + 1..].iter().chain(below.clone().filter(|way| !is_kept(way)));
                let lower = lower.filter(|&&lower| !excludes(&ways[upper].1.asks, &ways[lower].1.asks));
                above.extend(lower.filter(|&&lower| ways[lower].0 != ways[upper].0).map(|&lower| (upper, lower)));
            }
        }
        let mut reached = above.clone();
        for by in 0..ways.len() {
            let into: Vec<usize> = reached.iter().filter(|(_, to)| *to == by).map(|(from, _)| *from).collect();
            let from: Vec<usize> = reached.iter().filter(|(from, _)| *from == by).map(|(_, to)| *to).collect();
            reached.extend(into.iter().flat_map(|a| from.iter().map(move |b| (*a, *b))));
        }
        let circles: HashSet<usize> = (0..ways.len()).filter(|way| reached.contains(&(*way, *way))).collect();
        let parted = circles.iter().copied().collect::<BTreeSet<_>>().into_iter().find_map(|way| {
            // What stands below it, of those it is in a circle with, by what it comes after.
            let mut each: BTreeMap<i64, BTreeSet<usize>> = BTreeMap::new();
            let mut plain = BTreeSet::new();
            for (at, order) in moments.iter().zip(&orders) {
                let Some(nth) = order.iter().position(|of| *of == way) else { continue };
                let in_circle = |of: &&usize| above.contains(&(way, **of)) && reached.contains(&(**of, way));
                let below: BTreeSet<usize> = order[nth + 1..].iter().filter(in_circle).copied().collect();
                match at.after {
                    None => plain.extend(below),
                    Some(after) => each.entry(after).or_default().extend(below),
                }
            }
            let mut by: Vec<(BTreeSet<usize>, BTreeSet<i64>)> = Vec::new();
            for (after, below) in each {
                match by.iter_mut().find(|(of, _)| *of == below) {
                    Some((_, skills)) => _ = skills.insert(after),
                    None => by.push((below, [after].into())),
                }
            }
            let is_plain = ways[way].1.after.is_empty();
            by.retain(|(below, _)| !is_plain || !below.is_subset(&plain));
            let is_apart = if is_plain { !by.is_empty() } else { by.len() > 1 };
            is_apart.then(|| (way, by.into_iter().map(|(_, after)| after).collect::<Vec<_>>()))
        });
        if let Some((way, mut parts)) = parted {
            if !ways[way].1.after.is_empty() {
                ways[way].1.after = parts.remove(0);
            }
            let more: Vec<_> =
                parts.into_iter().map(|after| (ways[way].0, Way { after, ..ways[way].1.clone() })).collect();
            ways.splice(way + 1..way + 1, more);
            continue;
        }
        let mut first: Vec<usize> = Vec::new();
        orders.iter().flatten().for_each(|way| first.extend((!first.contains(way)).then_some(*way)));
        let place = |way: &usize| first.iter().position(|of| of == way);
        above.retain(|(upper, lower)| !reached.contains(&(*lower, *upper)) || place(upper) < place(lower));
        let mut levels = vec![0; ways.len()];
        for _ in 0..ways.len() {
            for &(upper, lower) in &above {
                levels[upper] = levels[upper].max(levels[lower] + 1);
            }
        }
        return (ways, levels, circles);
    }
}
// The ways an input gives there, first to last.
fn order(ways: &[(Press, Way)], at: &At) -> Vec<usize> {
    let mut out = Vec::new();
    for entry in &at.entries {
        let of = |is: &dyn Fn(&Way) -> bool| {
            ways.iter().position(|(press, way)| Gives::Press(*press) == entry.gives && is(way))
        };
        let own = of(&|way| way.is_at(at.after, at.air, at.held) && way.asks == entry.asks);
        let or = |after: Option<i64>| of(&|way| way.is_at(after, at.air, at.held) && way.asks.is_subset(&entry.asks));
        out.extend(own.or_else(|| or(at.after)).or_else(|| or(None)).filter(|way| !out.contains(way)));
    }
    out
}
