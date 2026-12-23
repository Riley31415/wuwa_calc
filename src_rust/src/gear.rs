use std::collections::BTreeMap;
use std::sync::{LazyLock, Mutex, OnceLock};

use serde_json::Value;

use crate::echoes::echo::*;
use crate::engine::prelude::*;

// Read from `import/gear/` on first use, then kept.
pub type Loaded<T> = LazyLock<&'static T>;
pub type Weapons = Loaded<[Weapon]>;

macro_rules! import {
    ($file:literal) => {
        LazyLock::new(|| serde_json::from_str(include_str!(concat!("../../import/", $file))).unwrap())
    };
}
type Entries = LazyLock<BTreeMap<String, Value>>;
static ECHOES: Entries = import!("gear/echoes.json");
static SONATAS: Entries = import!("gear/sonatas.json");
static WEAPONS: Entries = import!("gear/weapons.json");
static RESONATORS: Entries = import!("resonators.json");

macro_rules! loaded {
    ($of:ty: $($name:ident = $from:expr;)*) => {
        $(pub static $name: $crate::gear::Loaded<$of> = std::sync::LazyLock::new(|| $from);)*
    };
}
// An echo's mainslot, and its casts in order.
macro_rules! echoes {
    ($($slot:ident [$($cast:ident)*] = $from:expr;)*) => {
        $($crate::gear::loaded! { Mainslot: $slot = $from; }
        $crate::gear::echoes! { @casts $slot, 0, $($cast)* })*
    };
    (@casts $slot:ident, $at:expr,) => {};
    (@casts $slot:ident, $at:expr, $cast:ident $($next:ident)*) => {
        $crate::gear::loaded! { Action: $cast = $slot.actions[$at]; }
        $crate::gear::echoes! { @casts $slot, $at + 1, $($next)* }
    };
}
pub(crate) use {echoes, loaded};

impl From<&'static Loaded<Action>> for Word {
    fn from(action: &'static Loaded<Action>) -> Word {
        Word::from(**action)
    }
}

// One refinement of a weapon that is only had at that.
pub fn only(weapon: &'static Weapon) -> &'static [Weapon] {
    std::slice::from_ref(weapon)
}

pub fn keep<T>(value: T) -> &'static T {
    Box::leak(Box::new(value))
}
fn list<T>(values: impl IntoIterator<Item = T>) -> &'static [T] {
    Vec::leak(values.into_iter().collect())
}
fn rows(v: &Value) -> impl Iterator<Item = &Value> {
    v.as_array().into_iter().flatten()
}
fn text(v: &Value) -> &str {
    v.as_str().unwrap_or_else(|| panic!("no word: {v}"))
}
// One number, or the one of a refinement.
fn number(v: &Value, rank: usize) -> f64 {
    let v = v.get(rank).unwrap_or(v);
    v.as_f64().unwrap_or_else(|| panic!("no number: {v}"))
}
fn whole(v: &Value) -> Option<i32> {
    v.as_i64().map(|n| n as i32)
}
fn frames(v: &Value) -> Option<i32> {
    v.as_f64().map(|seconds| (seconds * 60.0).round() as i32)
}

macro_rules! named {
    ($word:expr; $of:ident: $($name:ident)*) => {
        match $word {
            $(stringify!($name) => $of::$name,)*
            other => panic!("no {} {other}", stringify!($of)),
        }
    };
}
fn stat(name: &str) -> Stat {
    named!(name; Stat: BaseAtk BaseHp BaseDef BonusAtk BonusHp BonusDef CritRate CritDmg ER TBB DmgBonus Amp
        HealingBonus DefIgnore DefPen ResIgnore)
}
fn cast(name: &str) -> Cast {
    named!(name; Cast: Basic Heavy Skill Liberation Intro Echo Outro)
}
fn tag(name: &str) -> Tag {
    match name {
        "Aero" => AERO,
        "Electro" => ELECTRO,
        "Fusion" => FUSION,
        "Glacio" => GLACIO,
        "Spectro" => SPECTRO,
        "Havoc" => HAVOC,
        "Physical" => PHYSICAL,
        "Basic" => BASIC,
        "Heavy" => HEAVY,
        "Skill" => SKILL,
        "Liberation" => LIBERATION,
        "Intro" => INTRO,
        "Outro" => OUTRO,
        "Echo" => ECHO,
        "Utility" => UTILITY,
        "Coordinated" => COORDINATED,
        "SpectroFrazzle" => SPECTRO_FRAZZLE,
        other => panic!("no tag {other}"),
    }
}
fn status(name: &str) -> G {
    match name {
        "Heals" => &HEALS,
        "Shield" => &SHIELD,
        "Burst" => &BURST,
        "Chafe" => &CHAFE,
        "Ember" => &EMBER,
        "Erosion" => &EROSION,
        "Flare" => &FLARE,
        "Frazzle" => &FRAZZLE,
        "HavocBane" => &HAVOC_BANE,
        "StrainInterfered" => &STRAIN_INTERFERED,
        "ConcordShifting" => &CONCORD_SHIFTING,
        "HackShifting" => &HACK_SHIFTING,
        "RuptureShifting" => &RUPTURE_SHIFTING,
        "StrainShifting" => &STRAIN_SHIFTING,
        other => panic!("no status {other}"),
    }
}

