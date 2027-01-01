use std::collections::BTreeMap;
use std::sync::{LazyLock, Mutex, OnceLock};

use serde_json::Value;

use crate::echoes::echo::*;
use crate::engine::height::{Build, Flight, Knot, LEVEL};
use crate::engine::prelude::*;

mod seconds;

// Read from `data/gear/` on first use, then kept.
pub type Loaded<T> = LazyLock<&'static T>;
pub type Weapons = Loaded<[Weapon]>;

macro_rules! import {
    ($file:literal) => {
        LazyLock::new(|| serde_json::from_str(include_str!(concat!("../../data/", $file))).unwrap())
    };
}
// By the game's ids.
type Entries = LazyLock<BTreeMap<u32, Value>>;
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
fn path(v: &Value) -> &'static [Knot] {
    list(rows(v).map(|knot| Knot {
        at: whole(&knot[0]).unwrap(),
        height: number(&knot[1], 0),
        speed: knot.get(2).and_then(Value::as_f64),
        flies: knot.get(2).is_some_and(Value::is_null),
    }))
}
fn whole(v: &Value) -> Option<i32> {
    v.as_i64().map(|n| n as i32)
}
fn time(v: &Value) -> Option<Time> {
    v.as_f64().map(|seconds| Time::units(seconds::units(seconds)))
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
fn weapon_type(v: &Value) -> WeaponType {
    named!(text(v); WeaponType: Sword Broadblade Pistols Gauntlets Rectifier)
}

fn stats(v: &Value, rank: usize) -> Vec<StatLine> {
    let tagged = |line: &Value| line.get(2).and_then(Value::as_str).map_or(ANY, tag);
    rows(v).map(|line| (stat(text(&line[0])), number(&line[1], rank), tagged(line))).collect()
}
fn piece(v: &Value, name: String, rank: usize) -> Effect {
    Effect { name: keep(name), stats: list(stats(&v["stats"], rank)), ..PIECE }
}
// Written by hand, with the name and stats it is worn with.
fn dressed(mut hand: Effect, plain: Effect) -> Effect {
    hand.name = plain.name;
    hand.stats = list([plain.stats, hand.stats].concat());
    hand
}
// An entry and its name.
fn entry(from: &'static Entries, id: u32) -> (&'static Value, &'static str) {
    let v = from.get(&id).unwrap_or_else(|| panic!("{id} is not in the import"));
    (v, text(&v["name"]))
}

// An echo's is kept by the name its edit left it with.
static ECHO_IDS: Mutex<BTreeMap<&'static str, u32>> = Mutex::new(BTreeMap::new());
pub fn echo_id(name: &str) -> Option<u32> {
    ECHO_IDS.lock().unwrap().get(name).copied()
}
pub fn sonata_id(name: &str) -> Option<u32> {
    SONATAS.iter().find(|(_, v)| v["name"] == name).map(|(&id, _)| id)
}

struct Own {
    element: Tag,
    weapon: WeaponType,
    body: Body,
    max_energy: f64,
    max_forte: [f64; 3],
    stats: &'static [StatLine],
    talents: &'static [StatLine],
    effect: OnceLock<Effect>,
    // Of its jump, then of its dodges in the air, back and forward.
    flights: [Flight; 3],
    build: Build,
}
static OWN: LazyLock<BTreeMap<u32, Own>> = LazyLock::new(|| {
    let own = |v: &Value| Own {
        element: tag(text(&v["element"])),
        weapon: weapon_type(&v["weapon"]),
        body: named!(text(&v["body"]); Body: FemaleS FemaleM FemaleMS FemaleXL MaleS MaleM MaleXL),
        max_energy: number(&v["energy"], 0),
        max_forte: [0, 1, 2].map(|i| number(&v["forte"], i)),
        stats: list(stats(&v["stats"], 0)),
        talents: list(stats(&v["talents"], 0)),
        effect: OnceLock::new(),
        flights: [
            Flight { rise: path(&v["jump"]), ..LEVEL },
            Flight { fall: path(&v["airDodges"][0]), ..LEVEL },
            Flight { fall: path(&v["airDodges"][1]), ..LEVEL },
        ],
        build: Build { half: number(&v["halfHeight"], 0), step: number(&v["stepHeight"], 0) },
    };
    RESONATORS.iter().map(|(&id, v)| (id, own(v))).collect()
});
impl Resonator {
    fn own(&self) -> &'static Own {
        &OWN[&self.id]
    }
    pub fn flights(&self) -> &'static [Flight; 3] {
        &self.own().flights
    }
    pub fn build(&self) -> Build {
        self.own().build
    }
    pub fn element(&self) -> Tag {
        self.own().element
    }
    pub fn weapon(&self) -> WeaponType {
        self.own().weapon
    }
    pub fn body(&self) -> Body {
        self.body.unwrap_or(self.own().body)
    }
    pub fn max_energy(&self) -> f64 {
        self.own().max_energy
    }
    pub fn max_forte(&self) -> [f64; 3] {
        self.max_forte.unwrap_or(self.own().max_forte)
    }
    pub fn stats(&self) -> &'static [StatLine] {
        self.own().stats
    }
    pub fn talents(&self) -> E {
        let own = self.own();
        let name = || if own.talents.is_empty() { "" } else { keep(format!("{}: Talents", self.name)) };
        own.effect.get_or_init(|| Effect { name: name(), stats: own.talents, ..PIECE })
    }
}

