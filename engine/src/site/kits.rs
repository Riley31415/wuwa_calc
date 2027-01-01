use std::ptr;

use serde_json::{Map, Value, json};

use super::effects::Effects;
use super::reach::LISTED;
use crate::engine::action::{Action, NEVER, Need, P, Recharge, Shot, StackNeed};
use crate::engine::effect::{Duration, E, Effect, Shows, Trigger, row_text};
use crate::engine::frames::Kind;
use crate::engine::gauges::Bars;
use crate::engine::resonator::{Mainslot, Moves, Resonator};
use crate::engine::stamina::Rate;
use crate::engine::stats::*;
use crate::engine::time::Time;
use crate::gear::echo_id;
use crate::resonators::LOADOUTS;

const KINDS: [Kind; 10] = [
    Kind::Energy,
    Kind::Concerto,
    Kind::Forte1,
    Kind::Forte2,
    Kind::Forte3,
    Kind::Offtune,
    Kind::DirectOfftune,
    Kind::Forte4,
    Kind::Stamina,
    Kind::Heal,
];
// As `data/` has them.
const ELEMENTS: [&str; 8] = ["", "Aero", "Electro", "Fusion", "Glacio", "Spectro", "Havoc", "Physical"];
const TYPES: [&str; 14] = [
    "",
    "Basic",
    "Heavy",
    "Skill",
    "Liberation",
    "Intro",
    "Outro",
    "Echo",
    "Status",
    "Break",
    "Rupture",
    "Concord",
    "Hack",
    "Utility",
];
const SUBTYPES: [&str; 7] =
    ["", "Coordinated", "SpectroFrazzle", "AeroErosion", "FusionBurst", "GlacioChafe", "ElectroFlare"];

