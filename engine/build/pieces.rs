use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write;

use serde_json::{Value, json};

use super::kit::{Join, Kit};
use super::pairs;
use super::sides::{self, Fired, Side};
use takes::{is_handed_on, written};

#[path = "lays.rs"]
mod lays;
#[path = "takes.rs"]
mod takes;
#[path = "terms.rs"]
mod terms;

// What the data has of a resonator's sequences and inherents, by the files of `data/`.
#[derive(Clone, Copy)]
pub struct Data<'a> {
    pub id: &'a str,
    // The resonator's as its kit calls it.
    pub name: &'a str,
    pub nodes: &'a Value,
    pub buffs: &'a Value,
    pub passives: &'a Value,
    pub plays: &'a Value,
    pub bullets: &'a Value,
    pub tags: &'a Value,
    pub inputs: &'a Value,
    // What each Forte gauge holds.
    pub caps: &'a Value,
}
// A press that is there, by a skill it is, with the plays that are its own or shot beside it.
#[derive(Clone, Default)]
pub struct There {
    pub skill: i64,
    pub name: String,
    pub plays: Vec<String>,
    // The frame of the press that a play comes at where it counts from its own first.
    pub comes: HashMap<String, i64>,
}
// An effect of the data, as an item of `pieces`.
pub struct Piece {
    pub name: String,
    pub code: String,
    // What its rows say that has no word here: such a piece is the kit's to finish.
    pub unsaid: Vec<String>,
    // Whole, and nothing that a fight counts.
    pub is_idle: bool,
    // What of its rows is in none of it, and why.
    pub left: Vec<String>,
}

