use std::cell::{OnceCell, RefCell};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::rc::Rc;

use serde_json::{Value, json};

use super::fields::PLAY;
use super::kit::{Join, Kit};
use super::{kind, pairs};

#[path = "dodges.rs"]
pub mod dodges;
#[path = "tables.rs"]
mod tables;

// What the data has of a resonator, by the files of `data/`.
pub struct Data<'a> {
    pub id: &'a str,
    pub plays: &'a Value,
    pub inputs: &'a Value,
    pub names: &'a Value,
    pub tags: &'a Value,
    pub buffs: &'a Value,
    // Only for the tables.
    pub passives: &'a Value,
    pub caps: &'a Value,
}
// A press of the data, as an item of `presses`.
pub struct Made {
    pub handle: String,
    pub skill: i64,
    pub code: String,
    // Of another way to a press, or another input of it, that press, whose static it takes the rest from.
    pub root: Option<String>,
    // Whether it is another montage than that press, with damage of its own.
    pub is_montage: bool,
    // Whether that is a static there is.
    pub is_rooted: bool,
    // What the data asks for it that has no word here: such a press is the kit's to finish.
    pub unsaid: Vec<String>,
    // The plays it is made of.
    keys: Vec<String>,
    // The skill's others on the same button, which a rotation that names this one may cast.
    ways: Vec<String>,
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
const ON_FIELD: &str = "行为状态.逻辑状态.前台";
const ON_GROUND: &str = "行为状态.位置状态.地面";
// A frame's time, as the game adds it to how long a button is down.
const FRAME: f32 = 1.0 / 60.0;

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
impl Asked {
    fn need(&self) -> Option<String> {
        let What::Least(bar, n) = &self.what else { return None };
        Some(if self.stands { format!("Need::Least({bar}, {n}.0)") } else { format!("Need::Most({bar}, {}.0)", n - 1) })
    }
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

// What a kit says a condition by: its word and what it is of, or all of a distance, which is from and to whom, and how far.
fn worded(asked: &[Value]) -> String {
    fn plain(of: &Value) -> String {
        match of {
            Value::Array(all) => all.iter().map(plain).collect::<Vec<_>>().join(","),
            of => of.as_str().map_or(of.to_string(), String::from),
        }
    }
    let word = asked[0].as_str().unwrap();
    match asked.get(1) {
        None => word.into(),
        Some(_) if word == "distance" => {
            format!("{word}({})", asked[1..].iter().map(plain).collect::<Vec<_>>().join(","))
        }
        Some(of) => format!("{word}({of})").replace(' ', ""),
    }
}
// More than half the height of any resonator.
const HALF: f64 = 150.0;
// What a condition on the world comes to in every fight here: open, flat ground with no water, and a target standing on it. None where
// it depends on more, as how near the target is.
fn world(asked: &[Value], is_grounded: Option<bool>) -> Option<bool> {
    match asked[0].as_str()? {
        "targetAbove" => Some(false),
        "above" => (is_grounded == Some(true)).then_some(false),
        "trace" => traced(&asked[1], is_grounded),
        // What she stands on is the world's own.
        "floor" => Some(false),
        "hits" => Some(asked[1] == "enemy"),
        // Whether it outranks what she is in, as the fight asks of every cast.
        "priority" => Some(true),
        // Runs from the ability's start.
        "clock" => (asked[3].as_f64()? >= 60.0).then(|| asked[2].as_str().unwrap().starts_with('<')),
        _ => None,
    }
}
// Whether a trace meets anything: the ground where it goes under the feet of who stands on it, or a body on its way.
fn traced(of: &Value, is_grounded: Option<bool>) -> Option<bool> {
    let meets: Vec<&str> = match &of["meets"] {
        Value::Array(all) => all.iter().filter_map(Value::as_str).collect(),
        one => one.as_str().into_iter().collect(),
    };
    let wide = |nth: usize| of["as"][if of["as"][0] == "box" { nth } else { 1 }].as_f64().unwrap_or(0.0);
    let ends = [&of["from"], &of["to"]];
    let far = |way: &str| ends.map(|end| end[way].as_f64().unwrap_or(0.0));
    let is_any = |kinds: &[&str]| meets.iter().any(|kind| kinds.contains(kind));
    let is_self = ends.iter().all(|end| end["of"] == "self");

    let is_ground = if is_any(&["WorldStatic", "WorldStaticIgnoreBullet", "IkGround", "Visible", "Camera"]) {
        let lowest = far("up").into_iter().fold(f64::MAX, f64::min) - wide(3);
        let is_standing = |end: &Value| match &end["of"] {
            Value::String(body) => body == "self" && is_grounded == Some(true),
            body => body[0] == "companion",
        };
        match lowest {
            _ if lowest >= 0.0 => Some(false),
            _ if lowest < -HALF && ends.into_iter().all(is_standing) => Some(true),
            _ => None,
        }
    } else {
        Some(false)
    };
    let is_body = if is_any(&["Pawn", "PawnMonster"]) {
        // The target is ahead of her.
        let is_behind = is_self && far("ahead").into_iter().fold(f64::MIN, f64::max) + wide(1) < 0.0;
        is_behind.then_some(false)
    } else {
        Some(false)
    };
    match (is_ground, is_body) {
        (Some(true), _) | (_, Some(true)) => Some(true),
        (Some(false), Some(false)) => Some(false),
        _ => None,
    }
}

// A montage the ability picks in place of one the press would go on with, by where she is pressed.
struct Pick<'a> {
    key: &'a str,
    // The frame of the press it begins on.
    at: i64,
    // Whether it cuts into a plain one, or goes on from the last of them: a press of its own, not a way of the plain.
    is_apart: bool,
    // What it asks, by every way it is met.
    ways: Vec<Vec<Vec<Value>>>,
}
// What picks between the montages of a skill.
#[derive(PartialEq)]
struct State<'a> {
    id: &'a str,
    ways: Vec<Vec<Vec<Value>>>,
}

// Where an input is pressed: in or out of the window of a skill, or with nothing playing.
#[derive(Clone, Copy)]
struct Moment<'a> {
    after: Option<After<'a>>,
    window: bool,
    air: bool,
    held: i64,
}
// A skill, by the state that picks other montages of it: the end of their keys, none for the plain ones, or the whole key of the
// one montage that is picked on the way.
type Press<'a> = (i64, &'a str);
// What a press comes after: a skill, and which of its montages where the kit plays more than one, by its name. None otherwise.
type After<'a> = (i64, &'a str);
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Gives<'a> {
    Press(Press<'a>),
    // The next event is asked in its place.
    Nothing,
    // A command, or a skill the kit says is none of these: what stands below it is not given.
    Another,
    // A skill the data has no play or no name of.
    Unknown,
}
impl Gives<'_> {
    fn is_press(&self) -> bool {
        matches!(self, Gives::Press(_))
    }
}
// What an input gives where its conditions are met, and no entry before it is.
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
struct Entry<'a> {
    gives: Gives<'a>,
    asks: All,
}
// What is given with one skill playing or none, on the ground or in the air.
struct At<'a> {
    after: Option<After<'a>>,
    air: bool,
    // How long the button was held, in milliseconds.
    held: i64,
    // Whether that skill lets the next one in before its end.
    opens: bool,
    // The states it leaves up, of those that are asked elsewhere.
    holds: HashSet<What>,
    entries: Vec<Entry<'a>>,
}
// The branches of one event in one blueprint; a form's last keeps the plain one's from being asked.
struct List<'a> {
    event: &'static str,
    // How long its button has to be down, in milliseconds.
    from: i64,
    ways: Vec<&'a Value>,
    form: Option<Asked>,
    // Whether a hold asks again on every tick.
    repeats: bool,
    is_last: bool,
}
impl List<'_> {
    // The frame behind the press on which its hold lets out what asks for so long a one (`ShouldTriggerHoldEvent`).
    fn lets_out(&self, held: i64) -> i64 {
        let (from, asked) = (seconds(self.from), seconds(held));
        let is_past = |down: f32| f64::from(down) - f64::from(FRAME) > f64::from(from);
        first_down(|down| down >= from.max(asked) && (self.repeats || is_past(down)))
    }
    // What letting go of a hold is, once its own skill plays.
    fn release(&self) -> Option<&'static str> {
        BUTTONS.iter().find(|(_, events)| events[0] == self.event && self.event.ends_with(" hold")).map(|of| of.1[1])
    }
}
type On = (&'static str, &'static [&'static str]);
// One way to a press: on the ground or in the air or either, after one of these skills (none: anything).
#[derive(Clone, PartialEq)]
struct Way<'a> {
    air: Option<bool>,
    after: BTreeSet<After<'a>>,
    asks: All,
    // At the least, in milliseconds.
    held: i64,
}
impl Way<'_> {
    fn is_at(&self, after: Option<After>, air: bool, held: i64) -> bool {
        self.air != Some(!air)
            && self.held == held
            && if let Some(after) = after { self.after.contains(&after) } else { self.after.is_empty() }
    }
}
#[derive(Clone)]
struct Pressed<'a> {
    input: &'static str,
    press: Press<'a>,
    way: Way<'a>,
    level: i32,
    in_window: bool,
    unsaid: Vec<String>,
    // The frames its button is down before it comes out.
    hold: Option<i64>,
    // When another begins it by itself.
    begun: Option<String>,
}

// The last skill a branch's count goes on to.
fn last_stage(way: &Value) -> i64 {
    let first = way["skill"].as_i64().unwrap();
    let below = |of: &&Value| of[0] == "count" && of[1] == way["plusCount"] && of[2] == "<";
    let most = way["when"].as_array().into_iter().flatten().find(below).and_then(|of| of[3].as_i64());
    way["upTo"].as_i64().unwrap_or(first + most.map_or(4, |n| n - 1))
}
fn millis(seconds: &Value) -> Option<i64> {
    seconds.as_f64().map(|seconds| (seconds * 1000.0).round() as i64)
}
fn seconds(millis: i64) -> f32 {
    millis as f32 / 1000.0
}
// The first frame behind a press on which its button has been down so long, that frame's own time with it.
fn first_down(is_long: impl Fn(f32) -> bool) -> i64 {
    let mut down = 0.0;
    let mut frames = 0..;
    let is_there = |_: &i64| {
        down += FRAME;
        is_long(down)
    };
    frames.find(is_there).unwrap()
}
// The frames each button is down before its hold comes out, in the blueprint that gives this skill, else the plain one.
pub fn holds_of(inputs: &Value, skill: i64) -> [Option<i64>; 4] {
    let blueprints = || pairs(inputs).filter(|(name, _)| *name != "tags").map(|(_, of)| of);
    let gives =
        |of: &&Value| pairs(of).filter_map(|(_, ways)| ways.as_array()).flatten().any(|way| way["skill"] == skill);
    let own = blueprints().find(gives).or_else(|| blueprints().next());
    ["Basic", "Skill", "Liberation", "Dodge"].map(|button| {
        let own = own?;
        let from = holds_after(own, button);
        let repeats = own["holdRepeats"][button] == true;
        Some(List { event: "", from, ways: vec![], form: None, repeats, is_last: false }.lets_out(from))
    })
}
// How long a button is down before its hold is asked: at once where the blueprint has no time for it.
fn holds_after(blueprint: &Value, button: &str) -> i64 {
    millis(&blueprint["holdAfter"][button]).unwrap_or(0)
}
// The end of a play's key, behind its skill and its montage.
fn tail(key: &str) -> &str {
    key.splitn(3, ' ').nth(2).unwrap_or_default()
}
fn montage(key: &str) -> &str {
    key.split(' ').nth(1).unwrap_or_default()
}
// Another montage that goes by the name of one before it.
fn is_namesake(key: &str) -> bool {
    tail(key).parse::<u32>().is_ok()
}
fn is_midair(key: &str) -> bool {
    tail(key).split(' ').any(|word| word == "midair")
}
// A key whichever stand it is pressed from.
fn stood(key: &str) -> String {
    key.replace(" midair", "")
}

pub struct Maker<'a> {
    of: Data<'a>,
    kit: &'a Kit,
    // The plays of each skill, by their keys.
    skills: HashMap<i64, Vec<&'a str>>,
    // The skills with no montage that a button casts to hand on to another, by their keys.
    through: HashMap<i64, &'a str>,
    // The montages another body plays of a skill beside her own of the same name.
    beside: HashMap<i64, Vec<&'a str>>,
    // The kit's presses that play each skill, in place of the data's.
    own: HashMap<i64, Vec<String>>,
    // And the montages each of those plays.
    montages: HashMap<String, HashSet<String>>,
    // Those it builds on the data's.
    built: HashMap<String, Vec<String>>,
    // The skills a count goes through, by its tag: the first and the last.
    stages: Vec<(i64, i64, i64)>,
    // What a skill that is given at one count alone finds there, by the tag and the skill.
    found_at: HashMap<(i64, i64), i64>,
    // What letting go of a hold gives while the hold's own skill plays, by its skill: that one, which deals nothing.
    charges: HashMap<i64, i64>,
    // What a skill with a play and no name of its own goes by.
    unnamed: HashMap<i64, String>,
    known: RefCell<HashMap<Vec<Entry<'a>>, Vec<Entry<'a>>>>,
    effects: RefCell<HashMap<String, Option<String>>>,
    rows: OnceCell<tables::Rows<'a>>,
    // The tags by the states they are asked as.
    asked_as: RefCell<BTreeMap<What, BTreeSet<i64>>>,
    parts: RefCell<HashMap<(i64, bool), Rc<Vec<State<'a>>>>>,
    // What the plain press of a skill goes by where the skill's own name is that of a montage picked on the way.
    renamed: HashMap<i64, String>,
    // And what each picked montage does.
    picked_as: RefCell<HashMap<(i64, &'a str), String>>,
    // The montages a press goes over to by its button, each with the state of the skill it is in and the stand it is pressed from.
    gone_over: RefCell<HashMap<Press<'a>, (&'a Value, bool)>>,
}