fn stats(v: &Value, rank: usize) -> Vec<StatLine> {
    let tagged = |line: &Value| line.get(2).map_or(ANY, |t| tag(text(t)));
    rows(v).map(|line| (stat(text(&line[0])), number(&line[1], rank), tagged(line))).collect()
}
// What its trigger asks, and whether that is asked after a hit rather than on a cast.
fn trigger(on: &Value) -> (Trigger, bool) {
    let words = || rows(on).skip(1).map(text);
    match text(&on[0]) {
        "cast" if on.get(1).is_none() => (Trigger::Always, false),
        "hit" => (Trigger::Always, true),
        "cast" => (Trigger::Cast(list(words().map(cast))), false),
        "inflicts" => (Trigger::Inflicts(list(words().map(status))), false),
        "applied" => (Trigger::Applied(list(words().map(status))), false),
        "type" => (Trigger::Type(list(words().map(tag))), true),
        "enemy" => (Trigger::Enemy(status(text(&on[1]))), true),
        other => panic!("no trigger {other}"),
    }
}
// A buff of the import as the change that gives it.
fn change(v: &Value, of: &'static str, rank: usize) -> (Change, bool) {
    let (mut when, after_hit) = trigger(&v["on"]);
    let mut gives = Vec::new();
    if let Some(name) = v["name"].as_str() {
        let stacks = whole(&v["stacks"]);
        let buff: G = keep(Gear {
            name: keep(name.to_string()),
            max_stacks: stacks.unwrap_or(BUFF.max_stacks),
            per_stack: stacks.is_some(),
            duration: frames(&v["seconds"]).map_or(BUFF.duration, Duration::Frames),
            stats: list(stats(&v["stats"], rank)),
            ..BUFF
        });
        gives.push(match (frames(&v["ready"]), text(&v["to"])) {
            (Some(ready), _) => own(keep(Gear {
                name: of,
                duration: Duration::Frames(ready),
                grants: list([Change { when: Trigger::Cast(&[Cast::Outro]), gives: list([next(buff)]), ..CHANGE }]),
                ..BUFF
            })),
            (_, "own") => own(buff),
            (_, "team") => team(buff),
            (_, "next") => next(buff),
            (_, other) => panic!("nobody is {other}"),
        });
    }
    if let Some(cooldown) = frames(&v["cooldown"]) {
        let gap: G = keep(Gear { duration: Duration::Frames(cooldown), ..BUFF });
        when = Trigger::All(list([when, Trigger::Not(keep(Trigger::Held(gap)))]));
        gives.push(own(gap));
    }
    let gains = [("Energy", Energy), ("Concerto", Concerto)].into_iter();
    let gains = gains.filter_map(|(name, kind)| v["gains"].get(name).map(|n| (kind, number(n, rank))));
    (Change { when, gives: list(gives), gains: list(gains), ..CHANGE }, after_hit)
}
// Its changes on a cast, and those after a hit.
fn changes(v: &Value, of: &'static str, rank: usize) -> [&'static [Change]; 2] {
    let (after_hit, on_cast): (Vec<_>, Vec<_>) =
        rows(&v["buffs"]).map(|buff| change(buff, of, rank)).partition(|(_, after_hit)| *after_hit);
    [on_cast, after_hit].map(|part| list(part.into_iter().map(|(change, _)| change)))
}
fn piece(v: &Value, name: String, rank: usize) -> Gear {
    let name = keep(name);
    let [grants, after_hit] = changes(v, name, rank);
    Gear { name, stats: list(stats(&v["stats"], rank)), grants, after_hit, ..PIECE }
}
// Written by hand, with the name and stats it is worn with.
fn dressed(mut hand: Gear, plain: Gear) -> Gear {
    hand.name = plain.name;
    hand.stats = list([plain.stats, hand.stats].concat());
    hand
}
fn entry(from: &'static Entries, name: &str, by_hand: bool) -> &'static Value {
    let v = from.get(name).unwrap_or_else(|| panic!("{name} is not in the import"));
    assert!(by_hand || v["special"] != true, "{name} is special: its buffs are to be written by hand");
    v
}

// The game's ids of an echo and of a sonata. An echo's is kept by the name its edit left it with.
static ECHO_IDS: Mutex<BTreeMap<&'static str, i32>> = Mutex::new(BTreeMap::new());
pub fn echo_id(name: &str) -> Option<i32> {
    ECHO_IDS.lock().unwrap().get(name).copied()
}
pub fn sonata_id(name: &str) -> Option<i32> {
    whole(&SONATAS.get(name)?["id"])
}

struct Own {
    stats: &'static [StatLine],
    talents: &'static [StatLine],
    gear: OnceLock<Gear>,
}
static OWN: LazyLock<BTreeMap<u32, Own>> = LazyLock::new(|| {
    let own = |v: &Value| Own {
        stats: list(stats(&v["stats"], 0)),
        talents: list(stats(&v["talents"], 0)),
        gear: OnceLock::new(),
    };
    RESONATORS.iter().map(|(id, v)| (id.parse().unwrap(), own(v))).collect()
});
impl Resonator {
    pub fn stats(&self) -> &'static [StatLine] {
        OWN[&self.id].stats
    }
    pub fn talents(&self) -> G {
        let own = &OWN[&self.id];
        let name = || if own.talents.is_empty() { "" } else { keep(format!("{}: Talents", self.name)) };
        own.gear.get_or_init(|| Gear { name: name(), stats: own.talents, ..PIECE })
    }
}