// What an Outro casts and shoots, by the plays of it.
pub struct Outro {
    pub handle: String,
    name: String,
    montage: Option<String>,
    // Each bullet's play, and the press that is its hits.
    hits: Vec<(String, String)>,
    pub unsaid: Vec<String>,
}
// A press as an item of `presses`.
pub struct Press {
    pub handle: String,
    pub code: String,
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
const IN_FIGHT: i64 = 1996802261;
const ALWAYS: [&str; 1] = ["行为状态.逻辑状态.进入战斗"];
// What an Intro has as it takes over from the Outro before it.
const TAKES_OVER: &str = "功能.功能制作.QTE.连携技能触发效果";
const NEVER: [&str; 3] = ["行为状态.逻辑状态.濒死", "行为状态.位置状态.水中", "功能.逻辑状态标识.无敌"];
// Words in the tags that only another mode of the game gives: its roguelikes, its tower, one boss fight and the trials.
const OTHER_MODES: [&str; 4] = [".肉鸽", "RoleTower.", "Boss战.", "副本.试用角色"];

// What nothing here is ever short of: what she takes and withstands.
const HERS_TO_TAKE: [&str; 2] = ["ToughReduce", "DamageReduce"];
// What no fight has: one enemy that never dies, and nobody it hits.
const UNHEARD_OF: [&str; 5] = ["kill", "another dies", "dies", "struck", "damaged"];
// What saves her from a fatal blow, and what holds one of her values where it is.
const SAVES: &str = "39:server-only";
const LOCKS: [&str; 3] = ["14:LockValue", "15:LockUpperBound", "16:LockLowerBound"];
const LIFE: &str = "3";
// The most stacks a row names where it means any number.
const ANY_MANY: i64 = 99;
// The rows every resonator's kit has alike, by their names in the engine: a status of the enemy's.
const STATUSES: [(i64, &str); 11] = [
    (10011000, "CHAFE"),
    (10021000, "BURST"),
    (10031000, "FLARE"),
    (10041000, "EROSION"),
    (10051000, "FRAZZLE"),
    (10061000, "HAVOC_BANE"),
    (3159, "RUPTURE_SHIFTING"),
    (3160, "STRAIN_SHIFTING"),
    (3180, "HACK_SHIFTING"),
    (3169, "RUPTURE_INTERFERED"),
    (3170, "STRAIN_INTERFERED"),
];
// Where a row says what it gives.
const GIVING: [&str; 6] = ["gives", "runsOut", "cutShort", "overflows", "byStack", "summon"];

// The lists of changes of an effect.
const SIDES: [&str; 11] = [
    "at_start",
    "at_cast",
    "grants",
    "at_hit",
    "after_hit",
    "at_end",
    "at_full",
    "at_lapse",
    "at_loss",
    "at_every_cast",
    "at_every_hit",
];
// What a row gives as something befalls it, and the list of changes of that.
const BEFALLS: [(&str, &str); 3] = [("overflows", "at_full"), ("runsOut", "at_lapse"), ("cutShort", "at_loss")];
// Behind a change's `when`, till all it asks is known.
const NEVER_SO: &str = "Trigger::Never";
const WHEN_ENDS: &str = "\u{1}";
// Behind what the data has and a piece neither says nor tells: `tests/rows.rs` lets none pass.
const DROPPED: &str = "is dropped without a word";
// What only a row that somebody holds has.
const STAYS: [&str; 20] = [
    "stats",
    "seconds",
    "once",
    "converts",
    "stacksOf",
    "levels",
    "amps",
    "sets",
    "raises",
    "period",
    "passives",
    "stacks",
    "runsOut",
    "ends",
    "recharges",
    "effect",
    "staminaRate",
    "strain",
    "strainMore",
    "on",
];
// What a row does as it answers, and what it is while it is held.
const ANSWERS: [&str; 10] =
    ["on", "when", "gives", "cooldown", "cooldownPerTarget", "takes", "gains", "plays", "does", "to"];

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
// What gives a row by a count that is worked out as it is given.
pub fn by_formula(gives: &Value, id: i64) -> Option<&str> {
    gives.as_array().into_iter().flatten().filter(|one| one[0] == id).find_map(|one| one[1].as_str())
}
// The numbers behind the word of one thing asked.
fn ids_in(asked: &Value) -> impl Iterator<Item = i64> {
    asked.as_array().into_iter().flatten().skip(1).filter_map(Value::as_i64)
}
// The skills a condition names, however deep.
fn skills_in(when: &Value) -> Vec<i64> {
    let of = |asked: &Value| match asked[0].as_str() {
        Some("skill") => ids_in(asked).collect(),
        _ => skills_in(asked),
    };
    when.as_array().into_iter().flatten().filter(|asked| asked.is_array()).flat_map(of).collect()
}
// The numbers some words have.
fn numbers<'w>(words: impl IntoIterator<Item = &'w String>) -> impl Iterator<Item = i64> {
    words.into_iter().flat_map(|why| why.split(|c: char| !c.is_ascii_digit())).filter_map(|of| of.parse().ok())
}
fn all_of(mut parts: Vec<String>) -> String {
    if parts.iter().any(|part| part == NEVER_SO) {
        return NEVER_SO.into();
    }
    parts.retain(|part| part != "Trigger::Always");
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
fn worn(nodes: &Value, part: &str, buffs: &Value) -> Vec<i64> {
    let all = family(nodes, part, buffs);
    let gives = |of: i64, id: i64| of != id && mentions(&buffs[of.to_string()]["gives"], &[id]);
    let is_over = |id: i64| !buffs[id.to_string()]["seconds"].is_null() && all.iter().any(|of| gives(*of, id));
    all.iter().copied().filter(|id| !is_over(*id)).collect()
}

// The rows of a node: those the tables name, of those its text or a note alone does the ones she has for good that pay what none
// of the named does, and what comes with them.
fn family(nodes: &Value, part: &str, buffs: &Value) -> Vec<i64> {
    let of = |rows: &Value| ids(rows).into_iter().map(|(id, _)| id).collect::<Vec<_>>();
    let with_theirs = |mut all: Vec<i64>| {
        let mut at = 0;
        while at < all.len() {
            let row = &buffs[all[at].to_string()];
            let along = ["also", "with"].iter().flat_map(|field| of(&row[*field]));
            all.extend(along.filter(|id| !all.contains(id)).collect::<Vec<_>>());
            at += 1;
        }
        all
    };
    let (born, named) = (of(&nodes["born"]["rows"]), with_theirs(of(&nodes[part]["rows"])));
    let is_for_good = |id: &i64| {
        let row = &buffs[id.to_string()];
        let is_passing = ["seconds", "ends"].iter().any(|field| !row[*field].is_null());
        born.contains(id) || !is_passing && pairs(row).any(|(field, _)| STAYS.contains(&field.as_str()))
    };
    let known = [&nodes[part]["byText"], &nodes[part]["noted"]].into_iter().flat_map(of);
    let pays = |id: &i64| buffs[id.to_string()]["stats"].as_array().map_or(&[][..], Vec::as_slice);
    let is_paid =
        |id: &i64| !pays(id).is_empty() && pays(id).iter().all(|stat| named.iter().any(|of| pays(of).contains(stat)));
    let known =
        known.filter(|id| !named.contains(id) && is_for_good(id) && !is_paid(id) && !asks_for(buffs, *id, &named, 3));
    with_theirs(named.iter().copied().chain(known).collect())
}

// The rows a kit's piece stands for by its node alone, by the piece's name: for the presses that ask one of them.
pub fn rows(nodes: &Value, buffs: &Value) -> Vec<(String, Vec<String>)> {
    let rows = |part: &str| worn(nodes, part, buffs).iter().map(|id| format!("buff({id})")).collect();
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
        let family = family(of.nodes, part, of.buffs);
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

impl Outro {
    pub fn there(&self) -> impl Iterator<Item = There> {
        let skill = |key: &String| key.split(' ').next().unwrap().parse().unwrap_or(0);
        let cast = self.montage.iter().map(move |key| (skill(key), &self.handle, key));
        let hits = self.hits.iter().map(|(key, name)| (0, name, key));
        cast.chain(hits).map(|(skill, name, key)| There {
            skill,
            name: name.clone(),
            plays: vec![key.clone()],
            ..There::default()
        })
    }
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
    // Those of them that are a piece's own, said whole.
    said: BTreeSet<i64>,
    // Given for a time, and nothing asks for them.
    unread: BTreeSet<i64>,
    // What is written of the rows (a row, or `<row> <deed>`), and what is left out with the reason: `dropped` wants each in one.
    written: BTreeSet<String>,
    left: BTreeMap<String, &'static str>,
    // The presses that play a montage of the node's own, with damage rows of its own: no rate of it is theirs too.
    rated: BTreeSet<&'a str>,
    // What a piece takes or asks for as its own, by name.
    awaited: BTreeMap<i64, String>,
    // A buff of a piece's, and another row that takes it.
    takers: Vec<(i64, i64)>,
    // The bullets of the Outro, by the presses that are their hits.
    shots: Vec<(String, String)>,
    sides: Vec<Side>,
    // By the press and the change, where the ability makes it among its gives.
    places: HashMap<(String, String), Place>,
}
// A frame, a play of the press and a place in what that gives.
type Place = (i64, usize, usize);
// By the table and the row of each, the rows it is held by and those it gives.
type Answers = BTreeMap<(&'static str, i64), (Vec<i64>, Vec<i64>)>;
#[derive(Default)]
struct Roots {
    played: BTreeSet<i64>,
    // Each with the rows it is held by.
    answers: Vec<(&'static str, i64, Vec<i64>)>,
}
// When a press gives a row.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
enum At {
    Cast,
    // On a frame of it, to what it hits or not.
    Later(i64, bool),
    // For as long as it plays.
    Along,
    End,
    // On a hit of a damage row's, to what it hits or not.
    Hit(i64, bool),
}
impl At {
    fn frame(frame: i64) -> At {
        if frame == 0 { At::Cast } else { At::Later(frame, false) }
    }
}
#[derive(Default)]
struct Giving {
    at: BTreeMap<At, BTreeSet<String>>,
    // The stacks a press gives at once, where more than one.
    times: BTreeMap<(At, String), i64>,
    // What is given only where that holds, how many by each press, and how it is told.
    asked: BTreeMap<(At, Vec<String>), BTreeMap<String, i64>>,
    asked_told: BTreeSet<String>,
    // Where a press has such a give among its others.
    places: BTreeMap<(At, Vec<String>, String), Place>,
    // What no word is for.
    later: BTreeSet<String>,
    // Bullets that nothing in the data launches: told, and the rest is given.
    loose: BTreeSet<String>,
    // The plays that pay for it themselves.
    paid: BTreeSet<String>,
    unplayed: BTreeSet<String>,
}
impl Giving {
    fn tell_asked(mut self) -> Giving {
        self.asked.clear();
        self.later.append(&mut self.asked_told);
        self
    }
}
// A press of the data's as the kit has it: its handle there, what it is a form of, and whether the kit
// writes anew what it gives.
pub struct Taken {
    pub handle: String,
    pub root: Option<String>,
    // The press whose other montage it is: it gives for itself, in place of what that one does.
    pub montage_of: Option<String>,
    pub is_replaced: bool,
}
impl Taken {
    // What is by hand on the press whose montage it is holds for it as well.
    pub fn any(&self, press: &str, is: impl Fn(&str) -> bool) -> bool {
        is(press) || self.montage_of.as_deref().is_some_and(is)
    }
}
// What a press of the data's gives by its own plays: the changes for its `at_cast`, its `at_end` and each of its hits.
#[derive(Clone, Default)]
pub struct Gifts {
    pub at_cast: Vec<String>,
    pub at_end: Vec<String>,
    pub at_hit: BTreeMap<usize, Vec<String>>,
    pub instead: Vec<String>,
    // Those that the kit's press gives itself.
    pub by_hand: Vec<String>,
}
impl Gifts {
    fn is_same(&self, other: &Gifts) -> bool {
        (&self.at_cast, &self.at_end, &self.at_hit, &self.instead)
            == (&other.at_cast, &other.at_end, &other.at_hit, &other.instead)
    }
}
// A state one press gives, by when: the change as it is written.
#[derive(Clone, PartialEq)]
struct Gift {
    press: String,
    at: At,
    code: String,
}
// Whose piece it is: its name in the data and here, and the rows it has.
struct Node<'n> {
    part: &'n str,
    name: &'n str,
    family: &'n [i64],
}
#[derive(Clone, Copy, PartialEq)]
enum Holder {
    Own,
    Team,
    Enemy,
    Actor,
    Next,
    // Whoever takes over, as their Intro's QTE lands.
    Qte,
}
impl Holder {
    fn word(self, is_teams: bool) -> &'static str {
        match self {
            Holder::Enemy => "enemy",
            Holder::Next => "next",
            Holder::Qte if is_teams => "qte_team",
            Holder::Qte => "qte",
            Holder::Actor if !is_teams => "actor",
            Holder::Own if !is_teams => "own",
            _ => "team",
        }
    }
}
const EACH: &str = ".each()";
// What is done at once where all of `asks` holds.
#[derive(Clone, Default)]
struct Act {
    asks: Vec<String>,
    takes: Vec<String>,
    keeps: bool,
    gives: Vec<String>,
    gains: Vec<String>,
    // The bars set, or moved by another's amount.
    moves: Vec<String>,
    plays: Vec<String>,
}
impl Act {
    fn is_empty(&self) -> bool {
        [&self.takes, &self.gives, &self.gains, &self.moves, &self.plays].iter().all(|of| of.is_empty())
    }
    // Whether it gives as many as it takes.
    fn is_turn(&self) -> bool {
        self.gives.iter().any(|gift| gift.ends_with(EACH))
    }
    // Whether the two can be one change: what is turned is counted from all that the change takes.
    fn goes_with(&self, other: &Act) -> bool {
        self.asks == other.asks
            && !(self.is_turn() && !other.takes.is_empty() || other.is_turn() && !self.takes.is_empty())
    }
    fn add(&mut self, other: Act) {
        self.takes.extend(other.takes);
        self.gives.extend(other.gives);
        self.gains.extend(other.gains);
        self.moves.extend(other.moves);
        self.plays.extend(other.plays);
    }
    fn code(&self, when: &[String]) -> String {
        let mut code = format!("Change {{ when: {}{WHEN_ENDS}", all_of([when, &self.asks].concat()));
        let fields = [
            ("takes", &self.takes),
            ("gives", &self.gives),
            ("gains", &self.gains),
            ("moves", &self.moves),
            ("plays", &self.plays),
        ];
        for (field, of) in fields.into_iter().filter(|(_, of)| !of.is_empty()) {
            write!(code, "{field}: &[{}], ", of.join(", ")).unwrap();
        }
        code.push_str(if self.keeps { "keeps: true, " } else { "" });
        code + "..CHANGE }"
    }
    fn asks_for(&self, gift: &str) -> bool {
        let named = gift.split_once("(&").and_then(|(_, of)| of.split_once(')')).map(|(of, _)| format!("(&{of})"));
        named.is_some_and(|of| self.asks.iter().any(|ask| ask.contains(&of)))
    }
}
// One piece as it is put together, or a buff one gives.
#[derive(Default)]
struct Parts {
    // Each with the row that has to be awake for it.
    changes: Vec<(&'static str, String, Option<i64>)>,
    // A row whose stats are all it pays, with what those ask.
    pays: Vec<(String, String, bool)>,
    rows: Vec<String>,

    unsaid: Vec<String>,
    converts: Vec<String>,
    // The rows that tick.
    ticks: Vec<i64>,
    // Its own name, where it is a buff one gives.
    is_given: bool,
    named: Option<String>,
}

impl<'a> Maker<'a> {
    pub fn new(of: Data<'a>, kit: &'a Kit, there: &'a [There], alone: bool) -> Maker<'a> {
        Maker {
            of,
            kit,
            there,
            alone,
            out: Vec::new(),
            seen: BTreeSet::new(),
            said: BTreeSet::new(),
            unread: BTreeSet::new(),
            written: BTreeSet::new(),
            left: BTreeMap::new(),
            rated: BTreeSet::new(),
            awaited: BTreeMap::new(),
            takers: Vec::new(),
            shots: Vec::new(),
            sides: sides::sides(of.id, of.plays, of.bullets),
            places: HashMap::new(),
        }
    }
    // The Outro that is made for a kit which has none of its own, or builds on it.
    pub fn its_outro(&self) -> Option<Outro> {
        let (of, kit) = (&self.of, self.kit);
        let node = &of.nodes["outro"];
        let name = node["name"].as_str()?.to_string();
        let word = |part: &str| part.chars().filter(|c| c.is_alphanumeric()).collect::<String>().to_uppercase();
        let words = name.split([' ', '-']).map(word).filter(|word| !word.is_empty());
        let handle = words.collect::<Vec<_>>().join("_");
        let is_built = kit.built_on().any(|(built, _)| built == handle);
        if !is_built && (kit.has(&handle) || kit.has_outro()) {
            return None;
        }
        let is_hit = |key: &str| of.plays[key]["hits"].as_array().is_some_and(|hits| !hits.is_empty());
        let mut rows: Vec<i64> =
            ids(&node["rows"]).into_iter().map(|(id, _)| id).filter(|id| !self.is_a_nodes(*id)).collect();
        let (mut at, mut hits) = (0, Vec::new());
        while at < rows.len() {
            let row = &of.buffs[rows[at].to_string()];
            for played in row["plays"].as_array().into_iter().flatten() {
                let key = play_key(played);
                if (is_hit(&key) || self.side(&key).is_some()) && hits.iter().all(|(of, _)| *of != key) {
                    let nth = if hits.is_empty() { String::new() } else { format!("_{}", hits.len() + 1) };
                    hits.push((key, format!("{handle}_HITS{nth}")));
                }
            }
            let given = ["runsOut", "gives"].iter().flat_map(|field| ids(&row[*field])).map(|(id, _)| id);
            rows.extend(given.filter(|id| !rows.contains(id) && !self.is_a_nodes(*id)).collect::<Vec<_>>());
            at += 1;
        }
        let is_cast = |play: &Value| play["castBy"].as_array().into_iter().flatten().any(|by| by["on"] == "outro");
        let casts = pairs(of.plays).filter(|(key, play)| is_cast(play) && is_hit(key));
        let (plain, forms): (Vec<_>, Vec<_>) = casts.partition(|(_, play)| play["when"].is_null());
        let mut unsaid: Vec<String> = forms.iter().map(|(key, _)| format!("its form {key}")).collect();
        unsaid.extend((plain.len() > 1).then(|| "which of its montages it plays".into()));
        let montage = plain.first().map(|(key, _)| key.to_string());
        Some(Outro { handle, name, montage, hits, unsaid })
    }
    pub fn made(
        mut self,
        outro: Option<Outro>,
        presses: &HashMap<String, Taken>,
    ) -> (Vec<Piece>, Vec<Press>, BTreeMap<String, Gifts>, Vec<String>) {
        for (part, name) in NODES {
            if self.of.nodes.get(part).is_some() {
                self.node(part, name);
            }
        }
        let left = outro.map(|outro| self.outro(outro)).unwrap_or_default();
        let (mut gifts, mut told) = if self.alone { Default::default() } else { self.gifts(presses) };
        self.fires(presses, &mut gifts, &mut told);
        for (press, Taken { handle, montage_of, .. }) in presses {
            let Some(of) = montage_of.as_ref().map(|of| presses.get(of).map_or(of, |of| &of.handle)) else { continue };
            let (own, its) =
                (gifts.get(handle).cloned().unwrap_or_default(), gifts.get(of).cloned().unwrap_or_default());
            if own.is_same(&its) {
                gifts.remove(handle);
            } else if own.is_same(&Gifts::default()) {
                told.push(format!("{press} gives nothing of what {of} does, which has no word here"));
            }
        }
        (self.out, left, gifts, told)
    }
    // What a bullet leads to by the clock, by its key.
    fn side(&self, key: &str) -> Option<&Side> {
        let handle = sides::handle(key.strip_prefix("bullet ")?.parse().ok()?);
        self.sides.iter().find(|side| side.handle == handle)
    }
    // The press of the Outro, with what it gives as the next Intro takes over and the hits it leaves behind.
    fn outro(&mut self, of: Outro) -> Vec<Press> {
        let Outro { handle, name, montage, hits, mut unsaid } = of;
        self.shots = hits;
        let node = Node { part: "outro", name: "OUTRO", family: &[] };
        let (mut handed, mut cast) = (Vec::new(), Vec::new());
        for (id, _) in ids(&self.of.nodes["outro"]["rows"]) {
            let row = &self.of.buffs[id.to_string()];
            if self.is_idle(id) {
                self.leave(id, "nothing goes by it");
                continue;
            }
            if self.is_a_nodes(id) {
                self.leave(id, "its node's to give");
                continue;
            }
            if !is_handed_over(row) {
                let gives = serde_json::json!({ "gives": [id] });
                self.act(id, &gives, Holder::Own, Holder::Own, &[], &node, 4, &mut cast, &mut unsaid);
                continue;
            }
            let Some(asks) = self.needs(id, Holder::Own, &node, &mut unsaid) else { continue };
            for (field, value) in pairs(row) {
                let is_known = matches!(field.as_str(), "ends" | "runsOut" | "needs" | "seconds" | "gives")
                    || field == "stats" && paid(row).is_empty()
                    || field == "cutShort" && row["runsOut"] == *value;
                if !is_known {
                    unsaid.push(format!("{id} `{field}`"));
                }
            }
            for (field, on, acts) in [("gives", Holder::Own, &mut cast), ("runsOut", Holder::Qte, &mut handed)] {
                // By what of the giver's would end each at once.
                let mut gifts: BTreeMap<Vec<String>, Vec<Value>> = BTreeMap::new();
                for gift in row[field].as_array().into_iter().flatten() {
                    let (given, _) = ids(&Value::Array(vec![gift.clone()]))[0];
                    if self.is_a_nodes(given) {
                        self.leave(given, "its node's to give");
                        continue;
                    }
                    if let Some(stays) = self.stays(given, &node, &mut unsaid) {
                        gifts.entry(stays).or_default().push(gift.clone());
                    }
                }
                for (stays, gives) in gifts {
                    let gives = serde_json::json!({ "gives": gives });
                    let asks = [&asks[..], &stays].concat();
                    self.act(id, &gives, on, Holder::Own, &asks, &node, 4, acts, &mut unsaid);
                }
            }
        }
        let (mut changes, mut later) = (Vec::new(), Vec::new());
        let given: Vec<String> =
            handed.iter().flat_map(|act: &Act| act.gives.iter().map(|gift| held_by(gift).into())).collect();
        for mut act in handed {
            // What is given again is renewed.
            act.takes.retain(|taken| !given.iter().any(|of| of == held_by(taken)));
            // No change takes from who comes in.
            act.takes.retain(|taken| {
                let is_said = !taken.starts_with("qte(");
                if !is_said {
                    unsaid.push(format!("who comes in loses {}", held_by(taken)));
                }
                is_said
            });
            // Whoever leaves takes it off the team by then.
            act.takes.iter_mut().for_each(|taken| *taken = taken.replace("qte_team(", "team("));
            for of in [&mut act.gives, &mut act.asks] {
                let mut known = BTreeSet::new();
                of.retain(|one| known.insert(one.clone()));
            }
            let gives = Act { asks: act.asks.clone(), gives: std::mem::take(&mut act.gives), ..Act::default() };
            for (at, act, to) in [("", gives, &mut changes), ("at: HANDOFF, ", act, &mut later)] {
                if !act.is_empty() {
                    to.push(act.code(&[]).replacen(WHEN_ENDS, &format!(", {at}"), 1));
                }
            }
        }
        changes.extend(cast.iter().map(|act| act.code(&[]).replacen(WHEN_ENDS, ", ", 1)));
        changes.extend(later);
        let mut told = BTreeSet::new();
        unsaid.retain(|why| told.insert(why.clone()));
        let base = self.kit.base.as_ref().map_or("..ACTION".into(), |base| format!("..super::{base}"));
        let mut code = format!("name: named({name:?}), input: Input::SwapOut, cast: Cast::Outro, ");
        if let Some(key) = montage {
            write!(code, "plays: &[play(M{}, {key:?})], ", self.of.id).unwrap();
        }
        if !changes.is_empty() {
            write!(code, "effect: Effect {{ at_cast: &[{}], ..BUFF }}, ", changes.join(", ")).unwrap();
        }
        let hits = std::mem::take(&mut self.shots).into_iter().map(|(key, handle)| {
            let itself = || format!("play(M{}, {key:?}).apart()", self.of.id);
            let plays = self.side(&key).map_or_else(itself, |side| side.plays.clone());
            let code = format!("name: named({name:?}), plays: &[{plays}], {base}");
            Press { handle, code, unsaid: Vec::new() }
        });
        [Press { handle, code: code + &base, unsaid }].into_iter().chain(hits).collect()
    }
    // What the presses of the data give of the kit's states, by the press: `made` has them as the kit does. A state that the kit
    // gives otherwise than on a press or by rows is the kit's to give, and so is one whose giving has more to it than is said here.
    pub fn gifts(&mut self, made: &HashMap<String, Taken>) -> (BTreeMap<String, Gifts>, Vec<String>) {
        let (mut out, mut told) = (BTreeMap::<String, Gifts>::new(), Vec::new());
        let mut places = HashMap::new();
        let kit = self.kit;
        for effect in kit.declared("Effect") {
            let given = format!("(&super::{effect})");
            // What the pieces give it on, `None` where one names no press for it.
            let changes = self.out.iter().flat_map(|piece| in_the_fight(&piece.code));
            let by_pieces: Option<Vec<String>> = changes
                .filter(|change| lists(change, "gives").any(|list| list.contains(&given)))
                .map(|change| {
                    Some(change.split_once("Trigger::Action(&[")?.1.split(']').next()?.replace("&super::", ""))
                })
                .collect();
            let Some(by_pieces) = by_pieces.filter(|_| !is_node(effect)) else { continue };
            let is_a_pieces = |press: &str| by_pieces.iter().any(|of| of.split(", ").any(|of| of == press));
            let (mut why, mut others) = (Vec::new(), Vec::new());
            let mut gifts = self.gifts_of(effect, &mut why, &mut others);
            gifts.retain(|gift| !is_a_pieces(&gift.press));
            let presses: BTreeSet<&str> = gifts.iter().map(|gift| gift.press.as_str()).collect();
            let of_press = |press: &str| -> Vec<(&At, &String)> {
                gifts.iter().filter(|of| of.press == press).map(|of| (&of.at, &of.code)).collect()
            };
            let replaced = made.iter().filter(|(press, of)| of.is_replaced && presses.contains(press.as_str()));
            others.extend(replaced.map(|(press, _)| format!("{press} has gifts of its own")));
            // A form has what its root has.
            for (form, Taken { root, .. }) in made {
                let Some(root) = root.as_ref().filter(|root| of_press(form) != of_press(root)) else { continue };
                let is_given = made.get(root).is_some_and(|of| !of.is_replaced) && presses.contains(root.as_str());
                let to = if is_given { &mut why } else { &mut others };
                to.push(format!("{form} is a form of {root}"));
            }
            let is_elsewhere = kit.is_on_team(effect) && gifts.iter().any(|gift| gift.code.contains("own(&super"));
            let is_by_hand = is_elsewhere || self.is_by_hand(effect);
            let (what, mut why) = match (is_by_hand, why.is_empty()) {
                (true, true) => {
                    ("by hand, though its plays give it", presses.iter().map(|of| of.to_string()).collect())
                }
                (true, false) => ("by hand", why),
                (false, true) => ("not on every press", others),
                (false, false) => ("not given by its plays", why),
            };
            why.sort();
            why.dedup();
            let is_told = !why.is_empty() && !presses.is_empty();
            told.extend(is_told.then(|| format!("{what}, {effect}: {}", why.join(", "))));
            if is_by_hand || what == "not given by its plays" {
                continue;
            }
            // Several of the kit's can be built on one of the data's.
            let mut done = BTreeSet::new();
            for Gift { press, at, code } in gifts {
                let Some(of) = made.get(&press).filter(|of| of.root.is_none()) else { continue };
                if !done.insert((of.handle.clone(), at.clone(), code.clone())) {
                    continue;
                }
                let place = self.places.get(&(press.clone(), code.clone())).copied();
                places.extend(place.map(|place| ((of.handle.clone(), code.clone()), place)));
                let to = out.entry(of.handle.clone()).or_default();
                if of.any(&press, |press| kit.is_given_on(press, effect)) {
                    to.by_hand.push(match at {
                        At::Hit(nth, _) => format!("hit {nth} {code}"),
                        At::End => format!("at_end {code}"),
                        _ => format!("at_cast {code}"),
                    });
                    continue;
                }
                match at {
                    At::Hit(nth, _) => to.at_hit.entry(nth as usize).or_default().push(code),
                    At::End => to.at_end.push(code),
                    _ => to.at_cast.push(code),
                }
            }
        }
        self.terms(made, &mut out, &mut told);
        for (handle, of) in &mut out {
            // One that asks for what another gives comes ahead of it where the ability has it so, or, where that is not
            // known, where it asks for none of it.
            let place = |code: &String| places.get(&(handle.clone(), code.clone()));
            let asks_after = |of: &String, by: &String| {
                let given = by.split("gives: &[").nth(1).and_then(|of| of.split("(&").nth(1)).unwrap_or(")");
                let given = given.split(')').next().unwrap();
                let asks_any =
                    || [format!("Held(&{given})"), format!("_of(&{given})")].iter().any(|ask| of.contains(ask));
                !given.is_empty()
                    && match (place(of), place(by)) {
                        (Some(of), Some(by)) => of < by && asks_any(),
                        _ => of.contains(&format!("Not(&Trigger::Held(&{given}))")),
                    }
            };
            for nth in 1..of.at_cast.len() {
                let first = (0..nth).find(|before| asks_after(&of.at_cast[nth], &of.at_cast[*before]));
                if let Some(first) = first {
                    let one = of.at_cast.remove(nth);
                    of.at_cast.insert(first, one);
                }
            }
        }
        self.lays(made, &mut out, &mut told);
        self.takes(made, &mut out, &mut told);
        // One that turns all there are of a state into as many comes after what gives it.
        for of in out.values_mut() {
            let (turns, gives): (Vec<String>, Vec<String>) =
                std::mem::take(&mut of.at_cast).into_iter().partition(|code| code.contains(EACH));
            of.at_cast = gives.into_iter().chain(turns).collect();
        }
        (out, told)
    }
    // Whether the kit gives a state otherwise than on a press, in a way that may be what its plays do.
    fn is_by_hand(&self, effect: &str) -> bool {
        self.kit.givers(effect).any(|giver| !self.is_by_its_rows(giver, effect))
    }
    // Whether an effect gives a state by rows of its own or on its own clock, so that what plays give of it stands beside that.
    fn is_by_its_rows(&self, giver: &str, effect: &str) -> bool {
        let of_kind = |name: &str, kind: &str| -> Vec<i64> {
            let rows = self.kit.rows_of(name);
            rows.iter().filter_map(|row| row.strip_prefix(kind)?.trim_matches(['(', ')']).parse().ok()).collect()
        };
        let state = of_kind(effect, "buff");
        let gives = |row: &Value| {
            let given: Vec<i64> = ids(&row["gives"]).into_iter().map(|(id, _)| id).collect();
            let through = given.iter().any(|id| mentions(&self.of.buffs[id.to_string()]["gives"], &state));
            !is_unheard_of(row)
                && !row["on"].is_null()
                && (row["on"] == "tick" || through || given.iter().any(|id| state.contains(id)))
        };
        [("buff", self.of.buffs), ("passive", self.of.passives)]
            .iter()
            .any(|(kind, table)| of_kind(giver, kind).iter().any(|id| gives(&table[id.to_string()])))
    }
    // The side presses of the kit's, on the frame that a play of hers fires each.
    fn fires(&self, made: &HashMap<String, Taken>, out: &mut BTreeMap<String, Gifts>, told: &mut Vec<String>) {
        let side_of = |handle: &str| self.sides.iter().find(|side| side.handle == handle);
        let mut pressed: Vec<_> =
            self.kit.built_on().into_iter().filter_map(|(of, press)| Some((side_of(&of)?, press))).collect();
        // Of the hits of one destroyed bullet, those that ask for no more are the last, and take it.
        pressed.sort_by_key(|(side, _)| (side.destroyed, std::cmp::Reverse(side.handle.len())));
        for (nth, &(itself, side_press)) in pressed.iter().enumerate() {
            let is_last = pressed.get(nth + 1).is_none_or(|(next, _)| next.destroyed != itself.destroyed);
            let destroyed =
                itself.destroyed.map(|bullet| (bullet, self.kit.stands_for(&[format!("bullet({bullet})")])));
            let by_hand = self.kit.plays_by_hand(side_press);
            let same = self.sides.iter().filter(|side| side.plays == itself.plays);
            let mut done = BTreeSet::new();
            for Fired { by, at, asks } in same.flat_map(|side| &side.fired) {
                let is_by = |key: &String| {
                    key.strip_prefix(by.as_str()).is_some_and(|rest| matches!(rest.chars().next(), None | Some(' ')))
                };
                let fires =
                    self.there.iter().filter_map(|there| Some((there, there.plays.iter().find(|key| is_by(key))?)));
                for (there, key) in fires {
                    let Some(press) = made.get(&there.name) else { continue };
                    let is_root_given = press
                        .root
                        .as_ref()
                        .is_some_and(|root| self.there.iter().any(|of| of.name == *root && of.plays.iter().any(is_by)));
                    let known = self.of.plays[key]["when"].as_array().map_or(&[][..], Vec::as_slice);
                    let is_against =
                        |ask: &Value| known.iter().any(|known| negated(known) == *ask || negated(ask) == *known);
                    // A tag of the skill that plays it, or of others alone.
                    let has_skill = |ask: &Value| {
                        let tag = (ask[0] == "tag").then(|| &self.of.tags[ask[1].to_string()])?;
                        let is_its = ids(&tag["skills"]).iter().any(|(skill, _)| *skill == there.skill);
                        (is_its || pairs(tag).all(|(field, _)| field == "name" || field == "skills")).then_some(is_its)
                    };
                    if is_root_given || asks.iter().any(|ask| is_against(ask) || has_skill(ask) == Some(false)) {
                        continue;
                    }
                    let from = self.comes_at(key);
                    let why = if by_hand {
                        Some("by hand, though its play fires it".to_string())
                    } else if press.is_replaced {
                        Some("has gifts of its own".into())
                    } else if press.root.is_some() {
                        Some("is a form of another".into())
                    } else {
                        from.is_none().then(|| "does not begin with it".into())
                    };
                    let mut unsaid = Vec::new();
                    let asks: Vec<Value> =
                        asks.iter().filter(|ask| !known.contains(ask) && has_skill(ask).is_none()).cloned().collect();
                    let mut when = self.when(&Value::Array(asks), "cast", &[], &mut unsaid);
                    if unsaid.is_empty() && when.iter().any(|of| of == NEVER_SO) {
                        unsaid.push("the kit says never".into());
                    }
                    let mut takes = Vec::new();
                    match destroyed {
                        Some((_, Some(effect))) => {
                            when.push(format!("Trigger::Held(&super::{effect})"));
                            takes.extend(is_last.then(|| format!("own(&super::{effect})")));
                        }
                        Some((bullet, None)) => unsaid.push(format!("no state stands for bullet {bullet}")),
                        None => {}
                    }
                    if let Some(why) = why.or_else(|| (!unsaid.is_empty()).then(|| unsaid.join(", "))) {
                        told.push(format!("not fired, {side_press} at {at} of {}: {why}", there.name));
                        continue;
                    }
                    let at = at + from.unwrap_or(0);
                    if done.insert((press.handle.clone(), at, when.clone())) {
                        let act =
                            Act { asks: when, takes, plays: vec![format!("&super::{side_press}")], ..Act::default() };
                        let code = act.code(&[]).replacen(WHEN_ENDS, &format!(", at: {at}, "), 1);
                        out.entry(press.handle.clone()).or_default().at_cast.push(code);
                    }
                }
            }
        }
    }
    // What a row adds to a bar whose count the state is: the game gives its rows by what the bar holds.
    fn counts_in(&self, effect: &str, id: i64) -> Option<i64> {
        let [gain] = self.of.buffs[id.to_string()]["gains"].as_array()?.as_slice() else { return None };
        let [bar, n] = gain.as_array()?.as_slice() else { return None };
        let rows = self.kit.rows_of(effect);
        let is_given_by = |of: &Value| {
            let gives = of["gives"].as_array().into_iter().flatten();
            of["whileThere"] == true
                && of["about"] == json!([bar])
                && gives.into_iter().any(|row| rows.contains(&format!("buff({row})")))
        };
        let n = n.as_i64().filter(|n| *n > 0)?;
        pairs(self.of.buffs).any(|(_, of)| is_given_by(of)).then_some(n)
    }
    // When each press gives a state of the kit's. A hit's `At` has its place among those of the press.
    fn gifts_of(&mut self, effect: &str, why: &mut Vec<String>, others: &mut Vec<String>) -> Vec<Gift> {
        let node = Node { part: "press", name: "PRESS", family: &[] };
        let kit = self.kit;
        let buffs = self.of.buffs;
        let of_row = |row: &str| buffs[row.split_once('(')?.1.trim_end_matches(')')]["stacks"].as_i64();
        let most = kit.max_stacks(effect, &of_row);
        let mut out: Vec<Gift> = Vec::new();
        let (spans, mut spanned) = self.spans_of(effect, why);
        for row in kit.rows_of(effect) {
            let Some((kind, id)) = row.trim_end_matches(')').split_once('(') else { continue };
            let Ok(id) = id.parse::<i64>() else { continue };
            let is_its = kit.stands_for(std::slice::from_ref(&row)) == Some(effect);
            // A row that only pays or takes is no state: it stands in an effect's rows for what it takes.
            let only_pays = kind == "buff"
                && pairs(&buffs[id.to_string()]).all(|(field, _)| matches!(field.as_str(), "gains" | "clears"));
            let each = if only_pays { self.counts_in(effect, id) } else { Some(1) };
            let Some(each) = each else { continue };
            let mut giving = match kind {
                "buff" if is_its => self.giving(id, &[]),
                "bullet" if is_its => self.launching(id),
                _ => continue,
            };
            let is_nodes = kind == "buff" && self.is_a_nodes(id);
            giving.later.retain(|of| !spanned.remove(of));
            others.extend(giving.later.into_iter().chain(giving.loose));
            if giving.at.remove(&At::Along).is_some() {
                others.push(format!("{id} for as long as a press plays"));
            }
            let (mut gifts, mut unsaid) = (Vec::new(), Vec::new());
            let plain = std::mem::take(&mut giving.at).into_iter().map(|(at, presses)| {
                let times = |press: &String| giving.times.get(&(at.clone(), press.clone())).copied().unwrap_or(1);
                let presses: BTreeMap<String, i64> = presses.into_iter().map(|of| (of.clone(), times(&of))).collect();
                ((at, Vec::new()), presses)
            });
            let moments: Vec<_> = plain.chain(giving.asked).collect();
            for ((at, asked), presses) in moments {
                let (moment, its) = (at.clone(), asked.clone());
                let on = if matches!(at, At::Later(_, true) | At::Hit(_, true)) { Holder::Enemy } else { Holder::Own };
                let plain = |n: i64| {
                    let n = if n > 1 { format!(".n({n})") } else { String::new() };
                    format!("{}(&super::{effect}){n}", on.word(buffs[id.to_string()]["team"] == true))
                };
                let mut asks = asked;
                let itself = [format!("Trigger::Held(&super::{effect})"), format!("f.stacks_of(&super::{effect}) >=")];
                if asks.iter().any(|ask| itself.iter().any(|is| ask.contains(is) && !ask.starts_with("Trigger::Not(")))
                {
                    unsaid.push(format!("{id} asks for itself"));
                }
                if kind == "buff" {
                    let made = self.out.len();
                    let Some(all) = self.needs(id, on, &node, &mut unsaid) else { continue };
                    if self.out.len() > made {
                        self.out.truncate(made);
                        unsaid.push(format!("{id} asks what no effect of the kit's is"));
                    }
                    if all.contains(&format!("Trigger::Held(&super::{effect})")) {
                        unsaid.push(format!("{id} asks for itself"));
                    }
                    // Whoever left before the end of it would lose it at once.
                    if at == At::End && buffs[id.to_string()]["lostOnSwap"] == true {
                        asks.push("Trigger::Active".into());
                    }
                    asks.extend(all.into_iter().filter(|ask| !asks.contains(ask)).collect::<Vec<_>>());
                }
                for (press, n) in presses {
                    let n = (n * each).min(most);
                    let act = Act { asks: asks.clone(), gives: vec![plain(n)], ..Act::default() };
                    let moments = match at {
                        At::Hit(row, to_target) => {
                            let hits = self.hits_giving(&press, id, row).into_iter();
                            hits.map(|(nth, frame)| (At::Hit(nth, to_target), Some(frame))).collect()
                        }
                        At::Later(frame, _) => vec![(at.clone(), Some(frame))],
                        _ => vec![(at.clone(), None)],
                    };
                    for (at, frame) in moments {
                        // A second of one that is there already is nothing.
                        let is_there = |of: &Gift| {
                            of.press == press
                                && most == 1
                                && frame.is_some()
                                && of.at == At::Later(frame.unwrap(), false)
                        };
                        if gifts.iter().any(is_there) {
                            continue;
                        }
                        let (at, code) = written(&at, &act);
                        let place = giving.places.get(&(moment.clone(), its.clone(), press.clone())).copied();
                        self.places.extend(place.map(|place| ((press.clone(), code.clone()), place)));
                        gifts.push(Gift { press: press.clone(), at, code });
                    }
                }
            }
            if gifts.is_empty() {
                continue;
            }
            let all = either(&out, &gifts);
            // One that only a node's holder is given is told where it stands with the others, and else is left to the kit.
            if is_nodes && (all.is_none() || !unsaid.is_empty()) {
                continue;
            }
            why.extend(unsaid);
            if all.is_none() {
                why.push("its rows come at different times".into());
            }
            out = all.unwrap_or(gifts);
        }
        out.extend(self.gifts_through(effect, most, why, others));
        for gift in spans {
            if !out.contains(&gift) {
                out.push(gift);
            }
        }
        out
    }
    // What presses hold of a state for a part of their play, with how `giving` tells each. Where the row leaves another of
    // the state's behind, that one's clock starts as the span ends; else the state ends with it.
    fn spans_of(&mut self, effect: &str, why: &mut Vec<String>) -> (Vec<Gift>, BTreeSet<String>) {
        let node = Node { part: "press", name: "PRESS", family: &[] };
        let (buffs, plays) = (self.of.buffs, self.of.plays);
        let rows = self.rows_it_is(effect);
        let (mut out, mut told) = (Vec::new(), BTreeSet::new());
        for &id in &rows {
            let row = &buffs[id.to_string()];
            let others: Vec<i64> = rows.iter().copied().filter(|other| *other != id).collect();
            let runs_on = ids(&row["runsOut"]).iter().any(|(next, _)| others.contains(next));
            for (key, play) in pairs(plays) {
                let (Some(comes), Some(end)) = (self.comes_at(key), play["endSkill"].as_i64()) else { continue };
                for of in play["gives"]["held"].as_array().into_iter().flatten().filter(|of| of[2] == id) {
                    let asks = self.asks_beside(&of[3], key, &of[0], &[]);
                    let (Some(from), Some(to), Some(Some(mut asks))) = (of[0].as_i64(), of[1].as_i64(), asks) else {
                        continue;
                    };
                    let presses: Vec<String> =
                        self.there.iter().filter(|of| of.plays.contains(key)).map(|of| of.name.clone()).collect();
                    let is_handed_on = is_handed_on(&play["gives"], &others, to);
                    if presses.is_empty() || !runs_on && !is_handed_on && !others.is_empty() {
                        continue;
                    }
                    let Some(needs) = self.needs(id, Holder::Own, &node, why) else { continue };
                    asks.extend(needs);
                    told.insert(format!("{id} from {} to {} of {key}", of[0], of[1]));
                    let state = || vec![format!("{}(&super::{effect})", Holder::Own.word(row["team"] == true))];
                    let ends = if to < end { At::Later(comes + to, false) } else { At::End };
                    let mut all = vec![(At::frame(comes + from), Act { asks, gives: state(), ..Act::default() })];
                    if runs_on {
                        let asks = vec![format!("Trigger::Held(&super::{effect})")];
                        all.push((ends, Act { asks, gives: state(), ..Act::default() }));
                    } else if !is_handed_on {
                        let moments = BTreeSet::from([ends, At::End]).into_iter();
                        all.extend(moments.map(|at| (at, Act { takes: state(), ..Act::default() })));
                    }
                    for press in presses {
                        out.extend(all.iter().map(|(at, act)| {
                            let (at, code) = written(at, act);
                            Gift { press: press.clone(), at, code }
                        }));
                    }
                }
            }
        }
        (out, told)
    }
    // What presses give of a state by rows that are nothing but what they give.
    fn gifts_through(&mut self, effect: &str, most: i64, why: &mut Vec<String>, others: &mut Vec<String>) -> Vec<Gift> {
        let node = Node { part: "press", name: "PRESS", family: &[] };
        let buffs = self.of.buffs;
        let rows = self.rows_it_is(effect);
        let is_only = |row: &Value| {
            pairs(row)
                .all(|(field, _)| matches!(field.as_str(), "needs" | "gives" | "takes" | "gains" | "asMany" | "keeps"))
        };
        let through = pairs(buffs).filter(|(_, row)| is_only(row) && !is_turn(row) && mentions(&row["gives"], &rows));
        // By what each asks: one that goes by this row or by that one goes either way.
        let mut given_by: BTreeMap<(String, At, String), (Act, BTreeSet<Vec<String>>)> = BTreeMap::new();
        for (key, row) in through {
            let Ok(id) = key.parse::<i64>() else { continue };
            if self.standing(&[format!("buff({id})")]).is_some() {
                continue;
            }
            let giving = self.giving(id, &[]);
            if giving.at.is_empty() && giving.asked.is_empty() {
                continue;
            }
            let is_kept = row["asMany"] == true;
            if !is_kept && !row["takes"].is_null() {
                others.push(format!("{id} takes too"));
                continue;
            }
            others.extend(giving.later.into_iter().chain(giving.loose));
            let moments = giving.at.into_iter().map(|(at, presses)| ((at, Vec::new()), presses.into_iter().collect()));
            let asked = giving.asked.into_iter().map(|(of, presses)| (of, presses.into_keys().collect()));
            for ((at, mut asks), presses) in moments.chain(asked).collect::<Vec<(_, Vec<String>)>>() {
                let to_target = match at {
                    At::Cast => false,
                    At::Later(_, to_target) => to_target,
                    _ => {
                        others.push(format!("{id} gives it, not on a frame"));
                        continue;
                    }
                };
                let on = if to_target { Holder::Enemy } else { Holder::Own };
                let Some(all) = self.needs(id, on, &node, why) else { continue };
                asks.extend(all);
                let holds = |of: i64| on.word(buffs[of.to_string()]["team"] == true);
                let (given, n) = ids(&row["gives"]).into_iter().find(|(given, _)| rows.contains(given)).unwrap();
                if let Some(many) = by_formula(&row["gives"], given) {
                    why.push(format!("{id} gives {given} as many as {many}"));
                    continue;
                }
                let Some(all) = self.needs(given, on, &node, why) else { continue };
                asks.extend(all.into_iter().filter(|ask| !asks.contains(ask)).collect::<Vec<_>>());
                let mut act = Act { asks, keeps: is_kept, ..Act::default() };
                let many = if is_kept { EACH.into() } else { so_many(row, n.min(most)) };
                act.gives.push(format!("{}(&super::{effect}){many}", holds(given)));
                if is_kept {
                    for (taken, _) in ids(&row["takes"]) {
                        let Some(of) = self.standing(&[format!("buff({taken})")]) else {
                            why.push(format!("{id} counts {taken}"));
                            continue;
                        };
                        act.takes.push(format!("{}(&{of})", holds(taken)));
                    }
                }
                let mut asks = std::mem::take(&mut act.asks);
                asks.sort();
                asks.dedup();
                for press in presses {
                    let same = (press, at.clone(), act.code(&[]));
                    given_by.entry(same).or_insert_with(|| (act.clone(), BTreeSet::new())).1.insert(asks.clone());
                }
            }
        }
        let gifts = given_by.into_iter().flat_map(|((press, at, _), (act, asks))| {
            either_way(asks).into_iter().map(move |asks| {
                let (at, code) = written(&at, &Act { asks, ..act.clone() });
                Gift { press: press.clone(), at, code }
            })
        });
        gifts.collect()
    }
    // Which hits of a press give a row, of those of one damage row, and when they land.
    fn hits_giving(&self, press: &str, id: i64, row: i64) -> Vec<(i64, i64)> {
        let plays = self.there.iter().find(|of| of.name == press).map_or(&[][..], |of| &of.plays);
        let hits = plays.iter().flat_map(|key| {
            let from = self.comes_at(key).unwrap_or(0);
            self.of.plays[key]["hits"].as_array().into_iter().flatten().map(move |hit| (hit, from))
        });
        let is_one = |hit: &Value| hit["damage"].as_i64().unwrap_or(0) == row && mentions(&hit["gives"], &[id]);
        let all = hits.enumerate().filter(|(_, (hit, _))| is_one(hit));
        all.map(|(nth, (hit, from))| (nth as i64 + 1, from + hit["hitFrame"].as_i64().unwrap_or(0))).collect()
    }
    // When presses launch a bullet that a state stands for.
    fn launching(&self, bullet: i64) -> Giving {
        let mut out = Giving::default();
        for (key, play) in pairs(self.of.plays) {
            let launches = play["launches"].as_array().into_iter().flatten().filter(|of| of[1] == bullet);
            for (frame, when) in launches.filter_map(|of| Some((of[0].as_i64()?, &of[2]))) {
                let Some(asks) = self.asks_beside(when, key, &frame.into(), &[]) else { continue };
                let presses = self.there.iter().filter(|of| of.plays.contains(key)).map(|of| of.name.clone());
                let presses: BTreeSet<String> = presses.collect();
                if presses.is_empty() {
                    out.unplayed.insert(key.clone());
                    continue;
                }
                match (self.comes_at(key).map(|from| At::frame(from + frame)), asks) {
                    (Some(at), Some(asks)) if asks.is_empty() => out.at.entry(at).or_default().extend(presses),
                    (Some(at), Some(asks)) => {
                        let given = out.asked.entry((at, asks)).or_default();
                        given.extend(presses.into_iter().map(|press| (press, 1)));
                    }
                    _ => {
                        out.later.insert(format!("bullet {bullet} at {frame} of {key}"));
                    }
                }
            }
        }
        out
    }
    // Whether a row is given only with one of a sequence's or an inherent's: the piece of that one says it.
    fn is_a_nodes(&self, id: i64) -> bool {
        let row = &self.of.buffs[id.to_string()];
        NODES.iter().any(|(part, _)| self.is_only_with(row, "needs", &family(self.of.nodes, part, self.of.buffs)))
    }
    // What the giver of a row has to be in for it not to end at once: `None` where it always would.
    fn stays(&mut self, id: i64, node: &Node, unsaid: &mut Vec<String>) -> Option<Vec<String>> {
        let row = &self.of.buffs[id.to_string()];
        let mut out = Vec::new();
        for clause in row["ends"].as_array().into_iter().flatten().filter(|clause| clause["of"] == "giver") {
            match self.clause(id, "ends", clause, Holder::Own, node, unsaid) {
                Some(asks) if asks.is_empty() => return None,
                Some(asks) => {
                    let all = all_of(asks);
                    let turned = all.strip_prefix("Trigger::Not(&").and_then(|of| of.strip_suffix(')'));
                    out.push(turned.map_or_else(|| format!("Trigger::Not(&{all})"), String::from));
                }
                None => (),
            }
        }
        Some(out)
    }
    fn title(&self, part: &str) -> String {
        if part == "outro" {
            return format!("{}: Outro", self.of.name);
        }
        let name = self.of.nodes[part]["name"].as_str().unwrap_or_default();
        if part.starts_with('S') { format!("{} {part}: {name}", self.of.name) } else { format!("Inherent: {name}") }
    }
    fn node(&mut self, part: &str, name: &str) {
        let mut parts = Parts::default();
        let family = family(self.of.nodes, part, self.of.buffs);
        let mut answers = Answers::new();
        // What one before it has is that one's.
        let others = self.seen.clone();
        // Whether the data says what it does, be it something no fight counts.
        let mut is_answered = false;
        for id in worn(self.of.nodes, part, self.of.buffs) {
            parts.rows.push(format!("buff({id})"));
            is_answered |=
                pairs(&self.of.buffs[id.to_string()]).any(|(field, _)| !matches!(field.as_str(), "stats" | "also"));
            if self.does(id) {
                // Only a note ties it to the node: a montage of the node's own has such a rate already.
                if ids(&self.of.nodes[part]["noted"]).iter().any(|(noted, _)| *noted == id) {
                    self.rated = self.with_montage_of(&family);
                }
                self.row(id, part, name, &family, &mut parts);
                self.rated.clear();
            } else {
                self.leave(id, "nothing a fight counts");
            }
        }
        is_answered |= self.fired_with(&Node { part, name, family: &family }, &mut parts);
        let gated = self.gated(&family);
        for id in gated.iter().copied() {
            is_answered = true;
            if self.is_mute(id) && !self.said.contains(&id) && !self.is_never_given(id, 6) {
                self.unread.insert(id);
            }
            let why = [
                (self.said.contains(&id) || others.contains(&id), "said before"),
                (self.is_idle(id), "nothing goes by it"),
                (self.is_never_given(id, 6), "given by what no fight has"),
                (self.is_the_kits(id, &family), "the kit's own"),
            ];
            if let Some((_, why)) = why.into_iter().find(|(is, _)| *is) {
                self.leave(id, why);
                continue;
            }
            let is_born = ids(&self.of.nodes["born"]["rows"]).iter().any(|(born, _)| *born == id);
            // One that is given and stays is the buff's own, not the piece's.
            if is_born || !pairs(&self.of.buffs[id.to_string()]).any(|(field, _)| STAYS.contains(&field.as_str())) {
                parts.rows.push(format!("buff({id})"));
            }
            if is_born {
                self.row(id, part, name, &family, &mut parts);
            } else {
                let told = parts.unsaid.len();
                self.let_through(id, &Node { part, name, family: &family }, &mut answers, &mut parts);
                if parts.unsaid.len() > told {
                    self.left.entry(id.to_string()).or_insert("what gives it is told");
                }
            }
        }
        for ((table, of), (holders, gives)) in answers {
            // It is said whole with the row that has it.
            if holders.iter().any(|holder| self.said.contains(holder)) {
                self.leave_told(of, &holders, &gives, &parts.unsaid);
                continue;
            }
            self.answer_with(table, of, &holders, &gives, &Node { part, name, family: &family }, &mut parts);
        }
        self.rated = self.with_montage_of(&family);
        for (rate, row) in pairs(self.of.buffs).filter(|(row, _)| row.split(' ').next() == Some(part)) {
            let id = super::row_id(rate);
            let mut when = self.when(&row["when"], "", &family, &mut parts.unsaid);
            if when.is_empty() {
                parts.unsaid.push(format!("what `{rate}` is the rates of"));
            }
            let state = self.state_of(&row["when"], &others);
            if let Some(state) = state.filter(|state| !family.contains(state)) {
                let named = self.given(&[state], &Node { part, name, family: &family }, &mut parts.unsaid);
                when.push(format!("Trigger::Held(&{named})"));
            }
            parts.rows.push(id.clone());
            parts.pays.push((id, all_of(when), false));
        }
        self.rated.clear();
        if parts.changes.is_empty()
            && parts.pays.is_empty()
            && parts.unsaid.is_empty()
            && !is_answered
            && !self.is_asked(&family)
        {
            parts.unsaid.push("nothing in the data answers to it".into());
        }
        let unread = std::mem::take(&mut self.unread);
        let is_empty = parts.changes.is_empty() && parts.pays.is_empty() && parts.converts.is_empty();
        let tagged = unread.iter().filter(|id| self.has_tag(**id) && !is_empty);
        parts.unsaid.extend(tagged.map(|id| format!("what goes by {id}")));
        if is_empty && parts.unsaid.is_empty() {
            parts.unsaid.extend(unread.iter().map(|id| format!("what goes by {id}")));
        }
        let own = pairs(self.of.buffs).filter(|(row, _)| row.split(' ').next() == Some(part));
        let mut asked: Vec<&Value> = own.map(|(_, row)| &row["when"]).collect();
        let (dropped, mut left) = self.dropped(family.iter().chain(&gated).copied(), &parts.unsaid, &mut asked);
        parts.unsaid.extend(dropped.iter().map(|what| format!("{what} {DROPPED}")));
        for skill in asked.into_iter().flat_map(skills_in).collect::<BTreeSet<_>>() {
            let plays: Vec<&String> = self.dealing(skill).collect();
            if plays.is_empty() || self.presses(skill).next().is_some() {
                continue;
            }
            // In the kit, but in some press's by a word that isn't read here.
            match plays.iter().find(|key| self.kit.names_play(key)) {
                Some(key) => parts.unsaid.push(format!("the press that plays {key}")),
                None => left.push(format!("skill {skill}: no press")),
            }
        }
        for (id, of) in std::mem::take(&mut self.takers) {
            if self.is_never_given(of, 6) {
                self.leave(format!("{of} takes {id}"), "given by what no fight has");
            } else if !self.written.contains(&format!("{of} takes {id}")) {
                parts.unsaid.push(format!("{id} taken by {of}"));
            }
        }
        for (id, named) in std::mem::take(&mut self.awaited) {
            let codes = self.out.iter().map(|piece| &piece.code).chain(parts.changes.iter().map(|(_, code, _)| code));
            let mut gifts =
                codes.flat_map(|code| code.split("gives: &[").skip(1).filter_map(|of| of.split(']').next()));
            if !gifts.any(|of| of.contains(&format!("(&{named})"))) {
                parts.unsaid.push(format!("what gives {id}"));
            }
        }
        let is_idle = is_empty && parts.unsaid.is_empty() && is_answered;
        let title = self.title(part);
        let piece = self.piece(name.into(), &title, parts, true);
        self.out.push(Piece { is_idle, left, ..piece });
    }
    fn write(&mut self, what: impl ToString) {
        self.written.insert(what.to_string());
    }
    fn leave(&mut self, what: impl ToString, why: &'static str) {
        self.left.insert(what.to_string(), why);
    }
    // What the data has these rows do, down through what they give, that is neither written, told nor left out: and what is left out.
    // `asked` gets what those that are written ask.
    fn dropped(
        &self,
        rows: impl Iterator<Item = i64>,
        unsaid: &[String],
        asked: &mut Vec<&'a Value>,
    ) -> (BTreeSet<String>, Vec<String>) {
        let told: BTreeSet<String> = numbers(unsaid.iter().chain(self.out.iter().flat_map(|piece| &piece.unsaid)))
            .map(|id| id.to_string())
            .collect();
        let (mut dropped, mut left) = (BTreeSet::new(), BTreeSet::new());
        let mut open: Vec<(String, &'a Value)> =
            rows.map(|id| (id.to_string(), &self.of.buffs[id.to_string()])).collect();
        let mut known = BTreeSet::new();
        while let Some((what, row)) = open.pop() {
            if !known.insert(what.clone()) || what.split(' ').any(|of| told.contains(of)) {
                continue;
            }
            if !self.written.contains(&what) {
                match self.left.get(&what) {
                    Some(why) => _ = left.insert(format!("{what}: {why}")),
                    None => _ = dropped.insert(what),
                }
                continue;
            }
            // A deed, but for a gift, leads no further.
            let id = match what.split(' ').collect::<Vec<_>>()[..] {
                [_, "gives", given] => {
                    open.push((given.into(), &self.of.buffs[given]));
                    continue;
                }
                [id] | ["passive", id] => id,
                _ => continue,
            };
            for part in [row].into_iter().chain(row["does"].as_array().into_iter().flatten()) {
                asked.push(&part["when"]);
                let deeds = ["stats", "converts", "gains", "plays"].into_iter();
                let deeds = deeds.filter(|deed| part[*deed].as_array().is_some_and(|of| !of.is_empty()));
                open.extend(deeds.map(|deed| (format!("{id} {deed}"), &Value::Null)));
                for (field, deed) in [
                    ("gives", "gives"),
                    ("overflows", "gives"),
                    ("runsOut", "gives"),
                    ("cutShort", "gives"),
                    ("takes", "takes"),
                ] {
                    let of = ids(&part[field]).into_iter();
                    open.extend(of.map(|(of, _)| (format!("{id} {deed} {of}"), &Value::Null)));
                }
            }
            let passives = ids(&row["passives"]).into_iter();
            open.extend(passives.map(|(of, _)| (format!("passive {of}"), &self.of.passives[of.to_string()])));
        }
        (dropped, left.into_iter().collect())
    }
    // The rows that work, or that a play gives, only with one of these.
    fn gated(&self, family: &[i64]) -> Vec<i64> {
        let works = |row: &Value| ["works", "needs"].iter().any(|ask| self.is_only_with(row, ask, family));
        let rows = pairs(self.of.buffs).filter(|(_, row)| works(row)).filter_map(|(id, _)| id.parse().ok());
        let by_play = |play: &'a Value| {
            let given = play["gives"].get("at").and_then(Value::as_array).into_iter().flatten();
            given.filter(|of| self.is_met(&of[2], family) == Some(true)).filter_map(|of| of[1].as_i64())
        };
        let given = pairs(self.of.plays).flat_map(|(_, play)| by_play(play));
        let all: BTreeSet<i64> = rows.chain(given).filter(|id| !family.contains(id)).collect();
        all.into_iter().collect()
    }
    fn is_only_with(&self, row: &Value, ask: &str, family: &[i64]) -> bool {
        let asks = |one: &Value| self.answered(one, family) == Some(true) && !ALWAYS.contains(&tag_of(one));
        let only_with = |clause: &Value| {
            let any = clause["any"].as_array().filter(|any| any.len() == 1);
            clause["all"].as_array().into_iter().chain(any).flatten().any(asks)
        };
        row[ask].as_array().into_iter().flatten().any(only_with)
    }
    // Whether the kit has a row that is given only with these, as an effect of its own that its own presses give.
    fn is_the_kits(&self, id: i64, family: &[i64]) -> bool {
        let row = &self.of.buffs[id.to_string()];
        !self.alone
            && self.is_only_with(row, "needs", family)
            && !self.is_only_with(row, "works", family)
            && self.standing(&[format!("buff({id})")]).is_some()
    }
    // Whether a row does anything a fight counts.
    fn does(&self, id: i64) -> bool {
        let row = &self.of.buffs[id.to_string()];
        if row.is_null() {
            return true;
        }
        let is_life = row["given"][0] == LIFE;
        let effect = row["effect"].as_str().unwrap_or_default();
        if effect == SAVES || is_life && LOCKS.contains(&effect) {
            return false;
        }
        let is_answer = !row["on"].is_null();
        let answers = is_answer && !is_unheard_of(row);
        pairs(row).any(|(field, of)| match field.as_str() {
            "stats" => !of.as_array().is_some_and(Vec::is_empty),
            "attributes" => !of.as_array().unwrap().iter().all(is_hers_to_take),
            "passives" => ids(of).iter().any(|(passive, _)| !is_unheard_of(&self.of.passives[passive.to_string()])),
            "on" | "when" | "about" | "by" | "whose" | "whileThere" | "to" | "gives" | "takes" | "gains" | "plays"
                if is_answer =>
            {
                answers
            }
            "nothing" => row.get("gives").is_some(),
            "seconds" | "stacks" | "expiresBy" | "works" | "needs" | "ends" | "lostOnSwap" | "team" | "one"
            | "also" | "passes" | "cooldown" | "cooldownPerTarget" | "keepsTime" | "keepsBeat" | "pauses" => false,
            "takes" => row.get("asMany").is_some() || ids(of).iter().any(|(taken, _)| !self.is_idle(*taken)),
            _ => true,
        })
    }
    // Whether nothing but what no fight has would give a row.
    fn is_never_given(&self, id: i64, deep: u8) -> bool {
        if is_unnamed(&self.of.buffs[id.to_string()]) {
            return true;
        }
        let born = ids(&self.of.nodes["born"]["rows"]);
        if deep == 0
            || born.iter().any(|(of, _)| *of == id)
            || pairs(self.of.plays).any(|(_, play)| mentions(&play["gives"], &[id]) || mentions(&play["hits"], &[id]))
        {
            return false;
        }
        let gives = |of: &Value| GIVING.iter().any(|field| mentions(&of[*field], &[id]));
        let rows = pairs(self.of.buffs).filter(|(of, row)| **of != id.to_string() && gives(row));
        let rows = rows.map(|(of, row)| is_unheard_of(row) || self.is_never_given(of.parse().unwrap_or(0), deep - 1));
        let passives = pairs(self.of.passives).filter(|(_, row)| gives(row)).map(|(_, row)| is_unheard_of(row));
        let all: Vec<bool> = rows.chain(passives).collect();
        !all.is_empty() && all.into_iter().all(|is| is)
    }
    // A tag of its own is there for something to read, in the data or not.
    fn has_tag(&self, id: i64) -> bool {
        pairs(self.of.tags).any(|(_, of)| ids(&of["buffs"]).iter().any(|(row, _)| *row == id))
    }
    // Whether a row does nothing, and nothing else goes by it.
    fn is_idle(&self, id: i64) -> bool {
        let row = &self.of.buffs[id.to_string()];
        let others = || pairs(self.of.buffs).filter(|(of, _)| **of != id.to_string());
        let goes_by = |of: &Value| {
            let clauses = ["works", "needs", "ends"].iter().flat_map(|ask| of[*ask].as_array().into_iter().flatten());
            let asked = clauses.flat_map(pairs).flat_map(|(_, asked)| asked.as_array().into_iter().flatten());
            let mut open = asked.filter(|one| !NEVER.contains(&tag_of(one)));
            open.any(|one| mentions(one, &[id])) || mentions(&of["when"], &[id])
        };
        !row.is_null()
            && !self.does(id)
            && !self.is_asked(&[id])
            && !others()
                .chain(pairs(self.of.passives))
                .any(|(_, of)| goes_by(of) || !of["asMany"].is_null() && mentions(&of["takes"], &[id]))
    }
    // Idle, and the row doesn't say what it is there for: how much less she takes, or what her HP can't pass.
    fn is_mute(&self, id: i64) -> bool {
        let row = &self.of.buffs[id.to_string()];
        let is_told = !row["attributes"].is_null() || row["given"][0] == LIFE;
        self.is_idle(id) && (!is_told || self.has_tag(id))
    }
    fn with_montage_of(&self, family: &[i64]) -> BTreeSet<&'a str> {
        let is_ours = |asked: &Value| self.is_met(&Value::Array(vec![asked.clone()]), family) == Some(true);
        let asks = |key: &String| self.of.plays[key]["when"].as_array().into_iter().flatten().any(is_ours);
        self.there.iter().filter(|of| of.plays.iter().any(asks)).map(|of| of.name.as_str()).collect()
    }
    // The bullets of its rows that a play has with this node alone, for the presses that are the play without it.
    fn fired_with(&mut self, node: &Node, to: &mut Parts) -> bool {
        let (plays, before) = (self.of.plays, to.changes.len());
        let is_a_rows = |bullet: i64| {
            let shot = Value::from(vec![Value::from("bullet"), bullet.into()]);
            let plays =
                |id: &i64| self.of.buffs[id.to_string()]["plays"].as_array().is_some_and(|all| all.contains(&shot));
            node.family.iter().any(plays)
        };
        let with = ids(&self.of.nodes[node.part]["bullets"]["with"]);
        for bullet in with.into_iter().map(|(bullet, _)| bullet).filter(|bullet| is_a_rows(*bullet)).collect::<Vec<_>>()
        {
            let mut at: BTreeMap<i64, BTreeSet<&str>> = BTreeMap::new();
            for (key, play) in pairs(plays) {
                let (ours, rest): (Vec<_>, Vec<_>) = (play["when"].as_array().into_iter().flatten().cloned())
                    .partition(|asked| self.is_met(&serde_json::json!([asked]), node.family) == Some(true));
                let montage = |key: &str| key.split(' ').take(2).map(String::from).collect::<Vec<_>>();
                let is_without = |of: &String| {
                    let when = plays[of]["when"].as_array().map_or(&[][..], Vec::as_slice);
                    montage(of) == montage(key) && when == rest
                };
                let fired = play["launches"].as_array().into_iter().flatten().filter(|of| of[1] == bullet);
                for frame in fired.filter(|_| !ours.is_empty()).filter_map(|of| of[0].as_i64()) {
                    let there = self.there.iter().filter(|of| !of.plays.contains(key));
                    let of = there.filter_map(|of| Some((of, of.plays.iter().find(|of| is_without(of))?)));
                    let of = of.filter_map(|(of, key)| Some((self.comes_at(key)? + frame, of.name.as_str())));
                    of.for_each(|(frame, press)| {
                        at.entry(frame).or_default().insert(press);
                    });
                }
            }
            for (frame, presses) in at {
                let asked: Vec<_> = ["press"].into_iter().chain(presses).collect();
                let played = serde_json::json!([["bullet", bullet]]);
                let gift = serde_json::json!({ "on": "cast", "at": frame, "when": [asked], "plays": played });
                self.answer(bullet, &gift, "buffs", &[], node, to);
            }
        }
        to.changes.len() > before
    }
    // The buff of this piece's that a montage with a rate of its own asks for, where the skills of the rate have one.
    fn state_of(&self, when: &Value, others: &BTreeSet<i64>) -> Option<i64> {
        let asked = when.as_array()?.iter().filter(|asked| asked[0] == "skill");
        let skills: Vec<&Value> = asked.flat_map(|asked| &asked.as_array().unwrap()[1..]).collect();
        let is_of = |key: &str| skills.iter().any(|skill| key.split(' ').next() == Some(&skill.to_string()));
        let plays = pairs(self.of.plays).filter(|(key, _)| is_of(key));
        let (tagged, plain): (Vec<_>, Vec<_>) = plays
            .map(|(_, play)| play)
            .partition(|play| play["when"].as_array().into_iter().flatten().any(|asked| asked[0] == "tag"));
        let rates = |plays: &[&Value]| -> BTreeSet<i64> {
            let hits = plays.iter().flat_map(|play| play["hits"].as_array().into_iter().flatten());
            hits.filter_map(|hit| hit["mv"].as_i64()).collect()
        };
        // Plays of the same rates under the tag are raised without it too.
        if !rates(&tagged).is_disjoint(&rates(&plain)) {
            return None;
        }
        let tags = tagged.iter().flat_map(|play| play["when"].as_array().into_iter().flatten());
        let states: BTreeSet<i64> = tags
            .filter(|asked| asked[0] == "tag")
            .flat_map(|asked| ids(&self.of.tags[asked[1].to_string()]["buffs"]))
            .map(|(row, _)| row)
            .filter(|row| self.seen.contains(row) && !others.contains(row))
            .collect();
        states.first().copied().filter(|_| states.len() == 1)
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
    // The same as triggers, where there are words for all of it: none where that is how it always is.
    fn asks_beside(&self, when: &Value, key: &str, at: &Value, family: &[i64]) -> Option<Option<Vec<String>>> {
        let asked = self.asked_beside(when, key, at)?;
        if self.is_met(&Value::Array(asked.clone()), family) == Some(true) {
            return Some(Some(Vec::new()));
        }
        let mut asks = Vec::new();
        for one in &asked {
            match self.asked(one.as_array()?, "cast", family) {
                Ok(ask) if ask == NEVER_SO => return None,
                Ok(ask) if ask == "Trigger::Always" => (),
                Ok(ask) => asks.push(ask),
                Err(_) => return Some(None),
            }
        }
        Some(Some(asks))
    }
    // What a gift asks beside the tags that its play or the skill of it has, or `None` where those rule it out.
    fn asked_beside(&self, when: &Value, key: &str, at: &Value) -> Option<Vec<Value>> {
        let mut left = Vec::new();
        for asked in when.as_array().into_iter().flatten() {
            match self.stands_by(asked, key, at) {
                Some(true) => (),
                Some(false) => return None,
                None => left.push(asked.clone()),
            }
        }
        Some(left)
    }
    // Whether a play answers that itself, by a tag that none but skills and their plays have.
    fn stands_by(&self, asked: &Value, key: &str, at: &Value) -> Option<bool> {
        match asked[0].as_str()? {
            "not" => self.stands_by(&Value::from(asked.as_array()?[1..].to_vec()), key, at).map(|is| !is),
            "any" => {
                let parts: Vec<_> = asked.as_array()?[1..].iter().map(|part| self.stands_by(part, key, at)).collect();
                let is_open = !parts.contains(&Some(true)) && parts.contains(&None);
                (!is_open).then(|| parts.contains(&Some(true)))
            }
            "tag" => {
                let skill = key.split(' ').next().and_then(|skill| skill.parse::<i64>().ok());
                let tag = &self.of.tags[asked[1].to_string()];
                let is_its = tag["skills"].as_array().is_some_and(|all| all.iter().any(|of| of.as_i64() == skill));
                let is_a_skills = (!tag["skills"].is_null() || !tag["plays"].is_null())
                    && pairs(tag).all(|(field, _)| ["name", "skills", "plays"].contains(&field.as_str()));
                let Some(times) = tag["plays"][key].as_array() else {
                    return (is_its || is_a_skills).then_some(is_its);
                };
                let is_on = times.iter().any(|of| of[0].as_i64() <= at.as_i64() && at.as_i64() <= of[1].as_i64());
                (is_its || is_on).then_some(true)
            }
            _ => None,
        }
    }
    // The frame of the press that a play's own first is, where that is one in all that have it: its frames count from the
    // play the skill begins with, unless it comes at one by itself.
    fn comes_at(&self, key: &String) -> Option<i64> {
        let of_press = |of: &There| {
            let first = &of.plays[0];
            let is_from_first = self.of.plays[first]["starts"].is_null()
                && first.split(' ').next() == key.split(' ').next()
                && (key == first || !self.of.plays[key]["starts"].is_null());
            of.comes.get(key).copied().or(is_from_first.then_some(0))
        };
        let mut all = self.there.iter().filter(|of| of.plays.contains(key)).map(of_press);
        let first = all.next().unwrap_or(Some(0));
        first.filter(|_| all.all(|of| of == first))
    }
    // What the plays of her presses take of a row, as its own changes.
    fn taken(&mut self, id: i64, row: &Value, to: &mut Parts) {
        let mut taken: BTreeMap<(&str, i64), BTreeSet<String>> = BTreeMap::new();
        let mut unplayed = Vec::new();
        for (key, play) in pairs(self.of.plays) {
            let presses = self.there.iter().filter(|of| of.plays.contains(key)).map(|of| of.name.as_str());
            let presses: BTreeSet<&str> = presses.collect();
            let starts = play["starts"].as_i64().unwrap_or(0);
            for (kind, one) in ["startRemoves", "removes", "endRemoves"]
                .iter()
                .flat_map(|kind| play["gives"][*kind].as_array().into_iter().flatten().map(move |one| (*kind, one)))
                .filter(|(kind, one)| if *kind == "removes" { one[1] == id } else { **one == id || one[0] == id })
            {
                let is_plain = one.get(if kind == "removes" { 2 } else { 1 }).is_none();
                let at = match (kind, one[0].as_i64()) {
                    ("startRemoves", _) if starts == 0 => Some(("at_cast", self.comes_at(key).unwrap_or(0))),
                    ("endRemoves", _) => Some(("at_end", 0)),
                    ("removes", Some(frame)) => self.comes_at(key).map(|from| ("at_cast", from + frame)),
                    _ => None,
                };
                if kind == "removes" && !row["stacks"].is_null() {
                    to.unsaid.push(format!("how many {id} {key} takes"));
                    continue;
                }
                if presses.is_empty() {
                    unplayed.push(format!("{id} taken by {key}"));
                    continue;
                }
                match at.filter(|_| is_plain && to.named.is_some()) {
                    Some(at) => taken.entry(at).or_default().extend(presses.iter().map(|press| press.to_string())),
                    None => to.unsaid.push(format!("{id} taken by {key}")),
                }
            }
        }
        unplayed.into_iter().for_each(|what| self.leave(what, "no press"));
        let takes = |row: &Value| mentions(&row["takes"], &[id]) || mentions(&row["clears"], &[id]);
        let takers = pairs(self.of.buffs).filter(|(of, row)| **of != id.to_string() && takes(row) && to.is_given);
        let takers: Vec<(i64, &Value)> = takers.filter_map(|(of, row)| Some((of.parse().ok()?, row))).collect();
        for (of, row) in takers {
            let is_plain = pairs(row).all(|(field, _)| ["takes", "clears"].contains(&field.as_str()));
            let mut unsaid = Vec::new();
            let roots = self.roots(of, &[], 4, &mut unsaid);
            let giving = self.giving(of, &[]).tell_asked();
            let ats: Option<Vec<_>> = giving
                .at
                .into_iter()
                .map(|(at, presses)| match at {
                    At::Cast => Some((("at_cast", 0), presses)),
                    At::Later(frame, _) => Some((("at_cast", frame), presses)),
                    At::End => Some((("at_end", 0), presses)),
                    _ => None,
                })
                .collect();
            match ats.filter(|_| {
                is_plain
                    && unsaid.is_empty()
                    && roots.answers.is_empty()
                    && giving.later.is_empty()
                    && giving.loose.is_empty()
            }) {
                Some(ats) => ats.into_iter().for_each(|(at, presses)| taken.entry(at).or_default().extend(presses)),
                // Where the piece has the one that takes it, it is said there.
                None => self.takers.push((id, of)),
            }
        }
        let Some(named) = &to.named else { return };
        let holder = Holder::Own.word(row["team"] == true);
        for ((side, frame), presses) in taken {
            let Some(presses) = self.actions(presses.iter().map(String::as_str).collect()) else { continue };
            let later = if frame > 0 { format!("at: {frame}, ") } else { String::new() };
            let code = format!("Change {{ when: {presses}{WHEN_ENDS}{later}takes: &[{holder}(&{named})], ..CHANGE }}");
            to.changes.push((side, code, None));
        }
    }
    // Whether a play has all a row does from that frame on among its own gains, or a form of it that a press has.
    // `None` where neither has, though it gains of the same: the row is there in place of those.
    fn is_paid(&self, id: i64, key: &str, from: i64) -> Option<bool> {
        let row = &self.of.buffs[id.to_string()];
        let is_plain = |(field, of): (&String, &Value)| match field.as_str() {
            "stats" => of.as_array().is_some_and(Vec::is_empty),
            "on" => of == "tick",
            "gains" | "seconds" | "period" | "ticksAtOnce" | "waking" | "works" | "needs" => true,
            _ => false,
        };
        let gains = row["gains"].as_array().filter(|_| pairs(row).all(is_plain));
        let Some(gains) = gains else { return Some(false) };
        let has = |play: &Value, gain: &Value, is_as_much: bool| {
            let of = play["effects"][gain[0].as_str().unwrap_or_default()].as_array().into_iter().flatten();
            of.filter(|at| at[0].as_i64() >= Some(from)).any(|at| !is_as_much || at[1] == gain[1])
        };
        let named = |key: &str| key.split(' ').take(2).collect::<Vec<_>>().join(" ");
        let forms = pairs(self.of.plays).filter(|(of, _)| {
            of.as_str() == key || named(of) == named(key) && self.there.iter().any(|press| press.plays.contains(of))
        });
        let mut forms = forms.map(|(_, play)| play);
        if forms.any(|play| gains.iter().all(|gain| has(play, gain, true))) {
            return Some(true);
        }
        (!gains.iter().any(|gain| has(&self.of.plays[key], gain, false))).then_some(false)
    }
    // The bullets that give a row to whoever is near or hit.
    fn shot(&self, id: i64) -> impl Iterator<Item = &'a String> {
        pairs(self.of.bullets).filter(move |(_, of)| mentions(&of["gives"], &[id])).map(|(bullet, _)| bullet)
    }
    // When presses launch a bullet that gives a row.
    fn launched(&self, id: i64, bullet: &str, family: &[i64], out: &mut Giving) {
        let (of, number) = (&self.of.bullets[bullet], bullet.parse::<i64>().unwrap_or(0));
        let is_shot = |of: &Value, field: &str| mentions(&of[field], &[number]);
        let is_shot_by_more = pairs(self.of.bullets).any(|(_, of)| is_shot(of, "fires"))
            || pairs(self.of.buffs).any(|(_, row)| is_shot(row, "plays"));
        let to_target = mentions(&of["gives"]["target"], &[id]);
        let of_its_target = of["gives"]["when"].as_array().cloned().unwrap_or_default();
        let is_own = ["once", "self"].iter().any(|whom| mentions(&of["gives"][*whom], &[id]));
        // Each hit of a longer one gives again.
        let is_plain = is_own != to_target
            && ["delay", "interval", "hits"].iter().all(|field| of[*field].is_null())
            && !mentions(&of["gives"]["inside"], &[id])
            && (is_own || of["gives"]["hits"].is_null())
            && !is_shot_by_more;
        let mut is_launched = is_shot_by_more;
        for (key, play) in pairs(self.of.plays) {
            let launches = play["launches"].as_array().into_iter().flatten().filter(|of| of[1] == number);
            for (frame, when) in launches.filter_map(|of| Some((of[0].as_i64()?, &of[2]))) {
                is_launched = true;
                let when = when.as_array().into_iter().flatten().chain(&of_its_target).cloned().collect();
                let Some(asks) = self.asks_beside(&when, key, &frame.into(), family) else { continue };
                let presses = self.there.iter().filter(|of| of.plays.contains(key)).map(|of| of.name.clone());
                let presses: BTreeSet<String> = presses.collect();
                if presses.is_empty() {
                    out.unplayed.insert(key.clone());
                    continue;
                }
                let is_in_it = frame > 0 && Some(frame) <= play["endSkill"].as_i64();
                let what = format!("{id} by bullet {bullet} at {frame} of {key}");
                let at = self.comes_at(key).filter(|_| is_plain && is_in_it);
                match (at.map(|from| At::Later(from + frame, to_target)), asks) {
                    (Some(at), Some(asks)) if asks.is_empty() => out.at.entry(at).or_default().extend(presses),
                    (Some(at), Some(asks)) => {
                        out.asked_told.insert(what);
                        let given = out.asked.entry((at, asks)).or_default();
                        given.extend(presses.into_iter().map(|press| (press, 1)));
                    }
                    _ => {
                        out.later.insert(what);
                    }
                }
            }
        }
        if !is_launched {
            out.loose.insert(format!("{id} by bullet {bullet}"));
        } else if is_shot_by_more {
            out.later.insert(format!("{id} by bullet {bullet}"));
        }
    }
    // The presses that give a row as they play, by when they do.
    fn giving(&self, id: i64, family: &[i64]) -> Giving {
        let mut out = Giving::default();
        for bullet in self.shot(id) {
            self.launched(id, bullet, family, &mut out);
        }
        for (key, play) in pairs(self.of.plays) {
            let gives = &play["gives"];
            if !mentions(gives, &[id]) && !mentions(&play["hits"], &[id]) {
                continue;
            }
            let presses: BTreeSet<&str> =
                self.there.iter().filter(|of| of.plays.contains(key)).map(|of| of.name.as_str()).collect();
            // A move of another mode's, or one the kit has no press for.
            if presses.is_empty() {
                out.unplayed.insert(key.clone());
                continue;
            }
            let starts = play["starts"].as_i64().unwrap_or(0);
            let from = self.comes_at(key);
            let at_cast = (starts == 0).then(|| At::frame(from.unwrap_or(0)));
            let mut times: BTreeMap<At, i64> = BTreeMap::new();
            let mut asked_times: BTreeMap<(At, Vec<String>), i64> = BTreeMap::new();
            let mut add = |at: Option<At>, what: String| match at {
                Some(at) => {
                    *times.entry(at.clone()).or_default() += 1;
                    for press in &presses {
                        let n = out.times.entry((at.clone(), press.to_string())).or_default();
                        *n = times[&at].max(*n);
                        out.at.entry(at.clone()).or_default().insert(press.to_string());
                    }
                }
                None => {
                    out.later.insert(format!("{id} {what} of {key}"));
                }
            };
            // A montage that the skill picks on the way does not start it again.
            let is_begun = |of: &There| {
                let first = of.plays.first().filter(|first| *first != key);
                first.is_some_and(|first| mentions(&self.of.plays[first]["gives"]["start"], &[id]))
            };
            let is_start = !self.there.iter().filter(|of| of.plays.contains(key)).all(is_begun);
            let at_start = gives["start"].as_array().into_iter().flatten().filter(|of| is_start && **of == id);
            for of in at_start {
                add(at_cast.clone(), format!("with {of}"));
            }
            for _ in gives["end"].as_array().into_iter().flatten().filter(|of| **of == id) {
                add(Some(At::End), String::new());
            }
            if mentions(&gives["while"], &[id]) {
                let lasts = self.of.buffs[id.to_string()]["seconds"].as_f64();
                let outlasts =
                    lasts.is_none_or(|of| i64::from(super::frames_in(of)) >= play["endSkill"].as_i64().unwrap_or(0));
                let is_whole = at_cast.as_ref() == Some(&At::Cast) && outlasts;
                add(is_whole.then_some(At::Along), "while it plays".into());
            }
            for of in gives["held"].as_array().into_iter().flatten().filter(|of| of[2] == id) {
                let hits = play["hits"].as_array().into_iter().flatten().map(|hit| hit["hitFrame"].as_i64());
                let has_hits = || hits.clone().next().is_some() && hits.clone().all(|at| at < of[1].as_i64());
                let is_whole = at_cast.as_ref().is_none_or(|at| *at == At::Cast)
                    && of[0] == starts
                    && (of[1].as_i64() >= play["endSkill"].as_i64() || has_hits())
                    && of.get(3).is_none();
                add(is_whole.then_some(At::Along), format!("from {} to {}", of[0], of[1]));
            }
            let mut given = Vec::new();
            let places = gives["at"].as_array().into_iter().flatten().enumerate();
            for (place, of) in places.filter(|(_, of)| of[1] == id) {
                let Some(asks) = self.asks_beside(&of[2], key, &of[0], family) else { continue };
                // The press has it with its own.
                if let Some(frame) = of[0].as_i64().filter(|frame| *frame > 0) {
                    match self.is_paid(id, key, frame) {
                        Some(true) => {
                            out.paid.insert(key.clone());
                            continue;
                        }
                        Some(false) => (),
                        None => {
                            add(None, "in place of a gain".into());
                            continue;
                        }
                    }
                }
                let at = match of[0].as_i64() {
                    Some(0) => at_cast.clone(),
                    // The press may be left on its last frame, ahead of what that frame does.
                    Some(frame) if frame > 0 && from.is_some() && play["endSkill"] == frame => Some(At::End),
                    Some(frame) if frame > 0 => from.map(|from| At::Later(from + frame, false)),
                    _ => None,
                };
                if let Some((at, asks)) = at.clone().zip(asks.clone()) {
                    let frame = if let At::Later(frame, _) = at { frame } else { 0 };
                    for press in self.there.iter().filter(|press| press.plays.contains(key)) {
                        let nth = press.plays.iter().position(|of| of == key).unwrap();
                        let known = out.places.entry((at.clone(), asks.clone(), press.name.clone()));
                        known.or_insert((frame, nth, place));
                    }
                }
                given.push((at, asks, format!("at {}", of[0])));
            }
            for of in gives["on"].as_array().into_iter().flatten().filter(|of| of[1] == id) {
                let Some(asks) = self.asks_beside(&of[2], key, &of[0], family) else { continue };
                given.push((
                    (of[0] == json!([["ability ends"]])).then_some(At::End),
                    asks,
                    format!("on {}", short(&of[0])),
                ));
            }
            let hits: Vec<&Value> = play["hits"].as_array().into_iter().flatten().collect();
            for hit in hits.iter().filter(|hit| mentions(&hit["gives"], &[id])) {
                let Some(asks) = self.asks_beside(&hit["gives"]["when"], key, &hit["hitFrame"], family) else {
                    continue;
                };
                // Told by its damage row, where no hit beside it has the same and gives none.
                let is_alone = hits.iter().all(|of| of["damage"] != hit["damage"] || mentions(&of["gives"], &[id]));
                let is_plain = pairs(&hit["gives"]).all(|(whom, of)| whom != "inside" || !mentions(of, &[id]));
                let to_target = mentions(&hit["gives"]["target"], &[id]);
                let at = At::Hit(hit["damage"].as_i64().unwrap_or(0), to_target);
                given.push(((is_alone && is_plain).then_some(at), asks, "on a hit".into()));
            }
            for (at, asks, what) in given {
                match (at, asks) {
                    (at, Some(asks)) if asks.is_empty() => add(at, what),
                    (Some(at), Some(asks)) => {
                        out.asked_told.insert(format!("{id} {what} of {key}"));
                        *asked_times.entry((at, asks)).or_default() += 1;
                    }
                    _ => add(None, what),
                }
            }
            for (asked, times) in asked_times {
                for press in &presses {
                    let n = out.asked.entry(asked.clone()).or_default().entry(press.to_string()).or_default();
                    *n = times.max(*n);
                }
            }
        }
        out
    }
    // What answers with a row, through those that only lead to it: rows and passives by their table, and the rows plays give.
    fn roots(&self, id: i64, family: &[i64], deep: u8, unsaid: &mut Vec<String>) -> Roots {
        let mut roots = Roots::default();
        if pairs(self.of.plays).any(|(_, play)| mentions(&play["gives"], &[id]) || mentions(&play["hits"], &[id]))
            || self.shot(id).next().is_some()
        {
            roots.played.insert(id);
        }
        let gives = |row: &Value| mentions(&row["gives"], &[id]);
        for of in pairs(self.of.passives).filter(|(_, row)| gives(row) && !is_unheard_of(row)).map(|(of, _)| of) {
            let is_held = |(holder, row): &(&String, &Value)| {
                mentions(&row["passives"], &[of.parse().unwrap_or(0)]).then(|| holder.parse().unwrap_or(0))
            };
            let holders: Vec<i64> = pairs(self.of.buffs).filter_map(|of| is_held(&of)).collect();
            roots.answers.push(("passives", of.parse().unwrap_or(0), holders));
        }
        for (of, row) in pairs(self.of.buffs).filter(|(of, row)| **of != id.to_string() && !is_unheard_of(row)) {
            let of: i64 = of.parse().unwrap_or(0);
            let mut open = GIVING.iter().filter(|field| !["gives", "overflows", "runsOut", "cutShort"].contains(field));
            if open.any(|field| mentions(&row[*field], &[id])) {
                unsaid.push(format!("{id} as {of} has it"));
            }
            let is_the_kits = !self.alone && self.standing(&[format!("buff({of})")]).is_some();
            let is_left = BEFALLS.iter().any(|(field, _)| mentions(&row[*field], &[id]));
            if is_left && is_the_kits {
                unsaid.push(format!("{id} as {of} has it"));
            } else if is_left && deep > 0 {
                let more = self.roots(of, family, deep - 1, unsaid);
                roots.played.extend(more.played);
                roots.answers.extend(more.answers);
            }
            if !gives(row) || deep == 0 {
                continue;
            }
            if row["on"].is_null() {
                let clauses = row["needs"].as_array().into_iter().flatten();
                let open = clauses.filter(|clause| !self.is_settled(clause, family));
                unsaid.extend(open.map(|clause| format!("{of} `needs` {}", short(clause))));
                unsaid.extend((!row["when"].is_null()).then(|| format!("{of} `when`")));
                let more = self.roots(of, family, deep - 1, unsaid);
                roots.played.extend(more.played);
                roots.answers.extend(more.answers);
            } else {
                roots.answers.push(("buffs", of, vec![of]));
            }
        }
        roots
    }
    // A row its node alone lets through, as the plays that give it do so. What else answers with it is `answers`.
    fn let_through(&mut self, id: i64, node: &Node, answers: &mut Answers, to: &mut Parts) {
        let mut unsaid = Vec::new();
        let roots = self.roots(id, node.family, 4, &mut unsaid);
        // This piece gives it already, and nothing else does.
        if self.seen.contains(&id) && roots.played.is_empty() && roots.answers.is_empty() {
            to.unsaid.append(&mut unsaid);
            return;
        }
        let is_direct = roots.played.len() == 1 && roots.played.contains(&id);
        if unsaid.is_empty() && roots.answers.is_empty() && (is_direct || roots.played.is_empty()) {
            return self.by_plays(id, id, node.part, node.name, node.family, to);
        }
        to.unsaid.append(&mut unsaid);
        for of in roots.played {
            self.by_plays(of, id, node.part, node.name, node.family, to);
        }
        for (table, of, holders) in roots.answers {
            let (_, gives) = answers.entry((table, of)).or_insert((holders, Vec::new()));
            if !gives.contains(&id) {
                gives.push(id);
            }
        }
    }
    // A row or a passive that gives these, for as much of what it does as is the node's.
    fn answer_with(&mut self, table: &str, of: i64, holders: &[i64], gives: &[i64], node: &Node, to: &mut Parts) {
        let mut row = if table == "buffs" { &self.of.buffs } else { &self.of.passives }[of.to_string()].clone();
        let is_worn = |holder: &i64| {
            node.family.contains(holder) || ids(&self.of.nodes["born"]["rows"]).iter().any(|(born, _)| born == holder)
        };
        let sleeps = |holder: &&i64| {
            let mut works = self.of.buffs[holder.to_string()]["works"].as_array().into_iter().flatten();
            works.any(|clause| !self.is_settled(clause, node.family))
        };
        let worn: Vec<&i64> = holders.iter().filter(|holder| is_worn(holder)).collect();
        let mut awake = Vec::new();
        if !worn.is_empty() && worn.iter().all(sleeps) {
            let holder = &self.of.buffs[worn[0].to_string()];
            match self.awake(*worn[0], holder, node, &mut to.unsaid) {
                Some(asks) => awake = asks,
                None => return gives.iter().for_each(|id| self.leave(id, "never so in a fight")),
            }
            awake.extend(self.sleeps(holder).then(|| format!("crate::buffs::B{}.works({})", self.of.id, worn[0])));
        }
        if worn.is_empty() {
            let held: Vec<String> = holders.iter().map(|of| format!("buff({of})")).collect();
            if self.standing(&held).is_some() {
                let asked = row["when"].as_array().cloned().unwrap_or_default();
                row["when"] = asked.into_iter().chain([serde_json::json!(["held", held])]).collect();
            } else {
                to.unsaid.push(self.no_giver(*holders.first().unwrap_or(&of)));
                row["when"] = serde_json::json!([["never"]]);
            }
        }
        row["gives"] = serde_json::json!(gives);
        for field in ["takes", "gains", "plays"] {
            row[field] = Value::Null;
        }
        self.answer(of, &row, table, &awake, node, to);
        self.leave_told(of, holders, gives, &to.unsaid);
    }
    // What is given by a row that is told goes with it.
    fn leave_told(&mut self, of: i64, holders: &[i64], gives: &[i64], unsaid: &[String]) {
        let is_told = numbers(unsaid).any(|told| told == of || holders.contains(&told));
        for id in gives.iter().filter(|_| is_told) {
            self.left.entry(id.to_string()).or_insert("what gives it is told");
        }
    }
    // Whether the state of the Outro leaves it to whoever takes over, as the Intro ends that.
    fn is_left_by_outro(&self, id: i64) -> bool {
        ids(&self.of.nodes["outro"]["rows"]).iter().any(|(state, _)| {
            let row = &self.of.buffs[state.to_string()];
            is_handed_over(row) && row["needs"].is_null() && mentions(&row["runsOut"], &[id])
        })
    }
    fn no_giver(&self, id: i64) -> String {
        let rows = pairs(self.of.buffs).filter(|(of, _)| **of != id.to_string()).chain(pairs(self.of.passives));
        let gives = |row: &Value| GIVING.iter().chain(&["passives", "also"]).any(|field| mentions(&row[*field], &[id]));
        let mut plays = pairs(self.of.plays).map(|(_, play)| play);
        let is_there = rows.map(|(_, row)| row).any(gives)
            || plays.any(|play| mentions(&play["gives"], &[id]) || mentions(&play["hits"], &[id]))
            || self.shot(id).next().is_some();
        if is_there { format!("what gives {id}") } else { format!("{id} has no giver in the data") }
    }
    // What plays give as `of`, which is or leads to `id`.
    fn by_plays(&mut self, of: i64, id: i64, part: &str, name: &str, family: &[i64], to: &mut Parts) {
        let (root, mut giving) = (of, self.giving(of, family));
        // Where a press gives it for this alone, one that gives it to anyone is none of this.
        let anyway = if family.is_empty() { BTreeMap::new() } else { self.giving(of, &[]).at };
        let is_anyway = |at: &At, press: &String| anyway.get(at).is_some_and(|of| of.contains(press));
        if giving.at.iter().any(|(at, of)| of.iter().any(|press| !is_anyway(at, press))) {
            giving.at.iter_mut().for_each(|(at, of)| of.retain(|press| !is_anyway(at, press)));
            giving.at.retain(|_, of| !of.is_empty());
        }
        if !giving.paid.is_empty() && giving.at.is_empty() && giving.asked.is_empty() && giving.later.is_empty() {
            return self.leave(id, "its press pays it");
        }
        if giving.at.is_empty() && giving.asked.is_empty()
            || !self.alone && self.standing(&[format!("buff({id})")]).is_some()
        {
            giving.later.append(&mut giving.loose);
        }
        to.unsaid.extend(std::mem::take(&mut giving.loose));
        // What the kit has it as can be more than this one row.
        let is_asked = !giving.asked.is_empty();
        let is_later = is_asked || giving.at.keys().any(|at| matches!(at, At::Later(..)));
        let stands = |id: i64| self.standing(&[format!("buff({id})")]).is_some();
        let leads_to_its = || ids(&self.of.buffs[id.to_string()]["gives"]).iter().any(|(given, _)| stands(*given));
        if !self.alone && (is_later && stands(id) || is_asked && leads_to_its()) {
            return self.leave(id, "the kit's own");
        }
        let is_never = giving.at.is_empty() && giving.asked.is_empty();
        if is_never || !giving.later.is_empty() {
            // This piece gives it already, and a play no press has does too.
            if !self.seen.insert(id) && is_never && giving.later.is_empty() {
                return;
            }
            // A press of the kit's gives it.
            if !self.alone && self.standing(&[format!("buff({id})")]).is_some() {
                return self.leave(id, "the kit's own");
            }
            if is_never && giving.later.is_empty() && self.is_left_by_outro(id) {
                let gift = serde_json::json!({ "on": "outro", "gives": [id], "to": "taker" });
                return self.answer(id, &gift, "buffs", &[], &Node { part, name, family }, to);
            }
            to.unsaid.extend((is_never && giving.later.is_empty()).then(|| self.no_giver(id)));
            to.unsaid.extend(giving.later);
            return;
        }
        let row = &self.of.buffs[id.to_string()];
        let at_cast: BTreeSet<&str> = [At::Cast, At::Along]
            .iter()
            .flat_map(|at| giving.at.get(at).into_iter().flatten())
            .map(String::as_str)
            .collect();
        let pays_on = |asked: &Value| {
            let skills = || asked.as_array().unwrap()[1..].iter().filter_map(Value::as_i64);
            asked[0] == "skill" && skills().flat_map(|skill| self.presses(skill)).all(|press| at_cast.contains(press))
        };
        // It is there for all that it pays on, so it may as well always be.
        if of == id && row["on"].is_null() && row["when"].as_array().into_iter().flatten().any(pays_on) {
            return self.row(id, part, name, family, to);
        }
        // Where every press that deals by a row gives it, the rows say who.
        let mut landing: BTreeMap<bool, BTreeSet<i64>> = BTreeMap::new();
        giving.at.keys().for_each(|at| {
            if let At::Hit(row, to_target) = at {
                landing.entry(*to_target).or_default().insert(*row);
            }
        });
        let deals = |of: &There, rows: &BTreeSet<i64>| {
            let hits = of.plays.iter().flat_map(|key| self.of.plays[key]["hits"].as_array().into_iter().flatten());
            hits.filter(|hit| rows.contains(&hit["damage"].as_i64().unwrap_or(0)))
                .all(|hit| mentions(&hit["gives"], &[root]))
        };
        landing.retain(|_, rows| self.there.iter().all(|of| deals(of, rows)));
        for (to_target, rows) in &landing {
            let asked: Vec<Value> =
                ["damage".into()].into_iter().chain(rows.iter().map(|row| Value::from(*row))).collect();
            let mut gift = serde_json::json!({ "on": "lands", "when": [asked], "gives": [id] });
            if *to_target {
                gift["to"] = "target".into();
            }
            self.answer(id, &gift, "buffs", &[], &Node { part, name, family }, to);
        }
        let asked = giving.asked.into_iter().map(|(of, presses)| (of, presses.into_keys().collect()));
        for ((at, asks), presses) in giving.at.into_iter().map(|(at, of)| ((at, Vec::new()), of)).chain(asked) {
            if asks.is_empty() && matches!(at, At::Hit(_, to_target) if landing.contains_key(&to_target)) {
                continue;
            }
            let asked: Vec<Value> = ["press".into()].into_iter().chain(presses.into_iter().map(Value::from)).collect();
            let gift = match at {
                At::Cast => serde_json::json!({ "on": "cast", "when": [asked], "gives": [id] }),
                At::Later(frame, to_target) => {
                    let mut gift = serde_json::json!({ "on": "cast", "at": frame, "when": [asked], "gives": [id] });
                    if to_target {
                        gift["to"] = "target".into();
                    }
                    gift
                }
                At::End => serde_json::json!({ "on": "end", "when": [asked], "gives": [id] }),
                At::Hit(row, to_target) => {
                    let mut gift =
                        serde_json::json!({ "on": "lands", "when": [asked, ["damage", row]], "gives": [id] });
                    if to_target {
                        gift["to"] = "target".into();
                    }
                    gift
                }
                At::Along => {
                    let when = self.when(&serde_json::json!([asked]), "cast", family, &mut to.unsaid);
                    let known = ["stats", "when", "works", "needs", "seconds"];
                    self.along(id, &when, &known, &Node { part, name, family }, to);
                    continue;
                }
            };
            self.answer(id, &gift, "buffs", &asks, &Node { part, name, family }, to);
        }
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
        if !to.is_given {
            self.said.insert(id);
        }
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
                    | "once"
                    | "converts"
                    | "expiresBy"
                    | "lostOnSwap"
                    | "works"
                    | "needs"
                    | "passives"
                    | "team"
                    | "also"
                    | "nothing"
                    | "ends"
                    | "by"
                    | "about"
                    | "period"
                    | "ticksAtOnce"
                    | "waking"
            ) || matches!(field.as_str(), "overflows" | "emptiedBySpill" | "runsOut" | "cutShort")
                && to.is_given
                || field == "attributes" && row[field].as_array().unwrap().iter().all(is_hers_to_take)
                || field == "with" && ids(&row[field]).iter().all(|(id, _)| family.contains(id))
                || field == "whileThere" && row["on"] == "bar"
                || field == "keepsTime" && to.is_given
                || ANSWERS.contains(&field.as_str());
            if !is_known && !matches!(field.as_str(), "starts" | "spends") {
                to.unsaid.push(format!("{id} `{field}`"));
            }
        }
        // Put up again it has as many as at first, where that is its most.
        if !row["starts"].is_null() && row["starts"] != row["stacks"] {
            to.unsaid.push(format!("{id} `starts`"));
        }
        let spends = row["spends"].as_i64().zip(to.named.clone());
        if !row["spends"].is_null() && spends.is_none() {
            to.unsaid.push(format!("{id} `spends`"));
        }
        if row["cooldown"].is_f64() | row["cooldown"].is_i64() && row["on"].is_null() {
            to.unsaid.push(format!("{id} `cooldown`"));
        }
        to.unsaid.extend(self.open(id, family, to.is_given));
        // What it asks for to work that its own table has no word for is asked of all it does.
        let node = Node { part, name, family };
        let is_so = |ask: &str, is: &dyn Fn(&Value) -> bool| row[ask].as_array().into_iter().flatten().any(is);
        let never = |clause: &Value| self.never_is(clause, &[]);
        if is_so("works", &never) || is_so("needs", &never) || is_so("ends", &|clause| self.is_settled(clause, &[])) {
            // What is left of it as the fight starts goes by what she did before.
            if row["on"] == "tick" && !(row["gives"].is_null() && row["gains"].is_null()) {
                to.unsaid.push(format!("{id} ticks before the fight"));
            }
            return self.leave(id, "never so in a fight");
        }
        let Some(awake) = self.awake(id, row, &node, &mut to.unsaid) else {
            return self.leave(id, "never so in a fight");
        };
        self.write(id);
        let pays = !paid(row).is_empty();
        let mut asks = row["works"].as_array().into_iter().flatten();
        let sleeps = self.sleeps(row) && asks.any(|clause| !self.is_settled(clause, family));
        for of in row["converts"].as_array().into_iter().flatten() {
            let mut when = self.when(&row["when"], "", family, &mut to.unsaid);
            when.extend(awake.iter().cloned());
            if sleeps {
                when.push(format!("crate::buffs::B{}.works({id})", self.of.id));
            }
            match convert(of, row["team"] == true, &all_of(when)) {
                Some(of) if row["stacks"].is_null() => {
                    to.converts.push(of);
                    self.write(format!("{id} converts"));
                }
                _ => to.unsaid.push(format!("{id} converts {}", short(of))),
            }
        }
        let from = to.changes.len();
        if pays {
            let mut when =
                if row["on"].is_null() { self.when(&row["when"], "", family, &mut to.unsaid) } else { vec![] };
            when.extend(awake.iter().cloned());
            let when = all_of(when);
            if let (Some((n, named)), true) = (&spends, row["on"].is_null()) {
                let spent = format!("Change {{ when: {when}{WHEN_ENDS}takes: &[own(&{named}).n({n})], ..CHANGE }}");
                to.changes.push(("after_hit", spent, None));
            }
            to.pays.push((id.to_string(), when, sleeps));
            self.write(format!("{id} stats"));
        }
        if !row["on"].is_null() {
            let before = to.changes.len();
            self.answer(id, row, "buffs", &awake, &node, to);
            if let Some((n, named)) = spends {
                match &to.changes[before..] {
                    [(side, one, _)] if !one.contains("takes: ") => {
                        let spent = one.replace("..CHANGE }", &format!("takes: &[own(&{named}).n({n})], ..CHANGE }}"));
                        let side = *side;
                        to.changes.truncate(before);
                        to.changes.push((side, spent, None));
                    }
                    _ => to.unsaid.push(format!("{id} `spends`")),
                }
            }
        }
        let before = if row["on"].is_null() { to.changes.len() } else { from };
        for (passive, _) in ids(&row["passives"]) {
            let of = &self.of.passives[passive.to_string()];
            to.rows.push(format!("passive({passive})"));
            if is_unheard_of(of) {
                self.leave(format!("passive {passive}"), "set off by what no fight has");
                continue;
            }
            self.write(format!("passive {passive}"));
            if of.is_null() {
                to.unsaid.push(format!("passive {passive}, which is not in `passives/`"));
                continue;
            }
            let is_known = |field: &str| matches!(field, "nothing" | "by" | "about") || ANSWERS.contains(&field);
            for (field, _) in pairs(of).filter(|(field, _)| !is_known(field)) {
                to.unsaid.push(format!("passive {passive} `{field}`"));
            }
            self.answer(passive, of, "passives", &awake, &node, to);
        }
        if sleeps {
            to.changes[before..].iter_mut().for_each(|(.., row)| *row = Some(id));
        }
        self.taken(id, row, to);
        if let Some(named) = to.named.clone() {
            self.spill(id, row, &named, &node, to);
        }
    }
    // What it does as it is given past its most or ends, whether it is awake or not.
    fn spill(&mut self, id: i64, row: &Value, named: &str, node: &Node, to: &mut Parts) {
        for (field, side) in BEFALLS {
            let mut acts = Vec::new();
            if !row[field].is_null() {
                let gives = serde_json::json!({ "gives": row[field] });
                let on = if row["team"] == true { Holder::Team } else { Holder::Own };
                self.act(id, &gives, on, Holder::Own, &[], node, 4, &mut acts, &mut to.unsaid);
            }
            if side == "at_full" && row["emptiedBySpill"] == true {
                let holder = Holder::Own.word(row["team"] == true);
                acts.push(Act { takes: vec![format!("{holder}(&{named})")], ..Act::default() });
            }
            // Its time can end within a stride of the clock, where a play has no frame to start on.
            if side == "at_lapse" && acts.iter().any(|act| !act.plays.is_empty()) {
                to.unsaid.push(format!("{id} plays as it runs out"));
            }
            to.changes.extend(acts.iter().map(|act| (side, act.code(&[]), None)));
        }
    }
    // What a row asks to work that its table has no word for: `None` where that is never so.
    fn awake(&mut self, id: i64, row: &Value, node: &Node, unsaid: &mut Vec<String>) -> Option<Vec<String>> {
        let mut awake = Vec::new();
        for clause in row["works"].as_array().into_iter().flatten() {
            if !self.is_tied(clause) {
                awake.extend(self.clause(id, "works", clause, Holder::Own, node, unsaid)?);
            }
        }
        Some(awake)
    }
    // What a row or a passive does as it is set off.
    fn answer(&mut self, id: i64, row: &Value, table: &str, awake: &[String], node: &Node, to: &mut Parts) {
        let Node { part, name, family } = *node;
        let on = row["on"].as_str().unwrap_or("nothing");
        let by_all = row["by"] == "team";
        let side = match on {
            "cast" | "outro" | "intro" | "echo" if by_all => "at_every_cast",
            "cast" | "outro" | "intro" | "echo" => "at_cast",
            "hit" | "damage" | "inflicts" | "shield" if by_all => "at_every_hit",
            "inflicts" => "grants",
            "hit" | "damage" => "after_hit",
            "lands" => "at_hit",
            "end" if !by_all => "at_end",
            "tick" if table == "buffs" => "tick",
            // The last one is behind it.
            "fight ends" | "fight begins" => "at_start",
            "tag" | "untag" if row["about"] == serde_json::json!([IN_FIGHT]) => "at_start",
            "bar" if row["whileThere"] == true && row["by"].is_null() => {
                return self.along_a_bar(id, row, awake, node, to);
            }
            _ => {
                to.unsaid.push(format!("{id} on `{on}`"));
                return;
            }
        };
        if !row["by"].is_null() && !by_all {
            to.unsaid.push(format!("{id} by {}", row["by"]));
        }
        let mut when = self.when(&row["when"], on, family, &mut to.unsaid);
        // What answers later asks the rest on its own frame.
        let mut then = Vec::new();
        (if row["at"].is_null() { &mut when } else { &mut then }).extend(awake.iter().cloned());
        if on == "inflicts" {
            let put_up: Option<Vec<String>> = ids(&row["about"]).iter().map(|(of, _)| status(*of)).collect();
            match put_up.filter(|of| !of.is_empty()) {
                Some(of) => {
                    let word = if by_all { "Applied" } else { "Inflicts" };
                    when.push(format!(
                        "Trigger::{word}(&[{}])",
                        of.iter().map(|of| format!("&{of}")).collect::<Vec<_>>().join(", ")
                    ));
                }
                None => to.unsaid.push(format!("{id} about {}", row["about"])),
            }
        } else if !row["about"].is_null() && side != "at_start" {
            to.unsaid.push(format!("{id} `about`"));
        }
        when.extend((on == "shield").then(|| "Trigger::Applied(&[&crate::engine::mechanics::SHIELD])".into()));
        let own_cast = [("outro", "Outro"), ("intro", "Intro"), ("echo", "Echo")].into_iter().find(|(of, _)| *of == on);
        when.extend(own_cast.map(|(_, cast)| format!("Trigger::Cast(&[Cast::{cast}])")));
        let mut acts = Vec::new();
        let node = Node { part, name, family: &[family, &[id]].concat() };
        let doer = if by_all { Holder::Actor } else { Holder::Own };
        if side == "at_start" && !["fight begins", "tag"].contains(&on) {
            for (taken, _) in ids(&row["takes"]) {
                self.leave(format!("{id} takes {taken}"), "before the fight");
            }
            self.before(id, row, &node, 4, &mut acts, &mut to.unsaid);
            acts.iter_mut().for_each(|act| act.takes.clear());
            acts.retain(|act| !act.is_empty());
        } else {
            self.act(id, row, Holder::Own, doer, &[], &node, 4, &mut acts, &mut to.unsaid);
        }
        acts.retain(|act| all_of([&when[..], &then, &act.asks].concat()) != NEVER_SO);
        if acts.is_empty() {
            return;
        }
        if side != "at_start" && !(row["cooldown"].is_null() && row["cooldownPerTarget"].is_null()) {
            let cooldown = self.cooldown(name, id, if table == "buffs" { "buff" } else { "passive" });
            when.push(format!("Trigger::Not(&Trigger::Held(&{cooldown}))"));
            let gift = format!("own(&{cooldown})");
            // It runs from the answer, whatever of it comes to something, and keeps none of it out.
            match &mut acts[..] {
                [one] if one.asks.is_empty() => one.gives.insert(0, gift),
                _ => acts.push(Act { gives: vec![gift], ..Act::default() }),
            }
        }
        if side == "tick" {
            to.ticks.push(id);
        }
        let code = |act: &Act| {
            let Some(frame) = row["at"].as_i64() else { return act.code(&when) };
            let mut asks = then.clone();
            asks.extend(act.asks.iter().filter(|ask| !then.contains(ask)).cloned());
            let asks = if asks.is_empty() { String::new() } else { format!("then: {}, ", all_of(asks)) };
            let later = format!("{WHEN_ENDS}at: {frame}, {asks}");
            Act { asks: Vec::new(), ..act.clone() }.code(&when).replacen(WHEN_ENDS, &later, 1)
        };
        // What goes by a status put up asks as the hit lands, and not past its damage.
        let is_status = |gift: &String| STATUSES.iter().any(|(row, _)| status(*row).as_deref() == Some(held_by(gift)));
        let puts_up = |act: &Act| side == "after_hit" && act.gives.iter().any(is_status);
        let side_of = |act: &Act| if puts_up(act) { "at_hit" } else { side };
        to.changes.extend(acts.iter().map(|act| (side_of(act), code(act), None)));
    }
    // What a row gives for as long as a bar stands somewhere pays where it does.
    fn along_a_bar(&mut self, id: i64, row: &Value, awake: &[String], node: &Node, to: &mut Parts) {
        let mut when = self.when(&row["when"], "", node.family, &mut to.unsaid);
        when.extend(awake.iter().cloned());
        for (given, _) in ids(&row["gives"]) {
            self.write(format!("{id} gives {given}"));
            self.along(given, &when, &["stats", "when", "works", "needs"], node, to);
        }
    }
    // A buff that is there just as long as what it pays by, as more of what the piece pays.
    fn along(&mut self, id: i64, when: &[String], known: &[&str], node: &Node, to: &mut Parts) {
        let row = &self.of.buffs[id.to_string()];
        self.seen.insert(id);
        if self.is_idle(id) {
            return self.leave(id, "nothing goes by it");
        }
        if !pairs(row).all(|(field, _)| known.contains(&field.as_str())) || paid(row).is_empty() {
            to.unsaid.push(format!("{id} while it is there"));
            return;
        }
        let asks = self.needs(id, Holder::Own, node, &mut to.unsaid);
        let Some((asks, awake)) = asks.zip(self.awake(id, row, node, &mut to.unsaid)) else {
            return self.leave(id, "never so in a fight");
        };
        let own = self.when(&row["when"], "", node.family, &mut to.unsaid);
        to.rows.push(format!("buff({id})"));
        to.pays.push((id.to_string(), all_of([when, &asks, &awake, &own].concat()), self.sleeps(row)));
        self.write(id);
        self.write(format!("{id} stats"));
    }
    // The effect that is there while a row or a passive waits, one and the same for every way that sets it off.
    fn cooldown(&mut self, of: &str, id: i64, kind: &str) -> String {
        let name = format!("{of}_{id}_COOLDOWN");
        let table = if kind == "buff" { "crate::buffs::B" } else { "crate::cooldowns::P" };
        let code = format!("rows: rows(&[{kind}({id})]), duration: {table}{}.cooldown({id}), ..BUFF", self.of.id);
        if self.out.iter().all(|piece| piece.name != name) {
            self.out.push(Piece { name: name.clone(), code, unsaid: vec![], is_idle: false, left: vec![] });
        }
        name
    }
    // What is left as a fight starts of what the last one's end sets off: whatever has a time has run out.
    fn before(&mut self, id: i64, row: &Value, node: &Node, deep: u8, acts: &mut Vec<Act>, unsaid: &mut Vec<String>) {
        let (gone, stay): (Vec<_>, Vec<_>) = ids(&row["gives"]).into_iter().partition(|(given, _)| {
            let of = &self.of.buffs[given.to_string()];
            let ends_in_fight = |clause: &Value| {
                let mut asked = pairs(clause).filter(|(kind, _)| *kind != "of");
                asked.all(|(kind, of)| kind == "any" || kind == "all" && of.as_array().is_some_and(|of| of.len() == 1))
                    && self.is_settled(clause, &[])
            };
            !of["seconds"].is_null() || of["ends"].as_array().into_iter().flatten().any(ends_in_fight)
        });
        let of = |all: Vec<(i64, i64)>| all.into_iter().map(|(id, n)| serde_json::json!([id, n])).collect::<Vec<_>>();
        let left = serde_json::json!({ "gives": of(stay), "gains": row["gains"], "to": row["to"] });
        self.act(id, &left, Holder::Own, Holder::Own, &[], node, deep, acts, unsaid);
        for (given, _) in gone {
            self.seen.insert(given);
            self.leave(format!("{id} gives {given}"), "over before the fight");
            self.leave(given, "over before the fight");
            let of = self.of.buffs[given.to_string()].clone();
            if deep == 0 || !of["gains"].is_null() || !of["when"].is_null() || !of["passives"].is_null() {
                unsaid.push(format!("{given} before the fight"));
                continue;
            }
            // Its ticks, and what it leaves behind.
            for field in ["gives", "runsOut", "cutShort"] {
                if !of[field].is_null() {
                    let left = serde_json::json!({ "gives": of[field] });
                    self.before(given, &left, node, deep - 1, acts, unsaid);
                }
            }
        }
    }
    // What a row does at once, and what the rows do that it gives and nobody holds.
    fn act(
        &mut self,
        id: i64,
        row: &Value,
        on: Holder,
        // Who set it off.
        doer: Holder,
        asks: &[String],
        node: &Node,
        deep: u8,
        acts: &mut Vec<Act>,
        unsaid: &mut Vec<String>,
    ) {
        let on = match row["to"].as_str() {
            None if row["to"].is_null() => on,
            Some("target") => Holder::Enemy,
            Some("giver") => Holder::Own,
            Some("attacker") => doer,
            Some("team") => Holder::Team,
            Some("next" | "incoming") => Holder::Next,
            // As the state of the Outro has them.
            Some("taker") => Holder::Qte,
            // Where its hits go.
            Some("aimed at")
                if on == Holder::Qte || ["takes", "gives", "gains"].iter().all(|of| row[*of].is_null()) =>
            {
                on
            }
            _ => {
                unsaid.push(format!("{id} `to` {}", row["to"]));
                return;
            }
        };
        let mut own = Act { asks: asks.to_vec(), ..Act::default() };
        for gain in row["gains"].as_array().into_iter().flatten() {
            match self.moved(gain, |bar| self.kit.bar(bar)) {
                // No change moves the bars of who comes in.
                Some(act) if on == Holder::Qte && !act.is_empty() => {
                    unsaid.push(format!("who gains {}", act.gains.join(", ")));
                }
                Some(act) if !act.is_empty() => {
                    own.add(act);
                    self.write(format!("{id} gains"));
                }
                _ => unsaid.push(format!("{id} gains {gain}")),
            }
        }
        for played in row["plays"].as_array().into_iter().flatten() {
            let key = play_key(played);
            if on == Holder::Qte {
                match self.shots.iter().find(|(of, _)| *of == key) {
                    Some((_, press)) if self.kit.has(press) => own.plays.push(format!("&super::{press}")),
                    Some((_, press)) => own.plays.push(format!("&{press}")),
                    None => self.leave(format!("{id} plays {key}"), "no hit"),
                }
                self.write(format!("{id} plays"));
                continue;
            }
            let mut presses = self.kit.plays().into_iter().chain(self.kit.plays_apart());
            let itself = presses.find(|(of, _)| *of == key).map(|(_, press)| press);
            let side = self.side(&key).map(|side| side.handle.as_str());
            let mut built = self.kit.built_on().filter(|(of, _)| Some(of.as_str()) == side).map(|(_, press)| press);
            match itself.or_else(|| built.next()) {
                Some(press) => {
                    own.plays.push(format!("&super::{press}"));
                    self.write(format!("{id} plays"));
                }
                // A heal has no press: it is what answers to one that counts.
                None if self.only_heals(&key) => {
                    own.gives.push("own(&crate::engine::mechanics::HEALS)".into());
                    self.write(format!("{id} plays"));
                }
                None => unsaid.push(format!("{id} plays {key}")),
            }
        }
        for (taken, n) in ids(&row["takes"]) {
            let deed = format!("{id} takes {taken}");
            if let Some(status) = status(taken) {
                own.takes.push(format!("enemy(&{status})"));
                self.write(deed);
                continue;
            }
            if self.is_idle(taken) {
                self.leave(deed, "nothing goes by it");
                continue;
            }
            let of = &self.of.buffs[taken.to_string()];
            if !of.is_null() && !pairs(of).any(|(field, _)| STAYS.contains(&field.as_str())) {
                self.leave(deed, "it never stays");
                continue;
            }
            let holder = on.word(of["team"] == true);
            // All of them where it says no number.
            let is_all = row["takes"].as_array().unwrap().iter().any(|one| *one == taken);
            match self.standing(&[format!("buff({taken})")]).or_else(|| self.awaited(taken, node, unsaid)) {
                Some(of) if is_node(&of) => unsaid.push(format!("{id} takes {taken}, which {of} has")),
                Some(of) if is_all => own.takes.push(format!("{holder}(&{of})")),
                Some(of) => own.takes.push(format!("{holder}(&{of}).n({n})")),
                None => unsaid.push(format!("{id} takes {taken}")),
            }
            self.write(deed);
        }
        let mut others = Vec::new();
        for (given, n) in ids(&row["gives"]) {
            let of = &self.of.buffs[given.to_string()];
            self.seen.insert(given);
            let deed = format!("{id} gives {given}");
            if let Some(many) = by_formula(&row["gives"], given) {
                unsaid.push(format!("{deed} as many as {many}"));
                continue;
            }
            let is_state = self.has_tag(given) || !of["seconds"].is_null() || !of["stacks"].is_null();
            if self.is_mute(given) && is_state {
                self.unread.insert(given);
            }
            if let Some(status) = status(given) {
                let of = if on == Holder::Enemy { "enemy" } else { on.word(false) };
                own.gives.push(format!("{of}(&{status}){}", so_many(row, n)));
                self.leave(given, "a status of the engine's");
                self.write(deed);
                continue;
            }
            if self.is_idle(given) {
                self.leave(deed, "nothing goes by it");
                continue;
            }
            if of.is_null() {
                unsaid.push(format!("{given}, which it gives and is not in `buffs/`"));
                continue;
            }
            if of.get("nothing").is_some() && of.get("gives").is_none() {
                self.leave(deed, "nothing in it");
                continue;
            }
            let more = match self.needs(given, on, node, unsaid) {
                Some(more) => [asks, &more].concat(),
                None => {
                    self.leave(deed, "never so in a fight");
                    continue;
                }
            };
            if !pairs(of).any(|(field, _)| STAYS.contains(&field.as_str())) {
                let is_known = |field: &str| {
                    let mut asked = of["when"].as_array().into_iter().flatten();
                    is_turn(of)
                        && (field == "asMany" || field == "when" && asked.all(|ask| asks_what_is_taken(of, ask)))
                };
                if deep == 0 || n > 1 {
                    unsaid.push(format!("{given} {n} times"));
                    continue;
                }
                for (field, _) in pairs(of) {
                    if !["gives", "takes", "gains", "plays", "needs", "does", "to", "team", "also"]
                        .contains(&field.as_str())
                        && !is_known(field)
                    {
                        unsaid.push(format!("{given} `{field}`"));
                    }
                }
                self.act(given, of, on, doer, &more, node, deep - 1, &mut others, unsaid);
                self.write(deed);
                self.write(given);
                continue;
            }
            let alike = if n > 1 { vec![given] } else { self.alike(given, &row["gives"], node.family) };
            self.write(deed);
            if alike[0] != given {
                continue;
            }
            let n = n * of["starts"].as_i64().unwrap_or(1);
            // What a piece says it pays by, none gives.
            let standing = self.standing(&[format!("buff({given})")]).filter(|of| is_node(of) && !self.alone);
            if let Some(piece) = standing {
                unsaid.push(format!("{given}, which {piece} has"));
                continue;
            }
            // Life a shield keeps, and what goes by one, is the kit's.
            if of["shield"] == true && of["passives"].is_null() {
                unsaid.push(format!("{given} is a shield"));
                continue;
            }
            if on == Holder::Enemy && BEFALLS.iter().any(|(field, _)| of[*field].is_array()) {
                unsaid.push(format!("{given} gives on the enemy"));
            }
            let named = self.given(&alike, node, unsaid);
            let gift = format!("{}(&{named}){}", on.word(of["team"] == true), so_many(row, n));
            // What one before it asks not to be there yet comes behind that one.
            let is_awaited = others.iter().any(|act: &Act| act.asks_for(&gift));
            let to = if more == own.asks && !is_awaited {
                &mut own
            } else {
                others.push(Act { asks: more, ..Act::default() });
                others.last_mut().unwrap()
            };
            // Two rows can be one effect of the kit's.
            if !to.gives.contains(&gift) {
                to.gives.push(gift);
            }
        }
        for part in row["does"].as_array().into_iter().flatten() {
            self.act(id, part, on, doer, asks, node, deep.saturating_sub(1), &mut others, unsaid);
        }
        for act in [own].into_iter().chain(others).filter(|act| !act.is_empty()) {
            let from =
                acts.iter().rposition(|of| act.gives.iter().any(|gift| of.asks_for(gift))).map_or(0, |at| at + 1);
            match acts[from..].iter_mut().find(|of| of.goes_with(&act)) {
                Some(of) => of.add(act),
                None => acts.push(act),
            }
        }
    }
    // What has to hold for a row to be given, past what is always so: `None` where it never does.
    fn needs(&mut self, id: i64, on: Holder, node: &Node, unsaid: &mut Vec<String>) -> Option<Vec<String>> {
        let row = &self.of.buffs[id.to_string()];
        let mut out: Vec<String> = Vec::new();
        for clause in row["needs"].as_array().into_iter().flatten() {
            out.extend(self.clause(id, "needs", clause, on, node, unsaid)?);
        }
        let mut known = BTreeSet::new();
        out.retain(|one| known.insert(one.clone()));
        Some(out)
    }
    // What a clause asks that is not always so, as triggers that all have to hold: `None` where they never do.
    fn clause(
        &mut self,
        id: i64,
        asks: &str,
        clause: &Value,
        on: Holder,
        node: &Node,
        unsaid: &mut Vec<String>,
    ) -> Option<Vec<String>> {
        if self.is_settled(clause, node.family) {
            return Some(Vec::new());
        }
        let word = if clause.get("of").is_none() && on == Holder::Enemy { "Enemy" } else { "Held" };
        let mut out = Vec::new();
        for (kind, asked) in pairs(clause).filter(|(kind, _)| *kind != "of") {
            let mut parts = Vec::new();
            let mut is_open = false;
            for one in asked.as_array().unwrap() {
                match self.answered(one, node.family) {
                    Some(is) => match (kind.as_str(), is) {
                        ("all", false) | ("none", true) => return None,
                        ("any", true) | ("notAll", false) => return Some(Vec::new()),
                        _ => (),
                    },
                    None => match self.held(one, id, word, node, unsaid) {
                        Some(of) => parts.push(of),
                        None => is_open = true,
                    },
                }
            }
            // A state it has no word for is one she never is in.
            if is_open {
                unsaid.push(format!("{id} `{asks}` {}", short(clause)));
                match kind.as_str() {
                    "notAll" => continue,
                    "all" => parts.push(NEVER_SO.into()),
                    "any" if parts.is_empty() => parts.push(NEVER_SO.into()),
                    _ => (),
                }
            }
            match kind.as_str() {
                "all" => out.extend(parts),
                "none" => out.extend(parts.iter().map(|part| format!("Trigger::Not(&{part})"))),
                _ if parts.is_empty() => return None,
                "any" => out.push(any_of(parts)),
                _ => out.push(format!("Trigger::Not(&{})", all_of(parts))),
            }
        }
        Some(out)
    }
    // One thing a clause asks of a holder, as a trigger.
    fn held(&mut self, one: &Value, by: i64, word: &str, node: &Node, unsaid: &mut Vec<String>) -> Option<String> {
        match one.as_str() {
            Some("onField") => return Some("Trigger::Active".into()),
            Some("offField") => return Some("Trigger::Not(&Trigger::Active)".into()),
            Some(_) => return None,
            None => (),
        }
        // A sequence of hers, by the kit's piece of it.
        if let Some(part) = one["node"].as_str().filter(|part| word == "Held" && self.kit.has(part)) {
            return Some(format!("Trigger::Held(&super::{part})"));
        }
        let is_more = ["skills", "plays", "abilities"].iter().any(|of| one.get(of).is_some());
        let of: Vec<i64> = if one.is_number() {
            vec![one.as_i64()?]
        } else {
            [&one["buffs"], &one["elsewhere"]].into_iter().flat_map(ids).map(|(of, _)| of).collect()
        };
        // One that a skill has for as long as it runs.
        if let Some(skills) = one["skills"].as_array().filter(|_| word == "Held" && pairs(one).count() == 2) {
            return self.asked(&[vec!["skill".into()], skills.clone()].concat(), "", node.family).ok();
        }
        if is_more || of.is_empty() {
            return None;
        }
        // One it puts up itself.
        let own = [of[0]];
        let named = match self.standing(&of.iter().map(|of| format!("buff({of})")).collect::<Vec<_>>()) {
            Some(named) => named,
            None if of.len() == 1
                && ids(&self.of.buffs[by.to_string()]["gives"]).iter().any(|(given, _)| *given == of[0]) =>
            {
                self.given(&own, node, unsaid)
            }
            None => {
                let awaited = if of.len() == 1 { self.awaited(of[0], node, unsaid) } else { None };
                let Some(named) = awaited else { return self.joined(one).filter(|_| word == "Held") };
                named
            }
        };
        Some(format!("Trigger::{word}(&{named})"))
    }
    // What the kit joins a tag to that a clause has by its name.
    fn joined(&self, one: &Value) -> Option<String> {
        let name = one.get("tag")?;
        let mut named = pairs(self.of.tags).filter(|(_, of)| of["name"] == *name);
        named.find_map(|(id, _)| self.join(self.kit.joins.get(&format!("tag({id})"))?))
    }
    // The kit's effect that carries a row, by its path from the pieces.
    fn standing(&self, rows: &[String]) -> Option<String> {
        self.kit.stands_for(rows).map(|name| if self.kit.has(name) { format!("super::{name}") } else { name.into() })
    }
    // Each effect that stands for one of them: any of these gives a tag.
    fn every_standing(&self, rows: &[String]) -> impl Iterator<Item = String> {
        rows.iter().filter_map(|row| self.standing(std::slice::from_ref(row))).collect::<BTreeSet<_>>().into_iter()
    }
    // Those given with it that differ from it by what they pay alone: one buff has all of them.
    fn alike(&self, id: i64, among: &Value, family: &[i64]) -> Vec<i64> {
        let rest = |id: i64| {
            let mut row = self.of.buffs[id.to_string()].clone();
            let pays = row.as_object_mut()?.remove("stats")?;
            let is_plain = |(field, of): (&String, &Value)| match field.as_str() {
                "seconds" | "stacks" | "expiresBy" | "lostOnSwap" | "team" | "works" | "needs" => true,
                "ends" => of.as_array().into_iter().flatten().all(|clause| {
                    self.never_is(clause, family) || *clause == serde_json::json!({ "none": ["onField"] })
                }),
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
    fn open(&self, id: i64, family: &[i64], is_given: bool) -> Vec<String> {
        let row = &self.of.buffs[id.to_string()];
        let is_said = |asked: &str, clause: &Value| match asked {
            // The rest is `awake`'s.
            "works" => true,
            "needs" => self.is_settled(clause, family),
            _ => {
                let is_by_row = is_given && (row["stats"].is_array() || row["once"].is_object());
                is_by_row && super::is_stayed(clause)
                    || row["lostOnSwap"] == true && clause.get("of").is_none()
                    || self.never_is(clause, family)
            }
        };
        let open = |asked: &'static str| {
            let clauses = row[asked].as_array().into_iter().flatten().filter(move |clause| !is_said(asked, clause));
            clauses.map(move |clause| format!("{id} `{asked}` {}", short(clause)))
        };
        // What it needs to be given is with what gives it.
        let asked = if is_given { &["works", "ends"][..] } else { &["works", "needs", "ends"] };
        asked.iter().flat_map(|asked| open(asked)).collect()
    }
    // One this piece gives, maybe further on: `node` asks at its end whether it does.
    fn awaited(&mut self, id: i64, node: &Node, unsaid: &mut Vec<String>) -> Option<String> {
        let gives = |(_, row): (&String, &Value)| GIVING.iter().any(|field| mentions(&row[*field], &[id]));
        let is_given = pairs(self.of.buffs).any(gives) || pairs(self.of.passives).any(gives);
        if status(id).is_some() || self.made_here(id).is_none() && !is_given {
            return None;
        }
        let named = self.given(&[id], node, unsaid);
        self.awaited.insert(id, named.clone());
        Some(named)
    }
    fn made_here(&self, id: i64) -> Option<String> {
        let end = format!("_{id}");
        self.out.iter().find(|piece| piece.name.ends_with(&end)).map(|piece| piece.name.clone())
    }
    // The buff a row is, the kit's or one made here.
    fn given(&mut self, all: &[i64], node: &Node, unsaid: &mut Vec<String>) -> String {
        let Node { part, name, family } = *node;
        let id = all[0];
        if !self.alone
            && let Some(own) = self.standing(&[format!("buff({id})")])
        {
            self.leave(id, "the kit's own");
            return own;
        }
        if let Some(known) = self.made_here(id) {
            unsaid.extend(self.out.iter().find(|piece| piece.name == known).unwrap().unsaid.iter().cloned());
            return known;
        }
        let (named, title) = (format!("{name}_{id}"), self.title(part));
        // It can lead back to itself.
        self.out.push(Piece { name: named.clone(), code: String::new(), unsaid: vec![], is_idle: false, left: vec![] });
        let at = self.out.len() - 1;
        if all.len() > 1 {
            self.seen.extend(all);
            for of in all {
                self.write(of);
                self.write(format!("{of} stats"));
            }
            unsaid.extend(self.open(id, family, true));
            let (table, rows) =
                (format!("B{}", self.of.id), all.iter().map(i64::to_string).collect::<Vec<_>>().join(", "));
            self.out[at].code =
                format!("name: {title:?}, ..{{ use crate::buffs::{table}; crate::buffs!({table}, {rows}) }}");
            return named;
        }
        let mut parts =
            Parts { rows: vec![format!("buff({id})")], is_given: true, named: Some(named.clone()), ..Parts::default() };
        let row = &self.of.buffs[id.to_string()];
        self.row(id, part, name, family, &mut parts);
        if parts.pays.is_empty() && (row["stats"].is_array() || row["once"].is_object()) {
            parts.pays.push((id.to_string(), "Trigger::Always".into(), self.sleeps(row)));
            self.written.insert(format!("{id} stats"));
        }
        let piece = self.piece(named.clone(), &title, parts, false);
        unsaid.extend(piece.unsaid.iter().cloned());
        self.out[at] = piece;
        named
    }
    fn piece(&self, name: String, title: &str, mut parts: Parts, is_worn: bool) -> Piece {
        let mut code = format!("name: {title:?}");
        let table = format!("crate::buffs::B{}", self.of.id);
        // The whole of it sleeps with the one row it is all of, else each part by its own.
        let of_pay = |pays: &[(String, String, bool)]| pays.first().and_then(|(id, ..)| id.parse::<i64>().ok());
        let one = match &parts.pays[..] {
            [] => parts.changes.first().and_then(|(.., row)| *row),
            [(_, _, sleeps)] if is_worn && *sleeps => of_pay(&parts.pays),
            _ => None,
        };
        let is_whole = !is_worn || one.is_some() && parts.changes.iter().all(|(.., row)| *row == one);
        if is_whole && is_worn && parts.pays.is_empty() {
            write!(code, ", sleeps: {table}.sleeps({})", one.unwrap()).unwrap();
        }
        let awake = |(side, code, row): &(&'static str, String, Option<i64>)| match row {
            Some(row) if !is_whole => {
                let works = format!("{table}.works({row})");
                let (when, rest) = code["Change { when: ".len()..].split_once(WHEN_ENDS).unwrap();
                let when = match when {
                    "Trigger::Always" => works,
                    when => format!("Trigger::All(&[{when}, {works}])"),
                };
                (*side, format!("Change {{ when: {when}, {rest}"))
            }
            _ => (*side, code.replacen(WHEN_ENDS, ", ", 1)),
        };
        let changes: Vec<(&str, String)> = parts.changes.iter().map(awake).collect();
        for side in SIDES {
            let of: Vec<&str> = changes.iter().filter(|(at, _)| *at == side).map(|(_, code)| code.as_str()).collect();
            if !of.is_empty() {
                write!(code, ", {side}: &[{}]", of.join(", ")).unwrap();
            }
        }
        let ticks: Vec<&str> = changes.iter().filter(|(at, _)| *at == "tick").map(|(_, code)| code.as_str()).collect();
        match &parts.ticks[..] {
            [] => (),
            [one] => {
                let fire = format!("Fire::Change(&[{}])", ticks.join(", "));
                write!(code, ", tick: Some(Tick {{ fire: {fire}, ..{table}.ticks({one}) }})").unwrap();
            }
            _ => parts.unsaid.push("several that tick".into()),
        }
        if !parts.converts.is_empty() {
            write!(code, ", converts: &[{}]", parts.converts.join(", ")).unwrap();
        }
        let own = parts.rows.join(", ");
        let is_alike = parts.pays.iter().all(|(_, when, sleeps)| *when == parts.pays[0].1 && !sleeps);
        match &parts.pays[..] {
            [] if is_worn && parts.rows.is_empty() => code += ", ..PIECE",
            [] if is_worn => write!(code, ", rows: rows(&[{own}]), ..PIECE").unwrap(),
            [] => write!(code, ", rows: rows(&[{own}]), ..BUFF").unwrap(),
            [(id, when, sleeps)] if is_whole || !sleeps => {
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
        let mut told = BTreeSet::new();
        parts.unsaid.retain(|why| told.insert(why.clone()));
        Piece { name, code, unsaid: parts.unsaid, is_idle: false, left: vec![] }
    }
    // By the row as a kit writes it.
    fn lines(&self, id: &str) -> Vec<String> {
        let line = |s: &Value| {
            let of = s[0].as_str().unwrap();
            format!("(Stat::{of}, {}, {})", super::number(s.get(1)), super::tag(s.get(2).unwrap_or(&Value::Null)))
        };
        let row = pairs(self.of.buffs).find(|(row, _)| super::row_id(row) == id).unwrap().1;
        paid(row).iter().map(line).collect()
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
        if OTHER_MODES.iter().any(|mode| tag.contains(mode)) || self.is_nobodys_tag(one) {
            return Some(false);
        }
        let of = one["buffs"].as_array().map_or(std::slice::from_ref(one), Vec::as_slice);
        of.iter().any(|row| row.as_i64().is_some_and(|row| family.contains(&row))).then_some(true)
    }
    // Whether a tag comes only by rows that nothing gives.
    fn is_nobodys_tag(&self, one: &Value) -> bool {
        let is_nobodys = |row: &Value| {
            pairs(self.of.tags).any(|(_, by)| by["nobody"].as_array().is_some_and(|all| all.contains(row)))
        };
        pairs(one).count() == 2
            && one["buffs"].as_array().is_some_and(|rows| !rows.is_empty() && rows.iter().all(is_nobodys))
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
    // Whether what a clause asks is never so while its node is there.
    fn never_is(&self, clause: &Value, family: &[i64]) -> bool {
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
                    out.push(NEVER_SO.into());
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
        let held = |rows: &[String], word: &str, is: bool| {
            let of = self.every_standing(rows).map(|of| format!("Trigger::{word}(&{of})")).collect::<Vec<_>>();
            let of = (!of.is_empty()).then(|| any_of(of)).ok_or_else(text)?;
            Ok(if is { of } else { format!("Trigger::Not(&{of})") })
        };
        // A shield put up, and not one that changes.
        if on == "shield" && *asked == [Value::from("value"), "UpdateType".into(), "==".into(), 0.into()] {
            return Ok("Trigger::Always".into());
        }
        // Some damage or more, some life or more.
        if on != "cast" && asked[0] == "value" && asked[1] == "DamageValue" && asked[2] == ">=" && asked[3] == 1 {
            return Ok("Trigger::Always".into());
        }
        let is_target = asked[0] == "target";
        if asked[0] == "never" {
            return Ok(NEVER_SO.into());
        }
        match if is_target { asked[1].as_str() } else { asked[0].as_str() }.unwrap_or_default() {
            // A fight has no life that runs low: the kit says where hers does.
            "hp" => match asked[asked.len() - 2].as_str() {
                Some(">" | ">=") => Ok("Trigger::Always".into()),
                Some("<" | "<=") => Ok(NEVER_SO.into()),
                _ => Err(text()),
            },
            "buff" if asked.len() == 4 + usize::from(is_target) => {
                let [.., row, sign, n] = asked else { return Err(text()) };
                let (sign, n) = sign.as_str().zip(n.as_i64()).ok_or_else(text)?;
                let is = match (sign, n) {
                    (">" | "!=", 0) | (">=", 1) => true,
                    ("==" | "<=", 0) | ("<", 1) => false,
                    _ if is_target => return Err(text()),
                    _ => {
                        let (least, most) = match sign {
                            "<" => (0, n - 1),
                            "<=" => (0, n),
                            ">" => (n + 1, ANY_MANY),
                            ">=" => (n, ANY_MANY),
                            _ => (n, n),
                        };
                        let of = self.asked(&["stacks".into(), row.clone(), least.into(), most.into()], on, family);
                        let of = of.map_err(|_| text())?;
                        return Ok(if sign == "!=" { format!("Trigger::Not(&{of})") } else { of });
                    }
                };
                held(&[format!("buff({row})")], if is_target { "Enemy" } else { "Held" }, is)
            }
            // How often a tag is held, where one row alone gives it.
            "count" if asked.len() == 4 && !is_target => match &ids(&self.of.tags[asked[1].to_string()]["buffs"])[..] {
                [(row, _)] => self
                    .asked(&["buff".into(), (*row).into(), asked[2].clone(), asked[3].clone()], on, family)
                    .map_err(|_| text()),
                _ => Err(text()),
            },
            "stacks" if asked.len() == 4 + usize::from(is_target) => {
                let asked = &asked[usize::from(is_target)..];
                let of_row = asked[1].as_i64().unwrap_or_default();
                let (least, most) = asked[2].as_i64().zip(asked[3].as_i64()).ok_or_else(text)?;
                let row = [format!("buff({of_row})")];
                let (of, on, held) = match (status(of_row), self.standing(&row)) {
                    (Some(of), _) => (of, "enemy_stacks", "Enemy"),
                    (_, Some(of)) if is_target => (of, "enemy_stacks", "Enemy"),
                    (_, Some(of)) if self.kit.is_on_team(of.trim_start_matches("super::")) => {
                        (of, "team_stacks", "Team")
                    }
                    (_, Some(of)) => (of, "stacks_of", "Held"),
                    _ => return Err(text()),
                };
                let is_all = status(of_row).is_none()
                    && most >= self.of.buffs[of_row.to_string()]["stacks"].as_i64().unwrap_or(1)
                    || most >= ANY_MANY;
                Ok(match (least, is_all) {
                    (0, true) => "Trigger::Always".into(),
                    (1, true) => format!("Trigger::{held}(&{of})"),
                    (_, true) => format!("Trigger::If(|f| f.{on}(&{of}) >= {least})"),
                    (0, false) if most == 0 => format!("Trigger::Not(&Trigger::{held}(&{of}))"),
                    _ if least == most => format!("Trigger::If(|f| f.{on}(&{of}) == {least})"),
                    _ => format!("Trigger::If(|f| ({least}..={most}).contains(&f.{on}(&{of})))"),
                })
            }
            "tag" if is_target && asked.len() == 3 => {
                let id = asked[2].as_i64().unwrap_or_default();
                let given = ids(&self.of.tags[id.to_string()]["buffs"]);
                let rows = given.iter().map(|(row, _)| format!("buff({row})")).chain([format!("tag({id})")]);
                held(&rows.collect::<Vec<_>>(), "Enemy", true)
            }
            _ if is_target => Err(text()),
            "skill" => {
                let mut presses: BTreeSet<&str> = numbers().flat_map(|skill| self.unrated(skill)).collect();
                if on != "cast" && !presses.is_empty() {
                    presses.extend(self.shot_by(&numbers().collect::<Vec<_>>()));
                }
                if presses.is_empty() && numbers().any(|skill| self.presses(skill).next().is_some()) {
                    return Ok(NEVER_SO.into());
                }
                self.actions(presses).ok_or_else(text)
            }
            "genre" => {
                let casts = asked[1..].iter().map(|genre| cast(genre.as_str().unwrap_or_default()));
                let casts: Option<Vec<_>> = casts.map(|cast| Some(format!("Cast::{}", cast?))).collect();
                casts.map(|casts| format!("Trigger::Cast(&[{}])", casts.join(", "))).ok_or_else(text)
            }
            // A Tune Break's.
            "type" if asked[1..] == [Value::from(11)] => {
                Ok("Trigger::Action(&[&crate::engine::mechanics::TUNE_BREAK])".into())
            }
            "type" | "element" | "subtype"
                if on != "cast" && on != "end" && asked[1..].iter().all(|of| of.is_string()) =>
            {
                Ok(format!("Trigger::Type(&[{}])", tags(&asked[1..])))
            }
            "damage" if on != "cast" && on != "end" => {
                let hits = |key: &String| self.of.plays[key]["hits"].as_array().into_iter().flatten();
                let dealt = |row: i64| {
                    self.there.iter().any(|of| of.plays.iter().flat_map(hits).any(|hit| hit["damage"] == row))
                        || self.kit.names_play(&format!("damage {row}"))
                };
                if !numbers().any(dealt) {
                    return Err(format!("{} with no press", text()));
                }
                let rows: Vec<String> = numbers().map(|row| row.to_string()).collect();
                Ok(format!("Trigger::Deals(&[{}])", rows.join(", ")))
            }
            // Its damage row is dealt by other bullets too: by the presses where these alone deal it.
            "bullet" if on != "cast" && on != "end" => {
                let is_asked = |bullet: &Value| asked[1..].contains(bullet);
                let rows: BTreeSet<i64> = self
                    .there
                    .iter()
                    .flat_map(|of| self.bullets_of(of))
                    .filter(|(_, bullet)| is_asked(bullet))
                    .map(|(row, _)| row)
                    .collect();
                let deals = |of: &&There| self.bullets_of(of).into_iter().any(|(row, _)| rows.contains(&row));
                let (theirs, others): (Vec<&There>, Vec<&There>) = self
                    .there
                    .iter()
                    .filter(deals)
                    .partition(|of| self.bullets_of(of).into_iter().any(|(_, bullet)| is_asked(bullet)));
                if theirs.is_empty() {
                    return Err(format!("{} with no press", text()));
                }
                if theirs
                    .iter()
                    .flat_map(|of| self.bullets_of(of))
                    .any(|(row, bullet)| rows.contains(&row) && !is_asked(bullet))
                {
                    return Err(format!("{} beside another of its row", text()));
                }
                let rows: Vec<String> = rows.iter().map(|row| row.to_string()).collect();
                let deals = format!("Trigger::Deals(&[{}])", rows.join(", "));
                let presses = theirs.iter().map(|of| of.name.as_str()).collect();
                let presses = if others.is_empty() { None } else { self.actions(presses) };
                Ok(all_of([deals].into_iter().chain(presses).collect()))
            }
            "press" => {
                let named: Vec<String> =
                    asked[1..].iter().filter_map(Value::as_str).map(|of| format!("&super::{of}")).collect();
                Ok(format!("Trigger::Action(&[{}])", named.join(", ")))
            }
            "tag" if asked.len() == 2 => {
                let id = asked[1].as_i64().unwrap_or_default();
                let join = self.kit.joins.get(&format!("tag({id})"));
                if let Some(join) = join.filter(|join| !matches!(join, Join::Effect(_))) {
                    return self.join(join).ok_or_else(text);
                }
                let given = ids(&self.of.tags[id.to_string()]["buffs"]);
                if given.iter().any(|(row, _)| family.contains(row)) {
                    return Ok("Trigger::Always".into());
                }
                let rows: Vec<String> = given.iter().map(|(row, _)| format!("buff({row})")).collect();
                let rows = [rows, vec![format!("tag({id})")]].concat();
                // One the kit says has it, and any other that stands for a row that gives it.
                let named = self.every_standing(&rows).map(|of| format!("Trigger::Held(&{of})"));
                let named: BTreeSet<String> = join.and_then(|join| self.join(join)).into_iter().chain(named).collect();
                (!named.is_empty()).then(|| any_of(named.into_iter().collect())).ok_or_else(text)
            }
            "held" => {
                let rows: Vec<String> =
                    asked[1].as_array().into_iter().flatten().filter_map(Value::as_str).map(String::from).collect();
                held(&rows, "Held", true)
            }
            "not" => self.asked(&asked[1..], on, family).map(|of| format!("Trigger::Not(&{of})")).map_err(|_| text()),
            word @ ("any" | "all") => {
                // Damage rows of the presses it names beside them add nothing.
                let skills: Vec<i64> =
                    asked[1..].iter().filter(|part| part[0] == "skill" && word == "any").flat_map(ids_in).collect();
                let hits = |key: &String| self.of.plays[key]["hits"].as_array().into_iter().flatten();
                let is_new = |part: &&Value| {
                    let rows: Vec<i64> = ids_in(part).collect();
                    let deals = |of: &&There| {
                        of.plays.iter().flat_map(hits).any(|hit| rows.contains(&hit["damage"].as_i64().unwrap_or(0)))
                    };
                    let mut dealt = self.there.iter().filter(deals).peekable();
                    part[0] != "damage"
                        || skills.is_empty()
                        || dealt.peek().is_none()
                        || !dealt.all(|of| skills.contains(&of.skill))
                };
                let parts: Result<Vec<String>, String> = asked[1..]
                    .iter()
                    .filter(is_new)
                    .map(|part| self.asked(part.as_array().ok_or_else(text)?, on, family))
                    .collect();
                parts.map(if word == "any" { any_of } else { all_of })
            }
            bar if bar.starts_with("forte") => self.by_how_full(asked).ok_or_else(text),
            _ => Err(text()),
        }
    }
    fn join(&self, join: &Join) -> Option<String> {
        match join {
            Join::Never => Some(NEVER_SO.into()),
            Join::Always => Some("Trigger::Always".into()),
            Join::Effect(of) if self.kit.has(of) => Some(format!("Trigger::Held(&super::{of})")),
            Join::Effect(of) => Some(format!("Trigger::Held(&{of})")),
            Join::Every(all) => all.iter().map(|one| self.join(one)).collect::<Option<Vec<_>>>().map(all_of),
            Join::Lacks(of) => self.join(&Join::Effect(of.clone())).map(|of| format!("Trigger::Not(&{of})")),
            Join::Own | Join::Grounded | Join::Least(..) | Join::Most(..) | Join::Skill(_) => None,
        }
    }
    fn only_heals(&self, key: &str) -> bool {
        let hits = self.of.plays[key]["hits"].as_array().map_or(&[][..], Vec::as_slice);
        !hits.is_empty() && hits.iter().all(|hit| hit["heals"] == true)
    }
    // The plays of a skill that hit.
    fn dealing(&self, skill: i64) -> impl Iterator<Item = &'a String> {
        let hits = |play: &Value| play["hits"].as_array().is_some_and(|hits| !hits.is_empty());
        let plays = pairs(self.of.plays).filter(move |(_, play)| hits(play)).map(|(key, _)| key);
        plays.filter(move |key| key.split(' ').next() == Some(&skill.to_string()))
    }
    // The damage row of each hit of a press, and its bullet where some condition asks for one.
    fn bullets_of(&self, of: &There) -> Vec<(i64, &'a Value)> {
        let hits = of.plays.iter().flat_map(|key| self.of.plays[key]["hits"].as_array().into_iter().flatten());
        hits.map(|hit| (hit["damage"].as_i64().unwrap_or(0), &hit["bullet"])).collect()
    }
    fn presses(&self, skill: i64) -> impl Iterator<Item = &str> {
        self.there.iter().filter(move |of| of.skill == skill).map(|of| of.name.as_str())
    }
    // Less those of a skill that plays a montage of its own for the sequence, whose rates it has.
    fn unrated(&self, skill: i64) -> impl Iterator<Item = &str> {
        let is_rated = self.presses(skill).any(|press| self.rated.contains(press));
        self.presses(skill).filter(move |_| !is_rated)
    }
    // The side presses that no other skill's press fires: a bullet's hit is its skill's.
    fn shot_by(&self, skills: &[i64]) -> Vec<&'a str> {
        let is_theirs = |side: &Side| {
            let by = side.fired.iter().flat_map(|fired| {
                let is_by = |key: &str| {
                    key.strip_prefix(&fired.by).is_some_and(|rest| matches!(rest.chars().next(), None | Some(' ')))
                };
                let has = |key: &str| {
                    let when = self.of.plays[key]["when"].as_array();
                    fired.asks.iter().all(|ask| when.is_some_and(|when| when.contains(ask)))
                };
                let is_told = pairs(self.of.plays).any(|(key, _)| is_by(key) && has(key));
                self.there
                    .iter()
                    .filter(move |there| there.plays.iter().any(|key| is_by(key) && (has(key) || !is_told)))
            });
            let by: BTreeSet<i64> = by.map(|there| there.skill).collect();
            !by.is_empty() && by.iter().all(|skill| skills.contains(skill))
        };
        let built = self.kit.built_on();
        built
            .filter(|(of, _)| self.sides.iter().any(|side| side.handle == *of && is_theirs(side)))
            .map(|(_, press)| press)
            .collect()
    }
    fn actions(&self, of: BTreeSet<&str>) -> Option<String> {
        let named: Vec<String> = of.iter().map(|press| format!("&super::{press}")).collect();
        (!named.is_empty()).then(|| format!("Trigger::Action(&[{}])", named.join(", ")))
    }
}
// What one stat gives another, where the engine reads it as the row does: live, off all of it and off its own holder.
fn convert(of: &Value, is_teams: bool, when: &str) -> Option<String> {
    let known = ["to", "from", "over", "per", "step", "most", "of"];
    let is_plain = pairs(of).all(|(field, _)| known.contains(&field.as_str()));
    let [from] = &of["from"].as_array()?[..] else { return None };
    let from = from.as_str().filter(|from| !from.starts_with("Forte"))?;
    if !is_plain || !of["of"].is_null() && (of["of"] != "giver" || is_teams) {
        return None;
    }
    let to = of["to"].as_array()?;
    let mut code = format!(
        "Convert {{ from: Stat::{from}, per: {}, to: (Stat::{}, {})",
        super::number(of.get("per")),
        to[0].as_str()?,
        super::tag(to.get(1).unwrap_or(&Value::Null))
    );
    for field in ["over", "step", "most"].into_iter().filter(|field| !of[*field].is_null()) {
        write!(code, ", {field}: {}", super::number(of.get(field))).unwrap();
    }
    if when != "Trigger::Always" {
        write!(code, ", when: {when}").unwrap();
    }
    Some(code + ", ..CONVERT }")
}
fn play_key(played: &Value) -> String {
    format!("{} {}", played[0].as_str().unwrap_or_default(), played[1])
}
// What a gift gives, less who gets it and how many.
fn held_by(gift: &str) -> &str {
    gift.split_once("(&").and_then(|(_, of)| of.split_once(')')).map_or(gift, |(of, _)| of)
}
fn negated(ask: &Value) -> Value {
    let all = ask.as_array().map_or(&[][..], Vec::as_slice);
    if ask[0] == "not" { all[1..].into() } else { [&["not".into()], all].concat().into() }
}
fn is_node(name: &str) -> bool {
    NODES.iter().any(|(_, node)| name.trim_start_matches("super::") == *node)
}
// Whether it turns what it takes into as many of another.
fn is_turn(row: &Value) -> bool {
    row["asMany"] == true && row["keeps"] != true
}
// What a code has in its lists of a field.
fn lists<'a>(code: &'a str, field: &str) -> impl Iterator<Item = &'a str> {
    let from = format!("{field}: &[");
    code.match_indices(&from)
        .filter_map(|(at, of)| code[at + of.len()..].split(']').next())
        .collect::<Vec<_>>()
        .into_iter()
}
// The changes of a code, less those it makes before any press.
fn in_the_fight(code: &str) -> impl Iterator<Item = &str> {
    let mut parts = code.split("Change {");
    let is_start = |head: &str| head.ends_with("at_start: &[");
    let mut starts = parts.next().is_some_and(is_start);
    parts.filter(move |part| {
        let tail = part.split_once("..CHANGE }").map_or("", |(_, tail)| tail);
        let was = starts;
        starts = if tail.contains("&[") { is_start(tail) } else { was };
        !was
    })
}
fn so_many(row: &Value, n: i64) -> String {
    match n {
        _ if is_turn(row) => EACH.into(),
        ..=1 => String::new(),
        _ => format!(".n({n})"),
    }
}
// Whether it asks that some of what a row takes is there: none is as good as no row.
fn asks_what_is_taken(row: &Value, ask: &Value) -> bool {
    let taken = ids(&row["takes"]);
    let is_of_it = |ask: &Value| ask[0] == "stacks" && ask[2] == 1 && taken.iter().any(|(of, _)| ask[1] == *of);
    ask[0] == "any" && ask.as_array().unwrap()[1..].iter().all(is_of_it) || taken.len() == 1 && is_of_it(ask)
}
fn status(id: i64) -> Option<String> {
    STATUSES.iter().find(|(of, _)| *of == id).map(|(_, name)| format!("crate::engine::mechanics::{name}"))
}
fn tag_of(asked: &Value) -> &str {
    asked["tag"].as_str().unwrap_or_default()
}
// The stats of a row that pays plain ones, for each of its stacks or once.
fn paid(row: &Value) -> &[Value] {
    let of = if row["once"].is_object() { &row["once"]["stats"] } else { &row["stats"] };
    of.as_array().map_or(&[], Vec::as_slice)
}
// What nothing of the game names was left behind: nothing gives it.
fn is_unnamed(row: &Value) -> bool {
    row["unnamed"] == true
}
fn is_unheard_of(row: &Value) -> bool {
    is_unnamed(row) || row["on"].as_str().is_some_and(|on| UNHEARD_OF.contains(&on))
}
fn is_hers_to_take(of: &Value) -> bool {
    HERS_TO_TAKE.iter().any(|name| of["attribute"] == *name)
}
// Whether a row waits on who comes in, to end as they take over.
fn is_handed_over(row: &Value) -> bool {
    row["ends"].as_array().is_some_and(|ends| {
        let is_it = |all: &Vec<Value>| all.len() == 1 && tag_of(&all[0]) == TAKES_OVER;
        ends.len() == 1 && ends[0]["all"].as_array().is_some_and(is_it)
    })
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
// What is asked of one or of the other, without an ask that is turned round between two that are the same but for it.
fn either_way(mut all: BTreeSet<Vec<String>>) -> BTreeSet<Vec<String>> {
    let pair = |all: &BTreeSet<Vec<String>>| {
        all.iter().find_map(|one| {
            one.iter().enumerate().find_map(|(nth, ask)| {
                let (mut other, mut rest) = (one.clone(), one.clone());
                other[nth] = format!("Trigger::Not(&{ask})");
                other.sort();
                rest.remove(nth);
                all.contains(&other).then(|| (one.clone(), other, rest))
            })
        })
    };
    while let Some((one, other, rest)) = pair(&all) {
        all.remove(&one);
        all.remove(&other);
        all.insert(rest);
    }
    all
}
// What two rows of a state give of it: the same, or each its own where the term of one is that of the other turned. What both
// of those give is given on any.
fn either(one: &[Gift], other: &[Gift]) -> Option<Vec<Gift>> {
    if one.is_empty() || one == other {
        return Some(other.to_vec());
    }
    let parts = |gift: &Gift| {
        let (before, after) = gift.code.split_once(", gives: ")?;
        match before.split_once(", then: ") {
            Some((moment, term)) => Some((term.to_string(), format!("{moment}, gives: {after}"))),
            None => {
                let (_, term) = before.split_once("when: ")?;
                Some((term.to_string(), format!("Change {{ when: Trigger::Always, gives: {after}")))
            }
        }
    };
    let mut out = one.to_vec();
    for gift in other {
        let (term, code) = parts(gift)?;
        for of in one {
            let is = parts(of)?.0;
            if is != format!("Trigger::Not(&{term})") && term != format!("Trigger::Not(&{is})") {
                return None;
            }
        }
        let same = one.iter().position(|of| {
            of.press == gift.press && of.at == gift.at && parts(of).is_some_and(|(_, same)| same == code)
        });
        match same {
            Some(nth) => out[nth].code = code,
            None => out.push(gift.clone()),
        }
    }
    Some(out)
}