impl<'a> Maker<'a> {
    pub fn new(of: Data<'a>, kit: &'a Kit) -> Maker<'a> {
        let (mut skills, mut own, mut built) =
            (HashMap::<i64, Vec<&str>>::new(), HashMap::<i64, Vec<String>>::new(), HashMap::new());
        let mut montages: HashMap<String, HashSet<String>> = HashMap::new();
        let mut beside = HashMap::<i64, Vec<&str>>::new();
        let mut through = HashMap::<i64, &str>::new();
        let named = |key: &str| key.splitn(3, ' ').take(2).collect::<Vec<_>>().join(" ");
        let hers = pairs(of.plays).filter(|(_, play)| play["actor"].is_null());
        let hers: HashSet<String> = hers.map(|(key, _)| named(key)).collect();
        for (key, play) in pairs(of.plays) {
            if let Ok(skill) = key.parse::<i64>()
                && play["hits"].is_null()
            {
                if !play["input"].is_null() {
                    through.insert(skill, key);
                }
            } else if let Ok(skill) = key.split(' ').next().unwrap().parse() {
                let is_beside = !play["actor"].is_null() && hers.contains(&named(key));
                let of = if is_beside { &mut beside } else { &mut skills };
                of.entry(skill).or_default().push(key.as_str());
            }
        }
        for (key, name) in kit.plays() {
            let Ok(skill) = key.split(' ').next().unwrap().parse() else { continue };
            let names = own.entry(skill).or_default();
            names.extend((!names.iter().any(|of| of == name)).then(|| name.to_string()));
            montages.entry(name.into()).or_default().insert(montage(&key).into());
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
        let found_at = found_at(&of);
        let charges = charges(&of);
        let is_named = |skill: &&i64| of.names[skill.to_string()]["handle"].is_string();
        let unnamed = skills.keys().filter(|skill| !is_named(skill)).map(|skill| (*skill, format!("SKILL_{skill}")));
        let unnamed = unnamed.collect();
        let mut maker = Maker {
            stages,
            found_at,
            charges,
            unnamed,
            of,
            kit,
            skills,
            through,
            beside,
            own,
            montages,
            built,
            known: RefCell::default(),
            effects: RefCell::default(),
            asked_as: RefCell::default(),
            parts: RefCell::default(),
            renamed: HashMap::new(),
            picked_as: RefCell::default(),
            gone_over: RefCell::default(),
            rows: OnceCell::new(),
        };
        maker.renamed = maker.skills.keys().filter_map(|skill| Some((*skill, maker.plain_name(*skill)?))).collect();
        maker
    }
    // The name of the plain montage, where a picked one has none but the skill's.
    fn plain_name(&self, skill: i64) -> Option<String> {
        let named = |key: &str| self.of.names[key]["handle"].as_str();
        let of_skill = named(&skill.to_string())?;
        let has_none = |air: bool| {
            let at = Moment { after: None, window: false, air, held: 0 };
            let is_said = |of: &Vec<Value>| match self.ask(of, at, Some(skill), "") {
                Known(is) => is,
                Asks(of) => !matches!(of.what, What::Unsaid(_)),
            };
            let is_whole = |pick: &Pick| pick.ways.iter().any(|way| way.iter().all(is_said));
            let mut picked = self.picked((skill, ""), air).into_iter().flatten().filter(|pick| !pick.is_apart);
            picked.any(|pick| named(pick.key).is_none() && is_whole(&pick))
        };
        let own = named(self.plain(skill).last()?).filter(|own| *own != of_skill)?;
        let is_anothers = pairs(self.of.names).any(|(key, name)| !key.contains(' ') && name["handle"] == own);
        (has_none(false) || has_none(true))
            .then(|| if is_anothers { format!("{own}_{skill}") } else { own.to_string() })
    }
    // What a press of a state or of a picked montage is called, before it is numbered.
    fn named(&self, (skill, state): Press, apart: String) -> String {
        let plain = self.handle(skill).unwrap();
        if self.is_through((skill, state)) {
            return format!("{plain}_BY_{}", self.play(state)["input"].as_str().unwrap().to_uppercase());
        }
        let own = self.of.names[state]["handle"].as_str().or(self.of.names[skill.to_string()]["handle"].as_str());
        match own.filter(|own| !self.play(state).is_null() && *own != plain) {
            Some(own) => own.to_string(),
            None => format!("{plain}_{apart}"),
        }
    }
    fn play(&self, key: &str) -> &Value {
        &self.of.plays[key]
    }
    fn handle(&self, skill: i64) -> Option<&str> {
        if let Some(own) = self.renamed.get(&skill) {
            return Some(own);
        }
        self.of.names[skill.to_string()]["handle"].as_str().or(self.unnamed.get(&skill).map(String::as_str))
    }
    // What the press of a skill goes by in the kit.
    fn items(&self, skill: i64) -> Vec<String> {
        self.items_of((skill, ""))
    }
    fn items_of(&self, (skill, of): After) -> Vec<String> {
        // One names all its forms.
        let firsts = |of: &Vec<String>| of.iter().filter(|name| !self.kit.is_form(name, of)).cloned().collect();
        let plays_it = |name: &&String| of.is_empty() || self.montages[*name].contains(of);
        let own = self.own.get(&skill).into_iter().flatten().filter(plays_it).cloned().collect();
        let mut out: Vec<String> = firsts(&own);
        let plain = self.plain(skill);
        let is_made = !self.is_never(skill)
            && !self.is_own(skill, &plain)
            && (of.is_empty() || plain.iter().any(|key| montage(key) == of));
        if let Some(handle) = self.handle(skill).filter(|_| is_made) {
            match self.built.get(handle) {
                Some(built) => out.extend(firsts(built)),
                None if self.unnamed.contains_key(&skill) => (),
                None => out.extend((!self.kit.has(handle)).then(|| handle.to_string())),
            }
        }
        out
    }
    // Those of its plain montage, where it has others that are picked.
    fn items_plain(&self, skill: i64) -> Vec<String> {
        let is_picked = |air: bool| self.picked((skill, ""), air).iter().any(Result::is_ok);
        match self.plain(skill).last() {
            Some(last) if is_picked(false) || is_picked(true) => self.items_of((skill, montage(last))),
            _ => self.items(skill),
        }
    }
    // What the press of the skill's own handle plays.
    fn plain(&self, skill: i64) -> Vec<&'a str> {
        [false, true].into_iter().flat_map(|air| self.chain((skill, ""), air).0).collect()
    }
    // Whether a press of the kit's has one of these montages of the skill.
    fn is_own(&self, skill: i64, keys: &[&str]) -> bool {
        self.own_of(skill, keys).next().is_some()
    }
    fn own_of(&self, skill: i64, keys: &[&str]) -> impl Iterator<Item = &String> {
        let plays_one = |name: &&String| keys.iter().any(|key| self.montages[*name].contains(montage(key)));
        self.own.get(&skill).into_iter().flatten().filter(plays_one)
    }
    // The states that pick other montages of a skill, each with what it asks.
    fn states(&self, skill: i64) -> Vec<(&'a str, &'a Value)> {
        let mut out: Vec<(&str, &Value)> = Vec::new();
        for &key in self.with_sides(skill) {
            let when = &self.of.plays[key]["when"];
            if !when.is_null() && !self.is_picked(skill, key) && !out.iter().any(|(_, of)| *of == when) {
                out.push((tail(key), when));
            }
        }
        // Who has a sequence has those under it too: of the montages of two the later one's is played.
        let sequence = |asked: &Vec<Value>| match self.said(&format!("{}({})", asked[0].as_str()?, asked[1]))? {
            Asks(Asked { what: What::Held(name, _), stands: true }) => name.strip_prefix('S')?.parse::<i32>().ok(),
            _ => None,
        };
        let latest = |when: &Value| self.either(when.as_array()?).iter().flatten().filter_map(sequence).max();
        out.sort_by_key(|(_, when)| std::cmp::Reverse(latest(when)));
        out
    }
    fn with_sides(&self, skill: i64) -> impl Iterator<Item = &&'a str> {
        [&self.skills, &self.beside].into_iter().filter_map(move |of| of.get(&skill)).flatten()
    }
    fn when_of(&self, (skill, state): Press) -> &'a Value {
        let of = self.with_sides(skill).copied().find(|key| !state.is_empty() && tail(key) == state);
        of.map_or(&Value::Null, |key| &self.of.plays[key]["when"])
    }
    // What another body plays beside a montage of hers and that hits otherwise than it: the state's own, else the plain one.
    fn side_of(&self, (skill, state): Press, key: &str) -> Option<&'a str> {
        let hers = self.play(key);
        let all = self.beside.get(&skill)?.iter().copied();
        let mut all: Vec<&str> = all.filter(|of| montage(of) == montage(key)).collect();
        all.sort_by_key(|of| is_midair(of) != is_midair(key));
        let when = Some(self.when_of((skill, state))).filter(|when| !when.is_null()).unwrap_or(&hers["when"]);
        let of_state = all.iter().find(|of| !when.is_null() && self.play(of)["when"] == *when);
        let is_plain = |of: &&&str| of.rsplit(' ').next().is_some_and(|nth| nth.parse::<u32>().is_ok());
        let one = of_state.or_else(|| all.iter().find(is_plain))?;
        let hits = &self.play(one)["hits"];
        (!hits.is_null() && *hits != hers["hits"]).then_some(*one)
    }
    // What a play casts on another body that hits as it does not itself: when, and the play.
    fn casts_beside(&self, key: &str) -> Vec<(i64, &'a str)> {
        let play = self.play(key);
        let of = |cast: &Value| {
            let keys = self.skills.get(&cast[1].as_i64()?)?;
            let &[one] = keys.as_slice() else { return None };
            let (at, other) = (cast[0].as_i64()?, self.play(one));
            let lands = |play: &Value, later: i64| -> Vec<(Value, i64)> {
                let hits = play["hits"].as_array().into_iter().flatten();
                hits.map(|hit| (hit["damage"].clone(), hit["hitFrame"].as_i64().unwrap_or(0) + later)).collect()
            };
            let is_beside = !other["actor"].is_null() && !other["hits"].is_null() && lands(other, at) != lands(play, 0);
            is_beside.then_some((at, one))
        };
        play["casts"].as_array().into_iter().flatten().filter_map(of).collect()
    }
    // All that picks between the montages of a skill, first to last: a state after what is picked on the way in it, the plain last.
    fn parts(&self, skill: i64, air: bool) -> Rc<Vec<State<'a>>> {
        if let Some(known) = self.parts.borrow().get(&(skill, air)) {
            return known.clone();
        }
        // One that comes first and that no state has another of is picked in all of them.
        let in_all = |pick: &Pick| {
            let is_of_state = |key: &&str| montage(key) == montage(pick.key) && !self.play(key)["when"].is_null();
            pick.at == 0 && !self.with_sides(skill).any(|key| is_of_state(key))
        };
        let picked = |of: &'a str| {
            let picked = self.picked((skill, of), air).into_iter().filter_map(Result::ok);
            picked.filter(move |pick| !pick.is_apart && !self.plays_alike((skill, of), self.id_of(pick.key), air))
        };
        let of_all = picked("").filter(in_all).map(|pick| State { id: self.id_of(pick.key), ways: pick.ways });
        let states = self.states(skill).into_iter().map(|(id, when)| (id, self.either(when.as_array().unwrap())));
        let of_each = states.chain([("", vec![vec![]])]).flat_map(|(of, ways)| {
            let with = |pick: Pick<'a>| {
                let of_pick = |way: &Vec<Vec<Value>>| {
                    pick.ways.iter().map(|own| [way.clone(), own.clone()].concat()).collect::<Vec<_>>()
                };
                State { id: self.id_of(pick.key), ways: ways.iter().flat_map(of_pick).collect() }
            };
            let mut all: Vec<State> = picked(of).filter(|pick| !in_all(pick)).map(with).collect();
            all.push(State { id: of, ways });
            all
        });
        let all = of_all.chain(of_each);
        let all = Rc::new(all.collect::<Vec<_>>());
        self.parts.borrow_mut().insert((skill, air), all.clone());
        all
    }
    // What the ability picks on the way of a press, or why such a montage is no way of it.
    fn picked(&self, press: Press, air: bool) -> Vec<Result<Pick<'a>, (&'a str, String)>> {
        let (skill, _) = press;
        let (chain, _) = self.replaced(press, air);
        let all = self.skills.get(&skill).map(Vec::as_slice).unwrap_or_default();
        let when = self.when_of(press);
        let is_one = |key: &&&str| {
            let play = self.play(key);
            play["otherwise"] == true
                && play["actor"].is_null()
                && play["picks"].is_array()
                && play["when"] == *when
                && !chain.iter().any(|of| montage(of) == montage(key) && !is_namesake(key))
        };
        let ones: Vec<&str> = all.iter().filter(is_one).copied().collect();
        let of_stand = |key: &&&str| {
            is_midair(key) == air || !ones.iter().any(|of| stood(of) == stood(key) && is_midair(of) == air)
        };
        let mut out = Vec::new();
        for &key in ones.iter().filter(of_stand) {
            match self.pick(&chain, key, air) {
                Ok(pick) => out.push(Ok(pick)),
                Err(why) => out.push(Err((key, why))),
            }
        }
        // One further on tells a press further apart.
        out.sort_by_key(|of| std::cmp::Reverse(of.as_ref().map_or(0, |pick: &Pick| pick.at)));
        out
    }
    fn pick(&self, chain: &[&'a str], key: &'a str, air: bool) -> Result<Pick<'a>, String> {
        let play = self.play(key);
        if chain.is_empty() {
            return Err("there is no plain one".into());
        }
        let mut found: Option<Pick> = None;
        let mut whys: Vec<String> = Vec::new();
        for way in play["picks"].as_array().unwrap() {
            let own = if air && !way["midair"].is_null() { &way["midair"] } else { &way["at"] };
            let at = if way["on"].is_null() { Some(0) } else { play["starts"].as_i64().or(own.as_i64()) };
            match at.ok_or("when it comes".to_string()).and_then(|at| {
                if self.runs_on(chain, key, at) {
                    return Err("it only runs on".into());
                }
                Ok((at, self.asked_on_the_way(chain, at, way, air)?))
            }) {
                Ok((at, ways)) => match &mut found {
                    Some(of) if of.at != at => whys.push("it comes at several frames".into()),
                    Some(of) => of.ways.extend(ways),
                    None => found = Some(Pick { key, at, is_apart: self.is_apart(chain, at), ways }),
                },
                Err(why) => whys.extend((!whys.contains(&why)).then_some(why)),
            }
        }
        let pick = found.ok_or_else(|| whys.join(", "))?;
        if play["starts"].is_null() && pick.at > 0 {
            if self.next_at(play).is_some() {
                return Err("its frames count from its own start, and it goes on".into());
            }
            self.gains_at_cast(chain, key)?;
        }
        Ok(pick)
    }
    // Whether what a play gives as it begins is the cast's, as the first of the press gives it too.
    fn gains_at_cast(&self, chain: &[&str], key: &str) -> Result<bool, String> {
        let first = &self.play(chain[0])["onCast"];
        let own: Vec<(&String, &Value)> = pairs(&self.play(key)["onCast"]).collect();
        let at_cast = own.iter().filter(|(kind, _)| !first[*kind].is_null()).count();
        match own.len() {
            0 => Ok(true),
            n if n == at_cast => Ok(true),
            _ if at_cast > 0 || own.iter().any(|(_, n)| !n.is_number()) => Err("when it gives what it gives".into()),
            _ => Ok(false),
        }
    }
    // What a pick asks at the cast, as far as the cast can tell, where it takes the place of one of the chain.
    fn asked_on_the_way(
        &self,
        chain: &[&str],
        at: i64,
        way: &Value,
        air: bool,
    ) -> Result<Vec<Vec<Vec<Value>>>, String> {
        let Some(nth) = self.begins_at(chain, at) else { return Err("it comes after the plain ones".into()) };
        let is_apart = self.is_apart(chain, at);
        let before = &chain[..nth];
        let is_up = if air {
            !chain.iter().take(nth + 1).any(|key| self.play(key)["lands"].as_i64().is_some_and(|lands| lands <= at))
        } else {
            let mut spans = before.iter().filter_map(|key| self.play(key)["air"].as_array()).flatten();
            spans.any(|span| span[0].as_i64() <= Some(at) && span[1].as_i64() > Some(at))
        };
        let mut asked: Vec<Value> = Vec::new();
        let all = way["when"].as_array().into_iter().flatten().filter_map(Value::as_array);
        // What an event asks, as what is asked there, with whether that is the cast.
        let all = all.flat_map(|of| match &of[..] {
            [at, on, rest @ ..] if at == "at" => {
                let is_at_cast = on[0] == "start";
                let all: Vec<Vec<Value>> = match rest.iter().all(Value::is_array) {
                    true => rest.iter().filter_map(Value::as_array).cloned().collect(),
                    false => vec![rest.to_vec()],
                };
                all.into_iter().map(|of| (is_at_cast, of)).collect()
            }
            of => vec![(way["on"].is_null(), of.to_vec())],
        });
        for (is_at_cast, of) in all {
            let (is_not, word) = (of[0] == "not", of[usize::from(of[0] == "not")].as_str().unwrap_or_default());
            if ["ground", "air"].contains(&word) && !is_at_cast {
                if ((word == "air") == is_up) == is_not {
                    return Err("she is not where it asks".into());
                }
                continue;
            }
            if of.len() == 1 + usize::from(is_not) && matches!(self.said(word), Some(Known(yes)) if yes == is_not) {
                return Err("what it asks is never so as it is pressed".into());
            }
            // What goes over to a press of its own is the kit's to say anyway.
            let why = self.no_word_at_cast(before, &Value::Array(of.clone()));
            if let Some(why) = why.filter(|why| !is_apart || why == "unread") {
                return Err(why);
            }
            asked.push(Value::Array(of));
        }
        if asked.is_empty() && !is_apart { Err("it asks nothing".into()) } else { Ok(self.either(&asked)) }
    }
    // What of a condition no cast can tell: what has no state, or what the press itself changes on the way.
    fn no_word_at_cast(&self, before: &[&str], of: &Value) -> Option<String> {
        let all = of.as_array()?;
        match all[0].as_str()? {
            "any" => all[1..].iter().find_map(|of| self.no_word_at_cast(before, of)),
            "not" => self.no_word_at_cast(before, &Value::Array(all[1..].to_vec())),
            "ground" | "air" | "buff" => None,
            "tag" | "count" => {
                let plays = &self.of.tags[all[1].to_string()]["plays"];
                let is_put_on =
                    |key: &&str| !plays[format!("{} {}", key.split(' ').next().unwrap(), montage(key))].is_null();
                before.iter().any(is_put_on).then(|| format!("tag({}) of its own plays", all[1]))
            }
            bar if bar.starts_with("forte") => {
                let changes = |key: &&str| {
                    let play = self.play(key);
                    let hits = play["hits"].as_array().into_iter().flatten();
                    [&play["onCast"], &play["effects"]].into_iter().chain(hits).any(|of| !of[bar].is_null())
                };
                before.iter().any(changes).then(|| format!("{bar}, which it changes on the way"))
            }
            word => (self.said(&worded(all)).is_none() && world(all, None).is_none()).then(|| word.to_string()),
        }
    }
    // What a chain goes over to as she touches the ground, where the ability picks that in every case but for a tag of the play she
    // lands from: behind which of the chain, and from which of its frames to which the tag lets it.
    fn landing(&self, chain: &[&str]) -> Option<(usize, &'a str, i64, i64)> {
        let skill = chain.first()?.split(' ').next()?;
        let all = self.skills.get(&skill.parse().ok()?)?;
        (0..chain.len()).find_map(|nth| {
            let from = self.play(chain[nth]);
            let is_last = nth + 1 == chain.len();
            all.iter().find_map(|&key| {
                let to = self.play(key);
                let goes_on = ["hits", "then", "starts"].iter().any(|of| !to[*of].is_null());
                if goes_on || ![&Value::Null, &from["when"]].contains(&&to["when"]) || !self.gives_no_more(from, to) {
                    return None;
                }
                let montage = montage(chain[nth]);
                let name = |tag: &Value| &self.of.tags[tag.to_string()]["name"];
                let ways = to["picks"].as_array()?;
                // Asked on each tick of the play, or as a tag of it comes and, where she is up then, as she lands.
                let waits = |on: &Value| {
                    let all = ways.iter().filter_map(|way| way["on"].as_array()).filter(|all| all.contains(on));
                    all.flatten().any(|of| name(&of[1]) == ON_GROUND)
                };
                let way =
                    ways.iter().filter(|way| way["on"].as_array().is_some_and(|on| on.len() == 1)).find(|way| {
                        let on = &way["on"][0];
                        on[0] == "plays" && on[1] == montage || on[0] == "tag" && waits(on)
                    })?;
                let asked = way["when"].as_array().filter(|_| way["at"].is_null() && way["midair"].is_null())?;
                let own = Some(&way["on"][0]).filter(|on| on[0] == "tag");
                let (mut first, mut last) = (0, from["endSkill"].as_i64()?);
                for of in asked.iter().chain(own) {
                    match of[0].as_str()? {
                        "ground" => continue,
                        "tag" if name(&of[1]) == ON_FIELD => continue,
                        // That it plays says so.
                        "at" if own.is_some() && of[1][0] == "start" => continue,
                        "tag" => (),
                        _ => return None,
                    }
                    let plays = &self.of.tags[of[1].to_string()]["plays"];
                    let held = plays[format!("{skill} {montage}")].as_array()?.last()?;
                    first = first.max(held[0].as_i64()?);
                    last = last.min(held[1].as_i64().filter(|&until| until >= 0).unwrap_or(last));
                }
                let lands = from["lands"].as_i64().filter(|_| !from["bound"].is_null());
                let always = lands.is_some_and(|lands| lands <= last);
                (asked.iter().any(|of| of[0] == "ground") && (is_last || always)).then_some((nth, key, first, last))
            })
        })
    }
    // Whether one play gives nothing that another doesn't as it begins.
    fn gives_no_more(&self, than: &Value, play: &Value) -> bool {
        let is_in = |field: &str, of: &Value| than["gives"][field].as_array().is_some_and(|all| all.contains(of));
        pairs(&play["onCast"]).all(|(kind, n)| than["onCast"][kind] == *n)
            && pairs(&play["gives"])
                .all(|(field, of)| of.as_array().is_some_and(|all| all.iter().all(|of| is_in(field, of))))
    }
    // Which of a chain is the first that a montage from this frame of the press on is played in place of: none of it, where it goes on
    // from the end of the last.
    fn begins_at(&self, chain: &[&str], at: i64) -> Option<usize> {
        let begins = |nth: usize| self.play(chain[nth])["starts"].as_i64().unwrap_or(0);
        let nth = (0..chain.len()).find(|&nth| begins(nth) >= at || nth == 0 && at == 0).unwrap_or(chain.len());
        (nth < chain.len() || self.ends(chain) >= Some(at)).then_some(nth)
    }
    fn is_apart(&self, chain: &[&str], at: i64) -> bool {
        at > 0 && !chain.iter().any(|key| self.play(key)["starts"] == at)
    }
    fn ends(&self, chain: &[&str]) -> Option<i64> {
        self.play(chain.last()?)["endSkill"].as_i64()
    }
    // Whether a montage is no more than what is left playing behind the last of a press, where any next press cuts it.
    fn runs_on(&self, chain: &[&str], key: &str, at: i64) -> bool {
        let is_last = self.begins_at(chain, at).is_none_or(|nth| nth == chain.len());
        is_last && self.play(key)["hits"].is_null()
    }
    // When a play goes on to the next of its press, where the skill is not over by then.
    fn next_at(&self, play: &Value) -> Option<i64> {
        play["then"].as_i64().filter(|&then| play["endSkill"].as_i64().is_none_or(|end| then <= end))
    }
    // What a picked montage goes by from either stand.
    fn id_of(&self, key: &'a str) -> &'a str {
        let of = stood(key);
        self.skills[&key.split(' ').next().unwrap().parse::<i64>().unwrap()]
            .iter()
            .find(|key| **key == of)
            .unwrap_or(&key)
    }
    // Whether a picked montage differs from the plain one in nothing but its looks.
    fn plays_alike(&self, press: Press, id: &'a str, air: bool) -> bool {
        let of = |press: Press| -> Vec<BTreeMap<&String, &Value>> {
            let plays = self.chain(press, air).0.into_iter().map(|key| self.play(key));
            plays
                .map(|play| pairs(play).filter(|(field, _)| *field != "otherwise" && *field != "picks").collect())
                .collect()
        };
        of(press) == of((press.0, id))
    }
    // What the picks of a press stand in place of: in the air the ground's, where only what is picked has a montage there.
    fn replaced(&self, press: Press, air: bool) -> (Vec<&'a str>, bool) {
        let own = self.chain(press, air);
        if own.0.is_empty() && air { self.chain(press, false) } else { own }
    }
    // The state a picked montage is picked in, and its pick.
    fn pick_of(&self, (skill, id): Press, air: bool) -> Option<(&'a str, Pick<'a>)> {
        if self.play(id).is_null() {
            return None;
        }
        let when = &self.play(id)["when"];
        let of = self.states(skill).into_iter().find(|(_, of)| *of == when).map_or("", |(of, _)| of);
        let pick = self.picked((skill, of), air).into_iter().flatten().find(|pick| self.id_of(pick.key) == id);
        pick.map(|pick| (of, pick))
    }
    // The chain of a press with a pick in place of what begins there, and what the pick goes on with.
    fn chain_by(&self, press: Press, air: bool) -> Option<(Vec<&'a str>, bool)> {
        let (skill, id) = press;
        let gone_over = self.gone_over.borrow().get(&press).copied();
        let (mut chain, is_whole, key, when) = if let Some((when, air)) = gone_over {
            let of_id = || self.skills[&skill].iter().filter(|key| stood(key) == stood(id));
            (vec![], true, *of_id().find(|key| is_midair(key) == air).or(of_id().next())?, when)
        } else {
            let (of, pick) = self.pick_of(press, air)?;
            let (mut chain, is_whole) = self.replaced((skill, of), air);
            chain.truncate(self.begins_at(&chain, pick.at)?);
            (chain, is_whole, pick.key, &self.play(id)["when"])
        };
        chain.push(key);
        loop {
            let last = *chain.last().unwrap();
            let Some(then) = self.next_at(self.play(last)) else { break };
            let behind = format!("after {}", montage(key));
            let goes_on = |key: &&&str| {
                let play = self.play(key);
                let is_of_state = play["when"] == *when || play["when"].is_null();
                play["starts"] == then && is_of_state && !chain.contains(key)
            };
            let mut all: Vec<&str> = self.skills[&skill].iter().filter(goes_on).copied().collect();
            all.sort_by_key(|key| self.play(key)["when"] != *when);
            let air = gone_over.map_or(air, |(_, air)| air);
            let is_there = |key: &&&str| is_midair(key) == air;
            let behind: Vec<&str> = all.iter().filter(|key| tail(key).contains(&behind)).copied().collect();
            let own = behind.iter().find(is_there).or(behind.first());
            let Some(next) = own.or(all.iter().find(|key| is_there(key) && self.play(key)["otherwise"] != true)) else {
                break;
            };
            chain.push(next);
        }
        Some((chain, is_whole))
    }
    // The montages one press of a skill runs through, less a run-up that is no more than its frames on the ground, and whether it has
    // no others.
    fn chain(&self, press: Press, air: bool) -> (Vec<&'a str>, bool) {
        let (mut chains, is_whole) = self.chains(press, air);
        if chains.is_empty() { (vec![], false) } else { (chains.remove(0), is_whole && chains.is_empty()) }
    }
    // Each run of montages a press can play, by which of them comes first, and whether those are all.
    fn chains(&self, (skill, state): Press, air: bool) -> (Vec<Vec<&'a str>>, bool) {
        let state = if self.is_through((skill, state)) { "" } else { state };
        if !self.play(state).is_null() {
            return self
                .chain_by((skill, state), air)
                .map_or((vec![], false), |(chain, is_whole)| (vec![chain], is_whole));
        }
        let all = self.skills.get(&skill).map(Vec::as_slice).unwrap_or_default();
        let midair = |key: &str| tail(key).split(' ').next() == Some("midair");
        let is_plain_midair = |key: &&str| tail(key) == "midair" && self.play(key)["otherwise"] != true;
        let is_midair = air && all.iter().any(is_plain_midair);
        // The data has a montage once where it plays the same from both stands: then a chain in the air begins with that one.
        let begins = |key: &str| self.play(key)["starts"].is_null() && self.play(key)["when"].is_null();
        let is_shared = is_midair && !all.iter().any(|key| tail(key) == "midair" && begins(key));
        let when = self.when_of((skill, state));
        let is_of = |key: &&&str| !when.is_null() && self.play(key)["when"] == *when;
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
                || tail(key) == if is_midair && !(is_shared && begins(key)) { "midair" } else { "" }
                    && self.play(key)["otherwise"] != true
                    && self.play(key)["when"].is_null()
                    && !of_state.iter().any(|of| montage(of) == montage(key))
        };
        let plain: Vec<&str> = all.iter().filter(plain).copied().collect();
        let (mut chains, left) = self.linked(plain);
        let runs_up = |key: &str| {
            const FRAMES: [&str; 13] = [
                "cast",
                "castBy",
                "casts",
                "hands",
                "input",
                "starts",
                "then",
                "castPriority",
                "endSkill",
                "animPriority",
                "onCast",
                "cooldownSeconds",
                "picks",
            ];
            let play = self.play(key);
            pairs(play).all(|(field, _)| FRAMES.contains(&field.as_str()) || !PLAY.reads(field))
                && pairs(&play["animPriority"]).all(|(_, level)| *level == play["castPriority"])
        };
        for chain in &mut chains {
            while chain.len() > 1
                && runs_up(chain[0])
                && ["castPriority", "onCast"].iter().all(|of| self.play(chain[0])[*of] == self.play(chain[1])[*of])
            {
                chain.remove(0);
            }
        }
        (chains, left.is_empty())
    }
    // Whether it plays the same from the ground and out of the air, but for the frame she lands on.
    fn is_one_play(&self, press: Press) -> bool {
        const STAND: [&str; 10] =
            ["air", "bound", "castBy", "casts", "fall", "hands", "lands", "picks", "rise", "touches"];
        let of = |air: bool| -> Vec<Vec<(&String, &Value)>> {
            let plays = self.chain(press, air).0.into_iter().map(|key| self.play(key));
            plays
                .map(|play| {
                    pairs(play).filter(|(field, _)| !STAND.contains(&field.as_str()) && PLAY.reads(field)).collect()
                })
                .collect()
        };
        of(false) == of(true)
    }
    // Whether it hits the same from the ground and out of the air, sooner or later: what a kit says of the hits holds for both.
    fn hits_alike(&self, press: Press) -> bool {
        let of = |air: bool| -> Vec<&Value> {
            let hits = self.chain(press, air).0.into_iter().filter_map(|key| self.play(key)["hits"].as_array());
            hits.flatten().map(|hit| &hit["damage"]).collect()
        };
        of(false) == of(true)
    }
    // Each of them behind the ones it goes on from, and those that go on from none of them.
    fn linked(&self, mut left: Vec<&'a str>) -> (Vec<Vec<&'a str>>, Vec<&'a str>) {
        let mut chains: Vec<Vec<&str>> = Vec::new();
        while let Some(first) = left.iter().position(|key| chains.is_empty() || self.play(key)["starts"].is_null()) {
            let mut chain = vec![left.remove(first)];
            // A montage that goes on behind the skill's end is a stand: no part of the press, and no other way to play it.
            let goes_on = |key: &str| {
                let play = self.play(key);
                (play["then"].as_i64(), play["then"].as_i64() > play["endSkill"].as_i64().or(play["then"].as_i64()))
            };
            let (mut at, mut has_ended) = goes_on(chain[0]);
            let mut nth = if chains.is_empty() { first } else { 0 };
            while let Some(next) =
                left[nth..].iter().position(|key| at.is_some() && self.play(key)["starts"].as_i64() == at)
            {
                nth += next;
                let key = left.remove(nth);
                if !has_ended {
                    chain.push(key);
                }
                let (then, ends) = goes_on(key);
                (at, has_ended) = (then, has_ended || ends);
            }
            chains.push(chain);
        }
        (chains, left)
    }
    // Those a skill plays in no state that is known, the ones for a state that was not read among them.
    fn runs(&self, skill: i64, air: bool) -> Vec<Vec<&'a str>> {
        let is_other = |key: &&str| {
            let play = self.play(key);
            play["otherwise"] == true && play["when"].is_null() && tail(key) == if air { "midair" } else { "" }
        };
        let mut others: Vec<&str> = self.skills.get(&skill).into_iter().flatten().copied().filter(is_other).collect();
        let mut runs = self.chains((skill, ""), air).0;
        while !others.is_empty() {
            let (more, left) = self.linked(others);
            runs.extend(more);
            others = left;
        }
        runs
    }
    // The montage a skill comes before a press by, where it is a picked one that no press of the kit's has.
    fn picks_one(&self, (skill, of): After) -> Option<&'a str> {
        if of.is_empty() || self.is_never(skill) || self.is_own(skill, &[&format!("{skill} {of}")]) {
            return None;
        }
        let all = [false, true].map(|air| self.parts(skill, air));
        let is_it = |id: &&str| !self.play(id).is_null() && montage(id) == of;
        let in_place = all.iter().flat_map(|all| all.iter().map(|of| of.id)).find(is_it);
        let made =
            || self.picked_as.borrow().keys().filter(|(by, _)| *by == skill).map(|(_, id)| *id).filter(is_it).min();
        // In no state ahead of one that is for a state.
        let plain = || {
            let picked = [false, true].into_iter().flat_map(|air| self.picked((skill, ""), air)).flatten();
            picked.map(|pick| pick.key).find(is_it)
        };
        in_place.map(|of| plain().unwrap_or(of)).or_else(made)
    }
    // Whether a press goes over to it by its button.
    fn is_by_button(&self, (skill, of): After) -> bool {
        let all = self.skills.get(&skill).into_iter().flatten().filter(|key| montage(key) == of);
        let ways = all.filter_map(|key| self.play(key)["picks"].as_array()).flatten();
        ways.filter_map(|way| way["when"].as_array()).flatten().any(is_down)
    }
    // What a skill plays before the next press comes on.
    fn run(&self, (skill, of): After, air: bool) -> Vec<&'a str> {
        let mut runs = self.runs(skill, air);
        let own = runs.iter().position(|run| !of.is_empty() && run.iter().any(|key| montage(key) == of));
        if runs.is_empty() { vec![] } else { runs.swap_remove(own.unwrap_or(0)) }
    }
    // A skill as what comes before a press: where it has several montages, once for each that a press of the kit plays.
    fn afters(&self, skill: i64) -> Vec<After<'a>> {
        let ways = [false, true].into_iter().flat_map(|air| self.runs(skill, air));
        let names: BTreeSet<&str> = ways.map(|chain| montage(chain.last().unwrap())).collect();
        let is_played = |of: &&str| {
            self.is_own(skill, &[of])
                || self.picks_one((skill, of)).is_some()
                || self.is_by_button((skill, of))
                || !self.items_of((skill, of)).is_empty()
        };
        let is_several = names.len() > 1;
        let played: Vec<&str> = names.into_iter().filter(is_played).collect();
        if is_several && !played.is_empty() {
            played.into_iter().map(|of| (skill, of)).collect()
        } else {
            vec![(skill, "")]
        }
    }

    // Whether a tag stands there, or what of the kit's says so.
    fn tag(&self, id: i64, at: Moment, gives: Option<i64>) -> Answer {
        let answer = self.tag_there(id, at, gives);
        if let Asks(of) = &answer {
            self.asked_as.borrow_mut().entry(of.what.clone()).or_default().insert(id);
        }
        answer
    }
    // The states asked elsewhere that stand there for certain, as the play before gives them.
    fn left_up(&self, at: Moment) -> HashSet<What> {
        let is_up = |id: &i64| matches!(self.tag_there(*id, at, None), Known(true));
        self.asked_as.borrow().iter().filter(|(_, ids)| ids.iter().any(is_up)).map(|(of, _)| of.clone()).collect()
    }
    fn tag_there(&self, id: i64, at: Moment, gives: Option<i64>) -> Answer {
        let by = &self.of.tags[id.to_string()];
        let of = |kind: &str| by[kind].as_array().into_iter().flatten().filter_map(Value::as_i64).collect::<Vec<_>>();
        let is_its_own = |after: After| of("skills").contains(&after.0) || self.holds_as_it_opens(after, &by["plays"]);
        if self.kit.joins.get(&format!("tag({id})")) == Some(&Join::Grounded) {
            return Known(!at.air);
        }
        if let Some(said) = self.said(&format!("tag({id})")).or_else(|| self.said(&format!("count({id})"))) {
            return said;
        }
        if let Some(is) = by["fight"].as_bool() {
            return Known(is);
        }
        if at.after.is_some_and(is_its_own) {
            return Known(true);
        }
        let rows: Vec<String> =
            of("buffs").iter().map(|id| format!("buff({id})")).chain([format!("tag({id})")]).collect();
        let is_own = self.kit.joins.get(&format!("tag({id})")) == Some(&Join::Own);
        if let Some(effect) = self.effect(&rows).filter(|_| !is_own) {
            return asks(What::Held(effect, 1));
        }
        if at.after.is_some_and(|after| self.adds(after, by) > 0) {
            return Known(true);
        }
        // Its own cooldown is asked by the fight.
        if gives.is_some_and(|skill| of("cooldowns").contains(&skill)) {
            return Known(false);
        }
        let others = ["buffs", "cooldowns", "abilities", "blueprints", "code"];
        if is_own || others.iter().all(|kind| by[*kind].is_null()) {
            Known(false)
        } else {
            unsaid(format!("tag({id})"))
        }
    }
    // Whether only plays put the tag on, and none of those before.
    fn is_played_out(&self, id: i64, at: Moment) -> bool {
        let by = &self.of.tags[id.to_string()];
        let others = ["buffs", "skills", "added", "cooldowns", "abilities", "blueprints", "code"];
        let is_play = |key: &&str| !by["plays"][*key].is_null();
        !by["plays"].is_null()
            && others.iter().all(|kind| by[*kind].is_null())
            && !at.after.is_some_and(|after| self.run(after, at.air).iter().any(is_play))
    }
    // How many of a tag's buffs a skill leaves up as the next press comes on.
    fn adds(&self, after: After, by: &Value) -> usize {
        let Some(opens) = self.opens(after).or_else(|| Some(self.last(after, false)?.1)) else {
            // One with no montage has no end to come on behind.
            return by["added"][after.0.to_string()].as_array().map_or(0, Vec::len);
        };
        let spans = self.run(after, false).into_iter().filter_map(|key| by["added"][key].as_array()).flatten();
        spans.filter(|span| span[0].as_i64() <= Some(opens) && span[1].as_i64().is_none_or(|end| opens < end)).count()
    }
    // How often a tag is counted there, where the data says and nothing of the kit's counts it: a skill of several stages comes
    // out at its own count.
    fn counted(&self, id: i64, at: Moment) -> Option<i64> {
        let is_the_kits = |of: &What| matches!(of, What::Held(..)) || self.a_count(id, of).is_some();
        if matches!(self.tag_there(id, Moment { after: None, ..at }, None), Asks(of) if is_the_kits(&of.what)) {
            return None;
        }
        let Some(after) = at.after else { return Some(0) };
        let adds = self.adds(after, &self.of.tags[id.to_string()]) as i64;
        let stages = self.stages.iter().find(|(tag, first, last)| *tag == id && (*first..=*last).contains(&after.0));
        let found = stages.map(|(_, first, _)| after.0 - first).or(self.found_at.get(&(id, after.0)).copied());
        (adds > 0).then(|| found.unwrap_or(0) + adds)
    }
    fn is_exact(&self, id: i64, at: Moment) -> bool {
        self.stages.iter().any(|(tag, ..)| *tag == id)
            || at.after.is_some_and(|after| self.found_at.contains_key(&(id, after.0)))
    }
    // How much of a bar one of a tag is, where the kit counts it in one.
    fn a_count(&self, id: i64, of: &What) -> Option<i64> {
        match of {
            What::Least(_, one) if self.kit.joins.contains_key(&format!("count({id})")) => Some(*one),
            _ => None,
        }
    }
    fn holds_as_it_opens(&self, after: After, spans: &Value) -> bool {
        [false, true].iter().any(|&air| {
            let Some((_, opens)) = self.last(after, air) else { return false };
            self.run(after, air).into_iter().any(|key| {
                let mut held = spans[format!("{} {}", after.0, montage(key))].as_array().into_iter().flatten();
                held.any(|span| span[0].as_i64() <= Some(opens) && span[1].as_i64().is_none_or(|end| opens <= end))
            })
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
        self.join(self.kit.joins.get(what)?)
    }
    // The states a tag stands for, where the kit says several.
    fn every(&self, tag: i64) -> Option<&Vec<Join>> {
        match self.kit.joins.get(&format!("tag({tag})"))? {
            Join::Every(all) => Some(all),
            _ => None,
        }
    }
    fn join(&self, of: &Join) -> Option<Answer> {
        Some(match of {
            Join::Never => Known(false),
            Join::Always => Known(true),
            Join::Effect(name) => asks(What::Held(name.clone(), 1)),
            Join::Lacks(name) => asks(What::Held(name.clone(), 1)).turned(),
            Join::Least(bar, least) => asks(What::Least(bar.clone(), *least as i64)),
            Join::Most(bar, most) => asks(What::Least(bar.clone(), *most as i64 + 1)).turned(),
            Join::Own | Join::Grounded | Join::Every(_) | Join::Skill(_) => return None,
        })
    }
    fn bar(&self, gauge: &str, of: &[Value]) -> Answer {
        let nth = gauge.trim_start_matches("forte").parse::<usize>().unwrap_or(1) - 1;
        let cap = self.of.caps[nth].as_f64().unwrap_or(0.0);
        let is_share = of[0] == "of its most";
        let (sign, n) =
            if is_share { (&of[1], of[2].as_f64().unwrap() * cap) } else { (&of[0], of[1].as_f64().unwrap()) };
        let (bar, share) = match self.kit.joins.get(gauge) {
            Some(Join::Effect(own)) => (own.clone(), self.kit.share(own, cap)),
            _ => (self.kit.bar(kind(gauge).unwrap()), 1.0),
        };
        if is_share && cap == 0.0 || bar == "None" {
            return unsaid(gauge);
        }
        let (n, cap) = (n * share, cap * share);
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
            Asks(Asked { what, stands: true })
                if matches!(what, What::Held(..)) || has == "count" && self.a_count(id(), &what).is_some() =>
            {
                let n = count(nth + 1) as i64;
                let (least, stands) = match sign(nth) {
                    ">=" => (n, true),
                    ">" => (n + 1, true),
                    "<" => (n, false),
                    "<=" => (n + 1, false),
                    sign => unreachable!("{sign} is parted by `bounds`"),
                };
                let most = if let What::Held(effect, _) = &what { self.most(effect) } else { i64::MAX };
                match what {
                    _ if least <= 0 => Known(stands),
                    _ if least > most && !stands => Known(true),
                    _ if least > most => unsaid(format!("{has}({})", asked[1])),
                    What::Least(bar, one) => Asks(Asked { what: What::Least(bar, one * least), stands }),
                    What::Held(effect, _) => Asks(Asked { what: What::Held(effect, least), stands }),
                    What::Unsaid(_) => unreachable!("no count"),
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
            "not" if asked[1] == "tag" => self.tag(asked[2].as_i64().unwrap(), at, gives).turned(),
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
            "ended" => Known(at.after.is_none()),
            "held" => Known(is_met(at.held as f64, sign(1), (count(2) * 1000.0).round())),
            "tag" => match self.tag(id(), at, gives) {
                Asks(Asked { what: What::Held(..), .. }) if gives.is_some() && self.is_played_out(id(), at) => {
                    Known(false)
                }
                of => of,
            },
            "count" => match self.counted(id(), at) {
                Some(n) if self.is_exact(id(), at) => Known(is_met(n as f64, sign(2), count(3))),
                _ => one(self.tag(id(), at, gives), "count", 2),
            },
            "buff" => {
                let effect = self.effect(&[format!("buff({})", id())]);
                one(effect.map_or_else(|| unsaid(format!("buff({})", id())), |of| asks(What::Held(of, 1))), "buff", 2)
            }
            // She is the one who comes on.
            "incoming" => self.ask(&asked[1..], at, gives, event),
            "playing" => Known(at.after.is_some_and(|after| after.0 == id())),
            // The skill that is open, or 0.
            "next stage" => {
                let next = self.stage_after(id()).map_or(-1.0, |next| next as f64);
                match (is_met(next, sign(2), count(3)), is_met(0.0, sign(2), count(3))) {
                    (true, false) => self.next_stage(id()),
                    (false, true) => self.next_stage(id()).turned(),
                    (is_met, _) => Known(is_met),
                }
            }
            // What a cast costs is asked by the fight.
            "stamina" => Known(!is_met(0.0, sign(1), count(2))),
            "every" => self.join(&self.every(id()).unwrap()[count(2) as usize]).unwrap(),
            "energy" if event.starts_with("Liberation") => Known(sign(asked.len() - 2).starts_with('>')),
            forte if forte.starts_with("forte") => self.bar(forte, &asked[1..]),
            // The kit says what stands for a number that is up: asked as one that 0 is too, it is not to be.
            "board" if asked[3].as_f64().is_some_and(|n| is_met(0.0, sign(2), n)) => {
                self.said(&worded(asked)).map_or_else(|| unsaid(worded(asked)), Answer::turned)
            }
            _ => {
                let said = worded(asked);
                self.said(&said).or_else(|| world(asked, Some(!at.air)).map(Known)).unwrap_or_else(|| unsaid(said))
            }
        }
    }
    fn stage_after(&self, skill: i64) -> Option<i64> {
        self.skills.get(&skill)?.iter().find_map(|key| self.play(key)["nextSkill"].as_i64())
    }
    // Whether the stage after this skill's is open.
    fn next_stage(&self, skill: i64) -> Answer {
        let of = format!("skill({skill})");
        match self.effect(std::slice::from_ref(&of)) {
            Some(effect) => asks(What::Held(effect, 1)),
            None => unsaid(of),
        }
    }

    // Conditions with each of its `any`s as one of what they name, by every pick of them.
    fn either(&self, when: &[Value]) -> Vec<Vec<Vec<Value>>> {
        let mut out = vec![vec![]];
        for of in when.iter().map(|of| of.as_array().unwrap()) {
            let picks: Vec<Vec<Vec<Value>>> = match of[0].as_str() {
                Some("any") => of[1..].iter().flat_map(|of| self.picks(of)).collect(),
                _ => self.picks(&Value::Array(of.clone())),
            };
            let with = |so_far: &Vec<Vec<Value>>| {
                picks.iter().map(|pick| [so_far.clone(), pick.clone()].concat()).collect::<Vec<_>>()
            };
            out = out.iter().flat_map(with).collect();
        }
        out
    }
    // One condition as those a press can ask at once, by every way it is met.
    fn picks(&self, of: &Value) -> Vec<Vec<Vec<Value>>> {
        let part = |tag: &Value, nth: usize| vec!["every".into(), tag.clone(), nth.into()];
        let all = |tag: &Value| 0..self.every(tag.as_i64().unwrap()).map_or(0, Vec::len);
        match (of[0].as_str(), of[1].as_str()) {
            (Some("tag"), _) if !all(&of[1]).is_empty() => vec![all(&of[1]).map(|nth| part(&of[1], nth)).collect()],
            (Some("not"), Some("tag")) if !all(&of[2]).is_empty() => {
                all(&of[2]).map(|nth| vec![[vec!["not".into()], part(&of[2], nth)].concat()]).collect()
            }
            _ => bounds(of),
        }
    }

    // What a branch gives, a skill of several stages by those that are open.
    fn given(&self, way: &Value, at: Option<Moment>) -> Vec<(Option<i64>, Option<Answer>)> {
        if let Some(first) = way["nextStageOf"].as_i64() {
            let mut stages = vec![(Some(first), None)];
            while let Some(stage) =
                self.stage_after(stages[0].0.unwrap()).filter(|stage| stages.iter().all(|of| of.0 != Some(*stage)))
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
            let fresh = Moment { after: None, window: false, air: false, held: 0 };
            let is_reached = |stage: i64| {
                let count = ["count".into(), tag.into(), ">=".into(), (stage - first).into()];
                match self.ask(&count, at.unwrap_or(fresh), None, "") {
                    Asks(of) if matches!(of.what, What::Unsaid(_)) => unsaid(format!("count({tag})")),
                    said => said,
                }
            };
            let stages = later.map(|stage| (Some(stage), Some(is_reached(stage))));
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
            let own = if at.held < list.from { vec![] } else { self.given_by(list, at, form) };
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
                .flat_map(|of| self.either(when).into_iter().map(move |when| (of.clone(), when)));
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
                // What only hands on comes to what it begins, each where its ability does.
                let twin = skill.filter(|skill| !self.through.contains_key(skill)).and_then(|skill| self.twin(skill));
                let skill = twin.or(skill);
                let gives = match skill.filter(is_here) {
                    Some(skill) => Gives::Press((skill, "")),
                    None if way["command"] == "nothing" => Gives::Nothing,
                    None if skill.is_none_or(|skill| self.is_never(skill)) => Gives::Another,
                    None => Gives::Unknown,
                };
                if let Some(&key) = skill.and_then(|skill| self.through.get(&skill)) {
                    let begun = self.handed_on(key).filter(|(to, _)| is_here(to));
                    let ways = begun.flat_map(|(to, when)| self.either(when).into_iter().map(move |when| (to, when)));
                    for (to, when) in ways {
                        let Some(asks) = met(asks.clone(), when.iter().map(ask)) else { continue };
                        let ends = asks.is_empty();
                        let state = if self.is_bare(key) { "" } else { key };
                        out.push(Entry { gives: Gives::Press((to, state)), asks });
                        if ends {
                            return out;
                        }
                    }
                }
                if let Gives::Press((skill, _)) = gives {
                    for State { id, ways } in self.parts(skill, at.air).iter().filter(|of| !of.id.is_empty()) {
                        for when in ways {
                            let Some(asks) = met(asks.clone(), when.iter().map(ask)) else { continue };
                            let ends = asks.is_empty();
                            out.push(Entry { gives: Gives::Press((skill, id)), asks });
                            if ends {
                                return out;
                            }
                        }
                    }
                }
                if !gives.is_press()
                    && let (Some(charge), Some(release)) = (skill, list.release())
                {
                    let lists = self.asked(&[release]);
                    let there = Moment { after: Some((charge, "")), window: self.opens((charge, "")).is_some(), ..at };
                    let goes_on = self.entries(&lists, there).into_iter().filter(|of| of.gives.is_press());
                    out.extend(goes_on.filter_map(|of| both(&of.asks, &asks).map(|asks| Entry { asks, ..of })));
                }
                match gives {
                    Gives::Unknown if ends => out.push(Entry { gives: Gives::Nothing, asks }),
                    Gives::Unknown => (),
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
    // Where the next press comes on: with no window, once the play has no priority left to hold any back.
    fn last(&self, after: After, air: bool) -> Option<(&Value, i64)> {
        let play = self.play(self.run(after, air).last()?);
        let free = pairs(&play["animPriority"]).filter(|(_, level)| **level == 0);
        let free = free.filter_map(|(frame, _)| frame.parse().ok()).min();
        Some((play, play["chainFrame"].as_i64().or(free).or(play["endSkill"].as_i64())?))
    }
    fn ends_in_air(&self, after: After, air: bool) -> bool {
        let Some((last, next)) = self.last(after, air) else { return air };
        if air {
            return last["lands"].as_i64().is_none_or(|lands| lands > next);
        }
        let mut spans = self.run(after, air).into_iter().filter_map(|key| self.play(key)["air"].as_array()).flatten();
        spans.any(|span| span[0].as_i64() <= Some(next) && Some(next) <= span[1].as_i64())
    }
    // Whether she is in the air as it begins another by itself.
    fn is_up(&self, after: After, from: bool, on: Comes) -> bool {
        let run = self.run(after, from);
        let Some(last) = run.last().map(|key| self.play(key)) else { return from };
        let at = match on {
            Comes::AtEnd => last["endSkill"].as_i64(),
            Comes::Fading(at) | Comes::At(at) | Comes::LetGo(at) => Some(at),
        };
        if from {
            return last["lands"].as_i64().is_none_or(|lands| Some(lands) > at);
        }
        let mut spans = run.into_iter().filter_map(|key| self.play(key)["air"].as_array()).flatten();
        spans.any(|span| span[0].as_i64() <= at && at <= span[1].as_i64())
    }
    // Whether she stands there on a frame the next press can come on, from a window's opening to the end of its play.
    fn stands(&self, after: After, from: bool, air: bool) -> bool {
        let Some((_, next)) = self.last(after, from) else { return from == air };
        let run = self.run(after, from);
        let windows = run.iter().enumerate().filter_map(|(nth, key)| {
            let play = self.play(key);
            let opens = play["chainFrame"].as_i64().or((nth + 1 == run.len()).then_some(next))?;
            Some((play, opens, play["endSkill"].as_i64().unwrap_or(opens).max(opens)))
        });
        let stands = |(play, opens, ends): (&Value, i64, i64)| {
            if from {
                let lands = play["lands"].as_i64();
                return if air { lands.is_none_or(|at| at > opens) } else { lands.is_some_and(|at| at <= ends) };
            }
            let spans =
                || play["air"].as_array().into_iter().flatten().filter_map(|of| of[0].as_i64().zip(of[1].as_i64()));
            match air {
                true => spans().any(|(up, down)| up <= ends && opens <= down),
                false => !spans().any(|(up, down)| up <= opens && ends <= down),
            }
        };
        windows.into_iter().any(stands)
    }
    fn opens(&self, after: After) -> Option<i64> {
        if DODGES.iter().any(|(dodge, _)| *dodge == after.0) {
            return Some(0);
        }
        self.last(after, false)?.0["chainFrame"].as_i64()
    }
    // The first frame of a play that a skill comes out of.
    fn lets_out(&self, play: &Value, skill: i64) -> Option<i64> {
        let cast = self.play(self.chain((skill, ""), false).0.first()?)["castPriority"].as_i64()?;
        let drops = pairs(&play["animPriority"]).filter(|(_, level)| level.as_i64() < Some(cast));
        drops.filter_map(|(frame, _)| frame.parse().ok()).chain(play["chainFrame"].as_i64()).min()
    }
    fn cuts_before(&self, skill: i64, after: After, opens: i64) -> bool {
        let Some(cast) = self.run((skill, ""), false).first().and_then(|key| self.play(key)["castPriority"].as_i64())
        else {
            return false;
        };
        let levels = self.run(after, false).into_iter().flat_map(|key| pairs(&self.play(key)["animPriority"]));
        let mut levels: Vec<(i64, i64)> =
            levels.filter_map(|(frame, level)| Some((frame.parse().ok()?, level.as_i64()?))).collect();
        levels.sort_by_key(|(frame, _)| *frame);
        levels.iter().any(|&(frame, level)| frame < opens && level < cast)
    }
    // What a press can come after there.
    fn contexts(&self, air: bool) -> Vec<After<'a>> {
        let stances = self.stances();
        let intros = || self.skills.keys().copied().filter(|skill| self.is_intro(*skill));
        let mut all: BTreeSet<i64> = stances.keys().chain(self.own.keys()).copied().chain(intros()).collect();
        // What a play begins by itself at a moment of its own, not by what it meets.
        let begun = self.hands().into_iter().filter(|(_, _, hand)| hand["on"] != json!([["plays"]]));
        all.extend(begun.filter_map(|(_, _, hand)| hand["skill"].as_i64()));
        all.retain(|skill| {
            self.skills.contains_key(skill) && !self.items(*skill).is_empty() && !self.is_charge(*skill)
        });
        all.extend(DODGES.iter().map(|(skill, _)| *skill));
        all.extend(self.skills.keys().filter(|skill| self.is_break(**skill)));
        let ends_here = |after: &After| {
            let skill = after.0;
            let from = if self.is_intro(skill) { [true, false] } else { *stances.get(&skill).unwrap_or(&[true; 2]) };
            match skill {
                100003 => air,
                100001 => !air,
                _ => [false, true].iter().any(|&of| from[of as usize] && self.stands(*after, of, air)),
            }
        };
        all.into_iter().flat_map(|skill| self.afters(skill)).filter(ends_here).collect()
    }
    fn is_charge(&self, skill: i64) -> bool {
        self.charges.values().any(|charge| *charge == skill)
    }
    // The `input_priority` of a press with nothing below it, as `Press::new` has it where none is written.
    fn lowest(&self, skill: i64) -> i32 {
        if self.play(self.skills[&skill][0])["cast"] == "DodgeCounter" { 10 } else { 0 }
    }
    // How long a button can be held to give something else, shortest first. A tap is not.
    fn lengths(&self, (input, events): On) -> Vec<i64> {
        let Some(button) = input.strip_suffix("Hold") else { return vec![0] };
        let blueprints = || pairs(self.of.inputs).filter(|(name, _)| *name != "tags").map(|(_, events)| events);
        let own: Vec<i64> = blueprints().map(|of| holds_after(of, button)).collect();
        let least = *own.iter().min().unwrap();
        let ways = events.iter().flat_map(|event| blueprints().filter_map(|of| of[*event].as_array())).flatten();
        let asked = ways.filter_map(|way| way["when"].as_array()).flat_map(|when| self.either(when)).flatten();
        let asked = asked.filter(|of| of[0] == "held");
        let turns = asked.filter_map(|of| Some(millis(&of[2])? + i64::from(matches!(of[1].as_str()?, "<=" | ">"))));
        turns.filter(|&turn| turn > least).chain(own).collect::<BTreeSet<_>>().into_iter().collect()
    }
    // What a skill with no montage casts as it starts, each with what that asks.
    fn handed_on(&self, key: &str) -> impl Iterator<Item = (i64, &'a [Value])> {
        let hands = self.of.plays[key]["hands"].as_array().into_iter().flatten();
        let hands = hands.filter(|hand| hand["on"] == json!([["start"]]) && hand["after"].is_null());
        hands.filter_map(|hand| {
            Some((hand["skill"].as_i64()?, hand["when"].as_array().map(Vec::as_slice).unwrap_or_default()))
        })
    }
    // Whether it adds nothing to what it hands on to: no cast, gains or cooldown.
    fn is_bare(&self, key: &str) -> bool {
        let play = self.play(key);
        play["cast"] == "None" && ["gives", "gains", "cooldownSeconds"].iter().all(|of| play[*of].is_null())
    }
    fn is_through(&self, (_, state): Press) -> bool {
        self.through.values().any(|key| *key == state)
    }
    // No press of its own.
    fn is_never(&self, skill: i64) -> bool {
        matches!(self.kit.joins.get(&format!("skill({skill})")), Some(Join::Never | Join::Skill(_)))
            || self.is_never_cast(skill)
    }
    // The skill whose press it is another way to.
    fn twin(&self, skill: i64) -> Option<i64> {
        match self.kit.joins.get(&format!("skill({skill})"))? {
            Join::Skill(twin) => Some(*twin),
            _ => None,
        }
    }
    // An Intro that nothing of hers casts, where the data says what casts the others.
    fn is_never_cast(&self, skill: i64) -> bool {
        self.is_intro(skill)
            && !self.goes_on(skill)
            && self.triggers(skill).next().is_none()
            && !self.is_handed(skill)
            && self.skills.keys().any(|of| self.is_intro(*of) && self.triggers(*of).next().is_some())
    }
    fn is_handed(&self, skill: i64) -> bool {
        pairs(self.of.plays).any(|(_, play)| {
            let of = |field: &str| play[field].as_array().into_iter().flatten();
            of("casts").any(|cast| cast[1] == skill) || of("hands").any(|hand| hand["skill"] == skill)
        })
    }
    // Whether it begins where another skill hands on to it.
    fn goes_on(&self, skill: i64) -> bool {
        !self.play(self.skills[&skill][0])["starts"].is_null()
    }
    // What casts a skill without a press, each once.
    fn triggers(&self, skill: i64) -> impl Iterator<Item = &'a Value> {
        let first = self.skills.get(&skill).and_then(|keys| keys.first());
        first.and_then(|key| self.of.plays[key]["castBy"].as_array()).into_iter().flatten()
    }
    // What she has to be in for the game to cast this Intro and no other of hers.
    fn asked_to_arrive(&self, skill: i64) -> All {
        let intros: Vec<&Value> = self.triggers(skill).filter(|by| by["on"] == "intro").collect();
        let when = |by: &Value| self.either(by["when"].as_array().map(Vec::as_slice).unwrap_or_default());
        let at = Moment { after: None, window: false, air: false, held: 0 };
        let asks = match &intros.into_iter().flat_map(when).collect::<Vec<_>>()[..] {
            [way] => met(All::new(), way.iter().map(|of| self.ask(of, at, None, "Swap in"))),
            _ => None,
        };
        let unsaid = What::Unsaid("which Intro the game casts".into());
        asks.unwrap_or_else(|| All::from([Asked { what: unsaid, stands: true }]))
    }
    fn is_on(&self, skill: i64, input: &str) -> bool {
        let first = self.skills.get(&skill).and_then(|keys| keys.first());
        first.is_some_and(|key| self.play(key)["input"] == input)
    }
    fn is_intro(&self, skill: i64) -> bool {
        self.is_on(skill, "Intro")
    }
    // No press of the kit's: every resonator has the engine's.
    fn is_break(&self, skill: i64) -> bool {
        self.is_on(skill, "TuneBreak")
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
            // What she arrives with is cast by her own blueprint, whichever the form's is of the inputs.
            if form.is_some() && events == ARRIVAL.1 && blueprint[events[0]].is_null() {
                continue;
            }
            for event in events {
                let ways = blueprint[*event].as_array().into_iter().flatten().collect();
                let button = event.strip_suffix(" hold");
                let from = button.map_or(0, |button| holds_after(blueprint, button));
                let repeats = button.is_some_and(|button| blueprint["holdRepeats"][button] == true);
                out.push(List { event, from, ways, form: form.clone(), repeats, is_last: false });
            }
            if let (Some(form), Some(last)) = (form, out.last_mut()) {
                last.is_last = true;
                last.form = Some(form);
            }
        }
        out
    }
    fn pressed(&self, on: On) -> Vec<Pressed<'a>> {
        let (input, events) = on;
        let lengths = self.lengths(on);
        let lists = self.asked(events);
        let entries = |after: Option<After<'a>>, air: bool, window: bool, held: i64| {
            self.entries(&lists, Moment { after, window, air, held })
        };
        let taps: HashSet<Gives> = BUTTONS
            .iter()
            .filter(|(tap, _)| lengths.len() > 1 && input.strip_suffix("Hold") == Some(*tap))
            .flat_map(|(_, events)| [false, true].map(|air| (events, air)))
            .flat_map(|(events, air)| {
                let lists = self.asked(events);
                let after = self.contexts(air).into_iter().map(|after| (Some(after), self.opens(after).is_some()));
                let moments = after.chain([(None, false)]).collect::<Vec<_>>().into_iter();
                let there = move |(after, window)| Moment { after, window, air, held: 0 };
                moments.flat_map(move |at| self.entries(&lists, there(at))).map(|of| of.gives).collect::<Vec<_>>()
            })
            .collect();
        let mut moments: Vec<At> = Vec::new();
        for (&held, air) in lengths.iter().flat_map(|held| [(held, false), (held, true)]) {
            moments.push(At {
                after: None,
                air,
                held,
                opens: true,
                holds: HashSet::new(),
                entries: entries(None, air, false, held),
            });
            let after = if input == ARRIVAL.0 { vec![] } else { self.contexts(air) };
            let there = |after: After<'a>| {
                let opens = self.opens(after).is_some();
                At {
                    after: Some(after),
                    air,
                    held,
                    opens,
                    holds: HashSet::new(),
                    entries: entries(Some(after), air, opens, held),
                }
            };
            moments.extend(after.into_iter().map(there));
        }
        for at in moments.iter_mut().filter(|at| at.after.is_some()) {
            at.holds = self.left_up(Moment { after: at.after, window: at.opens, air: at.air, held: at.held });
        }
        // What a shorter hold gives there, or a tap, needs no longer one.
        for nth in 0..moments.len() {
            let is_last = Some(&moments[nth].held) == lengths.last();
            let is_shorter =
                |of: &&At| of.held < moments[nth].held && of.after == moments[nth].after && of.air == moments[nth].air;
            let shorter: Vec<Entry> =
                moments.iter().filter(is_shorter).flat_map(|of| of.entries.iter().cloned()).collect();
            // What the hold itself gives is out by then, a tap's or not.
            let At { after, air, held, opens, .. } = moments[nth];
            let there = Moment { after, window: after.is_some() && opens, air, held };
            let by_hold: Vec<Gives> =
                self.entries(&self.asked(&events[..1]), there).iter().map(|of| of.gives).collect();
            let is_given = |of: &Entry| {
                !is_last && taps.contains(&of.gives) && !by_hold.contains(&of.gives)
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
        let of_press = |(press, ways): (Press<'a>, Vec<Way<'a>>)| {
            joined(ways, self.is_one_play(press)).into_iter().map(move |way| (press, way))
        };
        let (ways, levels, circles) =
            placed(found.into_iter().flat_map(of_press).collect(), &moments, |(skill, _)| self.lowest(*skill));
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
            // Where it would cut in before the window: whether the game takes it there.
            let is_early = |after: After<'a>| {
                self.opens(after).filter(|&opens| self.cuts_before(press.0, after, opens))?;
                let early = entries(Some(after), way.air == Some(true), false, way.held);
                Some(early.iter().any(|entry| entry.gives == Gives::Press(press)))
            };
            let gives = |at: &&At<'a>| {
                at.held == way.held
                    && way.air != Some(!at.air)
                    && at.entries.iter().any(|of| of.gives == Gives::Press(press))
            };
            let in_window = if way.after.is_empty() {
                let early: Vec<bool> =
                    moments.iter().filter(gives).filter_map(|at| at.after).filter_map(is_early).collect();
                !early.is_empty() && !early.contains(&true)
            } else {
                way.after.iter().any(|&after| is_early(after) == Some(false))
            };
            // By the hold itself, else by letting go.
            let hold = input.ends_with("Hold").then(|| {
                let own = self.asked(&events[..1]);
                let outs = moments.iter().filter(gives).flat_map(|at| {
                    let there =
                        Moment { after: at.after, window: at.after.is_some() && at.opens, air: at.air, held: way.held };
                    let lists = own.iter().filter(move |list| {
                        let list = std::slice::from_ref(*list);
                        self.entries(list, there).iter().any(|of| of.gives == Gives::Press(press))
                    });
                    lists.map(|list| list.lets_out(way.held))
                });
                outs.min().unwrap_or_else(|| first_down(|down| down >= seconds(way.held)) + 1)
            });
            made.push(Pressed { input, press, level: levels[nth], in_window, unsaid, hold, begun: None, way });
        }
        made
    }

    pub fn made(&self) -> Vec<Made> {
        let pressed: Vec<Pressed> = BUTTONS.iter().chain([&ARRIVAL]).flat_map(|on| self.pressed(*on)).collect();
        let mut presses: Vec<Press> = Vec::new();
        pressed.iter().for_each(|of| presses.extend((!presses.contains(&of.press)).then_some(of.press)));
        let intros = self.skills.keys().copied().filter(|skill| self.is_intro(*skill) && self.handle(*skill).is_some());
        // One another of her skills begins is no arrival of its own, where the data says what casts the others.
        let is_arrival = |skill: &i64| {
            self.triggers(*skill).next().is_some()
                || self.goes_on(*skill)
                || !self.is_handed(*skill)
                || !self.skills.keys().any(|of| self.is_intro(*of) && self.triggers(*of).next().is_some())
        };
        let mut intros: Vec<i64> = intros.filter(|skill| !self.is_never(*skill) && is_arrival(skill)).collect();
        intros.sort();

        let title = |skill: i64| {
            let name = &self.of.names[skill.to_string()];
            (name["group"].as_str(), name["stage"].as_i64())
        };
        let cast = |skill: i64| self.play(self.skills[&skill][0])["cast"].as_str();
        let on_a_button = |skill: i64| pressed.iter().any(|of| of.press.0 == skill && of.input != ARRIVAL.0);
        // An arrival's own skill, by the press it is the same move as, of her stand there where it has several.
        let arrivals: HashMap<i64, i64> = presses
            .iter()
            .map(|(skill, _)| *skill)
            .filter(|skill| !on_a_button(*skill))
            .filter_map(|skill| {
                let same = |of: &i64| on_a_button(*of) && title(*of) == title(skill) && cast(*of) == cast(skill);
                let stands = |of: i64| pressed.iter().filter(move |on| on.press.0 == of).map(|on| on.way.air);
                let is_there = |of: &i64| stands(*of).any(|air| stands(skill).any(|own| own == air));
                let all: Vec<i64> = presses.iter().map(|(of, _)| *of).filter(same).collect();
                Some((skill, *all.iter().find(|of| is_there(of)).or(all.first())?))
            })
            .collect();

        let is_one_button = |a: &Pressed, b: &Pressed| (a.input, a.way.held) == (b.input, b.way.held);
        let mut out: Vec<(Made, BTreeSet<After>)> = Vec::new();
        // A form is numbered where another skill of the kit goes by what it would be called.
        let mut handles: HashSet<String> =
            presses.iter().filter_map(|(skill, _)| self.handle(*skill)).map(str::to_string).collect();
        let mut numbered = |named: String| {
            let others = (2..).map(|nth| format!("{named}_{nth}"));
            let named = [named.clone()].into_iter().chain(others).find(|named| !handles.contains(named)).unwrap();
            handles.insert(named.clone());
            named
        };
        let mut on_button: Vec<(usize, &Pressed)> = Vec::new();
        for &press in &presses {
            let (skill, _) = press;
            let mut ways: Vec<&Pressed> = pressed.iter().filter(|of| of.press == press).collect();
            let data = self.play(self.skills[&skill][0])["input"].as_str();
            ways.sort_by_key(|of| (Some(of.input) != data, -of.way.held));
            let (first, others) = ways.split_first().unwrap();
            // A button with no time for a hold has already given on its press what the hold asks for a tick later.
            let is_at_once = |of: &Pressed| of.hold.is_none_or(|hold| hold <= 1);
            let is_alike = |of: &&&Pressed| {
                let alone =
                    |on: &str| pressed.iter().filter(|of| of.input == on).all(|of| of.level == self.lowest(of.press.0));
                of.input != first.input
                    && of.way.air == first.way.air
                    && of.way.asks == first.way.asks
                    && (of.hold == first.hold || is_at_once(of) && is_at_once(first))
                    && (of.input == ARRIVAL.0 || of.way.after == first.way.after && of.in_window == first.in_window)
                    && (of.level == first.level || alone(of.input))
            };
            let (alike, forms): (Vec<&&Pressed>, Vec<&&Pressed>) = others.iter().partition(is_alike);
            let plain = self.handle(skill).unwrap();
            let mut of_skill = presses.iter().filter(|(of, _)| *of == skill);
            let plainest = of_skill.clone().find(|(_, state)| state.is_empty()).or_else(|| of_skill.next());
            let is_state = plainest != Some(&press);
            // A pick goes by what the plain one does not ask.
            let beside = pressed
                .iter()
                .filter(|of| !self.play(press.1).is_null() && plainest == Some(&of.press) && of.input == first.input);
            let beside = beside.min_by_key(|of| of.way.air != first.way.air);
            let handle =
                if is_state { numbered(self.named(press, self.apart(first, beside))) } else { plain.to_string() };
            self.picked_as.borrow_mut().insert(press, handle.clone());
            let also: Vec<&str> = alike.iter().map(|of| of.input).collect();
            let same = if is_state { Some(&skill) } else { arrivals.get(&skill) };
            let mut inputs: HashSet<&str> = HashSet::from([first.input]);
            on_button.push((out.len(), *first));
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
                on_button.push((out.len(), form));
                let air = |of: &Pressed| of.way.air == Some(true);
                let plays_alike = self.chain(press, air(form)) == self.chain(press, air(first))
                    && self.ends_in_air((skill, ""), air(form)) == self.ends_in_air((skill, ""), air(first));
                let of = if plays_alike || press.1.is_empty() && self.hits_alike(press) {
                    self.form(&handle, named, form, first)
                } else {
                    self.press(&named, form, &[], Some(&skill))
                };
                out.push((of, form.way.after.clone()));
            }
        }
        for (nth, (at, of)) in on_button.iter().enumerate() {
            let is_plain = on_button
                .iter()
                .any(|(to, by)| by.press == of.press && Some(out[*to].0.handle.as_str()) == self.handle(of.press.0));
            let is_first = !on_button[..nth].iter().any(|(_, by)| by.press == of.press && is_one_button(by, of));
            let is_way = |(to, by): &&(usize, &Pressed)| {
                to != at
                    && is_one_button(by, of)
                    && is_first
                    && (by.press == of.press || is_plain && by.press.0 == of.press.0)
            };
            out[*at].0.ways = on_button.iter().filter(is_way).map(|(to, _)| out[*to].0.handle.clone()).collect();
        }
        for &skill in &intros {
            if self.goes_on(skill) {
                continue;
            }
            let asks = if intros.len() > 1 { self.asked_to_arrive(skill) } else { All::new() };
            let is_unsaid = |of: &Asked| if let What::Unsaid(what) = &of.what { Some(what.clone()) } else { None };
            let goes_on = intros.iter().any(|of| self.goes_on(*of)).then(|| "the skill it goes on into".into());
            let arrives = |state, level, asks: All| Pressed {
                input: "Intro",
                press: (skill, state),
                unsaid: asks.iter().filter_map(is_unsaid).chain(goes_on.clone()).collect(),
                way: Way { air: None, after: BTreeSet::new(), asks, held: 0 },
                level,
                in_window: false,
                hold: None,
                begun: None,
            };
            let plain = self.handle(skill).unwrap();
            let at = Moment { after: None, window: false, air: false, held: 0 };
            let in_state = |State { id: state, ways }: &State<'a>| {
                (!state.is_empty()).then_some(())?;
                let mut ways = ways
                    .iter()
                    .filter_map(|way| met(asks.clone(), way.iter().map(|of| self.ask(of, at, None, "Swap in"))));
                let first = ways.next()?;
                ways.next().is_none().then_some((*state, first))
            };
            let states: Vec<(&str, All)> = self.parts(skill, false).iter().filter_map(in_state).collect();
            let intro = arrives("", 0, asks.clone());
            let mut made = self.press(plain, &intro, &[], None);
            let levels = (1..=states.len() as i32).rev();
            let forms: Vec<Made> = states
                .into_iter()
                .zip(levels)
                .map(|((state, asks), level)| {
                    let form = arrives(state, level, asks);
                    let handle = numbered(self.named(form.press, self.apart(&form, Some(&intro))));
                    self.press(&handle, &form, &[], Some(&skill))
                })
                .collect();
            made.ways = forms.iter().map(|form| form.handle.clone()).collect();
            out.extend([made].into_iter().chain(forms).map(|made| (made, BTreeSet::new())));
        }
        let begun = self.begun();
        let mut roots: HashMap<i64, usize> = HashMap::new();
        for (nth, of) in begun.iter().enumerate() {
            let after = of.way.after.clone();
            let plain = self.handle(of.press.0).unwrap();
            let first = begun[..nth].iter().find(|first| first.press.0 == of.press.0);
            let is_pressed = presses.iter().any(|press| press.0 == of.press.0);
            let made = if is_pressed || first.is_some() {
                let first = first.unwrap_or(of);
                let told = if first.press == of.press { "BEGUN".into() } else { self.apart(of, Some(first)) };
                self.form(plain, numbered(self.named(of.press, told)), of, first)
            } else {
                self.press(&numbered(plain.to_string()), of, &[], None)
            };
            match roots.get(&of.press.0) {
                Some(&root) => {
                    let handle = made.handle.clone();
                    let (first, _): &mut (Made, _) = &mut out[root];
                    first.ways.push(handle);
                }
                None if !is_pressed => _ = roots.insert(of.press.0, out.len()),
                None => (),
            }
            out.push((made, after));
        }
        let known: BTreeSet<i64> = out.iter().map(|(made, _)| made.skill).collect();
        for of in self.triggered(&known) {
            let handle = numbered(self.handle(of.press.0).unwrap().to_string());
            out.push((self.press(&handle, &of, &[], None), of.way.after.clone()));
        }
        let apart = self.picked_apart(&pressed);
        for of in &apart {
            let handle = numbered(self.named(of.press, "PICKED".into()));
            self.picked_as.borrow_mut().insert(of.press, handle.clone());
            out.push((self.press(&handle, of, &[], None), of.way.after.clone()));
        }
        for of in self.goes_over(pressed.iter().chain(&apart)) {
            let told =
                if of.begun.as_ref().is_some_and(|begun| begun.starts_with("LetGo")) { "LET_GO" } else { "HELD" };
            let handle = numbered(self.named(of.press, told.into()));
            self.picked_as.borrow_mut().insert(of.press, handle.clone());
            let (skill, _) = of.press;
            let last = |press: Press<'a>| self.chain(press, of.way.air == Some(true)).0.last().map(|key| montage(key));
            // One that ends as the plain one does leads to what that does.
            let same = Some(&skill).filter(|_| last(of.press) == self.plain(skill).last().map(|key| montage(key)));
            out.push((self.press(&handle, &of, &[], same), of.way.after.clone()));
        }
        self.settled(out, &arrivals, &apart)
    }
    // What the ability goes over to on the way of a press, at a frame none of its plain montages begins on.
    fn picked_apart(&self, pressed: &[Pressed<'a>]) -> Vec<Pressed<'a>> {
        let mut out: Vec<Pressed> = Vec::new();
        for by in pressed {
            let (skill, state) = by.press;
            let picked = self.picked((skill, state), by.way.air == Some(true)).into_iter().flatten();
            let by_button = |pick: &Pick| pick.ways.iter().flatten().any(|of| is_down(&of.clone().into()));
            for pick in picked.filter(|pick| pick.is_apart && !by_button(pick)) {
                let press = (skill, self.id_of(pick.key));
                if out.iter().any(|of| of.press == press) {
                    continue;
                }
                let asked = |way: &Vec<Vec<Value>>| {
                    let all = way.iter().map(|of| Value::from(of.clone()).to_string().replace('"', ""));
                    all.collect::<Vec<_>>().join(" ")
                };
                let asked = pick.ways.iter().map(asked).collect::<Vec<_>>().join(", or ");
                let unsaid = vec![format!("what goes over to it at {}: {asked}", pick.at)];
                out.push(Pressed { press, unsaid, ..by.clone() });
            }
        }
        out
    }
    // What the ability goes over to as the button of a press is let go, or where it is still down at the end of a montage.
    fn goes_over<'b>(&self, pressed: impl Iterator<Item = &'b Pressed<'a>>) -> Vec<Pressed<'a>>
    where
        'a: 'b,
    {
        let mut out: Vec<Pressed> = Vec::new();
        for by in pressed {
            let ((skill, state), air) = (by.press, by.way.air == Some(true));
            let chain = self.chain(by.press, air).0;
            let when = self.states(skill).into_iter().find(|(of, _)| *of == state && !state.is_empty());
            let when = when.map_or(&self.of.plays[state]["when"], |(_, when)| when);
            let is_of_state = |key: &&&str| {
                let play = self.play(key);
                let is_left_playing = play["hits"].is_null() && play["then"].is_null();
                play["otherwise"] == true && !is_left_playing && (play["when"].is_null() || play["when"] == *when)
            };
            let ways = self.skills[&skill].iter().filter(is_of_state);
            let ways = ways.flat_map(|key| {
                self.play(key)["picks"].as_array().into_iter().flatten().map(move |way| (self.id_of(key), way))
            });
            for (id, way) in ways {
                let asked = way["when"].as_array().into_iter().flatten();
                let (buttons, asked): (Vec<&Value>, Vec<&Value>) = asked.partition(|of| is_down(of));
                let is_held = |of: &&Value| of[0] == "down";
                let begins = |name: &Value| {
                    let nth = chain.iter().position(|key| *name == montage(key))?;
                    let picked = self.pick_of(by.press, air).filter(|(_, pick)| pick.key == chain[nth]);
                    Some(picked.map_or(self.play(chain[nth])["starts"].as_i64().unwrap_or(0), |(_, pick)| pick.at))
                };
                let on = way["on"].as_array().map(Vec::as_slice).unwrap_or_default();
                let comes = match on {
                    _ if buttons.is_empty() => None,
                    [on] if on[0] == "end" && buttons.iter().all(is_held) => {
                        way["at"].as_i64().filter(|_| begins(&on[1]).is_some()).map(Comes::At)
                    }
                    [on] if on[0] == "plays" && !buttons.iter().any(is_held) => begins(&on[1]).map(Comes::LetGo),
                    _ => None,
                };
                let at = Moment { after: Some((skill, "")), window: true, air, held: 0 };
                let asked = asked.into_iter().filter_map(Value::as_array);
                let asks = met(All::new(), asked.map(|of| self.ask(of, at, Some(skill), "")));
                let (Some(comes), Some(asks)) = (comes, asks) else { continue };
                let after = (skill, if state.is_empty() { "" } else { montage(state) });
                let (press, (level, begun)) = ((skill, id), comes.said());
                if let Some(of) = out.iter_mut().find(|of| of.press == press) {
                    of.way.after.insert(after);
                    continue;
                }
                self.gone_over.borrow_mut().insert(press, (when, air));
                let unsaid = asks.iter().filter_map(|of| match &of.what {
                    What::Unsaid(what) => Some(if of.stands { what.clone() } else { format!("no {what}") }),
                    _ => None,
                });
                // One with no hits is pressed for what it begins by itself, held or not.
                let is_idle = chain.iter().all(|key| self.play(key)["hits"].is_null());
                let held =
                    (is_idle && !matches!(comes, Comes::LetGo(_))).then(|| "its button is still down".to_string());
                let unsaid = unsaid.chain(held);
                out.push(Pressed {
                    input: "Auto",
                    press,
                    level: level + asks.len() as i32,
                    in_window: false,
                    unsaid: unsaid.collect(),
                    way: Way { air: None, after: BTreeSet::from([after]), asks, held: 0 },
                    hold: None,
                    begun: Some(begun),
                });
            }
        }
        out
    }
    // What neither a button nor the frames of another press begins, of what hits: who begins it is the kit's to say.
    fn triggered(&self, known: &BTreeSet<i64>) -> Vec<Pressed<'a>> {
        let list = |of: &Value| {
            let all = of.as_array().into_iter().flatten().map(|of| of.to_string().replace('"', ""));
            all.collect::<Vec<_>>().join(" ")
        };
        let mut all: BTreeMap<i64, Vec<(String, &Value)>> = BTreeMap::new();
        let hands = self.hands();
        for &skill in self.skills.keys() {
            let is_others = |by: &&Value| {
                let on = by["on"].as_str().unwrap_or_default();
                ["intro", "outro", "tune break", "perfect dodge"].contains(&on)
            };
            for by in self.triggers(skill).filter(|by| !is_others(by)) {
                let through = by["through"].as_i64().map_or(String::new(), |of| format!(" through {of}"));
                let why = format!("{} {}{through}", by["on"].as_str().unwrap_or_default(), list(&by["about"]));
                all.entry(skill).or_default().push((why, &by["when"]));
            }
        }
        for (_, key, hand) in &hands {
            let after = hand["after"].as_f64().map_or(String::new(), |of| format!(" after {of}"));
            let why = format!("{key} at {}{after}", list(&hand["on"]));
            all.entry(hand["skill"].as_i64().unwrap()).or_default().push((why, &hand["when"]));
        }
        let of = |key: &str| key.split(' ').next().and_then(|skill| skill.parse::<i64>().ok());
        let is_hers = |key: &str| of(key).is_some_and(|skill| known.contains(&skill) || self.own.contains_key(&skill));
        for (key, play) in pairs(self.of.plays).filter(|(key, _)| is_hers(key)) {
            for cast in play["casts"].as_array().into_iter().flatten() {
                let Some(skill) = cast[1].as_i64() else { continue };
                all.entry(skill).or_default().push((format!("{key} at {}", cast[0]), &Value::Null));
            }
        }
        let hits = |skill: &i64| {
            let plays = self.skills.get(skill).into_iter().flatten().map(|key| &self.play(key)["hits"]);
            plays.filter_map(Value::as_array).any(|hits| !hits.is_empty())
        };
        all.retain(|skill, _| {
            hits(skill) && !known.contains(skill) && !self.is_never(*skill) && !self.is_break(*skill)
        });
        let pressed = all.into_iter().map(|(skill, by)| {
            let at = Moment { after: None, window: false, air: false, held: 0 };
            let when = |when: &Value| self.either(when.as_array().map(Vec::as_slice).unwrap_or_default());
            let ways = by.iter().flat_map(|(_, of)| when(of)).collect::<Vec<_>>();
            let ways = ways.iter().map(|way| met(All::new(), way.iter().map(|of| self.ask(of, at, None, ""))));
            let ways: Vec<Option<All>> = ways.collect();
            let asks = ways.first().filter(|first| ways.iter().all(|of| of == *first)).cloned().flatten();
            let mut why: Vec<String> = Vec::new();
            for (of, _) in by {
                why.extend((!why.contains(&of)).then_some(of));
            }
            let mut unsaid = vec![format!("what begins it: {}", why.join(", or "))];
            match &asks {
                Some(asks) => unsaid.extend(asks.iter().filter_map(|of| match &of.what {
                    What::Unsaid(what) => Some(if of.stands { what.clone() } else { format!("no {what}") }),
                    _ => None,
                })),
                None => unsaid.push("what that asks".into()),
            }
            let way = Way { air: None, after: BTreeSet::new(), asks: asks.unwrap_or_default(), held: 0 };
            let press = (skill, "");
            Pressed { input: "Auto", press, way, level: 0, in_window: false, unsaid, hold: None, begun: None }
        });
        pressed.collect()
    }
    // What the last montage of each skill begins by itself, by the data.
    fn hands(&self) -> Vec<(i64, &'a str, Value)> {
        let mut skills: Vec<i64> = self.skills.keys().copied().filter(|skill| !self.is_never(*skill)).collect();
        skills.sort();
        let is_anothers =
            |skill: i64| self.skills.get(&skill).is_none_or(|keys| !self.play(keys[0])["actor"].is_null());
        let mut out = Vec::new();
        for skill in skills {
            let keys: BTreeSet<&str> = self.plain(skill).into_iter().collect();
            for key in keys {
                let play = self.play(key);
                let of = |field: &str| play[field].as_array().into_iter().flatten();
                if !play["then"].is_null() {
                    continue;
                }
                out.extend(of("hands").map(|hand| (skill, key, hand.clone())));
                // What one that hits casts besides, or another body plays, is beside it, not behind it.
                if of("hits").next().is_none() {
                    let is_handed = |skill: &Value| of("hands").any(|hand| hand["skill"] == *skill);
                    let next = of("casts").filter(|of| !is_anothers(of[1].as_i64().unwrap()) && !is_handed(&of[1]));
                    out.extend(next.map(|of| (skill, key, json!({ "skill": of[1], "on": [["frame", of[0]]] }))));
                }
            }
        }
        out
    }
    // What a skill begins by itself, once for each way it does.
    fn begun(&self) -> Vec<Pressed<'a>> {
        let mut out: Vec<Pressed> = Vec::new();
        let stances = self.stances();
        // Her own body can't play another skill and wait for a press beside it: another's can, and so can one that ends.
        let is_anothers =
            |skill: i64| self.skills.get(&skill).is_some_and(|keys| !self.play(keys[0])["actor"].is_null());
        let hands = self.hands().into_iter().flat_map(|(skill, key, hand)| {
            let pressed = pressed_for(&hand).filter(|_| {
                let ends = hand["on"].as_array().into_iter().flatten().any(|of| of[0] == "ability ends");
                ends || is_anothers(hand["skill"].as_i64().unwrap())
            });
            let afters = if pressed.is_some() { self.pressed_after(&hand) } else { vec![Some((skill, ""))] };
            afters.into_iter().map(move |after| (skill, key, hand.clone(), pressed, after))
        });
        for (skill, key, hand, pressed, after) in hands {
            let (hand, target) = (&hand, hand["skill"].as_i64().unwrap());
            let is_idle = |skill: i64| {
                let keys = &self.skills[&skill];
                self.unnamed.contains_key(&skill) && keys.iter().all(|key| self.play(key)["hits"].is_null())
            };
            if !self.skills.contains_key(&target) || is_idle(target) || self.is_never(target) {
                continue;
            }
            let begins = if pressed.is_some() { Some(Comes::At(0)) } else { self.begun_on(key, hand) };
            let Some(on) = begins else { continue };
            // A tag its own montage has on from some frame on is that frame.
            let from =
                |of: &Value| of[0].as_str().filter(|word| *word == "tag").and_then(|_| self.span_from(&of[1], key));
            let asked: Vec<&Value> = hand["when"].as_array().into_iter().flatten().collect();
            if asked.iter().any(|of| of[0] == "down") {
                continue;
            }
            let on = asked.iter().filter_map(|of| from(of)).fold(on, Comes::later);
            // Nor is one it is to lack: let go before that, it is this, and after it what asks for the tag.
            let until = |of: &Value| {
                let tag = of.as_array().filter(|of| of[0] == "not" && of[1] == "tag").map(|of| &of[2]);
                tag.and_then(|tag| self.span_from(tag, key))
            };
            if asked.iter().filter_map(|of| until(of)).any(|until| !on.is_before(until)) {
                continue;
            }
            let (level, begun) = on.said();
            let is_left = |of: &&Value| from(of).is_none() && until(of).is_none() && !is_down(of);
            let asked: Vec<&Vec<Value>> = asked.into_iter().filter(is_left).filter_map(Value::as_array).collect();
            let begun = pressed.is_none().then_some(begun);
            // The tag an ability has as it runs is a state to one the player presses for, which comes under any play.
            let runs = |of: &[Value]| {
                let skills = (pressed.is_some() && of[0] == "tag").then(|| &self.of.tags[of[1].to_string()]["skills"]);
                skills.and_then(Value::as_array).is_some_and(|all| all.iter().any(|of| *of == skill))
            };
            let ask = |of: &[Value], at: Moment| {
                // It waits for what the play before still has up to be gone.
                let at = Moment { after: at.after.filter(|_| pressed.is_none() || of[0] != "not"), ..at };
                let said = runs(of).then(|| worded(of));
                said.map_or_else(
                    || self.ask(of, at, Some(target), ""),
                    |of| self.said(&of).unwrap_or_else(|| unsaid(of)),
                )
            };
            let asks = |air: bool| {
                let at = Moment { after, window: after.is_some(), air, held: 0 };
                met(All::new(), asked.iter().map(|of| ask(of, at)))
            };
            let (ground, air) = (asks(false), asks(true));
            let ways = if ground != air {
                vec![(Some(false), ground), (Some(true), air)]
            } else if self.is_one_play((target, "")) && self.parts(target, false) == self.parts(target, true) {
                vec![(None, ground)]
            } else {
                let from = stances.get(&skill).copied().unwrap_or([true, false]);
                let up: BTreeSet<bool> = (0..2)
                    .filter(|from_air| from[*from_air])
                    .map(|from_air| self.is_up((skill, ""), from_air == 1, on))
                    .collect();
                up.into_iter().map(|is_up| (Some(is_up), ground.clone())).collect()
            };
            let ways = ways.into_iter().filter_map(|(air, asks)| Some((air, asks?)));
            // Each as the montages of it that are picked there, up to one that nothing more is asked for: one that asks what
            // the kit can't say is left to the plain one.
            let ways = ways.flat_map(|(air, asks)| {
                let at = Moment { after, window: after.is_some(), air: air == Some(true), held: 0 };
                let mut all: Vec<(Option<bool>, &str, All)> = Vec::new();
                for of in self.parts(target, at.air).iter() {
                    let own = of
                        .ways
                        .iter()
                        .filter_map(|when| met(asks.clone(), when.iter().map(|of| self.ask(of, at, Some(target), ""))));
                    for own in own {
                        let is_said = |of: &Asked| !matches!(of.what, What::Unsaid(_)) || asks.contains(of);
                        if !own.iter().all(is_said) {
                            continue;
                        }
                        let is_last = own == asks;
                        all.push((air, of.id, own));
                        if is_last {
                            return all;
                        }
                    }
                }
                all
            });
            for (air, id, asks) in ways.collect::<Vec<_>>() {
                let press = (target, id);
                let input = pressed.unwrap_or("Auto");
                let is_same = |of: &&mut Pressed| {
                    of.press == press && of.input == input && of.begun == begun && of.way.air == air
                };
                if let Some(of) = out.iter_mut().filter(is_same).find(|of| of.way.asks == asks) {
                    of.way.after.extend(after);
                    continue;
                }
                let is_said = |of: &Pressed| {
                    after.is_none_or(|of_it| of.way.after.contains(&of_it)) && of.way.asks.is_subset(&asks)
                };
                if out.iter_mut().filter(is_same).any(|of| is_said(of)) {
                    continue;
                }
                let unsaid = asks.iter().filter_map(|of| match &of.what {
                    What::Unsaid(what) => Some(if of.stands { what.clone() } else { format!("no {what}") }),
                    _ => None,
                });
                let unsaid = unsaid.collect();
                let level = level + asks.len() as i32;
                let way = Way { air, after: after.into_iter().collect(), asks, held: 0 };
                let begun = begun.clone();
                out.push(Pressed { input, press, way, level, in_window: false, unsaid, hold: None, begun });
            }
        }
        out
    }
    // What one that the player presses for may come after: anything, or what has up a tag it asks.
    fn pressed_after(&self, hand: &Value) -> Vec<Option<After<'a>>> {
        let asked = hand["when"].as_array().into_iter().flatten().filter(|of| of[0] == "tag");
        let plays = asked.flat_map(|of| pairs(&self.of.tags[of[1].to_string()]["plays"]));
        let skills: BTreeSet<i64> = plays.filter_map(|(key, _)| key.split(' ').next()?.parse().ok()).collect();
        [None].into_iter().chain(skills.into_iter().map(|skill| Some((skill, "")))).collect()
    }
    // When a play begins another: none for what no press of hers says.
    fn begun_on(&self, key: &str, hand: &Value) -> Option<Comes> {
        let on: Vec<&Value> = hand["on"].as_array()?.iter().collect();
        let kinds: Vec<&str> = on.iter().filter_map(|of| of[0].as_str()).collect();
        let frame = on.iter().find(|of| of[0] == "frame").and_then(|of| of[1].as_i64()).unwrap_or(0);
        let is_let_go = hand["when"].as_array().into_iter().flatten().any(|of| of[0] == "not" && of[1] == "down");
        let is_played = |of: &&str| ["start", "plays", "frame"].contains(of);
        match kinds[..] {
            _ if !hand["after"].is_null() => None,
            ["end"] => Some(on[0][1].as_i64().map_or(Comes::AtEnd, Comes::Fading)),
            ["tag"] => self.span_from(&on[0][1], key).map(Comes::At),
            _ if kinds.iter().all(is_played) && !is_let_go => Some(Comes::At(frame)),
            _ if kinds.iter().all(|of| *of == "button" || is_played(of)) => Some(Comes::LetGo(frame)),
            _ => None,
        }
    }
    // The frame of a play from which it has a tag on, up to its end.
    fn span_from(&self, tag: &Value, key: &str) -> Option<i64> {
        let play = format!("{} {}", key.split(' ').next()?, montage(key));
        let spans = self.of.tags[tag.to_string()]["plays"][play].as_array()?;
        let end = self.play(key)["endSkill"].as_i64();
        spans.iter().find(|span| span[1].is_null() || span[1].as_i64() >= end).and_then(|span| span[0].as_i64())
    }
    // The skills a branch gives that become no press, unless the kit rules them out, with why.
    pub fn left_out(&self, made: &[Made]) -> Vec<(i64, String)> {
        let lists = pairs(self.of.inputs).filter(|(name, _)| *name != "tags").flat_map(|(_, events)| pairs(events));
        let ways = lists.filter_map(|(_, ways)| ways.as_array()).flatten();
        let skills: BTreeSet<i64> = ways.filter_map(|way| way["skill"].as_i64()).collect();
        let is_dodge = |skill: &i64| (100001..=100005).contains(skill);
        let is_left =
            |skill: &i64| !is_dodge(skill) && !self.is_never(*skill) && !made.iter().any(|of| of.skill == *skill);
        let why = |skill: i64| match self.skills.contains_key(&skill) {
            false => "no play in the data".into(),
            true => match self.never_met(skill) {
                whys if whys.iter().any(String::is_empty) => "under what gives something else".into(),
                whys => format!("never {}", whys.join(", nor ")),
            },
        };
        skills.into_iter().filter(is_left).map(|skill| (skill, why(skill))).collect()
    }
    // The montages an ability picks that no press has, with why.
    pub fn unpicked(&self, made: &[Made]) -> Vec<(&'a str, String)> {
        let mut out: BTreeMap<&str, String> = BTreeMap::new();
        for &skill in
            self.skills.keys().filter(|skill| !self.is_never(**skill) && made.iter().any(|of| of.skill == **skill))
        {
            let stands = || {
                let states = self.states(skill).into_iter().map(|(state, _)| state).chain([""]);
                states.flat_map(|state| [false, true].map(|air| (state, air)))
            };
            let landings: Vec<&str> = stands()
                .filter_map(|(state, air)| self.landing(&self.chain((skill, state), air).0))
                .map(|(_, key, ..)| key)
                .collect();
            for (state, air) in stands() {
                for pick in self.picked((skill, state), air) {
                    let (key, why) = match pick {
                        Ok(pick) if self.plays_alike((skill, state), self.id_of(pick.key), air) => {
                            (pick.key, "it plays as the plain one does".into())
                        }
                        Ok(pick) => (pick.key, "what it asks is never so as it is pressed".into()),
                        Err(of) => of,
                    };
                    if !landings.contains(&key)
                        && !made.iter().any(|of| of.keys.iter().any(|of| stood(of) == stood(key)))
                    {
                        out.entry(key).or_insert(why);
                    }
                }
            }
        }
        out.into_iter().collect()
    }
    // What each branch that gives a skill asks and the moment of the kit's that is the nearest to it has not, by the branch.
    fn never_met(&self, skill: i64) -> Vec<String> {
        let moments: Vec<Moment> = [false, true]
            .into_iter()
            .flat_map(|air| {
                let after = self.contexts(air).into_iter().map(Some).chain([None]);
                after.map(move |after| Moment { after, window: after.is_some(), air, held: i64::MAX })
            })
            .collect();
        let events = pairs(self.of.inputs).filter(|(name, _)| *name != "tags").flat_map(|(_, events)| pairs(events));
        let ways = events.flat_map(|(event, ways)| ways.as_array().into_iter().flatten().map(move |way| (event, way)));
        let of_skill = ways.filter(|(_, way)| way["skill"] == skill);
        let mut out: Vec<String> = Vec::new();
        for (event, way) in of_skill {
            let not_met = |at: &Moment<'a>| {
                let asked = way["when"].as_array().into_iter().flatten();
                let is_not =
                    |of: &&Value| matches!(self.ask(of.as_array().unwrap(), *at, Some(skill), event), Known(false));
                asked.filter(is_not).map(|of| of.to_string().replace('"', "")).collect::<Vec<_>>()
            };
            let nearest = moments.iter().map(not_met).min_by_key(Vec::len).unwrap().join(" ");
            out.extend((!out.contains(&nearest)).then_some(nearest));
        }
        out
    }
    // What tells a way to a press from its first, or a state's press from the plain one.
    fn apart(&self, of: &Pressed, first: Option<&Pressed>) -> String {
        let handle = |(skill, _): &After| match DODGES.iter().find(|(dodge, _)| dodge == skill) {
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
    fn settled(
        &self,
        mut out: Vec<(Made, BTreeSet<After>)>,
        arrivals: &HashMap<i64, i64>,
        apart: &[Pressed],
    ) -> Vec<Made> {
        loop {
            let there: HashSet<i64> = out
                .iter()
                .filter(|(of, _)| of.unsaid.is_empty() || self.is_built(&of.handle))
                .map(|(of, _)| of.skill)
                .collect();
            let whole: HashSet<String> =
                out.iter().filter(|(of, _)| of.unsaid.is_empty()).map(|(of, _)| of.handle.clone()).collect();
            let is_there = |of: &After| {
                let (skill, _) = of;
                if let Some(id) = self.picks_one(*of) {
                    let is_apart = apart.iter().any(|of| of.press == (*skill, id));
                    return self
                        .picked_as
                        .borrow()
                        .get(&(*skill, id))
                        .is_some_and(|name| whole.contains(name) || is_apart && self.is_built(name));
                }
                there.contains(skill)
                    || self.own.contains_key(skill)
                    || self.is_break(*skill)
                    || DODGES.iter().any(|(dodge, _)| dodge == skill)
            };
            let mut is_settled = true;
            for (made, after) in &mut out {
                if !after.is_empty() && !after.iter().any(is_there) && made.unsaid.is_empty() {
                    made.unsaid.push("comes after what is no press of the kit's".into());
                    is_settled = false;
                }
                let has_root = |of: &String| whole.contains(of) || self.kit.has(of);
                made.is_rooted = made.root.as_ref().is_none_or(has_root);
                if made.unsaid.is_empty() && !made.is_rooted {
                    made.unsaid.push("a way to a press the kit has not".into());
                    is_settled = false;
                }
            }
            if !is_settled {
                continue;
            }
            for (made, after) in &mut out {
                let is_form =
                    |of: &&After| arrivals.get(&of.0).is_some_and(|same| after.iter().any(|after| after.0 == *same));
                let after: Vec<After> = after.iter().filter(|of| is_there(of) && !is_form(of)).copied().collect();
                made.code.insert_str(0, &self.after(&after, made.skill, &there));
            }
            let roots: HashMap<String, String> =
                out.iter().filter_map(|(of, _)| Some((of.handle.clone(), of.root.clone()?))).collect();
            let is_the_kits = |name: &String| self.kit.declared("Action").any(|of| of == name);
            // The kit has these by another name.
            let hidden =
                out.iter().map(|(made, _)| made).filter(|made| self.is_the_kits(made) && !self.kit.has(&made.handle));
            let hidden: HashSet<String> = hidden.map(|made| made.handle.clone()).collect();
            for (made, _) in &mut out {
                // One that takes nothing from the first lacks what the kit adds to that, unless the kit writes both.
                let is_way = |name: &&String| {
                    if hidden.contains(*name) {
                        return false;
                    }
                    let mut all = std::iter::successors(roots.get(*name), |of| roots.get(*of));
                    let takes_it = all.any(|root| *root == made.handle || is_the_kits(root));
                    let is_apart = is_the_kits(&made.handle) && !takes_it;
                    is_the_kits(name) || whole.contains(*name) && !self.is_built(name) && !is_apart
                };
                let ways = made.ways.iter().filter(is_way);
                let ways: Vec<String> = ways.map(|name| format!("&super::{name}")).collect();
                if !ways.is_empty() {
                    made.code.insert_str(0, &format!("ways: &[{}], ", ways.join(", ")));
                }
            }
            return out.into_iter().map(|(made, _)| made).collect();
        }
    }
    pub fn is_built(&self, handle: &str) -> bool {
        self.built.contains_key(handle)
    }
    // The kit's presses built on it.
    pub fn built(&self, handle: &str) -> Vec<String> {
        self.built[handle].clone()
    }
    fn after(&self, after: &[After], skill: i64, there: &HashSet<i64>) -> String {
        let is_counter = self.play(self.skills[&skill][0])["cast"] == "DodgeCounter";
        if is_counter && after == [(PERFECT, "")] {
            return String::new();
        }
        let dodge = |skill: i64| DODGES.iter().find(|(dodge, _)| *dodge == skill).map(|(_, name)| *name);
        let mut names: Vec<String> = Vec::new();
        for &of in after.iter().filter(|(skill, _)| *skill != PERFECT) {
            match dodge(of.0) {
                Some(name) => names.push(format!("&{name}")),
                None if self.is_break(of.0) => names.push("&TUNE_BREAK".into()),
                None if self.picks_one(of).is_some() => {
                    let name = self.picked_as.borrow()[&(of.0, self.picks_one(of).unwrap())].clone();
                    let built = self.built.get(&name).cloned();
                    names.extend(built.unwrap_or(vec![name]).iter().map(|name| format!("&super::{name}")));
                }
                None => {
                    let own = self.own.get(&of.0).map(Vec::as_slice).unwrap_or_default();
                    let is_there = |name: &String| there.contains(&of.0) || own.contains(name);
                    let items = self.items_of(of).into_iter().filter(is_there);
                    names.extend(items.map(|name| format!("&super::{name}")));
                }
            }
        }
        let mut known = HashSet::new();
        names.retain(|name| known.insert(name.clone()));
        let mut out = String::new();
        if !names.is_empty() {
            out += &format!("after: &[{}], ", names.join(", "));
        }
        if after.contains(&(PERFECT, "")) {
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
        let needs = of.way.asks.iter().filter_map(Asked::need);
        let fields =
            [("holds", held(true)), ("lacks", held(false)), ("stacks", stacks.collect()), ("needs", needs.collect())];
        for (field, names) in fields {
            if !names.is_empty() {
                out += &format!("{field}: &[{}], ", names.join(", "));
            }
        }
        let rates = self.rates(of);
        if !rates.is_empty() {
            out += &format!("stamina_rate: &[{}], ", rates.join(", "));
        }
        if of.in_window {
            out += "in_window: true, ";
        }
        if let Some(begun) = &of.begun {
            out += &format!("begun: Begun::{begun}, ");
        }
        if let Some(hold) = of.hold {
            out += &format!("hold: {hold}, ");
        }
        out
    }
    // What the states a press holds do to the stamina, and the play its skill goes on to as it ends.
    fn rates(&self, of: &Pressed) -> Vec<String> {
        let mut spans: BTreeMap<(i64, Option<i64>, bool), i64> = BTreeMap::new();
        let mut add = |from, to, midair, rate: i64| {
            let of = spans.entry((from, to, midair)).or_insert(rate);
            *of = rate.min(*of);
        };
        let asks = of.way.asks.iter().filter(|of| of.stands);
        let held = asks.filter_map(|of| if let What::Held(name, _) = &of.what { Some(name) } else { None });
        let mut held: HashSet<i64> = held
            .flat_map(|name| self.kit.rows_of(name))
            .filter_map(|row| row.strip_prefix("buff(")?.trim_end_matches(')').parse().ok())
            .collect();
        let gone_without = |row: &i64| {
            let ends = self.of.buffs[row.to_string()]["ends"].as_array().into_iter().flatten();
            let asked = ends.flat_map(|of| of["none"].as_array().into_iter().chain(of["notAll"].as_array())).flatten();
            asked.flat_map(|one| one["buffs"].as_array().into_iter().flatten().filter_map(Value::as_i64))
        };
        held.extend(held.iter().flat_map(gone_without).collect::<Vec<_>>());
        for (_, row) in pairs(self.of.buffs).filter(|(_, row)| row["unnamed"] != true) {
            if let (Some(rate), Some(midair)) = (row["staminaRate"].as_i64(), works_in(row, &held)) {
                add(0, None, midair, rate);
            }
        }
        if let (chain, true) = self.chain(of.press, of.way.air == Some(true))
            && let [key] = chain[..]
        {
            let skill = key.split(' ').next().unwrap();
            // The skill's own tags are on it still.
            let is_so = |ask: &Value| {
                let is_not = ask[0] == "not";
                let tag = &self.of.tags[ask[if is_not { 2 } else { 1 }].to_string()];
                let is_its = tag["skills"].as_array().is_some_and(|all| all.iter().any(|of| of.to_string() == skill));
                is_its != is_not && !tag["skills"].is_null()
            };
            let play = self.play(key);
            let hands = play["hands"].as_array().into_iter().flatten();
            for hand in hands.filter(|of| of["on"] == json!([["end"]]) && of["after"].is_null()) {
                let next =
                    hand["skill"].as_i64().and_then(|skill| self.skills.get(&skill)).map(|keys| self.play(keys[0]));
                let Some(next) = next.filter(|next| next["input"].is_null()) else { continue };
                let Some(end) = play["endSkill"].as_i64() else { continue };
                if hand["when"].as_array().into_iter().flatten().all(is_so) {
                    for rate in next["staminaRate"].as_array().into_iter().flatten() {
                        let to = rate[1].as_i64().filter(|to| next["endSkill"].as_i64() > Some(*to)).map(|to| end + to);
                        add(end + rate[0].as_i64().unwrap(), to, rate[3] == true, rate[2].as_i64().unwrap());
                    }
                }
            }
        }
        let code = |((from, to, midair), rate): ((i64, Option<i64>, bool), i64)| {
            let to = to.map_or("NEVER".into(), |to| to.to_string());
            format!("Rate {{ from: {from}, to: {to}, per_second: {rate}.0, midair: {midair} }}")
        };
        spans.into_iter().map(code).collect()
    }
    // The plays of a press, so much later: a picked one that counts from its own start begins where it is picked.
    fn played(&self, press: Press, air: bool, to: i64) -> Vec<String> {
        let chain = self.chain(press, air).0;
        let is_picked = !self.gone_over.borrow().contains_key(&press);
        let pick = self.pick_of(press, air).map(|(_, pick)| pick).filter(|_| is_picked);
        let play = |(nth, key): (usize, &&str)| {
            let at = pick.as_ref().filter(|pick| pick.key == *key && self.play(key)["starts"].is_null());
            let at = at.map_or(0, |pick| pick.at);
            // The montage that it cuts into.
            let cut = pick.as_ref().filter(|pick| chain.get(nth + 1) == Some(&pick.key)).map(|pick| pick.at);
            let cut =
                cut.filter(|at| self.play(key)["then"].as_i64().or(self.play(key)["endSkill"].as_i64()) > Some(*at));
            let comes = match (at, to) {
                (0, 0) => String::new(),
                (0, _) => format!(".later({to})"),
                _ if self.gains_at_cast(&chain, key) == Ok(true) => format!(".later({})", at + to),
                _ => format!(".comes({})", at + to),
            };
            let cut = cut.map_or(String::new(), |at| format!(".during(0, {at})"));
            let picks = self.other_hits(key).map_or(String::new(), |(other, need)| {
                format!(".or_hits(play(M{}, {other:?}).hits, {need})", self.of.id)
            });
            format!("play(M{}, {key:?}){picks}{cut}{comes}", self.of.id)
        };
        let landing = self.landing(&chain);
        let played = landing.map_or(chain.len(), |(nth, ..)| nth + 1);
        let goes_over = landing.map(|(_, key, from, until)| {
            format!("play(M{}, {key:?}).on_landing({}, {})", self.of.id, from + to, until + to)
        });
        let beside = chain.iter().take(played).filter_map(|key| {
            let (one, starts) = (self.side_of(press, key)?, |key: &str| self.play(key)["starts"].as_i64().unwrap_or(0));
            let later = match to + starts(key) - starts(one) {
                0 => String::new(),
                later => format!(".later({later})"),
            };
            Some(format!("play(M{}, {one:?}){later}.apart()", self.of.id))
        });
        let cast = chain.iter().take(played).flat_map(|key| self.casts_beside(key)).map(|(at, one)| {
            let later = if to + at == 0 { String::new() } else { format!(".later({})", to + at) };
            format!("play(M{}, {one:?}){later}.apart()", self.of.id)
        });
        chain.iter().enumerate().take(played).map(play).chain(goes_over).chain(beside).chain(cast).collect()
    }
    fn is_counted(&self, of: &Pressed) -> bool {
        let first = self.chain(of.press, of.way.air == Some(true)).0.first().copied().unwrap_or("");
        of.begun.is_some() && !self.play(first)["starts"].is_null()
    }
    fn gains(&self, press: Press, air: bool) -> Vec<String> {
        self.chain(press, air).0.iter().flat_map(|key| self.between_hits(key)).collect()
    }
    fn press(&self, handle: &str, of: &Pressed, also: &[&str], same: Option<&i64>) -> Made {
        let air = of.way.air == Some(true);
        let mut unsaid = of.unsaid.clone();
        let (skill, _) = of.press;
        let (chain, is_whole) = self.chain(of.press, air);
        if !is_whole {
            unsaid.push("which of its montages it plays".into());
        }
        unsaid.extend(self.is_another(skill).into_iter().chain(self.asked_by_hits(skill)));
        let by = Some(of.press.1).filter(|_| self.is_through(of.press));
        let own_cast = &self.play(self.skills[&skill][0])["cast"];
        let first = self.play(by.unwrap_or(self.skills[&skill][0]));
        let mut code = self.conditions(of, self.lowest(skill));
        let charge = self.charges.get(&skill).and_then(|charge| {
            let key = *self.skills[charge].first()?;
            Some((key, self.lets_out(self.play(key), skill)?))
        });
        // Its frames are its own, not those of the press that begins it.
        let is_counted = self.is_counted(of);
        if is_counted && chain.len() > 1 {
            unsaid.push("from which frame its montages count".into());
        }
        // What it goes over to is the same cast still.
        let goes_on = self.gone_over.borrow().contains_key(&of.press);
        let own = if is_counted {
            ".begun()"
        } else if goes_on || by.is_some() {
            ".later(0)"
        } else {
            ""
        };
        let plays: Vec<String> = match charge.filter(|_| of.begun.is_none()) {
            Some((charge, to)) => {
                let held = format!("play(M{}, {charge:?}).during(0, {to})", self.of.id);
                [held].into_iter().chain(self.played(of.press, air, to)).collect()
            }
            None => self.played(of.press, air, 0).into_iter().map(|play| play + own).collect(),
        };
        let by_play = by.map(|key| format!("play(M{}, {key:?})", self.of.id));
        let plays: Vec<String> = by_play.into_iter().chain(plays).collect();
        code.insert_str(0, &format!("plays: &[{}], ", plays.join(", ")));
        let gains = self.gains(of.press, air);
        if !gains.is_empty() {
            code += &format!("bullets: &[{}], ", gains.join(", "));
        }
        if first["input"] != of.input {
            code += &format!("input: Input::{}, ", of.input);
        }
        if !also.is_empty() {
            let also: Vec<String> = also.iter().map(|input| format!("Input::{input}")).collect();
            code += &format!("also: &[{}], ", also.join(", "));
        }
        let own = |key: &str| self.of.names[key]["talent"].as_str();
        let usual = match first["cast"].as_str() {
            Some("Basic" | "Heavy" | "DodgeCounter") => Some("Normal"),
            cast => cast,
        };
        let talent = chain.last().and_then(|key| own(key)).or(own(&skill.to_string()));
        if goes_on {
            code += "cast: Cast::None, ";
        }
        let shells = chain.iter().flat_map(|key| self.play(key)["casts"].as_array().into_iter().flatten());
        if let Some(cast) = shells.filter_map(|of| of[2].as_str()).find(|cast| first["cast"] != *cast) {
            code += &format!("subcast: Cast::{cast}, ");
        }
        if let Some(cast) = own_cast.as_str().filter(|_| by.is_some() && first["cast"] != *own_cast) {
            code += &format!("subcast: Cast::{cast}, ");
        }
        if let Some(talent) = talent.or(usual.filter(|_| goes_on)).filter(|_| goes_on || talent != usual) {
            code += &format!("node: Node::{talent}, ");
        }
        if let Some(charges) = first["charges"].as_i64() {
            code += &format!("charges: {charges}, ");
        }
        if let Some(group) = first["cooldownGroup"].as_i64()
            && let Some((_, by)) = self.shared().into_iter().find(|(of, _)| *of == group)
        {
            code += &format!("shared_cooldown: Some(&COOLDOWN_{group}), ");
            if self.play(self.first_key(by))["cooldownSeconds"] != first["cooldownSeconds"] {
                code += &format!("cooldown: Some(crate::cooldowns::K{}.cooldown({skill}).time), ", self.of.id);
            }
        }
        // Another montage of the same skill keeps what the kit adds to its press, unless the kit adds to it by itself.
        let gains_alike = |of: Press| self.gains(of, air) == gains;
        let is_built_on = self.is_built(handle) && self.kit.taken_whole(handle).next().is_none();
        let is_itself = |name: &String| name == handle || self.built.get(handle).is_some_and(|all| all.contains(name));
        let is_montage = same == Some(&skill) && !goes_on && by.is_none() && !is_built_on && gains_alike((skill, ""));
        let of_same = same.and_then(|same| self.items_plain(*same).into_iter().find(|name| !is_itself(name)));
        let root = of_same.clone().filter(|_| is_montage);
        if let Some(root) = &root {
            let conditions = self.conditions(of, self.lowest(skill));
            let plays = plays.join(", ");
            code = format!("{conditions}plays: &[{plays}], ..form_on(&super::{root}, Input::{})", of.input);
        } else {
            if first["cast"].is_null() {
                unsaid.push("its cast".into());
            }
            if let Some(name) = of_same {
                code += &format!("form_of: Some(&super::{name}), ");
            }
            code += &match &self.kit.base {
                Some(base) => format!("..super::{base}"),
                None => "..ACTION".into(),
            };
        }
        let keys = chain.iter().map(|key| key.to_string()).collect();
        Made {
            handle: handle.into(),
            skill,
            code,
            is_montage: root.is_some(),
            root,
            is_rooted: true,
            unsaid,
            keys,
            ways: vec![],
        }
    }
    // The gains and losses of a play that come with no hit. One bullet takes the next of its bar, so they are all named.
    fn between_hits(&self, key: &str) -> Vec<String> {
        let play = self.play(key);
        let is_hit = |frame: &Value| play["hits"].as_array().into_iter().flatten().any(|hit| hit["hitFrame"] == *frame);
        let bars = pairs(&play["effects"]).filter_map(|(gauge, rows)| Some((kind(gauge)?, rows.as_array()?)));
        let is_counted = |bar: &str| bar != "Heal" && self.kit.bar(bar) != "None";
        let bars = bars.map(|(bar, rows)| (bar, less_ticks(play, rows, self.ticked_from(play, bar))));
        let bars = bars.filter(|(bar, rows)| is_counted(bar) && !rows.iter().all(|row| is_hit(&row[0])));
        bars.flat_map(|(bar, rows)| vec![format!("Bullet {{ at: At::Effect(Kind::{bar}), ..BULLET }}"); rows.len()])
            .collect()
    }
    // From when a state that the play gives changes the bar by itself, where the kit has that state tick.
    fn ticked_from(&self, play: &Value, bar: &str) -> Option<i64> {
        let ids = |of: &Value| -> Vec<i64> {
            let all = of.as_array().into_iter().flatten();
            all.filter_map(|row| row.as_i64().or_else(|| row[0].as_i64())).collect()
        };
        let changes = |row: &Value| {
            let gains = row["gains"].as_array().into_iter().flatten();
            gains.filter_map(|of| kind(of[0].as_str()?)).any(|of| of == bar)
        };
        let is_ticking = |id: i64| {
            let row = &self.of.buffs[id.to_string()];
            let left = ["gives", "runsOut", "cutShort"].into_iter().flat_map(|then| ids(&row[then]));
            let mut with_left = left.map(|id| &self.of.buffs[id.to_string()]).chain([row]);
            let effect = self.effect(&[format!("buff({id})")]);
            effect.is_some_and(|name| self.kit.writes(&name, "tick")) && with_left.any(changes)
        };
        let at_start = ids(&play["gives"]["start"]).into_iter().map(|id| (0, id));
        let later = play["gives"]["at"].as_array().into_iter().flatten();
        let given = at_start.chain(later.filter_map(|of| Some((of[0].as_i64()?, of[1].as_i64()?))));
        let with_those_it_gives = given.flat_map(|(at, id)| {
            let gives = ids(&self.of.buffs[id.to_string()]["gives"]);
            gives.into_iter().chain([id]).map(move |id| (at, id))
        });
        with_those_it_gives.filter(|(_, id)| is_ticking(*id)).map(|(at, _)| at).min()
    }
    // The bar that picks a play and that its own hits change.
    fn by_its_hits(&self, key: &str) -> Option<&[Value]> {
        let play = self.play(key);
        let is_changed = |bar: &str| play["hits"].as_array().into_iter().flatten().any(|hit| !hit[bar].is_null());
        let asked = play["when"].as_array()?.iter().filter_map(|of| Some(of.as_array()?.as_slice()));
        asked.into_iter().find(|of| of[0].as_str().is_some_and(|bar| kind(bar).is_some() && is_changed(bar)))
    }
    // The game asks such a bar as each of those hits is let go, not once at the cast: what the hits of a play are by then, and when.
    fn other_hits(&self, key: &str) -> Option<(&'a str, String)> {
        let skill = key.split(' ').next()?.parse().ok()?;
        let of = self.play(key);
        let alike = |other: &Value| {
            let rest = |of: &Value| -> Vec<String> {
                let own = pairs(of).filter(|(field, _)| !["hits", "when"].contains(&field.as_str()));
                own.map(|(field, value)| format!("{field} {value}")).collect()
            };
            let frames = |of: &Value| -> Vec<(Value, Value)> {
                let hits = of["hits"].as_array().into_iter().flatten();
                hits.map(|hit| (hit["hitFrame"].clone(), hit["commitFrame"].clone())).collect()
            };
            of["when"].is_null() && frames(of) == frames(other) && rest(of) == rest(other)
        };
        let stands = |other: &&str| montage(other) == montage(key) && is_midair(other) == is_midair(key);
        let others = self.skills.get(&skill)?.iter().copied().filter(stands);
        others.filter(|other| alike(self.play(other))).find_map(|other| {
            let asked = self.by_its_hits(other).filter(|_| self.play(other)["when"].as_array().unwrap().len() == 1)?;
            let Asks(asked) = self.bar(asked[0].as_str()?, &asked[1..]) else { return None };
            Some((other, asked.need()?))
        })
    }
    // Whether a play is only what the hits of another one are, so that no press of its own begins with it.
    fn is_picked(&self, skill: i64, key: &str) -> bool {
        let all = self.skills.get(&skill).into_iter().flatten();
        self.by_its_hits(key).is_some() && all.filter_map(|of| self.other_hits(of)).any(|(other, _)| other == key)
    }
    fn asked_by_hits(&self, skill: i64) -> Option<String> {
        let all = self.skills[&skill].iter().filter(|key| !self.is_picked(skill, key));
        let asked = all.filter_map(|key| self.by_its_hits(key)).next()?;
        Some(format!("{} as each hit asks it", asked[0].as_str()?))
    }
    fn is_another(&self, skill: i64) -> Option<String> {
        let why = match self.unnamed.contains_key(&skill) {
            true => "its name",
            false if self.items(skill).is_empty() => "its handle, which the kit has for another press",
            false => return None,
        };
        Some(why.into())
    }
    fn first_key(&self, skill: i64) -> &'a str {
        self.through.get(&skill).copied().unwrap_or_else(|| self.skills[&skill][0])
    }
    fn form(&self, root: &str, handle: String, of: &Pressed, first: &Pressed) -> Made {
        let (skill, _) = of.press;
        let keys = self.chain(of.press, of.way.air == Some(true)).0.iter().map(|key| key.to_string()).collect();
        let own = self.items_plain(skill).into_iter().next().filter(|_| self.handle(skill) == Some(root));
        let root = own.unwrap_or(root.into());
        let conditions = self.conditions(of, -1);
        let chain = |of: &Pressed| self.chain(of.press, of.way.air == Some(true)).0;
        let plays = if chain(of) == chain(first) || self.kit.writes(&root, "plays") {
            String::new()
        } else {
            let own = if self.is_counted(of) { ".begun()" } else { "" };
            let plays = self.played(of.press, of.way.air == Some(true), 0).into_iter().map(|play| play + own);
            format!("plays: &[{}], ", plays.collect::<Vec<_>>().join(", "))
        };
        let code = format!("{conditions}{plays}..form_on(&super::{root}, Input::{})", of.input);
        let mut unsaid = of.unsaid.clone();
        unsaid.extend(self.is_another(skill).into_iter().chain(self.asked_by_hits(skill)));
        Made { handle, skill, code, root: Some(root), is_montage: false, is_rooted: true, unsaid, keys, ways: vec![] }
    }
    // The cooldowns several of its presses spend together, each with a skill that has it.
    pub fn shared(&self) -> Vec<(i64, i64)> {
        let mut groups: Vec<(i64, BTreeSet<i64>)> = Vec::new();
        for (skill, is_through) in
            self.skills.keys().map(|of| (of, false)).chain(self.through.keys().map(|of| (of, true)))
        {
            let play = self.play(self.first_key(*skill));
            let has_time = play["cooldownSeconds"].as_f64().is_some_and(|time| time > 0.0);
            let Some(group) =
                play["cooldownGroup"].as_i64().filter(|_| has_time && (is_through || !self.items(*skill).is_empty()))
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
    // The kit's items that play one of its montages. The press a way is one of plays them too, and is not the way.
    fn played_by<'b>(&'b self, made: &'b Made) -> impl Iterator<Item = &'b String> {
        let keys: Vec<&str> = made.keys.iter().map(String::as_str).collect();
        let own: Vec<&String> = self.own_of(made.skill, &keys).collect();
        own.into_iter().filter(|name| made.is_montage || made.root.as_ref() != Some(name))
    }
    // The kit's own items that write what is whole here: its plays where it builds nothing on it, or all of it as it is.
    pub fn by_hand(&self, made: &Made) -> Vec<String> {
        if !made.unsaid.is_empty() {
            return vec![];
        }
        let own = self.played_by(made).filter(|_| !self.is_built(&made.handle)).cloned();
        own.chain(self.kit.taken_whole(&made.handle).map(String::from)).collect()
    }
    // Whether the kit has the press by another item, or an item of its own by this name.
    pub fn is_the_kits(&self, made: &Made) -> bool {
        self.played_by(made).next().is_some() || self.kit.has(&made.handle)
    }
}

// The changes of a bar by a play itself: a loss that goes on behind the skill's end is a tick of a state it gives, as is all
// that comes once a state ticks.
fn less_ticks<'a>(play: &Value, rows: &'a [Value], ticked_from: Option<i64>) -> &'a [Value] {
    let end = play["endSkill"].as_i64();
    let is_after = |row: &Value| row[1].as_f64() < Some(0.0) && end.is_some_and(|end| row[0].as_i64() > Some(end));
    let is_ticked = |row: &Value| ticked_from.is_some_and(|from| row[0].as_i64() > Some(from));
    let is_tick = |row: &Value| is_ticked(row) || rows.iter().any(|of| is_after(of) && of[1] == row[1]);
    &rows[..rows.iter().rposition(|row| !is_tick(row)).map_or(0, |last| last + 1)]
}
// When a press comes that another begins by itself.
#[derive(Clone, Copy, PartialEq)]
enum Comes {
    AtEnd,
    // As its montage starts to blend out.
    Fading(i64),
    At(i64),
    LetGo(i64),
}
impl Comes {
    fn later(self, from: i64) -> Comes {
        match self {
            Comes::AtEnd | Comes::Fading(_) => self,
            Comes::At(at) => Comes::At(at.max(from)),
            Comes::LetGo(at) => Comes::LetGo(at.max(from)),
        }
    }
    fn is_before(self, until: i64) -> bool {
        match self {
            Comes::AtEnd | Comes::Fading(_) => false,
            Comes::At(at) | Comes::LetGo(at) => at < until,
        }
    }
    // As it is written, with its place against the others: the player's comes before the end does, what needs no player before that.
    fn said(self) -> (i32, String) {
        match self {
            Comes::AtEnd => (0, "AtEnd".into()),
            Comes::Fading(at) => (0, format!("At({at})")),
            Comes::LetGo(at) => (10, format!("LetGo({at})")),
            Comes::At(at) => (20, format!("At({at})")),
        }
    }
}
// Whether a button is down then: it is let go by the time a rotation goes on.
fn is_down(of: &Value) -> bool {
    of[0] == "down" || of[0] == "not" && of[1] == "down"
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
// The skills every branch of which asks for the same exact count of a tag, or for none. An arrival asks nothing and comes behind no
// chain.
fn found_at(of: &Data) -> HashMap<(i64, i64), i64> {
    let mut counts: HashMap<i64, Vec<BTreeMap<i64, i64>>> = HashMap::new();
    let lists = pairs(of.inputs).filter(|(name, _)| *name != "tags").flat_map(|(_, events)| pairs(events));
    let lists = lists.filter(|(event, _)| *event != ARRIVAL.1[0]);
    for way in lists.filter_map(|(_, ways)| ways.as_array()).flatten() {
        let Some(skill) = way["skill"].as_i64() else { continue };
        let asked = way["when"].as_array().into_iter().flatten().filter_map(|of| match (of[0].as_str()?, &of[1]) {
            ("count", tag) if of[2] == "==" => Some((tag.as_i64()?, of[3].as_f64()? as i64)),
            ("not", word) if word == "tag" => Some((of[2].as_i64()?, 0)),
            _ => None,
        });
        counts.entry(skill).or_default().push(asked.collect());
    }
    let common = counts.into_iter().flat_map(|(skill, ways)| {
        let is_in_all = |(tag, n): &(i64, i64)| ways.iter().all(|way| way.get(tag) == Some(n));
        let first: Vec<(i64, i64)> = ways[0].iter().map(|(tag, n)| (*tag, *n)).filter(is_in_all).collect();
        first.into_iter().map(move |(tag, n)| ((tag, skill), n))
    });
    common.collect()
}
// Whether a row works for as long as these are there, and then whether in mid-air alone.
fn works_in(row: &Value, held: &HashSet<i64>) -> Option<bool> {
    let is_held = |one: &Value| {
        one["buffs"].as_array().is_some_and(|all| all.iter().filter_map(Value::as_i64).any(|of| held.contains(&of)))
    };
    let (mut stands, mut midair) = (false, false);
    for (kind, asked) in row["works"].as_array()?.iter().flat_map(pairs) {
        for one in asked.as_array()? {
            match kind.as_str() {
                "all" if is_held(one) => stands = true,
                "all" if one["tag"] == "行为状态.位置状态.空中" => midair = true,
                "all" if one == "onField" => (),
                // Nothing of hers puts it on.
                "none" if pairs(one).all(|(field, _)| field == "tag") => (),
                _ => return None,
            }
        }
    }
    stands.then_some(midair)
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
// The input a running ability waits for to begin another skill.
fn pressed_for(hand: &Value) -> Option<&'static str> {
    let mut on = hand["on"].as_array()?.iter();
    let button = on.find(|of| of[0] == "button")?[1].as_str()?;
    BUTTONS.iter().find(|(_, events)| events.contains(&button)).map(|(input, _)| *input)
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
fn both(a: &All, b: &All) -> Option<All> {
    met(a.clone(), b.iter().cloned().map(Asks))
}
fn turned(of: &Asked) -> Asked {
    Asked { stands: !of.stands, ..of.clone() }
}
// Whether so much or so little of a bar or an effect settles another amount of it.
fn implies(by: &Asked, asked: &Asked) -> bool {
    match (&by.what, &asked.what) {
        (What::Least(bar, n), What::Least(of, m)) | (What::Held(bar, n), What::Held(of, m)) => {
            bar == of && by.stands == asked.stands && if by.stands { n >= m } else { n <= m }
        }
        _ => by == asked,
    }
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
        out.retain(|(gives, _)| gives.is_press());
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
                if asked.stands || !of[nth].gives.is_press() {
                    continue;
                }
                let below: Vec<usize> = (nth + 1..of.len()).filter(|below| of[*below].gives.is_press()).collect();
                let skill = |at: usize| if let Gives::Press((skill, _)) = of[at].gives { Some(skill) } else { None };
                let of_its_skill = |at: usize| below.iter().copied().filter(|of| skill(*of) == skill(at)).collect();
                let alone = below.iter().map(|&at| vec![at]);
                let lifted: Vec<Vec<usize>> = alone.chain(below.iter().map(|&at| of_its_skill(at))).collect();
                // The same given on something else in its place, as "not" of two things at once is.
                let twin = (nth + 1..of.len()).find_map(|at| {
                    let mut own = of[at].asks.difference(&less[nth].asks);
                    let is_twin = of[at].gives == of[nth].gives && less[nth].asks.is_subset(&of[at].asks);
                    own.next().cloned().filter(|_| is_twin && own.next().is_none()).map(|own| (at, own))
                });
                let alone = lifted.iter().map(|those| (those, None));
                let with_twin = lifted.iter().filter_map(|those| Some((those, Some(twin.as_ref()?))));
                for (those, twin) in alone.chain(with_twin) {
                    let mut above: Vec<Entry> = those.iter().map(|&at| of[at].clone()).collect();
                    above.iter_mut().for_each(|of| {
                        of.asks.insert(turned(&asked));
                        of.asks.extend(twin.map(|(_, own)| turned(own)));
                    });
                    let rest = |from: usize, to: usize| {
                        let is_twin = |at: usize| twin.is_some_and(|(twin, _)| *twin == at);
                        let left = (from..to).filter(|at| !those.contains(at) && !is_twin(*at));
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
        return told(unbarred(of));
    }
}
// Without the entries that are never first.
fn told(mut of: Vec<Entry>) -> Vec<Entry> {
    let Some(mixes) = Mixes::of(&of) else { return of };
    let whole = mixes.first(&of);
    for nth in (0..of.len()).rev() {
        let less = [&of[..nth], &of[nth + 1..]].concat();
        if mixes.first(&less) == whole {
            of = less;
        }
    }
    of
}
// Without the entries that give nothing: what stands below one is kept from where it is met.
fn unbarred(of: Vec<Entry>) -> Vec<Entry> {
    let mut out: Vec<Entry> = Vec::new();
    let mut barred: Vec<All> = Vec::new();
    for entry in of {
        if !entry.gives.is_press() {
            barred.push(entry.asks);
            continue;
        }
        let mut kept = vec![entry];
        for bar in &barred {
            kept = kept.into_iter().flat_map(|entry| beside(bar, entry)).collect();
        }
        for entry in &mut kept {
            let all = entry.asks.clone();
            entry.asks.retain(|asked| !all.iter().any(|by| by != asked && implies(by, asked)));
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
// Ways that differ only in what they come after are one, and so are two of one play that differ in where she stands.
fn joined(ways: Vec<Way<'_>>, is_one_play: bool) -> Vec<Way<'_>> {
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
    if !is_one_play {
        return out;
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
    mut ways: Vec<(Press<'a>, Way<'a>)>,
    moments: &[At<'a>],
    lowest: impl Fn(&Press) -> i32,
) -> (Vec<(Press<'a>, Way<'a>)>, Vec<i32>, HashSet<usize>) {
    loop {
        let asked: Vec<Vec<(usize, &All)>> = moments.iter().map(|at| order(&ways, at)).collect();
        let orders: Vec<Vec<usize>> = asked.iter().map(|of| of.iter().map(|(way, _)| *way).collect()).collect();
        let mut above: HashSet<(usize, usize)> = HashSet::new();
        for ((at, order), asked) in moments.iter().zip(&orders).zip(&asked) {
            let is_plain = |(of, _): &(&At, _)| of.after.is_none() && of.air == at.air && of.held == at.held;
            let plain = moments.iter().zip(&orders).find(is_plain).unwrap().1;
            // Where nothing comes on before the end, what is not given there comes behind it.
            let is_barred = |way: usize| ways[way].1.asks.iter().any(|of| !of.stands && at.holds.contains(&of.what));
            let below = plain.iter().filter(|way| at.opens && !order.contains(way) && !is_barred(**way));
            for (nth, &upper) in order.iter().enumerate() {
                // What another already stands above whenever it is met needs no more above it.
                let is_kept =
                    |way: &&usize| order[..nth].iter().any(|over| ways[*over].1.asks.is_subset(&ways[**way].1.asks));
                let lower = order[nth + 1..].iter().chain(below.clone().filter(|way| !is_kept(way)));
                let asks_there = |way: usize| asked.iter().find(|of| of.0 == way).map_or(&ways[way].1.asks, |of| of.1);
                let lower = lower.filter(|&&lower| !excludes(asks_there(upper), asks_there(lower)));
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
            let mut each: BTreeMap<After, BTreeSet<usize>> = BTreeMap::new();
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
            let mut by: Vec<(BTreeSet<usize>, BTreeSet<After>)> = Vec::new();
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
        let mut levels: Vec<i32> = ways.iter().map(|(press, _)| lowest(press)).collect();
        for _ in 0..ways.len() {
            for &(upper, lower) in &above {
                levels[upper] = levels[upper].max(levels[lower] + 1);
            }
        }
        return (ways, levels, circles);
    }
}
// The ways an input gives there, first to last, each with what it asks there.
fn order<'a>(ways: &[(Press, Way)], at: &'a At) -> Vec<(usize, &'a All)> {
    let mut out: Vec<(usize, &All)> = Vec::new();
    for entry in &at.entries {
        let of = |is: &dyn Fn(&Way) -> bool| {
            ways.iter().position(|(press, way)| Gives::Press(*press) == entry.gives && is(way))
        };
        let own = of(&|way| way.is_at(at.after, at.air, at.held) && way.asks == entry.asks);
        let or = |after: Option<After>| of(&|way| way.is_at(after, at.air, at.held) && way.asks.is_subset(&entry.asks));
        let way = own.or_else(|| or(at.after)).or_else(|| or(None));
        out.extend(way.filter(|way| !out.iter().any(|of| of.0 == *way)).map(|way| (way, &entry.asks)));
    }
    out
}
