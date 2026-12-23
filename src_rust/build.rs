use std::{env, fmt::Write, fs, path::Path};

use serde_json::Value;

fn option(v: &Value) -> String {
    v.as_i64().map_or("None".into(), |n| format!("Some({n})"))
}
fn number(v: Option<&Value>) -> String {
    format!("{:?}", v.and_then(Value::as_f64).unwrap_or(0.0))
}
fn list<'a>(rows: impl Iterator<Item = String> + 'a) -> String {
    format!("&[{}]", rows.collect::<Vec<_>>().join(", "))
}
fn span(v: &Value) -> String {
    v.as_array().map_or("None".into(), |s| format!("Some(({}, {}))", s[0], s[1]))
}
fn kind(name: &str) -> Option<&'static str> {
    Some(match name {
        "energy" => "Energy",
        "concerto" => "Concerto",
        "stamina" => "Stamina",
        "offtune" => "Offtune",
        "heal" => "Heal",
        "forte1" => "Forte1",
        "forte2" => "Forte2",
        "forte3" => "Forte3",
        "forte4" => "Forte4",
        _ => return None,
    })
}
fn pairs(v: &Value) -> impl Iterator<Item = (&String, &Value)> {
    v.as_object().into_iter().flatten()
}

fn play(m: &Value) -> String {
    let hits = list(m["hits"].as_array().into_iter().flatten().map(|h| {
        let at = &h["hitFrame"];
        let commit = h.get("commitFrame").unwrap_or(at);
        let gives =
            list(pairs(h).filter_map(|(name, n)| Some(format!("(Kind::{}, {})", kind(name)?, number(Some(n))))));
        let kind = h["type"].as_str().unwrap().to_uppercase();
        format!("Hit {{ at: {at}, commit: {commit}, mv: {}, kind: {kind}, gives: {gives} }}", number(h.get("mv")))
    }));
    let on_cast = list(pairs(&m["onCast"]).map(|(name, v)| {
        let kind = kind(name).unwrap_or_else(|| panic!("onCast {name}"));
        let amount = if v.is_number() { format!("Some({:?})", v.as_f64().unwrap()) } else { "None".into() };
        format!("(Kind::{kind}, {amount})")
    }));
    let effects = list(pairs(&m["effects"]).map(|(name, rows)| {
        let kind = kind(name).unwrap_or_else(|| panic!("effect {name}"));
        let rows = list(rows.as_array().unwrap().iter().map(|r| format!("({}, {})", r[0], number(r.get(1)))));
        format!("(Kind::{kind}, {rows})")
    }));
    let mut anim: Vec<(i64, &Value)> =
        pairs(&m["animPriority"]).map(|(frame, tier)| (frame.parse().unwrap(), tier)).collect();
    anim.sort_by_key(|(frame, _)| *frame);
    let clears = match &m["clearsBreak"] {
        Value::Bool(false) => "Some(None)".into(),
        Value::Number(n) => format!("Some(Some({n}))"),
        _ => "None".to_string(),
    };
    let block = |k: &str| m["blocks"].get(k).cloned().unwrap_or(0.into());
    let stamina = list(
        m["stamina"].as_array().into_iter().flatten().map(|r| format!("({}, {:?})", r[0], r[1].as_f64().unwrap())),
    );
    let rates = list(m["staminaRate"].as_array().into_iter().flatten().map(|r| {
        let midair = r.get(3).and_then(Value::as_bool).unwrap_or(false);
        format!("Rate {{ from: {}, to: {}, per_second: {:?}, midair: {midair} }}", r[0], r[1], r[2].as_f64().unwrap())
    }));
    format!(
        "Play {{ cast_priority: {}, cooldown: {}, chain_frame: {}, break_point: {}, end_skill: {}, field_frames: {}, \
         qte_frames: {}, anim_priority: {}, swap: {}, input: {}, dodge: {}, clears_break: {clears}, timestop: {}, \
         motion_stop: {}, hits: {hits}, on_cast: {on_cast}, effects: {effects}, stamina: {stamina}, \
         stamina_rate: {rates}, slice: WHOLE }}",
        m["castPriority"].as_i64().unwrap_or(0),
        option(&m["cooldown"]),
        option(&m["chainFrame"]),
        option(&m["breakPoint"]),
        m["endSkill"],
        option(&m["fieldFrames"]),
        option(&m["qteFrames"]),
        list(anim.iter().map(|(frame, tier)| format!("({frame}, {tier})"))),
        block("swap"),
        block("input"),
        block("dodge"),
        span(&m["timestop"]),
        span(&m["motionStop"]),
    )
}

fn main() {
    let import = Path::new(&env::var("CARGO_MANIFEST_DIR").unwrap()).join("../import");
    println!("cargo:rerun-if-changed={}", import.display());
    let mut out = String::new();
    let mut files: Vec<_> = fs::read_dir(&import).unwrap().map(|f| f.unwrap().path()).collect();
    files.sort();
    for file in files.iter().filter(|f| f.extension().is_some_and(|e| e == "json") && !f.ends_with("resonators.json")) {
        let id = file.file_stem().unwrap().to_str().unwrap();
        let data: Value = serde_json::from_str(&fs::read_to_string(file).unwrap()).unwrap();
        if !pairs(&data).all(|(_, m)| m["endSkill"].is_number()) {
            continue;
        }
        writeln!(out, "pub const M{id}: &[(&str, Play)] = &[").unwrap();
        for (name, m) in pairs(&data) {
            writeln!(out, "({name:?}, {}),", play(m)).unwrap();
        }
        writeln!(out, "];").unwrap();
    }
    fs::write(Path::new(&env::var("OUT_DIR").unwrap()).join("frames.rs"), out).unwrap();
}
