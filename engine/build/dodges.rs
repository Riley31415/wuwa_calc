// The dodges that no kit has of its own, as each body's list of the Dodge button gives them, and the jump: what
// `resonator!` adds to a kit's presses.

use super::*;

// Every body's, which the frames of each resonator have: those the button gives, and those a perfect one is cast as on the
// ground, away and forward (`GA_LimitDodge`; in the air it has no montage).
pub const EVERYBODYS: std::ops::RangeInclusive<i64> = 100001..=100007;
const PERFECT_ONES: [i64; 2] = [100007, 100006];
const LOCKED: i64 = 1748929007;
// 前闪 and 空中前闪, which a dodge with a direction held has.
const FORWARD: [i64; 2] = [24802177, 1965311544];
// The button's list by whether a direction is held and whether the lockout is up.
const LISTS: [[&str; 2]; 2] = [["away", "away, locked"], ["forward", "forward, locked"]];

pub fn is_everybodys(key: &str) -> bool {
    key.split(' ').next().and_then(|skill| skill.parse().ok()).is_some_and(|skill| EVERYBODYS.contains(&skill))
}

// The rows that put the lockout up: by themselves, and by themselves or past their stacks.
pub struct Locks {
    pub up: Vec<String>,
    pub all: Vec<String>,
    // Of those, what goes once its holder is on the field and on the ground.
    pub landed: Vec<String>,
    shared: Vec<String>,
}
impl Locks {
    pub fn of(shared: &Value) -> Locks {
        let puts = |row: &Value| row["tags"].as_array().is_some_and(|tags| tags.iter().any(|tag| *tag == LOCKED));
        let past = |row: &Value| {
            let to = row["overflows"].as_array().into_iter().flatten();
            to.map(|of| &shared["rows"][of.to_string()]).any(puts)
        };
        let lands = |row: &Value| match &row["ends"] {
            Value::Null => false,
            ends if *ends == json!(["ground", "onField"]) => true,
            ends => panic!("actions/shared.json: a row that ends by {ends}"),
        };
        let rows = || pairs(&shared["rows"]);
        let named = |(id, _): (&String, &Value)| id.clone();
        Locks {
            up: rows().filter(|(_, row)| puts(row)).map(named).collect(),
            all: rows().filter(|(_, row)| puts(row) || past(row)).map(named).collect(),
            landed: rows().filter(|(_, row)| puts(row) && lands(row)).map(named).collect(),
            shared: rows().filter(|(_, row)| row["team"] == true).map(named).collect(),
        }
    }
    // A copy each of a shared row, or the team's one where all of theirs go at once.
    pub fn holder(&self, id: &String) -> &'static str {
        match (self.shared.contains(id), self.landed.contains(id)) {
            (false, _) => "own",
            (true, true) => "each",
            (true, false) => "team",
        }
    }
}

// What is asked with what `known` settles taken out, or none where that rules it out.
fn settled(when: &Value, known: &dyn Fn(&Value) -> Option<bool>) -> Option<Vec<Value>> {
    fn said(asked: &Value, known: &dyn Fn(&Value) -> Option<bool>) -> Option<bool> {
        let inner = || asked.as_array().unwrap()[1..].to_vec();
        match asked[0].as_str()? {
            "not" => said(&inner().into(), known).map(|is| !is),
            "any" => {
                let all: Vec<_> = inner().iter().map(|of| said(of, known)).collect();
                if all.contains(&Some(true)) { Some(true) } else { (!all.contains(&None)).then_some(false) }
            }
            _ => known(asked),
        }
    }
    let mut left = Vec::new();
    for asked in when.as_array().into_iter().flatten() {
        match said(asked, known) {
            Some(false) => return None,
            Some(true) => (),
            None => left.push(asked.clone()),
        }
    }
    Some(left)
}
// What the stick and the lockout come to in the button's list.
fn by_button(asked: &Value, moving: bool, locked: bool) -> Option<bool> {
    match asked[0].as_str()? {
        "moving" => Some(moving),
        // A direction that is held is the one she faces.
        "stick" => Some(moving && is_met(0.0, asked[1].as_str()?, asked[2].as_f64()?)),
        "tag" if asked[1] == LOCKED => Some(locked),
        _ => None,
    }
}
// And in the ability that casts a perfect one. Close to the target and facing it the one forward is that away, which is a
// press of its own here: whoever names the forward one is not so close.
fn by_trigger(asked: &Value, moving: bool) -> Option<bool> {
    match asked[0].as_str()? {
        "tag" if FORWARD.iter().any(|tag| asked[1] == *tag) => Some(moving),
        "distance" => Some(asked[1].as_str()?.starts_with('>')),
        _ => None,
    }
}