pub fn number(n: f64) -> Value {
    if n.fract() == 0.0 && n.abs() < 1e15 { json!(n as i64) } else { json!(n) }
}
fn known(frame: i32) -> Option<i32> {
    (frame < NEVER).then_some(frame)
}
fn casts(blocked: &[(Cast, i32)]) -> Value {
    blocked.iter().map(|&(cast, until)| (format!("{cast:?}"), json!(until))).collect()
}
fn span(of: (i32, i32)) -> Option<(i32, i32)> {
    (of.1 > 0).then_some(of)
}
fn action(p: P) -> Value {
    let bullets = p.shots.iter().filter(|s| s.mv > 0.0);
    json!({
        "name": p.name,
        "midair": p.action.cast_position == Position::Midair,
        "chainFrame": known(p.chain_frame),
        "endSkill": p.end_skill,
        "castPriority": p.cast_priority,
        "animPriority": p.anim_priority,
        "blocks": {
            "swap": p.swap, "input": p.common, "dodge": p.dodge, "jump": p.jump, "echo": p.echo,
            "casts": casts(&p.blocked_casts),
            "morph": p.morph, "arrival": p.arrival,
        },
        "timestop": span(p.timestop),
        "motionStop": span(p.motion_stop),
        "bullets": bullets.map(|s| json!({ "hitFrame": s.at, "commitFrame": s.commit, "mv": number(s.mv) }))
            .collect::<Value>(),
    })
}
fn bars(of: &Bars) -> Value {
    let some = KINDS.iter().filter(|&&kind| of[kind] != 0.0);
    Value::Object(some.map(|&kind| (format!("{kind:?}"), number(of[kind]))).collect())
}
fn word<'a>(names: &[&'a str], word: u32, band: u32) -> &'a str {
    names[(word >> band & 0x3f) as usize]
}
// A tag by what the data calls it.
pub fn tag_text(tag: Tag) -> &'static str {
    let bands: [(&[&str], u32); 3] = [(&ELEMENTS, 0), (&TYPES, 6), (&SUBTYPES, 12)];
    bands.into_iter().map(|(names, band)| word(names, tag.0, band)).find(|name| !name.is_empty()).unwrap_or("")
}
fn set(slots: &[(&str, bool)]) -> Vec<String> {
    slots.iter().filter(|(_, is_set)| *is_set).map(|(name, _)| name.to_string()).collect()
}
fn need(of: &Need) -> Value {
    match *of {
        Need::Least(kind, n) => json!([format!("{kind:?}"), ">=", number(n)]),
        Need::Most(kind, n) => json!([format!("{kind:?}"), "<=", number(n)]),
    }
}
fn shot(s: &Shot) -> Value {
    json!({
        "at": s.at,
        "commit": s.commit,
        "mv": number(s.mv),
        "element": word(&ELEMENTS, s.word, 0),
        "type": word(&TYPES, s.word, 6),
        "subtype": word(&SUBTYPES, s.word, 12),
        "scaling": format!("{:?}", s.scaling),
        "gives": bars(&s.gives),
        "hooks": set(&[
            ("at_hit", !s.at_hit.is_empty()),
            ("on_hit", s.on_hit.is_some()),
            ("every_hit", s.every_hit.is_some()),
        ]),
    })
}
// What an effect has written, by its fields' names.
fn slots(e: &Effect) -> Vec<String> {
    let never = |t: &Trigger| matches!(t, Trigger::Never);
    set(&[
        ("shows", !matches!(e.shows, Shows::Count)),
        ("max_stacks", e.max_stacks != 1),
        ("duration", !matches!(e.duration, Duration::Frames(0))),
        ("expires_by", e.expires_by != 0),
        ("pauses", e.pauses),
        ("stats", !e.stats.is_empty()),
        ("when", !matches!(e.when, Trigger::Always)),
        ("per_stack", e.per_stack),
        ("worn", e.worn),
        ("pays", !e.pays.is_empty()),
        ("retypes", e.retypes.is_some()),
        ("at_start", !e.at_start.is_empty()),
        ("at_cast", !e.at_cast.is_empty()),
        ("grants", !e.grants.is_empty()),
        ("at_hit", !e.at_hit.is_empty()),
        ("after_hit", !e.after_hit.is_empty()),
        ("at_end", !e.at_end.is_empty()),
        ("at_every_cast", !e.at_every_cast.is_empty()),
        ("at_every_hit", !e.at_every_hit.is_empty()),
        ("on_start", e.on_start.is_some()),
        ("on_cast", e.on_cast.is_some()),
        ("on_hit", e.on_hit.is_some()),
        ("on_after_hit", e.on_after_hit.is_some()),
        ("on_end", e.on_end.is_some()),
        ("every_cast", e.every_cast.is_some()),
        ("every_hit", e.every_hit.is_some()),
        ("apply", e.apply.is_some()),
        ("converts", !e.converts.is_empty()),
        ("lost_at_cast", !never(&e.lost_at_cast)),
        ("lost_at_end", !never(&e.lost_at_end)),
        ("lost_on_swap", e.lost_on_swap),
        ("lost_with_it", !e.lost_with_it.is_empty()),
        ("barred_by", e.barred_by.is_some()),
        ("tick", e.tick.is_some()),
    ])
}
fn recharge(of: &Recharge, p: P, all: &[P]) -> Value {
    let seconds = |time: Time| number(f64::from(time.in_units()) / 6000.0);
    let same = |other: &&P| !ptr::eq(**other, p) && other.cooldown.is_some_and(|its| its.key == of.key);
    json!({
        "seconds": seconds(of.time),
        "charges": of.charges,
        "upgrade": of.upgrade.map(|(held, time, charges)| json!([held.name, seconds(time), charges])),
        "with": all.iter().filter(same).map(|other| json!(other.name)).collect::<Value>(),
    })
}
// The static of the kit that it is, or is another form of.
pub fn item(p: P, r: &Resonator) -> Option<&'static str> {
    let (.., names) = LISTED.iter().find(|(_, id, _)| *id == r.id)?;
    let names = &names[names.len() - r.actions.len()..];
    let mut of: Option<&'static Action> = Some(p.action);
    while let Some(a) = of {
        if let Some(at) = r.actions.iter().position(|listed| ptr::eq(*listed, a)) {
            return Some(names[at]);
        }
        of = a.form_of;
    }
    None
}
// All else a press is made of: two of the same `asked` and `made` play alike, but for the code of the hooks named.
fn made(p: P, all: &[P]) -> Value {
    let a = p.action;
    let rate = |r: &Rate| json!([r.from, known(r.to), number(r.per_second), r.midair]);
    let mut hooks = set(&[("resolve", a.resolve.is_some()), ("waits", a.waits.is_some())]);
    hooks.extend(slots(p.effect));
    let mut out = json!({
        "subcast": format!("{:?}", a.subcast),
        "node": format!("{:?}", a.node()),
        "chainFrame": known(p.chain_frame),
        "breakPoint": known(p.break_point),
        "endSkill": p.end_skill,
        "fieldFrames": p.field_frames,
        "qteFrames": p.qte_frames,
        "castPriority": p.cast_priority,
        "animPriority": p.anim_priority,
        "clearsBreak": p.clears_break,
        "blocks": {
            "swap": p.swap, "input": p.common, "dodge": p.dodge, "jump": p.jump, "echo": p.echo,
            "casts": casts(&p.blocked_casts),
            "morph": p.morph, "arrival": p.arrival, "tuneBreak": p.tune_break,
        },
        "timestop": span(p.timestop),
        "motionStop": span(p.motion_stop),
    });
    let more = json!({
        "shots": p.shots.iter().map(shot).collect::<Value>(),
        "picked": p.picked.as_ref().map(|of| {
            let asked: Vec<i32> = of.asks.iter().map(|&(at, _)| at).collect();
            json!({ "need": need(&of.need), "asked": asked, "shots": of.other.shots.iter().map(shot).collect::<Value>() })
        }),
        "gives": bars(&p.gives),
        "empties": p.empties.iter().map(|kind| format!("{kind:?}")).collect::<Value>(),
        "renames": a.renames.iter().map(|(from, to)| json!([format!("{from:?}"), format!("{to:?}")])).collect::<Value>(),
        "stamina": p.stamina_gains.iter().map(|&(at, n)| json!([at, number(n)])).collect::<Value>(),
        "staminaRate": p.stamina_rate.iter().map(rate).collect::<Value>(),
        "cooldown": p.cooldown.as_ref().map(|of| recharge(of, p, all)),
        "pace": format!("{:?}", p.pace),
        "mainslot": a.mainslot.map(|echo| echo.name),
        "effect": p.effect.name,
        "is": set(&[("field", a.field), ("keeps_chain", a.keeps_chain)]),
        "hooks": hooks,
    });
    out.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
    out
}
fn played(p: P) -> Value {
    let plays = p.action.plays;
    // Which of its frames each begins on: none of one another body plays.
    let begins = plays.iter().map(|m| (!m.is_apart()).then(|| m.begins())).collect::<Value>();
    json!({ "name": p.name, "plays": plays.iter().map(|m| m.key).collect::<Value>(), "begins": begins })
}
// What lets an input give this press, and its place among those of that input.
fn asked(p: P, r: &Resonator, all: &[P]) -> Value {
    let effects = |of: &[E]| -> Value {
        let rows = |e: &E| e.rows.iter().map(|&row| row_text(row)).collect::<Value>();
        of.iter().map(|e| json!({ "name": e.name, "rows": rows(e) })).collect()
    };
    let stacks = |of: &StackNeed| {
        let (e, sign, n) = match *of {
            StackNeed::Least(e, n) => (e, ">=", n),
            StackNeed::Most(e, n) => (e, "<=", n),
        };
        json!({ "of": effects(&[e]), "sign": sign, "n": n })
    };
    let a = p.action;
    let mut out = played(p);
    let more = json!({
        "cast": format!("{:?}", p.cast),
        "input": format!("{:?}", p.input),
        "priority": p.input_priority,
        "position": format!("{:?}", a.cast_position),
        "ends": format!("{:?}", p.end_position),
        "after": a.after.iter().map(|of| played(of.press())).collect::<Value>(),
        "afterCasts": a.after_casts.iter().map(|cast| format!("{cast:?}")).collect::<Value>(),
        "inWindow": a.in_window,
        "holds": effects(a.holds),
        "lacks": effects(a.lacks),
        "stacks": a.stacks.iter().map(stacks).collect::<Value>(),
        "hold": p.input.held().then_some(p.hold),
        "needs": p.needs.iter().map(need).collect::<Value>(),
        "cooldown": p.cooldown.is_some(),
        "root": a.root().press().name,
        "item": item(p, r),
        "made": made(p, all),
    });
    out.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
    out
}
fn presses(moves: &Moves) -> Vec<P> {
    const ALL: [Input; INPUTS] = [
        Input::Basic,
        Input::BasicHold,
        Input::Skill,
        Input::SkillHold,
        Input::Liberation,
        Input::LiberationHold,
        Input::Echo,
        Input::Dodge,
        Input::PerfectDodge,
        Input::Jump,
        Input::TuneBreak,
        Input::Intro,
        Input::SwapOut,
        Input::SwapIn,
        Input::Auto,
        Input::None,
    ];
    ALL.iter().filter(|&&on| on != Input::Echo).flat_map(|&on| moves.on(on)).copied().collect()
}
fn pressed(of: &[P], r: &Resonator, all: &[P]) -> Value {
    of.iter().map(|&p| asked(p, r, all)).collect()
}
fn dodges(moves: &Moves) -> Value {
    let named = |p: &P| {
        let kind = match p.cast {
            Cast::GroundDodge => "ground",
            Cast::AirDodge => "air",
            Cast::PerfectDodge => "perfect",
            _ => return None,
        };
        let way = if p.input_priority == -2 { "forward" } else { "back" };
        let frames = json!({ "chain": known(p.chain_frame), "total": p.end_skill });
        (p.end_skill > 0).then(|| (format!("{kind} {way}"), frames))
    };
    // The last of a name wins, as the plain one comes behind those of a form.
    [Input::Dodge, Input::PerfectDodge].iter().flat_map(|&on| moves.on(on)).filter_map(named).collect()
}

