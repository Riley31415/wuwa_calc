use std::collections::{BTreeMap, BTreeSet, HashSet};

use serde_json::Value;

use super::super::super::pairs;
use super::super::Answer::{Asks, Known};
use super::super::{Asked, Maker, What};

// The game's own frame of a play that ends it.
const END: i64 = i32::MAX as i64;
// What `buttons::Met` has beside skills for where she stands.
const GROUND: i64 = 1;
const AIR: i64 = 2;

// A tag or a buff that something holds up, and whether anything of that is left that this cannot say.
pub struct Holders {
    pub of: Of,
    pub is_whole: bool,
}
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Of {
    Tag(i64),
    Buff(i64),
}
// Those whose buffs hang together share one `buttons::Kept`: its place, and which of its buffs count for each.
#[derive(Default)]
pub struct Grouped {
    pub kept: Vec<String>,
    pub places: BTreeMap<Of, (usize, u64)>,
}
type Steps = BTreeMap<String, Vec<(i64, usize, bool, String)>>;
const ON_FIELD: &str = "行为状态.逻辑状态.前台";
// Whom a row gives to that is not her.
const FOES: [&str; 5] = ["target", "aimed at", "attacker", "enemies", "giver's enemies"];
// A tag put on by itself, among the buffs: further down than any id.
const LOOSE: i64 = i64::MIN / 2;
fn tag_put_on(buff: i64) -> Option<i64> {
    (buff < LOOSE / 2).then(|| buff - LOOSE)
}

// The buff rows of a resonator and those of others that she is given, and those that nothing gives.
pub struct Rows<'a> {
    all: BTreeMap<i64, &'a Value>,
    nobodys: HashSet<i64>,
}
impl<'a> Rows<'a> {
    fn new(of: &super::super::Data<'a>) -> Rows<'a> {
        let others = pairs(of.tags).flat_map(|(_, by)| pairs(&by["rows"]));
        let all = others.chain(pairs(of.buffs)).filter_map(|(id, row)| Some((id.parse().ok()?, row))).collect();
        Rows { all, nobodys: pairs(of.tags).flat_map(|(_, by)| numbers(&by["nobody"])).collect() }
    }
}
// What gives one buff for another, by what becomes of that one.
const LINKS: [&str; 4] = ["runsOut", "cutShort", "overflows", "also"];

struct Reader<'a, 'b> {
    maker: &'b Maker<'a>,
    buffs: Vec<i64>,
    // Those the tag counts, before those they come from or end by.
    own: usize,
    is_whole: bool,
}

impl<'a> Maker<'a> {
    fn rows_of(&self) -> &Rows<'a> {
        self.rows.get_or_init(|| Rows::new(&self.of))
    }
    // The buffs of a tag that something gives.
    pub fn buffs_of(&self, id: i64) -> Vec<i64> {
        let by = &self.of.tags[id.to_string()];
        let all = by["buffs"].as_array().into_iter().flatten().filter_map(Value::as_i64);
        all.filter(|buff| !self.is_nobodys(*buff)).collect()
    }
    fn is_nobodys(&self, buff: i64) -> bool {
        self.rows_of().nobodys.contains(&buff)
    }
    // The buffs that count for it.
    fn own_buffs(&self, of: Of) -> Vec<i64> {
        let id = match of {
            Of::Tag(id) => id,
            Of::Buff(id) => return vec![id],
        };
        let mut acts = self.of.tags[id.to_string()]["acts"].as_array().into_iter().flatten();
        let loose = acts.any(|act| act["gives"][0] == "tag").then_some(LOOSE + id);
        self.buffs_of(id).into_iter().chain(loose).collect()
    }
    pub fn grouped(&self, asked: &BTreeSet<Of>) -> Grouped {
        // By all that each hangs on, those with something in common together.
        let mut groups: Vec<(BTreeSet<i64>, Vec<Of>)> = Vec::new();
        for &of in asked {
            let mut reader = Reader::new(self, self.own_buffs(of));
            reader.written();
            let (mut buffs, mut all) = (reader.buffs.into_iter().collect::<BTreeSet<i64>>(), vec![]);
            groups.retain_mut(|(others, tags)| {
                let is_apart = others.is_disjoint(&buffs);
                if !is_apart {
                    buffs.append(others);
                    all.append(tags);
                }
                is_apart
            });
            all.push(of);
            groups.push((buffs, all));
        }
        let mut out = Grouped::default();
        for (nth, (_, tags)) in groups.into_iter().enumerate() {
            let mut own: Vec<i64> = Vec::new();
            for buff in tags.iter().flat_map(|of| self.own_buffs(*of)) {
                own.extend((!own.contains(&buff)).then_some(buff));
            }
            let mut reader = Reader::new(self, own);
            out.kept.push(reader.written());
            assert!(reader.buffs.len() <= 64, "{}: {} buffs behind the tags {tags:?}", self.of.id, reader.buffs.len());
            for of in tags {
                let counts = self.own_buffs(of).into_iter().fold(0, |all, buff| all | 1 << reader.place(buff));
                out.places.insert(of, (nth, counts));
            }
        }
        out
    }
    pub fn holders(&self, of: Of) -> Option<Holders> {
        let by = match of {
            Of::Tag(id) => &self.of.tags[id.to_string()],
            Of::Buff(_) => &Value::Null,
        };
        let buffs = self.own_buffs(of);
        if buffs.is_empty() {
            return None;
        }
        let mut reader = Reader::new(self, buffs);
        reader.written();
        let named = |kind: &str| pairs(&by[kind]).map(|(name, _)| name.clone()).collect::<Vec<_>>();
        let blueprints = by["blueprints"].as_array().into_iter().flatten().filter_map(Value::as_str).map(String::from);
        let acts = by["acts"].as_array().map(Vec::as_slice).unwrap_or_default();
        let is_read = |name: &String| acts.iter().any(|act| act["ability"] == **name);
        let is_whole = reader.is_whole && named("abilities").into_iter().chain(blueprints).all(|name| is_read(&name));
        Some(Holders { of, is_whole })
    }
}