// `hand`: what it does past its stat, at each refinement.
pub fn weapon(tier: Rarity, id: u32, hand: [Effect; 5]) -> &'static [Weapon] {
    let (v, name) = entry(&WEAPONS, id);
    list(hand.into_iter().enumerate().map(|(rank, hand)| {
        let effect = dressed(hand, piece(v, name.to_string(), rank));
        Weapon { rank: rank + 1, id, kind: weapon_type(&v["kind"]), tier, effect }
    }))
}

// Which echoes a sonata has tells how many 4-costs it can be worn with: these are only that, a name and a cost.
static CARRIERS: LazyLock<BTreeMap<u32, &Mainslot>> = LazyLock::new(|| {
    let carrier = |v: &'static Value| Mainslot {
        effect: Effect { name: text(&v["name"]), ..PIECE },
        cost: whole(&v["cost"]).unwrap(),
        stats: &[],
        actions: &[],
    };
    ECHOES.iter().map(|(&id, v)| (id, keep(carrier(v)) as &Mainslot)).collect()
});
// `hand`: what its last piece does past its stats.
pub fn sonata(id: u32, hand: Effect) -> &'static Sonata {
    let (v, name) = entry(&SONATAS, id);
    let mut hand = Some(hand);
    let mut at = |pieces: &str, none: Effect| match v.get(pieces) {
        Some(v) => dressed(hand.take().unwrap_or(PIECE), piece(v, format!("{name} {pieces}pc"), 0)),
        None => none,
    };
    keep(Sonata {
        five: at("5", SONATA.five),
        three: at("3", SONATA.three),
        two: at("2", SONATA.two),
        one: at("1", SONATA.one),
        echoes: list(rows(&v["echoes"]).map(|echo| CARRIERS[&(echo.as_u64().unwrap() as u32)])),
    })
}

pub fn echo(id: u32) -> &'static Mainslot {
    echo_of(id, false, |_, _| ())
}
// `edit`: what it does past the import, or in its place.
pub fn echo_with(id: u32, edit: fn(&mut Mainslot, &mut Vec<Action>)) -> &'static Mainslot {
    echo_of(id, true, edit)
}
fn echo_of(id: u32, by_hand: bool, edit: fn(&mut Mainslot, &mut Vec<Action>)) -> &'static Mainslot {
    let (v, name) = entry(&ECHOES, id);
    assert!(by_hand || v["buffs"] != true, "{name} has buffs, which are to be written by hand");
    let stages = rows(&v["casts"]).count();
    let named = |i: usize| named(keep(name.to_string())).stage(if stages > 1 { i as u32 + 1 } else { 0 });
    let mut casts: Vec<_> = rows(&v["casts"]).enumerate().map(|(i, cast)| echo_cast(cast, named(i))).collect();
    let mut effect = piece(v, name.to_string(), 0);
    let stats = std::mem::take(&mut effect.stats);
    let mut slot = Mainslot { effect, cost: whole(&v["cost"]).unwrap(), stats, actions: &[] };
    edit(&mut slot, &mut casts);
    ECHO_IDS.lock().unwrap().insert(slot.effect.name, id);
    // Its casts name its effect, and it names its casts: they are filled in once it has a place.
    let slot = Box::into_raw(Box::new(slot));
    let effect: E = unsafe { &(*slot).effect };
    let mut actions: Vec<&'static Action> = Vec::new();
    for cast in casts {
        let after = list(actions.last().copied());
        actions.push(keep(Action { mainslot: Some(effect), after, ..cast }));
    }
    unsafe {
        (*slot).actions = list(actions);
        &*slot
    }
}
fn echo_cast(v: &Value, name: Title) -> Action {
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
    Action {
        name,
        cast_position: if air { base.cast_position } else { Grounded },
        end_position: if air && kind == "transform" { Grounded } else { base.end_position },
        cooldown: time(&v["cooldown"]).or(base.cooldown),
        charges: whole("charges").unwrap_or(base.charges),
        element: word("element", base.element),
        kind: word("type", base.kind),
        scaling: match v["scaling"].as_str() {
            Some(of) => named!(of; Scaling: Atk Hp Def),
            None => base.scaling,
        },
        bullets: list(bullets),
        ..base
    }
}