pub fn weapon(tier: Rarity, name: &str) -> &'static [Weapon] {
    weapons(tier, name, None)
}
pub fn weapon_with(tier: Rarity, name: &str, hand: [Gear; 5]) -> &'static [Weapon] {
    weapons(tier, name, Some(hand))
}
fn weapons(tier: Rarity, name: &str, hand: Option<[Gear; 5]>) -> &'static [Weapon] {
    let v = entry(&WEAPONS, name, hand.is_some());
    let kind = named!(text(&v["kind"]); WeaponType: Sword Broadblade Pistols Gauntlets Rectifier);
    let id = whole(&v["id"]).unwrap() as u32;
    list((0..5).map(|rank| {
        let plain = piece(v, name.to_string(), rank);
        let gear = match &hand {
            Some(hand) => dressed(hand[rank].clone(), plain),
            None => plain,
        };
        Weapon { rank: rank + 1, id, kind, tier, gear }
    }))
}

// Which echoes a sonata has tells how many 4-costs it can be worn with: these are only that, a name and a cost.
static CARRIERS: LazyLock<BTreeMap<&str, &Mainslot>> = LazyLock::new(|| {
    let carrier = |name: &'static String, v: &Value| Mainslot {
        gear: Gear { name, ..PIECE },
        cost: whole(&v["cost"]).unwrap(),
        stats: &[],
        actions: &[],
    };
    ECHOES.iter().map(|(name, v)| (name.as_str(), keep(carrier(name, v)) as &Mainslot)).collect()
});
pub fn sonata(name: &str) -> &'static Sonata {
    keep(sonata_of(name, false))
}
// `hand`: what its last piece does.
pub fn sonata_with(name: &str, hand: Gear) -> &'static Sonata {
    let mut sonata = sonata_of(name, true);
    let last = match () {
        _ if !sonata.five.name.is_empty() => &mut sonata.five,
        _ if !sonata.three.name.is_empty() => &mut sonata.three,
        _ => &mut sonata.one,
    };
    *last = dressed(hand, last.clone());
    keep(sonata)
}
fn sonata_of(name: &str, by_hand: bool) -> Sonata {
    let v = entry(&SONATAS, name, by_hand);
    let at = |pieces: &str, none: Gear| match v.get(pieces) {
        Some(v) => piece(v, format!("{name} {pieces}pc"), 0),
        None => none,
    };
    Sonata {
        five: at("5", SONATA.five),
        three: at("3", SONATA.three),
        two: at("2", SONATA.two),
        one: at("1", SONATA.one),
        echoes: list(rows(&v["echoes"]).map(|echo| CARRIERS[text(echo)])),
    }
}