impl<'a> Maker<'a> {
    // What the kit knows of what is asked: a state it has no word for is never up. None where such a one has to be.
    fn told(&self, asks: &All) -> Option<All> {
        let is_unsaid = |of: &&Asked| matches!(of.what, What::Unsaid(_));
        (!asks.iter().any(|of| is_unsaid(&of) && of.stands))
            .then(|| asks.iter().filter(|of| !is_unsaid(of)).cloned().collect())
    }
    // The button's presses in one stance: each with what it asks, a form and what is asked there, in the order they are
    // tried. One before it that asks no more leaves nothing of a press.
    fn dodged(&self, list: &'static str, air: bool, form: &All) -> Vec<(Press<'a>, All)> {
        let at = Moment { after: None, window: false, air, held: 0 };
        let entries = self.entries(&self.asked(&[list]), at).into_iter();
        self.reached(entries.map(|entry| (entry.gives, entry.asks)), form)
    }
    // The play of the dodge that a perfect one comes out of.
    fn dash(&self, list: &'static str, air: bool, form: &All) -> Option<&Value> {
        let at = Moment { after: None, window: false, air, held: 0 };
        let mut entries = self.entries(&self.asked(&[list]), at).into_iter();
        entries.find_map(move |entry| match entry.gives {
            Gives::Press(press) => {
                both(&self.told(&entry.asks)?, form)?;
                Some(self.play(self.chain(press, air).0[0]))
            }
            _ => None,
        })
    }
    // And what that is played as: hers by what the ability that casts them asks, the one that asks most first, and behind
    // them everybody's.
    fn perfect(&self, moving: bool, air: bool, form: &All) -> Vec<(Press<'a>, All)> {
        let at = Moment { after: None, window: false, air, held: 0 };
        let mut all: Vec<(usize, i64, Vec<Value>)> = Vec::new();
        for (&skill, keys) in self.skills.iter().filter(|(skill, _)| !EVERYBODYS.contains(skill)) {
            let play = self.play(keys[0]);
            if play["cast"] != "PerfectDodge" || !play["actor"].is_null() {
                continue;
            }
            let ways = play["castBy"].as_array().into_iter().flatten().filter(|way| way["on"] == "perfect dodge");
            all.extend(ways.filter_map(|way| {
                let asked = way["when"].as_array().map_or(0, Vec::len);
                Some((asked, skill, settled(&way["when"], &|asked| by_trigger(asked, moving))?))
            }));
        }
        all.sort_by_key(|(asked, skill, _)| (std::cmp::Reverse(*asked), *skill));
        let shared = PERFECT_ONES[usize::from(moving)];
        all.extend((!air && self.skills.contains_key(&shared)).then(|| (0, shared, vec![])));
        let mut asked = Vec::new();
        for (_, skill, when) in &all {
            let whens = self.either(when);
            for State { id, ways } in self.parts(*skill, air).iter() {
                for (when, way) in whens.iter().flat_map(|when| ways.iter().map(move |way| (when, way))) {
                    let asks = when.iter().chain(way).map(|of| self.ask(of, at, Some(*skill), "Dodge press"));
                    asked.extend(met(All::new(), asks).map(|asks| (Gives::Press((*skill, *id)), asks)));
                }
            }
        }
        self.reached(asked.into_iter(), form)
    }
    fn reached(&self, all: impl Iterator<Item = (Gives<'a>, All)>, form: &All) -> Vec<(Press<'a>, All)> {
        let mut out: Vec<(Press, All)> = Vec::new();
        for (gives, asks) in all {
            let Some(mut asks) = self.told(&asks).and_then(|asks| both(&asks, form)) else { continue };
            for (_, before) in &out {
                let mut more = before.difference(&asks);
                if let (Some(one), None) = (more.next(), more.next()) {
                    asks.insert(turned(one));
                }
            }
            if let Gives::Press(press) = gives
                && !self.own.contains_key(&press.0)
                && !out.iter().any(|(_, before)| before.is_subset(&asks))
            {
                out.push((press, asks));
            }
        }
        out
    }
    fn code_of(
        &self,
        press: Press<'a>,
        air: Option<bool>,
        asks: All,
        level: i32,
        dash: Option<&Value>,
        lacks: &[String],
        locks: &Locks,
    ) -> String {
        let play = self.play(self.chain(press, air == Some(true)).0[0]);
        let cast = play["cast"].as_str().unwrap();
        let base = match cast {
            "GroundDodge" => "GROUND",
            "AirDodge" => "AIR",
            "PerfectDodge" => "PERFECT",
            _ => panic!("{}: a dodge that is cast as {cast}", self.of.id),
        };
        let way = Way { air, after: BTreeSet::new(), asks, held: 0 };
        let input = if cast == "PerfectDodge" { "PerfectDodge" } else { "Dodge" };
        let of = Pressed { input, press, way, level, in_window: false, unsaid: vec![], hold: None, begun: None };
        let engine = "$crate::engine::resonator";
        let conditions = self.conditions(&of, 0).replace("super::", "");
        let row = |id: &String| format!("&{engine}::everybodys::B{id}");
        let (before, own) = conditions.split_once("lacks: &[").unwrap_or((&conditions, "], "));
        let (own, after) = own.split_once(']').unwrap();
        let own = own.split(", ").filter(|name| !name.is_empty()).map(String::from);
        let lacks = lacks.iter().map(row).chain(own).collect::<Vec<_>>().join(", ");
        let conditions = format!("{before}lacks: &[{lacks}]{after}");
        let pays = dash.unwrap_or(play);
        let given = pays["locks"].as_array().into_iter().flatten().map(|of| of[1].to_string());
        let given: Vec<String> = given
            .filter(|id| locks.all.contains(id))
            .map(|id| format!("{}({})", locks.holder(&id), row(&id)))
            .collect();
        let mut effect = match given.join(", ") {
            none if none.is_empty() => "effect: BUFF, ".into(),
            given => format!("effect: Effect {{ grants: &[Change {{ gives: &[{given}], ..CHANGE }}], ..BUFF }}, "),
        };
        if let Some(stamina) = dash.and_then(|dash| dash["onCast"]["stamina"].as_f64()) {
            effect += &format!("casts: &[(Kind::Stamina, {stamina:?})], ");
        }
        let name = if level == -2 { "name: named(\"Forward\"), " } else { "" };
        let plays = self.played(press, air == Some(true), 0).join(", ");
        format!("Action {{ {name}{conditions}{effect}plays: &[{plays}], ..{engine}::{base} }}")
    }
    fn of_body(&self, form: &All, locks: &Locks) -> Vec<String> {
        let mut out = Vec::new();
        for (moving, lists) in LISTS.iter().enumerate() {
            let level = -1 - moving as i32;
            let mut all: Vec<(Press, Option<bool>, All, bool)> = Vec::new();
            for air in [false, true] {
                let free = self.dodged(lists[1], air, form);
                for (press, asks) in self.dodged(lists[0], air, form) {
                    let is_locked = !free.iter().any(|(of, less)| *of == press && less.is_subset(&asks));
                    match all.iter_mut().find(|(of, _, all, lock)| (*of, &*all, *lock) == (press, &asks, is_locked)) {
                        Some(known) => known.1 = None,
                        None => all.push((press, Some(air), asks, is_locked)),
                    }
                }
            }
            for (press, air, asks, is_locked) in all {
                let lacks = if is_locked { &locks.up[..] } else { &[] };
                out.push(self.code_of(press, air, asks, level, None, lacks, locks));
            }
            let mut all: Vec<(Press, Option<bool>, All, &Value)> = Vec::new();
            for air in [false, true] {
                let Some(dash) = self.dash(lists[0], air, form) else { continue };
                let pays = |dash: &Value| (dash["locks"].clone(), dash["onCast"]["stamina"].clone());
                for (press, asks) in self.perfect(moving == 1, air, form) {
                    let known = all.iter_mut().find(|of| (of.0, &of.2) == (press, &asks) && pays(of.3) == pays(dash));
                    match known {
                        Some(known) => known.1 = None,
                        None => all.push((press, Some(air), asks, dash)),
                    }
                }
            }
            for (press, air, asks, dash) in all {
                out.push(self.code_of(press, air, asks, level, Some(dash), &locks.up, locks));
            }
        }
        out
    }
}

// The plays as one body makes them, the person's or a form's, and what the data calls those that go by another's name here:
// of two montages of one name the second has a number, and is the first where the other is the other body's.
fn of_one_body(plays: &Value, person: bool) -> (Value, Vec<(String, String)>) {
    let is_person = |play: &Value| play["person"] == true;
    let skill = |key: &str| key.split(' ').next().unwrap().to_string();
    let parted: HashSet<String> = pairs(plays).filter(|(_, play)| is_person(play)).map(|(key, _)| skill(key)).collect();
    let (mut out, mut renamed) = (serde_json::Map::new(), Vec::new());
    for (key, play) in pairs(plays) {
        let mut play = play.clone();
        let mut named = key.clone();
        if parted.contains(&skill(key)) {
            if is_person(&play) != person {
                continue;
            }
            let first = format!("{} {}", skill(key), montage(key));
            let is_first = |of: &str| of == first || of.strip_prefix(&first).is_some_and(|of| of.starts_with(' '));
            let mut before = pairs(plays).take_while(|(of, _)| *of != key);
            if !before.any(|(of, play)| is_first(of) && is_person(play) == person) {
                renamed.push((first.clone(), key.clone()));
                named = first;
                let play = play.as_object_mut().unwrap();
                play.remove("otherwise");
                play.remove("picks");
            }
        }
        out.insert(named, play);
    }
    (out.into(), renamed)
}

// Each as the code of an `Action`.
pub fn dodges(of: &Data, lists: &Value, locks: &Locks, kit: &Kit) -> Vec<String> {
    let bodies: Vec<_> = pairs(of.inputs).filter(|(name, _)| *name != "tags").collect();
    let plain = Maker::new(Data { ..*of }, kit);
    let forms: Vec<Option<Asked>> = bodies
        .iter()
        .skip(1)
        .map(|(name, _)| match plain.said(&format!("form({name})")) {
            Some(Asks(of)) => Some(of),
            _ => None,
        })
        .collect();
    let mut out = Vec::new();
    for (nth, (name, body)) in bodies.iter().enumerate() {
        let form: All = match nth {
            0 => forms.iter().flatten().map(|of| Asked { stands: !of.stands, ..of.clone() }).collect(),
            _ => match &forms[nth - 1] {
                Some(of) => All::from([of.clone()]),
                None => continue,
            },
        };
        let ways = if body["Dodge press"].is_null() {
            &lists["BP_InputComponent"]["Dodge press"]
        } else {
            &body["Dodge press"]
        };
        let lists = LISTS.iter().enumerate().flat_map(|(moving, lists)| {
            lists.iter().enumerate().map(move |(locked, list)| {
                let ways = ways.as_array().unwrap().iter();
                let known = |asked: &Value| by_button(asked, moving == 1, locked == 1);
                let settle = |way: &Value| {
                    let mut left = way.clone();
                    left["when"] = settled(&way["when"], &known)?.into();
                    Some(left)
                };
                let ways: Vec<Value> = ways.filter_map(settle).collect();
                (list.to_string(), Value::from(ways))
            })
        });
        let inputs = Value::Object([(name.to_string(), Value::Object(lists.collect()))].into_iter().collect());
        let (plays, renamed) = of_one_body(of.plays, nth == 0);
        let all = Maker::new(Data { plays: &plays, inputs: &inputs, ..*of }, kit).of_body(&form, locks);
        out.extend(all.into_iter().map(|code| {
            renamed.iter().fold(code, |code, (here, there)| code.replace(&format!("{here:?}"), &format!("{there:?}")))
        }));
    }
    out
}
