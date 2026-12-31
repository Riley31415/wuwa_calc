use std::collections::BTreeSet;
use std::fmt::Write;

use serde_json::Value;

use super::kit::{Join, Kit};
use super::pairs;

// What the data has of a resonator's sequences and inherents, by the files of `data/`.
pub struct Data<'a> {
    pub id: &'a str,
    // The resonator's as its kit calls it.
    pub name: &'a str,
    pub nodes: &'a Value,
    pub buffs: &'a Value,
    pub passives: &'a Value,
    pub plays: &'a Value,
    pub tags: &'a Value,
    pub inputs: &'a Value,
}
// A press that is there, by a skill it is, with the plays that are its own or shot beside it.
pub struct There {
    pub skill: i64,
    pub name: String,
    pub plays: Vec<String>,
}
// An effect of the data, as an item of `pieces`.
pub struct Piece {
    pub name: String,
    pub code: String,
    // What its rows say that has no word here: such a piece is the kit's to finish.
    pub unsaid: Vec<String>,
}

pub const NODES: [(&str, &str); 8] = [
    ("S1", "S1"),
    ("S2", "S2"),
    ("S3", "S3"),
    ("S4", "S4"),
    ("S5", "S5"),
    ("S6", "S6"),
    ("I1", "INHERENT_1"),
    ("I2", "INHERENT_2"),
];
// What a fight always is, and what it never is.
const ALWAYS: [&str; 1] = ["行为状态.逻辑状态.进入战斗"];
const NEVER: [&str; 2] = ["行为状态.逻辑状态.濒死", "行为状态.位置状态.水中"];

// What nothing here is ever short of: what she takes and withstands.
const HERS_TO_TAKE: [&str; 2] = ["ToughReduce", "DamageReduce"];

// What a row does as it answers, and what it is while it is held.
const ANSWERS: [&str; 6] = ["on", "when", "gives", "cooldown", "cooldownPerTarget", "takes"];

fn ids(of: &Value) -> Vec<(i64, i64)> {
    let mut out: Vec<(i64, i64)> = Vec::new();
    for one in of.as_array().into_iter().flatten() {
        let (id, n) =
            one.as_i64().map_or_else(|| (one[0].as_i64().unwrap(), one[1].as_i64().unwrap_or(1)), |id| (id, 1));
        match out.iter_mut().find(|(of, _)| *of == id) {
            Some((_, so_far)) => *so_far += n,
            None => out.push((id, n)),
        }
    }
    out
}
fn all_of(parts: Vec<String>) -> String {
    match &parts[..] {
        [] => "Trigger::Always".into(),
        [one] => one.clone(),
        _ => format!("Trigger::All(&[{}])", parts.join(", ")),
    }
}
fn any_of(parts: Vec<String>) -> String {
    if let [one] = &parts[..] { one.clone() } else { format!("Trigger::Any(&[{}])", parts.join(", ")) }
}
// `Fusion` is FUSION, as `tag` in `build.rs` has it.
fn tags(of: &[Value]) -> String {
    of.iter().map(super::tag).collect::<Vec<_>>().join(", ")
}
fn cast(genre: &str) -> Option<&'static str> {
    Some(match genre {
        "Basic" => "Basic",
        "Heavy" => "Heavy",
        "Skill" => "Skill",
        "Liberation" => "Liberation",
        "Intro" => "Intro",
        "DodgeCounter" => "DodgeCounter",
        "Echo" => "Echo",
        "Outro" => "Outro",
        "TuneBreak" => "TuneBreak",
        "GroundDodge" => "GroundDodge",
        "AirDodge" => "AirDodge",
        "PerfectDodge" => "PerfectDodge",
        _ => return None,
    })
}

// Of a node's rows those it is worn with: one that another gives for a time is long over as a fight starts.
fn worn(rows: &Value, buffs: &Value) -> Vec<i64> {
    let all: Vec<i64> = ids(rows).into_iter().map(|(id, _)| id).collect();
    let gives = |of: i64, id: i64| of != id && mentions(&buffs[of.to_string()]["gives"], &[id]);
    let is_over = |id: i64| !buffs[id.to_string()]["seconds"].is_null() && all.iter().any(|of| gives(*of, id));
    all.iter().copied().filter(|id| !is_over(*id)).collect()
}

// The rows a kit's piece stands for by its node alone, by the piece's name: for the presses that ask one of them.
pub fn rows(nodes: &Value, buffs: &Value) -> Vec<(String, Vec<String>)> {
    let rows = |part: &str| worn(&nodes[part]["rows"], buffs).iter().map(|id| format!("buff({id})")).collect();
    NODES.iter().map(|(part, name)| (name.to_string(), rows(part))).collect()
}

