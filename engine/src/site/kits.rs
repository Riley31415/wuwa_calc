use serde_json::{Map, Value, json};

use crate::engine::action::{NEVER, Need, P};
use crate::engine::effect::{E, row_text};
use crate::engine::resonator::{Mainslot, Moves};
use crate::engine::stats::{Cast, INPUTS, Input, Position};
use crate::gear::echo_id;
use crate::resonators::LOADOUTS;

fn number(n: f64) -> Value {
    if n.fract() == 0.0 && n.abs() < 1e15 { json!(n as i64) } else { json!(n) }
}
fn known(frame: i32) -> Option<i32> {
    (frame < NEVER).then_some(frame)
}
fn span(of: (i32, i32)) -> Option<(i32, i32)> {
    (of.1 > 0).then_some(of)
}
fn action(p: P) -> Value {
    let bullets = p.shots.iter().filter(|s| s.mv > 0.0);
    // Its time stop bars a swap by itself: that is no block of its data.
    let stopped = (p.timestop.0 + p.timestop.1).min(p.end_skill);
    let swap = if p.swap == stopped { 0 } else { p.swap };
    json!({
        "name": p.name,
        "midair": p.action.cast_position == Position::Midair,
        "chainFrame": known(p.chain_frame),
        "endSkill": p.end_skill,
        "castPriority": p.cast_priority,
        "animPriority": p.anim_priority,
        "blocks": {
            "swap": swap, "input": p.common, "dodge": p.dodge, "jump": p.jump, "echo": p.echo,
            "morph": p.morph, "arrival": p.arrival,
        },
        "timestop": span(p.timestop),
        "motionStop": span(p.motion_stop),
        "bullets": bullets.map(|s| json!({ "hitFrame": s.at, "commitFrame": s.commit, "mv": number(s.mv) }))
            .collect::<Value>(),
    })
}
fn played(p: P) -> Value {
    json!({ "name": p.name, "plays": p.action.plays.iter().map(|m| m.key).collect::<Value>() })
}
// What lets an input give this press, and its place among those of that input.
fn asked(p: P) -> Value {
    let effects = |of: &[E]| -> Value {
        let rows = |e: &E| e.rows.iter().map(|&row| row_text(row)).collect::<Value>();
        of.iter().map(|e| json!({ "name": e.name, "rows": rows(e) })).collect()
    };
    let need = |n: &Need| match *n {
        Need::Least(kind, n) => json!([format!("{kind:?}"), ">=", number(n)]),
        Need::Most(kind, n) => json!([format!("{kind:?}"), "<=", number(n)]),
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
        "needs": p.needs.iter().map(need).collect::<Value>(),
        "cooldown": p.cooldown.is_some(),
        "root": a.root().press().name,
    });
    out.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
    out
}
fn presses(moves: &Moves) -> Value {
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
    ALL.iter().filter(|&&on| on != Input::Echo).flat_map(|&on| moves.on(on)).map(|&p| asked(p)).collect()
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

// Every press that hits, for `extract/engine/check.py` to hold against the game: by the resonator's id, and by the
// mainslot's.
pub fn kits() -> Value {
    let (mut kits, mut echoes) = (Map::new(), Map::new());
    for of in LOADOUTS {
        let r = of.resonator;
        let slots = || of.sets.iter().map(|set| -> &'static Mainslot { set.mainslot });
        kits.entry(r.id.to_string()).or_insert_with(|| {
            let moves = Moves::new(r, slots().next().unwrap());
            let hits = r.presses().map(|a| a.press()).filter(|p| p.end_skill > 0);
            json!({
                "name": r.name,
                "actions": hits.filter(|p| p.shots.iter().any(|s| s.mv > 0.0)).map(action).collect::<Value>(),
                "moves": dodges(&moves),
                "presses": presses(&moves),
                "maxForte": r.max_forte(),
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