// What a kit wears, what its Matrix is, and what each press does beside its hits, over all the effects those lead to.
fn effects(r: &'static Resonator, all: &[P]) -> Value {
    let mut of = Effects::new(r, all);
    let (own, matrix) = (of.fields(&r.effect), r.matrix.map(|matrix| of.named(matrix)));
    let sequences: Vec<String> = r.sequences.iter().map(|piece| of.named(piece)).collect();
    let inherents: Vec<String> = r.inherents.iter().map(|piece| of.named(piece)).collect();
    let mut presses = Map::new();
    for p in all {
        let name = item(p, r).unwrap_or(&p.name).to_string();
        let hits: Map<String, Value> = p
            .shots
            .iter()
            .enumerate()
            .filter(|(_, shot)| !shot.at_hit.is_empty())
            .map(|(nth, shot)| (nth.to_string(), of.changes(shot.at_hit)))
            .collect();
        let effect = of.fields(p.effect);
        let of_it = json!({ "effect": effect, "hits": hits });
        if effect != json!({}) || !hits.is_empty() {
            presses.insert(name, of_it);
        }
    }
    json!({ "own": own, "matrix": matrix, "sequences": sequences, "inherents": inherents, "presses": presses, "all": of.all() })
}

// Every press that hits, for the data export's `check.py` to hold against the game: by the resonator's id, and by the
// mainslot's.
pub fn kits() -> Value {
    let (mut kits, mut echoes) = (Map::new(), Map::new());
    for of in LOADOUTS {
        let r = of.resonator;
        let slots = || of.sets.iter().map(|set| -> &'static Mainslot { set.mainslot });
        kits.entry(r.id.to_string()).or_insert_with(|| {
            let moves = Moves::new(r, slots().next().unwrap());
            let all = presses(&moves);
            // What comes of a press or a buff, and what stands in for another press.
            let told: Vec<_> = r.presses().map(ptr::from_ref).collect();
            let unlisted: Vec<P> =
                r.actions.iter().filter(|a| !told.contains(&ptr::from_ref(**a))).map(|a| a.press()).collect();
            let hits = r.presses().map(|a| a.press()).filter(|p| p.end_skill > 0);
            json!({
                "name": r.name,
                "actions": hits.filter(|p| p.shots.iter().any(|s| s.mv > 0.0)).map(action).collect::<Value>(),
                "moves": dodges(&moves),
                "presses": pressed(&all, r, &all),
                "played": pressed(&unlisted, r, &all),
                "maxForte": r.max_forte(),
                "effects": effects(r, &[&all[..], &unlisted].concat()),
                "tuneBreaks": moves.on(Input::TuneBreak).iter().map(|&p| action(p)).collect::<Value>(),
            })
        });
        for slot in slots() {
            let Some(id) = echo_id(slot.effect.name) else { continue };
            let casts = || slot.actions.iter().map(|a| action(a.press())).collect::<Value>();
            echoes.entry(id.to_string()).or_insert_with(|| json!({ "name": slot.effect.name, "actions": casts() }));
        }
    }
    json!({ "kits": kits, "echoes": echoes })
}