pub fn echo(name: &str) -> &'static Mainslot {
    echo_of(name, false, |_, _| ())
}
// `edit`: what it does past the import, or in its place.
pub fn echo_with(name: &str, edit: fn(&mut Mainslot, &mut Vec<Action>)) -> &'static Mainslot {
    echo_of(name, true, edit)
}
fn echo_of(name: &str, by_hand: bool, edit: fn(&mut Mainslot, &mut Vec<Action>)) -> &'static Mainslot {
    let v = entry(&ECHOES, name, by_hand);
    let stages = rows(&v["casts"]).count();
    let label = |i: usize| if stages > 1 { format!("{name} {}", i + 1) } else { name.to_string() };
    let mut casts: Vec<_> = rows(&v["casts"]).enumerate().map(|(i, cast)| echo_cast(cast, label(i))).collect();
    let mut gear = piece(v, name.to_string(), 0);
    let stats = std::mem::take(&mut gear.stats);
    let mut slot = Mainslot { gear, cost: whole(&v["cost"]).unwrap(), stats, actions: &[] };
    edit(&mut slot, &mut casts);
    ECHO_IDS.lock().unwrap().extend(whole(&v["id"]).map(|id| (slot.gear.name, id)));
    // Its casts name its gear, and it names its casts: they are filled in once it has a place.
    let slot = Box::into_raw(Box::new(slot));
    let gear: G = unsafe { &(*slot).gear };
    let mut actions: Vec<&'static Action> = Vec::new();
    for cast in casts {
        let after = list(actions.last().copied());
        actions.push(keep(Action { mainslot: Some(gear), after, ..cast }));
    }
    unsafe {
        (*slot).actions = list(actions);
        &*slot
    }
}
fn echo_cast(v: &Value, label: String) -> Action {
    let label = keep(label);
    let whole = |key: &str| whole(&v[key]);
    let kind = text(&v["kind"]);
    let base = match kind {
        "transform" => {
            let end = whole("end").unwrap();
            let morph = whole("morph").unwrap_or(end);
            let mut cast = transform(end, Some(morph));
            if let Some(arrival) = whole("arrival") {
                cast.blocks.arrival = Some(arrival);
                cast.field_frames = Some(end.max(arrival + STAND_UP));
            }
            if let Some(window) = whole("window") {
                cast.anim_priority = list([(0, 5), (window, 4), (morph, 5)]);
            }
            cast
        }
        "pseudo" => PSEUDO_TRANSFORM,
        "summon" => SUMMON,
        "insta" => INSTA_SUMMON,
        other => panic!("no echo cast {other}"),
    };
    let air = v["air"] == true;
    let word = |key: &str, none: Tag| v[key].as_str().map_or(none, tag);
    let bullets = rows(&v["bullets"]).map(|b| {
        let [at, commit, mv, energy] = [0, 1, 2, 3].map(|i| number(&b[i], 0));
        blow(at as i32, commit as i32, mv, if energy > 0.0 { list([(Energy, energy)]) } else { &[] })
    });
    let [at_cast, after_hit] = changes(v, label, 0);
    Action {
        label,
        cast_position: if air { base.cast_position } else { Grounded },
        end_position: if air && kind == "transform" { Grounded } else { base.end_position },
        cooldown: frames(&v["cooldown"]).or(base.cooldown),
        charges: whole("charges").unwrap_or(base.charges),
        element: word("element", base.element),
        kind: word("type", base.kind),
        scaling: match v["scaling"].as_str() {
            Some(of) => named!(of; Scaling: Atk Hp Def),
            None => base.scaling,
        },
        bullets: list(bullets),
        gear: Gear { at_cast, after_hit, ..BUFF },
        ..base
    }
}

#[test]
fn every_entry_reads() {
    let plain = |from: &'static Entries| from.iter().filter(|(_, v)| v["special"] != true).map(|(name, _)| name);
    for name in plain(&ECHOES) {
        echo(name);
    }
    for name in plain(&SONATAS) {
        sonata(name);
    }
    for name in plain(&WEAPONS) {
        weapon(Rarity::Limited, name);
    }
}
