use serde_json::{Map, Value, json};

use crate::engine::action::{NEVER, P};
use crate::engine::resonator::{Mainslot, Moves};
use crate::engine::stats::{Cast, Input, Position};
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
            "swap": swap, "input": p.common, "dodge": p.dodge, "morph": p.morph, "arrival": p.arrival,
        },
        "timestop": span(p.timestop),
        "motionStop": span(p.motion_stop),
        "bullets": bullets.map(|s| json!({ "hitFrame": s.at, "commitFrame": s.commit, "mv": number(s.mv) }))
            .collect::<Value>(),
    })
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