// Whether a row, or one it gives, that many deep, works only with one of these.
fn asks_for(buffs: &Value, id: i64, family: &[i64], deep: u8) -> bool {
    let own = &buffs[id.to_string()];
    ["works", "needs"].iter().any(|ask| mentions(&own[*ask], family))
        || deep > 0 && ids(&own["gives"]).iter().any(|(given, _)| asks_for(buffs, *given, family, deep - 1))
}
// The buffs a kit puts in a sequence by its own word alone: they stand from birth by the data, or nothing in it leads to them.
pub fn strays(of: &Data, kit: &Kit) -> Vec<String> {
    let stray = |part: &str, name: &str| -> Vec<String> {
        let family: Vec<i64> = ids(&of.nodes[part]["rows"]).into_iter().map(|(id, _)| id).collect();
        let is_stray = |id: &i64| {
            let own = &of.buffs[id.to_string()];
            let others = pairs(of.buffs).filter(|(row, _)| **row != id.to_string()).map(|(_, row)| row);
            let leads = others.chain([of.passives, of.plays]).any(|from| mentions(from, &[*id]));
            !own.is_null()
                && !family.contains(id)
                && !asks_for(of.buffs, *id, &family, 3)
                && (mentions(&of.nodes["born"], &[*id]) || !leads)
        };
        let rows = kit.rows_of(name);
        let buffs = rows.iter().filter_map(|row| row.strip_prefix("buff(")?.trim_end_matches(')').parse().ok());
        buffs.filter(is_stray).map(|id| id.to_string()).collect()
    };
    let sequences =
        NODES.iter().filter(|(part, _)| part.starts_with('S')).map(|(part, name)| (part, stray(part, name)));
    let strays = sequences.filter(|(_, rows)| !rows.is_empty());
    strays.map(|(part, rows)| format!("{} {part} {}", of.name, rows.join(", "))).collect()
}