fn numbers(of: &Value) -> impl Iterator<Item = i64> {
    // A row alone, or with how many of it or what it asks.
    of.as_array().into_iter().flatten().filter_map(|one| one.as_i64().or_else(|| one[0].as_i64()))
}

impl<'a, 'b> Reader<'a, 'b> {
    fn new(maker: &'b Maker<'a>, buffs: Vec<i64>) -> Reader<'a, 'b> {
        Reader { maker, own: buffs.len(), buffs, is_whole: true }
    }
    fn row(&self, buff: i64) -> &'a Value {
        self.maker.rows_of().all.get(&buff).copied().unwrap_or(&Value::Null)
    }
    fn rows(&self) -> impl Iterator<Item = (i64, &'a Value)> {
        self.maker.rows_of().all.iter().map(|(id, row)| (*id, *row))
    }
    // Where the server gives it: with an inherent skill she has it, a branch or a node is the kit's to say.
    fn parts(&self, buff: i64) -> Vec<&'a str> {
        let of = pairs(self.maker.of.tags).find_map(|(_, by)| by["parts"][buff.to_string()].as_array());
        of.into_iter().flatten().filter_map(|part| part[0].as_str()).collect()
    }
    fn place(&mut self, buff: i64) -> usize {
        self.buffs.iter().position(|of| *of == buff).unwrap_or_else(|| {
            self.buffs.push(buff);
            self.buffs.len() - 1
        })
    }
    fn places(&mut self, of: Vec<i64>) -> String {
        let places: BTreeSet<usize> = of.into_iter().map(|buff| self.place(buff)).collect();
        format!("&{places:?}").replace(['{', '}'], "|").replacen('|', "[", 1).replacen('|', "]", 1)
    }
    // The buffs that give one of those known, or clear one, and what they themselves come from.
    fn gather(&mut self) {
        let mut at = 0;
        while at < self.buffs.len() {
            let buff = self.buffs[at];
            self.asked_by(buff);
            at += 1;
            let all = self.rows();
            let gives = |row: &Value, kind: &str| numbers(&row[kind]).any(|of| of == buff);
            let brings = |row: &Value| LINKS.iter().any(|kind| gives(row, kind));
            let clears = |row: &Value| {
                let of = ["clears", "refuses"].into_iter().flat_map(|kind| row[kind].as_array().into_iter().flatten());
                at <= self.own
                    && (gives(row, "takes") || of.into_iter().any(|tag| numbers(&tag["buffs"]).any(|of| of == buff)))
            };
            let found: Vec<i64> = all
                .filter(|(id, row)| (brings(row) || clears(row)) && !self.maker.is_nobodys(*id))
                .map(|(id, _)| id)
                .collect();
            found.into_iter().for_each(|id| {
                self.place(id);
            });
        }
    }
    // The buffs its conditions name are of it too.
    fn asked_by(&mut self, buff: i64) {
        let row = self.row(buff).clone();
        for of in ["works", "needs", "ends"].iter().flat_map(|kind| row[*kind].as_array().into_iter().flatten()) {
            self.met(of);
        }
        self.watched(buff, &mut Vec::new(), &mut Vec::new());
    }
    fn written(&mut self) -> String {
        self.gather();
        let mut steps = Steps::new();
        let mut sourced: BTreeSet<usize> = BTreeSet::new();
        let mut out: Vec<String> = Vec::new();
        let mut at = 0;
        while at < self.buffs.len() {
            let buff = self.buffs[at];
            self.played(buff, at, &mut steps, &mut sourced);
            self.acted(buff, at, &mut steps, &mut sourced);
            let row = self.row(buff).clone();
            let mut works = Vec::new();
            let mut bars = Vec::new();
            self.watched(buff, &mut works, &mut bars);
            let parts = self.parts(buff);
            self.is_whole &= parts.iter().all(|part| *part == "inherent") && !self.is_moved_elsewhere(buff);
            let is_born =
                !parts.is_empty() || pairs(self.maker.of.tags).any(|(_, by)| numbers(&by["born"]).any(|of| of == buff));
            let is_brought = self.rows().any(|(id, other)| {
                self.buffs.contains(&id) && LINKS.iter().any(|kind| numbers(&other[*kind]).any(|of| of == buff))
            });
            if !sourced.contains(&at) && !is_born && !is_brought && bars.is_empty() && !self.maker.is_nobodys(buff) {
                self.is_whole = false;
            }
            let all = |kind: &str| row[kind].as_array().into_iter().flatten();
            works.extend(all("works").flat_map(|of| self.met(of)));
            let needs: Vec<String> = all("needs").flat_map(|of| self.met(of)).collect();
            let ends: Vec<String> = row["ends"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|of| self.met(of))
                .filter(|of| !of.is_empty())
                .map(|of| format!("&[{}]", of.join(", ")))
                .collect();
            let [clears, refuses] = ["clears", "refuses"].map(|kind| {
                let of = row[kind].as_array().into_iter().flatten().flat_map(|tag| numbers(&tag["buffs"]));
                let taken = numbers(&row["takes"]).filter(|_| kind == "clears");
                let there = of.chain(taken).filter(|of| self.buffs.contains(of) && *of != buff).collect();
                self.places(there)
            });
            // Several that run out one by one, and those given several at once.
            let most = row["stacks"].as_i64().unwrap_or(1);
            let is_many = |of: &Value| of[1].as_i64().is_some_and(|n| n > 1);
            // Those taken a few at a time.
            let mut some = row["takes"]
                .as_array()
                .into_iter()
                .flatten()
                .filter(|of| self.buffs.contains(&of[0].as_i64().unwrap()));
            let is_part = some.any(|of| {
                of[1]
                    .as_i64()
                    .is_some_and(|n| n > 0 && n < self.row(of[0].as_i64().unwrap())["stacks"].as_i64().unwrap_or(1))
            });
            self.is_whole &= !is_part;
            let links = LINKS.iter().flat_map(|kind| row[*kind].as_array().into_iter().flatten());
            self.is_whole &= !links.into_iter().any(is_many) && (most == 1 || row["expiresBy"].is_null());
            let [first, more] = ["starts", "adds"].map(|kind| row[kind].as_i64().unwrap_or(1));
            let [over, cut, spills, with] = LINKS.map(|kind| {
                let there = numbers(&row[kind]).filter(|of| self.buffs.contains(of)).collect();
                self.places(there)
            });
            let lasts =
                row["seconds"].as_f64().map_or("i32::MAX".to_string(), |s| ((s * 60.0).round() as i64).to_string());
            out.push(format!(
                "Buff {{ born: {is_born}, lasts: {lasts}, most: {most}, adds: [{first}, {more}], empties: {}, bars: &[{}], needs: &[{}], works: &[{}], \
                 ends: &[{}], over: {over}, cut: {cut}, spills: {spills}, with: {with}, clears: {clears}, \
                 refuses: {refuses} }}",
                row["emptiedBySpill"] == true,
                bars.join(", "),
                needs.join(", "),
                works.join(", "),
                ends.join(", "),
            ));
            at += 1;
        }
        let steps: Vec<String> = steps
            .into_iter()
            .map(|(key, mut of)| {
                // One taken and given on the same frame is given.
                of.sort_by_key(|(at, nth, adds, _)| (*at, *adds, *nth));
                of.dedup();
                let of = of.into_iter().map(|(at, buff, adds, when)| {
                    format!("Step {{ at: {at}, buff: {buff}, adds: {adds}, when: &[{when}] }}")
                });
                format!("({key:?}, &[{}])", of.collect::<Vec<_>>().join(", "))
            })
            .collect();
        format!("Kept {{ buffs: &[{}], steps: &[{}] }}", out.join(", "), steps.join(", "))
    }
    // What the plays do to it: as they start and end, on a frame, and by a hit.
    fn played(&mut self, buff: i64, nth: usize, steps: &mut Steps, sourced: &mut BTreeSet<usize>) {
        for (key, play) in pairs(self.maker.of.plays) {
            let starts = play["starts"].as_i64().unwrap_or(0);
            let mut of = Vec::new();
            let gives = &play["gives"];
            let all = |kind: &str| gives[kind].as_array().into_iter().flatten().filter_map(Value::as_i64);
            for (kind, at, adds) in [
                ("start", starts, true),
                ("while", starts, true),
                ("startRemoves", starts, false),
                ("end", END, true),
                ("while", END, false),
                ("endRemoves", END, false),
            ] {
                of.extend(all(kind).filter(|id| *id == buff).map(|_| (at, nth, adds, String::new())));
            }
            for (kind, adds) in [("at", true), ("removes", false), ("held", true)] {
                for line in gives[kind].as_array().into_iter().flatten() {
                    let id = usize::from(kind == "held") + 1;
                    if line[id] != buff {
                        continue;
                    }
                    let Some(when) = self.asked(&line[id + 1]) else { continue };
                    of.push((line[0].as_i64().unwrap(), nth, adds, when));
                    if kind == "held" {
                        of.push((line[1].as_i64().unwrap(), nth, false, String::new()));
                    }
                }
            }
            for hit in play["hits"].as_array().into_iter().flatten() {
                let own = ["self", "once"].iter().flat_map(|kind| numbers(&hit["gives"][*kind]).collect::<Vec<_>>());
                let frame = hit["hitFrame"].as_i64().unwrap_or(starts);
                of.extend(own.into_iter().filter(|id| *id == buff).map(|_| (frame, nth, true, String::new())));
            }
            if of.iter().any(|step| step.2) {
                sourced.insert(nth);
            }
            if !of.is_empty() {
                steps.entry(self.maker.key_of(key)).or_default().extend(of);
            }
        }
    }
    // What the abilities do to it by themselves.
    fn acted(&mut self, buff: i64, nth: usize, steps: &mut Steps, sourced: &mut BTreeSet<usize>) {
        let mut met: Vec<&Value> = Vec::new();
        let of_all = pairs(self.maker.of.tags).flat_map(|(_, by)| by["acts"].as_array().into_iter().flatten());
        let put_on = tag_put_on(buff);
        let of_tag = put_on.map(|tag| &self.maker.of.tags[tag.to_string()]["acts"]);
        let of_tag = of_tag.and_then(Value::as_array).into_iter().flatten();
        for act in of_all.filter(|_| put_on.is_none()).chain(of_tag) {
            let is = |of: &Value| if put_on.is_some() { of[0] == "tag" } else { *of == buff };
            let adds = is(&act["gives"]);
            if !adds && !is(&act["takes"]) || met.contains(&act) {
                continue;
            }
            met.push(act);
            let is_leaving = |tag: i64| self.maker.of.tags[tag.to_string()]["name"] == ON_FIELD;
            if act["on"][0] == "untag" && act["on"][1].as_i64().is_some_and(is_leaving) {
                continue;
            }
            if adds {
                sourced.insert(nth);
            }
            let after = act["after"].as_f64().map_or(0, |s| (s * 60.0).round() as i64);
            let on = act["on"].as_array().map(|on| (on[0].as_str().unwrap(), on.get(1).and_then(Value::as_str)));
            let frame = match on {
                None => after,
                Some(("end", _) | ("montage", Some("over"))) => END,
                // The same as it is over, or while it plays.
                Some(("montage", Some("cut"))) if !adds => END,
                _ => {
                    self.is_whole = false;
                    continue;
                }
            };
            // The engine's own dodges are told apart by the first of each, and no other skill all have is played.
            let dodge = |skill: &Value| {
                let of = super::DODGES.iter().find(|(_, all)| skill.as_i64().is_some_and(|skill| all.contains(&skill)));
                of.map(|(first, _)| first.to_string())
            };
            let skills = act["skills"].as_array().map(Vec::as_slice).unwrap_or_default();
            let mut keys: Vec<String> = skills.iter().filter_map(dodge).collect();
            if act["common"] == true && keys.is_empty() {
                continue;
            }
            let is_dodge = !keys.is_empty();
            keys.extend(skills.iter().filter_map(|skill| {
                let of = self.maker.skills.get(&skill.as_i64()?)?;
                let named = act["montage"].as_str().and_then(|name| of.iter().find(|key| super::montage(key) == name));
                // An end is that of its last montage.
                let plain = if frame == END { of.last() } else { of.first() };
                Some(self.maker.key_of(named.or(plain)?))
            }));
            let is_apart = !is_dodge && (keys.is_empty() || !act["castBy"].is_null());
            self.is_whole &= !is_apart || act["born"] == true;
            let Some(when) = self.asked(&act["when"]) else { continue };
            keys.dedup();
            for key in keys {
                steps.entry(key).or_default().push((frame, nth, adds, when.clone()));
            }
        }
    }
    // The bar that holds it up while it is from one to another.
    fn watched(&mut self, buff: i64, works: &mut Vec<String>, bars: &mut Vec<String>) {
        let gives = |row: &Value| {
            numbers(&row["gives"]).any(|of| of == buff) && !row["to"].as_str().is_some_and(|to| FOES.contains(&to))
        };
        let rows: Vec<Value> = self
            .rows()
            .into_iter()
            .filter(|(id, row)| gives(row) && !self.maker.is_nobodys(*id))
            .map(|(_, row)| row.clone())
            .collect();
        for row in rows {
            if row["on"] != "bar" || row["whileThere"] != true || !bars.is_empty() {
                self.is_whole = false;
                continue;
            }
            for of in row["when"].as_array().into_iter().flatten() {
                let of = of.as_array().unwrap();
                match of[0].as_str().filter(|word| word.starts_with("forte")).map(|bar| self.maker.bar(bar, &of[1..])) {
                    Some(Asks(Asked { what: What::Least(bar, n), stands })) => {
                        bars.push(format!("(Kind::{bar}, {n}.0, {stands})"));
                    }
                    Some(Known(true)) => (),
                    _ => self.is_whole = false,
                }
            }
            for of in row["works"].as_array().into_iter().flatten() {
                let met = self.met(of);
                works.extend(met);
            }
        }
    }
    // What an entry of `works`, `needs` or `ends` asks, each to be so.
    fn met(&mut self, of: &Value) -> Vec<String> {
        let mut out = Vec::new();
        // It is asked while she is on the field, and not on her way out.
        let has = |how: &str, word: &str| of[how].as_array().is_some_and(|of| of.contains(&word.into()));
        let away = ["leaving", "offField"];
        let is_never = has("none", "onField") || away.iter().any(|word| has("all", word));
        if is_never {
            out.push("Met { is: true, skills: &[], buffs: &[] }".into());
        }
        if is_never || has("any", "onField") {
            return out;
        }
        for (how, tags) in pairs(of).filter(|(how, _)| *how != "of") {
            let tags: Vec<&Value> = tags
                .as_array()
                .into_iter()
                .flatten()
                .filter(|tag| **tag != "onField" && away.iter().all(|word| **tag != *word))
                .collect();
            let sets: Vec<Option<(BTreeSet<i64>, Vec<i64>)>> = tags.iter().map(|tag| self.playing(tag)).collect();
            if sets.iter().any(Option::is_none) || how == "notAll" && sets.len() > 1 {
                self.is_whole = false;
                continue;
            }
            let sets: Vec<(BTreeSet<i64>, Vec<i64>)> = sets.into_iter().flatten().collect();
            let is = matches!(how.as_str(), "all" | "any");
            let groups = if how == "any" {
                let skills = sets.iter().flat_map(|of| of.0.iter().copied()).collect();
                vec![(skills, sets.iter().flat_map(|of| of.1.iter().copied()).collect())]
            } else {
                sets
            };
            for (skills, buffs) in groups {
                let buffs = self.places(buffs);
                out.push(format!(
                    "Met {{ is: {is}, skills: &{:?}, buffs: {buffs} }}",
                    skills.into_iter().collect::<Vec<_>>()
                ));
            }
        }
        out
    }
    // What an act or a gift asks, as a list of `Met`: none where that is never so.
    fn asked(&mut self, when: &Value) -> Option<String> {
        let mut out = Vec::new();
        for word in when.as_array().into_iter().flatten() {
            let word = word.as_array().unwrap();
            let is = word[0] != "not";
            let of = if is { &word[..] } else { &word[1..] };
            let place = |at: i64| Some((BTreeSet::from([at]), vec![]));
            let id = of.get(1).and_then(Value::as_i64);
            let set = match (of[0].as_str(), id) {
                (Some("ground"), _) => place(GROUND),
                (Some("air"), _) => place(AIR),
                (Some("tag"), Some(id)) => {
                    let by = &self.maker.of.tags[id.to_string()];
                    if let Some(stands) = by["fight"].as_bool() {
                        if stands == is { continue } else { return None }
                    }
                    let is_timed = !by["plays"].is_null()
                        || by["player"] == true
                        || by["acts"].as_array().is_some_and(|of| of.iter().any(|act| act["gives"][0] == "tag"));
                    self.playing(by).filter(|_| !is_timed && !by["name"].is_null())
                }
                _ => None,
            };
            match set {
                None => self.is_whole = false,
                Some((skills, buffs)) => {
                    let (skills, buffs) = (skills.into_iter().collect::<Vec<_>>(), self.places(buffs));
                    out.push(format!("Met {{ is: {is}, skills: &{skills:?}, buffs: {buffs} }}"));
                }
            }
        }
        Some(out.join(", "))
    }
    // Whether something gives or takes it at a time no play says: a passive, or a buff that does so as it stands.
    fn is_moved_elsewhere(&self, buff: i64) -> bool {
        let is = |of: &Value| numbers(of).any(|of| of == buff);
        let hers = |row: &Value| !row["to"].as_str().is_some_and(|to| FOES.contains(&to));
        let parts =
            |row: &Value| ["byStack", "does"].map(|kind| row[kind].as_array().cloned().unwrap_or_default()).concat();
        let moves = |row: &Value| is(&row["takes"]) || is(&row["gives"]);
        let by_part = |row: &Value| parts(row).iter().any(|part| hers(part) && moves(part));
        let changes = |row: &Value| ["takes", "raisesStacks", "extendsBuffs"].iter().any(|kind| is(&row[*kind]));
        let by_buff = |(id, row): (i64, &Value)| !self.maker.is_nobodys(id) && (changes(row) || by_part(row));
        self.rows().any(by_buff)
            || pairs(self.maker.of.passives).any(|(_, row)| hers(row) && moves(row) || by_part(row))
    }
    // The skills a tag stands for, and the buffs.
    fn playing(&self, tag: &Value) -> Option<(BTreeSet<i64>, Vec<i64>)> {
        match tag["tag"].as_str().or(tag["name"].as_str())? {
            "行为状态.位置状态.空中" => return Some((BTreeSet::from([AIR]), vec![])),
            "行为状态.位置状态.地面" => return Some((BTreeSet::from([GROUND]), vec![])),
            _ => (),
        }
        if ["node", "abilities", "blueprints", "code", "cooldowns"].iter().any(|kind| !tag[*kind].is_null()) {
            return None;
        }
        let of = |kind: &str| tag[kind].as_array().into_iter().flatten();
        let skill = |of: &Value| of.as_i64().or_else(|| of.as_str()?.split(' ').next()?.parse().ok());
        let skills = of("skills").chain(of("plays")).filter_map(skill).collect();
        let buffs = of("buffs").filter_map(Value::as_i64).filter(|buff| !self.maker.is_nobodys(*buff)).collect();
        Some((skills, buffs))
    }
}