pub struct Maker<'a> {
    of: Data<'a>,
    kit: &'a Kit,
    there: &'a [There],
    // Whether they are made with none of the kit's own standing in, to be held against those.
    alone: bool,
    out: Vec<Piece>,
    // The rows that are said so far, by a piece or as what one lacks.
    seen: BTreeSet<i64>,
    // The presses that play a montage of the node's own, with damage rows of its own: no rate of it is theirs too.
    rated: BTreeSet<&'a str>,
}
// When a play gives a row.
#[derive(PartialEq)]
enum Given {
    AtCast,
    // For as long as it plays.
    Along,
    Later(String),
}
// One piece as it is put together, or a buff one gives.
#[derive(Default)]
struct Parts {
    changes: Vec<(&'static str, String)>,
    // A row whose stats are all it pays, with what those ask.
    pays: Vec<(String, String, bool)>,
    rows: Vec<String>,
    // What a row that only answers needs to work.
    asleep: Vec<String>,
    unsaid: Vec<String>,
}

impl<'a> Maker<'a> {
    pub fn new(of: Data<'a>, kit: &'a Kit, there: &'a [There], alone: bool) -> Maker<'a> {
        Maker { of, kit, there, alone, out: Vec::new(), seen: BTreeSet::new(), rated: BTreeSet::new() }
    }
    pub fn made(mut self) -> Vec<Piece> {
        for (part, name) in NODES {
            if self.of.nodes.get(part).is_some() {
                self.node(part, name);
            }
        }
        self.out
    }
    fn title(&self, part: &str) -> String {
        let name = self.of.nodes[part]["name"].as_str().unwrap_or_default();
        if part.starts_with('S') { format!("{} {part}: {name}", self.of.name) } else { format!("Inherent: {name}") }
    }
    fn node(&mut self, part: &str, name: &str) {
        let mut parts = Parts::default();
        let family: Vec<i64> = ids(&self.of.nodes[part]["rows"]).iter().map(|(id, _)| *id).collect();
        for id in worn(&self.of.nodes[part]["rows"], self.of.buffs) {
            parts.rows.push(format!("buff({id})"));
            self.row(id, part, name, &family, &mut parts);
        }
        for id in self.gated(&family) {
            if self.seen.contains(&id) || self.is_idle(id) {
                continue;
            }
            parts.rows.push(format!("buff({id})"));
            if ids(&self.of.nodes["born"]["rows"]).iter().any(|(born, _)| *born == id) {
                self.row(id, part, name, &family, &mut parts);
            } else {
                self.by_plays(id, part, name, &family, &mut parts);
            }
        }
        self.rated = self.with_montage_of(&family);
        for (rate, row) in pairs(self.of.buffs).filter(|(row, _)| row.split(' ').next() == Some(part)) {
            let id = super::row_id(rate);
            let when = self.when(&row["when"], "", &family, &mut parts.unsaid);
            if when.is_empty() {
                parts.unsaid.push(format!("what `{rate}` is the rates of"));
            }
            parts.rows.push(id.clone());
            parts.pays.push((id, all_of(when), false));
        }
        self.rated.clear();
        if parts.changes.is_empty() && parts.pays.is_empty() && parts.unsaid.is_empty() && !self.is_asked(&family) {
            parts.unsaid.push("nothing in the data answers to it".into());
        }
        let title = self.title(part);
        let piece = self.piece(name.into(), &title, parts, true);
        self.out.push(piece);
    }
    // The rows that work, or that a play gives, only with one of these.
    fn gated(&self, family: &[i64]) -> Vec<i64> {
        let asks = |one: &Value| self.answered(one, family) == Some(true) && !ALWAYS.contains(&tag_of(one));
        let works = |row: &Value| {
            let clauses = row["works"].as_array().into_iter().flatten();
            clauses.flat_map(|clause| clause["all"].as_array().into_iter().flatten()).any(asks)
        };
        let rows = pairs(self.of.buffs).filter(|(_, row)| works(row)).filter_map(|(id, _)| id.parse().ok());
        let by_play = |play: &'a Value| {
            let given = play["gives"].get("at").and_then(Value::as_array).into_iter().flatten();
            given.filter(|of| self.is_met(&of[2], family) == Some(true)).filter_map(|of| of[1].as_i64())
        };
        let given = pairs(self.of.plays).flat_map(|(_, play)| by_play(play));
        let all: BTreeSet<i64> = rows.chain(given).filter(|id| !family.contains(id)).collect();
        all.into_iter().collect()
    }
    // Whether a row does nothing, and nothing else goes by it.
    fn is_idle(&self, id: i64) -> bool {
        let does = |(field, of): (&String, &Value)| match field.as_str() {
            "stats" => !of.as_array().is_some_and(Vec::is_empty),
            "attributes" => !of.as_array().unwrap().iter().all(is_hers_to_take),
            "seconds" | "stacks" | "expiresBy" | "works" | "needs" | "ends" | "lostOnSwap" | "team" | "one" => false,
            _ => true,
        };
        let row = &self.of.buffs[id.to_string()];
        let others = || pairs(self.of.buffs).filter(|(of, _)| **of != id.to_string());
        let goes_by = |of: &Value| ["works", "needs", "ends", "when"].iter().any(|ask| mentions(&of[*ask], &[id]));
        !row.is_null()
            && !pairs(row).any(does)
            && !self.is_asked(&[id])
            && !others().chain(pairs(self.of.passives)).any(|(_, of)| goes_by(of) || mentions(&of["takes"], &[id]))
    }
    fn with_montage_of(&self, family: &[i64]) -> BTreeSet<&'a str> {
        let is_ours = |asked: &Value| self.is_met(&Value::Array(vec![asked.clone()]), family) == Some(true);
        let asks = |key: &String| self.of.plays[key]["when"].as_array().into_iter().flatten().any(is_ours);
        self.there.iter().filter(|of| of.plays.iter().any(asks)).map(|of| of.name.as_str()).collect()
    }
    // Whether these alone settle what a gift asks: `None` where it asks something else too, or nothing.
    fn is_met(&self, when: &Value, family: &[i64]) -> Option<bool> {
        let of = when.as_array().filter(|when| !when.is_empty())?;
        let is_ours = |asked: &Value| {
            let buffs = ids(&self.of.tags[asked[1].to_string()]["buffs"]);
            asked[0] == "tag" && buffs.iter().any(|(row, _)| family.contains(row))
        };
        of.iter().all(is_ours).then_some(true)
    }
    // The skills whose plays give a row, and when.
    fn giving(&self, id: i64, family: &[i64]) -> Vec<(i64, Given)> {
        let mut out = Vec::new();
        for (key, play) in pairs(self.of.plays) {
            let Ok(skill) = key.split(' ').next().unwrap().parse() else { continue };
            let gives = &play["gives"];
            let later = |what: String| (skill, Given::Later(format!("{id} {what} of {key}")));
            let starts = play["starts"].as_i64().unwrap_or(0);
            for of in gives["start"].as_array().into_iter().flatten().filter(|of| **of == id) {
                out.push(if starts == 0 { (skill, Given::AtCast) } else { later(format!("with {of}")) });
            }
            for of in gives["held"].as_array().into_iter().flatten().filter(|of| of[2] == id) {
                let is_whole = of[0] == starts && of[1].as_i64() >= play["endSkill"].as_i64() && of.get(3).is_none();
                out.push(if is_whole { (skill, Given::Along) } else { later(format!("from {} to {}", of[0], of[1])) });
            }
            for of in gives["at"].as_array().into_iter().flatten().filter(|of| of[1] == id) {
                let is_plain = of.get(2).is_none() || self.is_met(&of[2], family) == Some(true);
                out.push(if is_plain && of[0] == starts && starts == 0 {
                    (skill, Given::AtCast)
                } else {
                    later(format!("at {}", of[0]))
                });
            }
            let hits = play["hits"].as_array().into_iter().flatten();
            out.extend(hits.filter(|hit| mentions(&hit["gives"], &[id])).map(|_| later("on a hit".into())));
        }
        // One of a skill's montages can give what the others don't.
        let without = |(key, play): &(&String, &Value)| {
            let skill = key.split(' ').next().unwrap().parse().unwrap_or(0);
            let deals = play["hits"].as_array().is_some_and(|hits| !hits.is_empty()) && play["starts"].is_null();
            let gives = |(of, _): &(i64, Given)| *of == skill;
            (deals && !mentions(&play["gives"], &[id]) && out.iter().any(gives)).then_some((skill, key.to_string()))
        };
        let others: Vec<(i64, String)> = pairs(self.of.plays).filter_map(|of| without(&of)).collect();
        out.extend(others.into_iter().map(|(skill, key)| (skill, Given::Later(format!("{id} not of {key}")))));
        out
    }
    fn by_plays(&mut self, id: i64, part: &str, name: &str, family: &[i64], to: &mut Parts) {
        let giving = self.giving(id, family);
        let later: BTreeSet<&String> = giving
            .iter()
            .filter_map(|(_, when)| if let Given::Later(when) = when { Some(when) } else { None })
            .collect();
        if giving.is_empty() || !later.is_empty() {
            self.seen.insert(id);
            to.unsaid.extend(giving.is_empty().then(|| format!("what gives {id}")));
            to.unsaid.extend(later.into_iter().cloned());
            return;
        }
        let skills: BTreeSet<i64> = giving.iter().map(|(skill, _)| *skill).collect();
        let row = &self.of.buffs[id.to_string()];
        let pays_on = |asked: &Value| {
            asked[0] == "skill"
                && asked.as_array().unwrap()[1..].iter().all(|of| skills.contains(&of.as_i64().unwrap()))
        };
        // It is there for all that it pays on, so it may as well always be.
        if row["on"].is_null() && row["when"].as_array().into_iter().flatten().any(pays_on) {
            return self.row(id, part, name, family, to);
        }
        if giving.iter().any(|(_, when)| *when == Given::Along) {
            self.seen.insert(id);
            to.unsaid.push(format!("{id} while {skills:?} play"));
            return;
        }
        let asked: Vec<Value> = ["skill".into()].into_iter().chain(skills.into_iter().map(Value::from)).collect();
        let gift = serde_json::json!({ "on": "cast", "when": [asked], "gives": [id] });
        self.answer(id, &gift, "buffs", part, name, family, to);
    }
    // Whether a press or a montage asks for one of these.
    fn is_asked(&self, family: &[i64]) -> bool {
        let has = |of: &Value| ids(&of["buffs"]).iter().any(|(row, _)| family.contains(row));
        let tags = pairs(self.of.tags).filter(|(_, of)| has(of)).filter_map(|(tag, _)| tag.parse().ok());
        let asked: Vec<i64> = family.iter().copied().chain(tags).collect();
        mentions(self.of.inputs, &asked) || pairs(self.of.plays).any(|(_, play)| mentions(&play["when"], &asked))
    }
    // Everything a held row does, on the piece or the buff it is part of.
    fn row(&mut self, id: i64, part: &str, name: &str, family: &[i64], to: &mut Parts) {
        self.seen.insert(id);
        let row = &self.of.buffs[id.to_string()];
        if row.is_null() {
            to.unsaid.push(format!("{id}, which is not in `buffs/`"));
            return;
        }
        for (field, _) in pairs(row) {
            let is_known = matches!(
                field.as_str(),
                "stats"
                    | "seconds"
                    | "stacks"
                    | "expiresBy"
                    | "lostOnSwap"
                    | "works"
                    | "needs"
                    | "passives"
                    | "team"
                    | "also"
                    | "nothing"
                    | "ends"
            ) || field == "attributes" && row[field].as_array().unwrap().iter().all(is_hers_to_take)
                || ANSWERS.contains(&field.as_str());
            if !is_known {
                to.unsaid.push(format!("{id} `{field}`"));
            }
        }
        if row["cooldown"].is_f64() | row["cooldown"].is_i64() && row["on"].is_null() {
            to.unsaid.push(format!("{id} `cooldown`"));
        }
        to.unsaid.extend(self.open(id, family));
        let pays = row["stats"].as_array().is_some_and(|stats| !stats.is_empty());
        let mut asks = row["works"].as_array().into_iter().flatten();
        let sleeps = self.sleeps(row) && asks.any(|clause| !self.is_settled(clause, family));
        if pays {
            let when = if row["on"].is_null() { self.when(&row["when"], "", family, &mut to.unsaid) } else { vec![] };
            to.pays.push((id.to_string(), all_of(when), sleeps));
        }
        if !row["on"].is_null() {
            if sleeps && !pays {
                to.asleep.push(format!("crate::buffs::B{}.sleeps({id})", self.of.id));
            }
            self.answer(id, row, "buffs", part, name, family, to);
        }
        for (passive, _) in ids(&row["passives"]) {
            let of = &self.of.passives[passive.to_string()];
            to.rows.push(format!("passive({passive})"));
            if of.is_null() {
                to.unsaid.push(format!("passive {passive}, which is not in `passives/`"));
                continue;
            }
            for (field, _) in pairs(of).filter(|(field, _)| *field != "nothing" && !ANSWERS.contains(&field.as_str())) {
                to.unsaid.push(format!("passive {passive} `{field}`"));
            }
            self.answer(passive, of, "passives", part, name, family, to);
        }
    }
    // What a row or a passive does as it is set off.
    fn answer(&mut self, id: i64, row: &Value, table: &str, part: &str, name: &str, family: &[i64], to: &mut Parts) {
        let on = row["on"].as_str().unwrap_or("nothing");
        let side = match on {
            "cast" => "at_cast",
            "hit" => "after_hit",
            "end" => "at_end",
            _ => {
                to.unsaid.push(format!("{id} on `{on}`"));
                return;
            }
        };
        let mut when = self.when(&row["when"], on, family, &mut to.unsaid);
        let (mut gives, mut gains, mut takes, mut plays) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
        if !row["cooldown"].is_null() || !row["cooldownPerTarget"].is_null() {
            let cooldown = format!("{name}_{id}_COOLDOWN");
            let (kind, of) =
                if table == "buffs" { ("buff", "crate::buffs::B") } else { ("passive", "crate::cooldowns::P") };
            let code = format!("rows: rows(&[{kind}({id})]), duration: {of}{}.cooldown({id}), ..BUFF", self.of.id);
            when.push(format!("Trigger::Not(&Trigger::Held(&{cooldown}))"));
            gives.push(format!("own(&{cooldown})"));
            self.out.push(Piece { name: cooldown, code, unsaid: vec![] });
        }
        let family = [family, &[id]].concat();
        let on_target = match row["to"].as_str() {
            None if row["to"].is_null() => false,
            Some("target") => true,
            _ => {
                to.unsaid.push(format!("{id} `to` {}", row["to"]));
                false
            }
        };
        for (given, n) in ids(&row["gives"]) {
            let of = &self.of.buffs[given.to_string()];
            self.seen.insert(given);
            if self.is_idle(given) {
                continue;
            }
            if of.is_null() {
                to.unsaid.push(format!("{given}, which it gives and is not in `buffs/`"));
                continue;
            }
            if of.get("nothing").is_some() && of.get("gives").is_none() {
                continue;
            }
            if of["stats"].is_null() && of["seconds"].is_null() && of["once"].is_null() {
                self.instant(given, of, &family, &mut gains, &mut plays, &mut to.unsaid);
                continue;
            }
            let alike = self.alike(given, &row["gives"], &family);
            if alike[0] != given {
                continue;
            }
            let n = n * of["starts"].as_i64().unwrap_or(1);
            let holder = if of["team"] == true {
                "team"
            } else if on_target {
                "enemy"
            } else {
                "own"
            };
            let named = self.given(&alike, part, name, &family, &mut to.unsaid);
            let gift = format!("{holder}(&{named}){}", if n > 1 { format!(".n({n})") } else { String::new() });
            // Two rows can be one effect of the kit's.
            if !gives.contains(&gift) {
                gives.push(gift);
            }
        }
        for (taken, n) in ids(&row["takes"]) {
            match self.standing(&[format!("buff({taken})")]) {
                Some(of) => takes.push(format!("own(&{of}).n({n})")),
                None => to.unsaid.push(format!("{id} takes {taken}")),
            }
        }
        if [&takes, &gives, &gains, &plays].iter().all(|of| of.is_empty()) {
            return;
        }
        let mut code = format!("Change {{ when: {}", all_of(when));
        for (field, of) in [("takes", takes), ("gives", gives), ("gains", gains), ("plays", plays)] {
            if !of.is_empty() {
                write!(code, ", {field}: &[{}]", of.join(", ")).unwrap();
            }
        }
        to.changes.push((side, code + ", ..CHANGE }"));
    }
    // A row that is on nobody: what it does as it is given.
    fn instant(
        &self,
        id: i64,
        row: &Value,
        family: &[i64],
        gains: &mut Vec<String>,
        plays: &mut Vec<String>,
        unsaid: &mut Vec<String>,
    ) {
        for (field, of) in pairs(row) {
            match field.as_str() {
                "gains" => {
                    for gain in of.as_array().into_iter().flatten() {
                        let bar = gain[0].as_str().and_then(super::kind).filter(|bar| *bar != "Stamina");
                        match (bar, gain[1].as_f64()) {
                            (Some(bar), Some(n)) if gain.as_array().unwrap().len() == 2 => {
                                gains.push(format!("(Kind::{}, {n:?})", self.kit.bar(bar)));
                            }
                            _ => unsaid.push(format!("{id} gains {gain}")),
                        }
                    }
                }
                "plays" => {
                    for played in of.as_array().into_iter().flatten() {
                        let key = format!("{} {}", played[0].as_str().unwrap_or_default(), played[1]);
                        let mut presses = self.kit.plays().into_iter().chain(self.kit.plays_apart());
                        match presses.find(|(of, _)| *of == key) {
                            Some((_, press)) => plays.push(format!("&super::{press}")),
                            None => unsaid.push(format!("{id} plays {key}")),
                        }
                    }
                }
                "needs" => {
                    let clauses = of.as_array().into_iter().flatten();
                    let open = clauses.filter(|clause| !self.is_settled(clause, family));
                    unsaid.extend(open.map(|clause| format!("{id} `needs` {}", short(clause))));
                }
                "nothing" | "also" => (),
                _ => unsaid.push(format!("{id} `{field}`")),
            }
        }
    }
    // The kit's effect that carries a row, by its path from the pieces.
    fn standing(&self, rows: &[String]) -> Option<String> {
        self.kit.stands_for(rows).map(|name| if self.kit.has(name) { format!("super::{name}") } else { name.into() })
    }
    // Those given with it that differ from it by what they pay alone: one buff has all of them.
    fn alike(&self, id: i64, among: &Value, family: &[i64]) -> Vec<i64> {
        let rest = |id: i64| {
            let mut row = self.of.buffs[id.to_string()].clone();
            let pays = row.as_object_mut()?.remove("stats")?;
            let is_plain = |(field, of): (&String, &Value)| match field.as_str() {
                "seconds" | "stacks" | "expiresBy" | "lostOnSwap" | "team" | "works" | "needs" => true,
                "ends" => of.as_array().into_iter().flatten().all(|clause| self.never_ends(clause, family)),
                _ => false,
            };
            (pays.as_array()?.len() == 1 && pairs(&row).all(is_plain)).then_some(row)
        };
        let Some(own) = rest(id).filter(|_| self.alone || self.standing(&[format!("buff({id})")]).is_none()) else {
            return vec![id];
        };
        ids(among).into_iter().filter(|(of, n)| *n == 1 && rest(*of).as_ref() == Some(&own)).map(|(of, _)| of).collect()
    }
    // What a row asks to work, to be given or to stay that no effect says.
    fn open(&self, id: i64, family: &[i64]) -> Vec<String> {
        let row = &self.of.buffs[id.to_string()];
        let is_said = |asked: &str, clause: &Value| match asked {
            "works" => self.is_settled(clause, family) || self.is_tied(clause),
            "needs" => self.is_settled(clause, family),
            _ => row["lostOnSwap"] == true || self.never_ends(clause, family),
        };
        let open = |asked: &'static str| {
            let clauses = row[asked].as_array().into_iter().flatten().filter(move |clause| !is_said(asked, clause));
            clauses.map(move |clause| format!("{id} `{asked}` {}", short(clause)))
        };
        ["works", "needs", "ends"].into_iter().flat_map(open).collect()
    }
    // The buff a row is, the kit's or one made here.
    fn given(&mut self, all: &[i64], part: &str, name: &str, family: &[i64], unsaid: &mut Vec<String>) -> String {
        let id = all[0];
        if !self.alone
            && let Some(own) = self.standing(&[format!("buff({id})")])
        {
            return own;
        }
        let end = format!("_{id}");
        if let Some(known) = self.out.iter().find(|piece| piece.name.ends_with(&end)) {
            unsaid.extend(known.unsaid.iter().cloned());
            return known.name.clone();
        }
        let (named, title) = (format!("{name}{end}"), self.title(part));
        // It can lead back to itself.
        self.out.push(Piece { name: named.clone(), code: String::new(), unsaid: vec![] });
        let at = self.out.len() - 1;
        if all.len() > 1 {
            self.seen.extend(all);
            unsaid.extend(self.open(id, family));
            let (table, rows) =
                (format!("B{}", self.of.id), all.iter().map(i64::to_string).collect::<Vec<_>>().join(", "));
            self.out[at].code =
                format!("name: {title:?}, ..{{ use crate::buffs::{table}; crate::buffs!({table}, {rows}) }}");
            return named;
        }
        let mut parts = Parts { rows: vec![format!("buff({id})")], ..Parts::default() };
        let row = &self.of.buffs[id.to_string()];
        self.row(id, part, name, family, &mut parts);
        if parts.pays.is_empty() && row["stats"].is_array() {
            parts.pays.push((id.to_string(), "Trigger::Always".into(), self.sleeps(row)));
        }
        let piece = self.piece(named.clone(), &title, parts, false);
        unsaid.extend(piece.unsaid.iter().cloned());
        self.out[at] = piece;
        named
    }
    fn piece(&self, name: String, title: &str, mut parts: Parts, is_worn: bool) -> Piece {
        let mut code = format!("name: {title:?}");
        let table = format!("crate::buffs::B{}", self.of.id);
        for side in ["at_cast", "after_hit", "at_end"] {
            let of: Vec<&str> =
                parts.changes.iter().filter(|(at, _)| *at == side).map(|(_, code)| code.as_str()).collect();
            if !of.is_empty() {
                write!(code, ", {side}: &[{}]", of.join(", ")).unwrap();
            }
        }
        match &parts.asleep[..] {
            [] => (),
            [one] if is_worn && parts.changes.len() == 1 && parts.pays.is_empty() => {
                write!(code, ", sleeps: {one}").unwrap();
            }
            _ if !is_worn => (),
            _ => parts.unsaid.push("rows that sleep apart from each other".into()),
        }
        let own = parts.rows.join(", ");
        let is_alike = parts.pays.iter().all(|(_, when, sleeps)| *when == parts.pays[0].1 && !sleeps);
        match &parts.pays[..] {
            [] if is_worn && parts.rows.is_empty() => code += ", ..PIECE",
            [] if is_worn => write!(code, ", rows: rows(&[{own}]), ..PIECE").unwrap(),
            [] => write!(code, ", rows: rows(&[{own}]), ..BUFF").unwrap(),
            [(id, when, _)] => {
                if when != "Trigger::Always" {
                    write!(code, ", when: {when}").unwrap();
                }
                if parts.rows.len() > 1 {
                    write!(code, ", rows: rows(&[{own}])").unwrap();
                }
                write!(code, ", ..{table}.buff({id}){}", if is_worn { ".worn()" } else { "" }).unwrap();
            }
            all if is_worn && is_alike => {
                let lines: Vec<String> = all.iter().flat_map(|(id, ..)| self.lines(id)).collect();
                let when = &all[0].1;
                if when != "Trigger::Always" {
                    write!(code, ", when: {when}").unwrap();
                }
                write!(code, ", rows: rows(&[{own}]), stats: &[{}], ..PIECE", lines.join(", ")).unwrap();
            }
            all => {
                let pay = |(id, when, sleeps): &(String, String, bool)| {
                    let asleep = sleeps.then(|| format!("{table}.works({id})"));
                    let when = [when.clone()].into_iter().filter(|when| when != "Trigger::Always").chain(asleep);
                    let (when, lines) = (all_of(when.collect()), self.lines(id).join(", "));
                    format!("Pay {{ when: {when}, stats: &[{lines}], ..PAY }}")
                };
                let pays: Vec<String> = all.iter().map(pay).collect();
                write!(code, ", rows: rows(&[{own}]), pays: &[{}], ..PIECE", pays.join(", ")).unwrap();
            }
        }
        parts.unsaid.dedup();
        Piece { name, code, unsaid: parts.unsaid }
    }
    // By the row as a kit writes it.
    fn lines(&self, id: &str) -> Vec<String> {
        let line = |s: &Value| {
            let of = s[0].as_str().unwrap();
            format!("(Stat::{of}, {}, {})", super::number(s.get(1)), super::tag(s.get(2).unwrap_or(&Value::Null)))
        };
        let row = pairs(self.of.buffs).find(|(row, _)| super::row_id(row) == id).unwrap().1;
        row["stats"].as_array().into_iter().flatten().map(line).collect()
    }
    fn sleeps(&self, row: &Value) -> bool {
        !super::sleeps(row).starts_with("Sleeps { needs: &[]")
    }
    // Whether `works` of the row's table says all of it.
    fn is_tied(&self, clause: &Value) -> bool {
        pairs(clause).filter(|(kind, _)| *kind != "of").all(|(kind, asked)| {
            asked.as_array().unwrap().iter().all(|one| match one.as_str() {
                Some(field) => matches!((kind.as_str(), field), ("all" | "none", "onField" | "offField")),
                None => super::givers(one).is_some(),
            })
        })
    }
    // What of an ask its own node or whoever gave it answers: `None` where neither does.
    fn answered(&self, one: &Value, family: &[i64]) -> Option<bool> {
        let tag = tag_of(one);
        if ALWAYS.contains(&tag) || NEVER.contains(&tag) {
            return Some(ALWAYS.contains(&tag));
        }
        let of = one["buffs"].as_array().map_or(std::slice::from_ref(one), Vec::as_slice);
        of.iter().any(|row| row.as_i64().is_some_and(|row| family.contains(&row))).then_some(true)
    }
    fn is_settled(&self, clause: &Value, family: &[i64]) -> bool {
        pairs(clause).filter(|(kind, _)| *kind != "of").all(|(kind, asked)| {
            let mut asked = asked.as_array().unwrap().iter().map(|one| self.answered(one, family));
            match kind.as_str() {
                "all" => asked.all(|is| is == Some(true)),
                "any" => asked.any(|is| is == Some(true)),
                "none" => asked.all(|is| is == Some(false)),
                _ => asked.any(|is| is == Some(false)),
            }
        })
    }
    // Whether what takes a row off is never so while its node is there.
    fn never_ends(&self, clause: &Value, family: &[i64]) -> bool {
        pairs(clause).filter(|(kind, _)| *kind != "of").any(|(kind, asked)| {
            let mut asked = asked.as_array().unwrap().iter().map(|one| self.answered(one, family));
            match kind.as_str() {
                "all" => asked.any(|is| is == Some(false)),
                "any" => asked.all(|is| is == Some(false)),
                "none" => asked.any(|is| is == Some(true)),
                _ => asked.all(|is| is == Some(true)),
            }
        })
    }
    fn when(&self, when: &Value, on: &str, family: &[i64], unsaid: &mut Vec<String>) -> Vec<String> {
        let mut out = Vec::new();
        for asked in when.as_array().into_iter().flatten() {
            match self.asked(asked.as_array().unwrap(), on, family) {
                Ok(of) => out.push(of),
                // Rather not at all than always.
                Err(why) => {
                    unsaid.push(why);
                    out.push("Trigger::Never".into());
                }
            }
        }
        out
    }
    fn asked(&self, asked: &[Value], on: &str, family: &[i64]) -> Result<String, String> {
        let text = || Value::from(asked).to_string().replace('"', "");
        if let Some(join) = self.kit.joins.get(&text().replace(' ', "")) {
            return self.join(join).ok_or_else(text);
        }
        let numbers = || asked[1..].iter().filter_map(Value::as_i64);
        match asked[0].as_str().unwrap_or_default() {
            "skill" => {
                let presses: BTreeSet<&str> = numbers().flat_map(|skill| self.presses(skill)).collect();
                self.actions(presses).ok_or_else(text)
            }
            "genre" => {
                let casts = asked[1..].iter().map(|genre| cast(genre.as_str().unwrap_or_default()));
                let casts: Option<Vec<_>> = casts.map(|cast| Some(format!("Cast::{}", cast?))).collect();
                casts.map(|casts| format!("Trigger::Cast(&[{}])", casts.join(", "))).ok_or_else(text)
            }
            "type" | "element" | "subtype" if on != "cast" && on != "end" => {
                Ok(format!("Trigger::Type(&[{}])", tags(&asked[1..])))
            }
            "damage" if on != "cast" => self.dealt(&numbers().collect::<Vec<_>>()).ok_or_else(text),
            "tag" if asked.len() == 2 => {
                let id = asked[1].as_i64().unwrap_or_default();
                if let Some(join) = self.kit.joins.get(&format!("tag({id})")) {
                    return self.join(join).ok_or_else(text);
                }
                let given = ids(&self.of.tags[id.to_string()]["buffs"]);
                if given.iter().any(|(row, _)| family.contains(row)) {
                    return Ok("Trigger::Always".into());
                }
                let rows: Vec<String> = given.iter().map(|(row, _)| format!("buff({row})")).collect();
                let rows = [rows, vec![format!("tag({id})")]].concat();
                self.standing(&rows).map(|of| format!("Trigger::Held(&{of})")).ok_or_else(text)
            }
            "not" => self.asked(&asked[1..], on, family).map(|of| format!("Trigger::Not(&{of})")).map_err(|_| text()),
            word @ ("any" | "all") => {
                let parts: Result<Vec<String>, String> =
                    asked[1..].iter().map(|part| self.asked(part.as_array().ok_or_else(text)?, on, family)).collect();
                parts.map(if word == "any" { any_of } else { all_of })
            }
            _ => Err(text()),
        }
    }
    fn join(&self, join: &Join) -> Option<String> {
        match join {
            Join::Never => Some("Trigger::Never".into()),
            Join::Always => Some("Trigger::Always".into()),
            Join::Effect(of) if self.kit.has(of) => Some(format!("Trigger::Held(&super::{of})")),
            Join::Effect(of) => Some(format!("Trigger::Held(&{of})")),
            Join::Every(all) => all.iter().map(|one| self.join(one)).collect::<Option<Vec<_>>>().map(all_of),
            Join::Own | Join::Least(..) | Join::Most(..) => None,
        }
    }
    fn presses(&self, skill: i64) -> impl Iterator<Item = &str> {
        self.there.iter().filter(move |of| of.skill == skill).map(|of| of.name.as_str())
    }
    fn actions(&self, of: BTreeSet<&str>) -> Option<String> {
        let named: Vec<String> =
            of.iter().filter(|press| !self.rated.contains(*press)).map(|press| format!("&super::{press}")).collect();
        if named.is_empty() && !of.is_empty() {
            return Some("Trigger::Never".into());
        }
        (!named.is_empty()).then(|| format!("Trigger::Action(&[{}])", named.join(", ")))
    }
    // The presses that deal these damage rows, where they deal no other.
    fn dealt(&self, rows: &[i64]) -> Option<String> {
        let mut presses = BTreeSet::new();
        for name in self.there.iter().map(|of| of.name.as_str()).collect::<BTreeSet<_>>() {
            let plays = self.there.iter().filter(|of| of.name == name).flat_map(|of| &of.plays);
            let hits = plays.flat_map(|key| self.of.plays[key]["hits"].as_array().into_iter().flatten());
            let of: BTreeSet<i64> = hits.filter_map(|hit| hit["damage"].as_i64()).collect();
            if of.iter().any(|row| rows.contains(row)) {
                if !of.iter().all(|row| rows.contains(row)) {
                    return None;
                }
                presses.insert(name);
            }
        }
        self.actions(presses)
    }
}
fn tag_of(asked: &Value) -> &str {
    asked["tag"].as_str().unwrap_or_default()
}
fn is_hers_to_take(of: &Value) -> bool {
    HERS_TO_TAKE.iter().any(|name| of["attribute"] == *name)
}
fn mentions(of: &Value, ids: &[i64]) -> bool {
    match of {
        Value::Number(n) => n.as_i64().is_some_and(|n| ids.contains(&n)),
        Value::Array(all) => all.iter().any(|one| mentions(one, ids)),
        Value::Object(all) => {
            all.iter().any(|(name, one)| name.parse().is_ok_and(|n| ids.contains(&n)) || mentions(one, ids))
        }
        _ => false,
    }
}
fn short(clause: &Value) -> String {
    let text = clause.to_string().replace('"', "");
    if text.chars().count() > 160 { text.chars().take(157).collect::<String>() + "..." } else { text }
}
