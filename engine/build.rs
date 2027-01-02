use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{LazyLock, Mutex};
use std::{collections::HashSet, env, fmt::Write, fs, thread};

use fields::Fields;
use kit::Kit;
use pieces::{Gifts, Piece, Taken, There};
use presses::dodges::{self, Locks};
use presses::{Data, Made, Maker};
use serde_json::Value;

#[path = "build/fields.rs"]
mod fields;
#[path = "build/kit.rs"]
mod kit;
#[path = "build/pieces.rs"]
mod pieces;
#[path = "build/presses.rs"]
mod presses;
#[path = "src/gear/seconds.rs"]
mod seconds;
#[path = "build/sides.rs"]
mod sides;

fn option(v: &Value) -> String {
    v.as_i64().map_or("None".into(), |n| format!("Some({n})"))
}
// The frame a bullet's time acts on: the first at or past it.
fn frames(v: &Value) -> Option<i32> {
    v.as_f64().map(frames_in)
}
fn frames_in(seconds: f64) -> i32 {
    (f64::from(seconds::units(seconds)) / 100.0).ceil() as i32
}
fn number(v: Option<&Value>) -> String {
    format!("{:?}", v.and_then(Value::as_f64).unwrap_or(0.0))
}
// `Time` as the engine counts it.
fn exact(v: &Value) -> Option<String> {
    v.as_f64().map(|seconds| format!("Time::units({})", seconds::units(seconds)))
}
fn or_none(time: Option<String>) -> String {
    time.unwrap_or("Time::NONE".into())
}
// In frames, whole or not: the reader refuses one it can't take.
fn ticks(v: &Value) -> String {
    format!("{:?}", v.as_f64().unwrap_or(0.0) * 60.0)
}
fn list<'a>(rows: impl Iterator<Item = String> + 'a) -> String {
    format!("&[{}]", rows.collect::<Vec<_>>().join(", "))
}
fn span(v: &Value) -> String {
    v.as_array().map_or("None".into(), |s| format!("Some(({}, {}))", s[0], s[1]))
}
// What the handler of a tag refuses, by the name the data has the tag by (`action::Block`).
fn refusal(tag: &str) -> Option<&'static str> {
    Some(match tag {
        "不能切人" => "Swap",
        "输入硬直" => "Common",
        "被击硬直时间" => "Stunned",
        "行为限制.禁止跳跃" => "GroundJump",
        "行为限制.滑翔禁止" => "Glide",
        "输入限制.禁止攻击" => "Key(Input::Basic)",
        "输入限制.禁止技能" => "Key(Input::Skill)",
        "输入限制.禁止大招" => "Key(Input::Liberation)",
        "输入限制.禁止幻象2" => "Key(Input::Echo)",
        "输入限制.禁止闪避" => "Key(Input::Dodge)",
        "输入限制.禁止跳跃" => "Key(Input::Jump)",
        "技能限制.禁止普攻" => "Genre(Cast::Basic)",
        "技能限制.禁止蓄力攻击" => "Genre(Cast::Heavy)",
        "技能限制.禁止E技能" => "Genre(Cast::Skill)",
        "技能限制.禁止大招" => "Genre(Cast::Liberation)",
        "技能限制.禁止QTE" => "Genre(Cast::Intro)",
        "技能限制.禁止地面闪避" => "Genre(Cast::GroundDodge)",
        "技能限制.禁止极限闪避" => "Genre(Cast::PerfectDodge)",
        "技能限制.禁止战斗幻象技能" => "Genre(Cast::Echo)",
        "技能限制.禁止空中闪避" => "Genre(Cast::AirDodge)",
        "camera" => "Camera",
        _ => return None,
    })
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

fn variant(of: &str, v: &Value, unset: &str) -> String {
    format!("{of}::{}", v.as_str().unwrap_or(unset))
}
// SpectroFrazzle is SPECTRO_FRAZZLE.
fn tag(v: &Value) -> String {
    let split = |c: char| if c.is_uppercase() { format!("_{c}") } else { c.to_uppercase().to_string() };
    v.as_str().unwrap_or("Any").chars().map(split).collect::<String>().trim_start_matches('_').into()
}

fn play(name: &str, m: &Value) -> String {
    let cooldown = exact(&m["cooldownSeconds"]).map_or("None".into(), |time| format!("Some({time})"));
    let hits = list(m["hits"].as_array().into_iter().flatten().map(|h| {
        fields::HIT.check(name, h);
        let at = &h["hitFrame"];
        let commit = h.get("commitFrame").unwrap_or(at);
        let asked = h.get("launchFrame").unwrap_or(commit);
        let gives =
            list(pairs(h).filter_map(|(name, n)| Some(format!("(Kind::{}, {})", kind(name)?, number(Some(n))))));
        let tags =
            format!("element: {}, kind: {}, subtype: {}", tag(&h["element"]), tag(&h["type"]), tag(&h["subtype"]));
        let scaling = variant("Scaling", &h["scaling"], "None");
        let mv = number(h.get("mv"));
        let damage = h["damage"].as_i64().unwrap_or(0);
        format!("Hit {{ at: {at}, commit: {commit}, asked: {asked}, mv: {mv}, damage: {damage}, {tags}, scaling: {scaling}, gives: {gives} }}")
    }));
    let at_cast = pairs(&m["onCast"]).flat_map(|(name, v)| one_by_one(v).iter().map(move |v| (name, v)));
    let on_cast = list(at_cast.map(|(name, v)| {
        let kind = kind(name).unwrap_or_else(|| panic!("onCast {name}"));
        let amount = if v.is_number() { format!("Some({:?})", v.as_f64().unwrap()) } else { "None".into() };
        format!("(Kind::{kind}, {amount})")
    }));
    let effects = list(pairs(&m["effects"]).map(|(name, rows)| {
        let kind = kind(name).unwrap_or_else(|| panic!("effect {name}"));
        let rows = list(rows.as_array().unwrap().iter().map(|r| {
            let empties = r.get(2).is_some();
            format!("Moved {{ at: {}, amount: {}, empties: {empties} }}", r[0], number(r.get(1)))
        }));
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
    let blocks = list(pairs(&m["blocks"]).map(|(tag, spans)| {
        let until = spans.as_array().and_then(|spans| spans.last()).and_then(|span| span[1].as_i64()).unwrap();
        format!("(Block::{}, {until})", refusal(tag).unwrap_or_else(|| panic!("{name}: no handler refuses by {tag}")))
    }));
    let stamina = list(
        m["stamina"].as_array().into_iter().flatten().map(|r| format!("({}, {:?})", r[0], r[1].as_f64().unwrap())),
    );
    let rates = list(m["staminaRate"].as_array().into_iter().flatten().map(|r| {
        let midair = r.get(3).and_then(Value::as_bool).unwrap_or(false);
        format!("Rate {{ from: {}, to: {}, per_second: {:?}, midair: {midair} }}", r[0], r[1], r[2].as_f64().unwrap())
    }));
    let holds =
        m["holds"].as_array().into_iter().flatten().map(|n| n.as_i64().map_or("HOLD_BUFFER".into(), |n| n.to_string()));
    let holds = format!("[{}]", holds.collect::<Vec<String>>().join(", "));
    let path = |of: &str| {
        let knot = |k: &Value| {
            let speed = k[2].as_f64().map_or("None".into(), |speed| format!("Some({speed:?})"));
            let flies = k.get(2).is_some_and(Value::is_null);
            format!("Knot {{ at: {}, height: {:?}, speed: {speed}, flies: {flies} }}", k[0], k[1].as_f64().unwrap())
        };
        list(m[of].as_array().into_iter().flatten().map(knot))
    };
    let bound = m["bound"].as_i64().map_or("NEVER".into(), |at| at.to_string());
    let flight = if ["rise", "fall", "touches"].iter().all(|of| m[*of].is_null()) {
        "LEVEL".into()
    } else {
        let (rise, fall, touches) = (path("rise"), path("fall"), option(&m["touches"]));
        format!("Flight {{ rise: {rise}, fall: {fall}, bound: {bound}, touches: {touches} }}")
    };
    let air = list(m["air"].as_array().into_iter().flatten().map(|span| format!("({}, {})", span[0], span[1])));
    format!(
        "({name:?}, Play {{ key: {name:?}, name: {}, cast: {}, button: {}, cast_priority: {}, cooldown: {cooldown}, chain_frame: {}, break_point: {}, end_skill: {}, field_frames: {}, \
         qte_frames: {}, anim_priority: {}, blocks: {blocks}, clears_break: {clears}, timestop: {}, \
         motion_stop: {}, hits: {hits}, on_cast: {on_cast}, effects: {effects}, stamina: {stamina}, \
         stamina_rate: {rates}, holds: {holds}, air: {air}, lands: {}, grounds_arriver: {}, flight: {flight}, slice: WHOLE }})",
        self::name(&m["name"]),
        variant("Cast", &m["cast"], "Any"),
        variant("Input", &m["input"], "Any"),
        m["castPriority"].as_i64().unwrap_or(0),
        option(&m["chainFrame"]),
        option(&m["breakPoint"]),
        m["endSkill"],
        option(&m["fieldFrames"]),
        option(&m["qteFrames"]),
        list(anim.iter().map(|(frame, tier)| format!("({frame}, {tier})"))),
        span(&m["timestop"]),
        span(&m["motionStop"]),
        option(&m["lands"]),
        m["groundsArriver"] == true,
    )
}

// Each amount of a gain of the cast: `["all", 50]` empties the bar, then gives.
fn one_by_one(gain: &Value) -> &[Value] {
    gain.as_array().map_or(std::slice::from_ref(gain), Vec::as_slice)
}
// What only a later montage of a skill gives as it begins is a gain of the frame it begins on, not of the cast.
fn with_late_gains(mut plays: Value) -> Value {
    let all = plays.clone();
    for (key, play) in plays.as_object_mut().unwrap() {
        let skill = |key: &str| key.split(' ').next().map(str::to_string);
        let Some(starts) = play.get("starts").and_then(Value::as_i64) else { continue };
        let befores = pairs(&all).filter(|(of, before)| skill(of) == skill(key) && before["then"] == starts);
        let befores: Vec<&Value> = befores.map(|(_, before)| before).collect();
        let Some(gains) = play.get_mut("onCast").and_then(Value::as_object_mut).filter(|_| !befores.is_empty()) else {
            continue;
        };
        let is_late = |kind: &String| befores.iter().all(|before| before["onCast"].get(kind).is_none());
        let (late, at_cast) = std::mem::take(gains).into_iter().partition(|(kind, _)| is_late(kind));
        *gains = at_cast;
        let late: serde_json::Map<String, Value> = late;
        for (kind, amount) in late {
            let effects =
                play.as_object_mut().unwrap().entry("effects").or_insert_with(|| Value::Object(Default::default()));
            let rows = effects.as_object_mut().unwrap().entry(kind).or_insert_with(|| Value::Array(Vec::new()));
            let given = one_by_one(&amount).iter().map(|amount| vec![starts.into(), amount.clone()].into());
            rows.as_array_mut().unwrap().splice(0..0, given);
        }
    }
    plays
}
// Each `all` a play takes later than its cast as what the gauge can hold, and a word that it is all there is.
fn with_amounts(mut plays: Tables) -> Tables {
    let caps = data("resonators.json");
    for (id, plays) in &mut plays {
        for (key, play) in plays.as_object_mut().unwrap() {
            for (gauge, rows) in play.get_mut("effects").and_then(Value::as_object_mut).into_iter().flatten() {
                let rows = rows.as_array_mut().unwrap().iter_mut().filter_map(Value::as_array_mut);
                for row in rows.filter(|row| row.get(1).is_some_and(|n| n == "all")) {
                    let nth = gauge.strip_prefix("forte").and_then(|nth| nth.parse::<usize>().ok());
                    let cap = nth.and_then(|nth| caps[&*id]["forte"][nth - 1].as_f64()).filter(|cap| *cap > 0.0);
                    row[1] = (-cap.unwrap_or_else(|| panic!("{id} {key}: all of {gauge}, which has no most"))).into();
                    row.push(true.into());
                }
            }
        }
    }
    plays
}
// How long a button of the resonator's is down before its hold comes out.
fn with_holds(mut plays: Tables) -> Tables {
    for (id, plays) in &mut plays {
        let inputs = data(format!("inputs/{id}.json"));
        for (key, play) in plays.as_object_mut().unwrap() {
            let skill = key.split(' ').next().and_then(|skill| skill.parse().ok()).unwrap_or_default();
            play["holds"] = presses::holds_of(&inputs, skill).to_vec().into();
        }
    }
    plays
}
// Each shot of a bullet with how long the hitlag of the plays that launch it holds it, where that is one for all of them.
fn with_hitlag(mut bullets: Tables, plays: &Tables) -> Tables {
    for (id, bullets) in &mut bullets {
        let plays = plays.iter().find(|(of, _)| of == id).map_or(&Value::Null, |(_, plays)| plays);
        let by = pairs(plays).filter_map(|(_, play)| play["playedBy"].as_array()).flatten();
        let steps: Vec<&Value> = by.filter_map(|by| by["through"].as_array()).flatten().collect();
        for (launcher, bullet) in bullets.as_object_mut().unwrap() {
            for shot in bullet.get_mut("fires").and_then(Value::as_array_mut).into_iter().flatten() {
                let is_it = |step: &&&Value| step["bullet"].to_string() == *launcher && step["after"] == shot["after"];
                let first = |held: &Value| held.get(0).unwrap_or(held).as_i64().unwrap_or(0);
                let held: BTreeSet<i64> = steps.iter().filter(is_it).map(|step| first(&step["hitlag"])).collect();
                if held.len() < 2 {
                    shot["hitlag"] = held.first().copied().unwrap_or(0).into();
                }
            }
        }
    }
    bullets
}
// Each play with what `data/names/` calls it, or its skill.
fn with_names(mut plays: Tables) -> Tables {
    let names: std::collections::HashMap<String, Value> = resonators("names", &fields::NAME).into_iter().collect();
    for (id, plays) in &mut plays {
        let Some(names) = names.get(id) else { continue };
        for (key, play) in plays.as_object_mut().unwrap() {
            let name = names.get(key).or_else(|| names.get(key.split(' ').next().unwrap()));
            play["name"] = name.cloned().unwrap_or_default();
        }
    }
    plays
}
fn name(v: &Value) -> String {
    let text = |of: &str| v[of].as_str().unwrap_or("");
    let stage = v["stage"].as_u64().unwrap_or(0);
    format!("Title {{ group: {:?}, stage: {stage}, note: {:?} }}", text("group"), text("note"))
}

// Its own, or the one it has for each it answers: a kit counts it once either way.
fn cooldown(v: &Value) -> String {
    or_none(["cooldown", "cooldownPerTarget", "cooldownPerAttacker"].iter().find_map(|kind| exact(&v[*kind])))
}
// Every number written in a kit or a piece: the rows that something there stands for are among them.
static NAMED: LazyLock<Mutex<HashSet<String>>> = LazyLock::new(|| {
    let files = ["src/resonators", "src/weapons", "src/echoes"].iter().flat_map(|from| files_in(Path::new(from)));
    Mutex::new(files.flat_map(|file| numbers(&fs::read_to_string(file).unwrap())).collect())
});
fn numbers(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_ascii_digit()).filter(|n| n.len() > 7).map(String::from).collect()
}
// The rows by which the calculator knows what a row asks after. None where they don't say all of it: a sequence's own is
// the kit's, and what a press holds, or something no kit has, is nobody's.
fn givers(asked: &Value) -> Option<String> {
    let is_more = ["node", "skills", "plays", "abilities", "elsewhere", "cooldowns", "blueprints"]
        .iter()
        .any(|of| asked.get(of).is_some());
    let of = asked["buffs"].as_array().map_or(std::slice::from_ref(asked), Vec::as_slice);
    let named = NAMED.lock().unwrap();
    let rows: Vec<_> = of.iter().map(Value::to_string).filter(|row| named.contains(row)).collect();
    (!is_more && !rows.is_empty()).then(|| rows.join(", "))
}
// What ends a row, turned round: what has to be so for it to stay. What asks for the field is left out, as is a clause
// that only all of its parts together end it by where one of them is not known.
fn stays(v: &Value) -> String {
    asks(&v["ends"].as_array().into_iter().flatten().filter_map(stayed).collect())
}
fn stayed(clause: &Value) -> Option<Value> {
    let mut out = serde_json::Map::new();
    for (kind, asked) in pairs(clause) {
        let turned = match kind.as_str() {
            "any" => "none",
            "notAll" => "all",
            "all" => "notAll",
            "none" => "any",
            _ => {
                out.insert(kind.clone(), asked.clone());
                continue;
            }
        };
        let all = asked.as_array().unwrap();
        let states: Vec<Value> = all.iter().filter(|one| !one.is_string()).cloned().collect();
        if states.is_empty() || states.len() < all.len() && matches!(turned, "any" | "notAll") {
            return None;
        }
        out.insert(turned.into(), states.into());
    }
    Some(out.into())
}
// Whether `stays` has all of a clause.
fn is_stayed(clause: &Value) -> bool {
    pairs(clause)
        .filter(|(kind, _)| *kind != "of")
        .all(|(_, asked)| asked.as_array().unwrap().iter().all(|one| !one.is_string() && givers(one).is_some()))
}
fn sleeps(v: &Value) -> String {
    let waking = match v["waking"].as_str() {
        Some("restarts") => "Restarts",
        Some("atOnce") => "AtOnce",
        _ => "RunsOn",
    };
    format!("Sleeps {{ needs: &[{}], waking: Waking::{waking} }}", asks(&v["works"]))
}
fn asks(clauses: &Value) -> String {
    let mut needs = Vec::new();
    for clause in clauses.as_array().into_iter().flatten() {
        let of_giver = clause.get("of").is_some();
        let mut ask = |what: String| needs.push(format!("Ask {{ what: Asks::{what}, of_giver: {of_giver} }}"));
        fields::WORKS.check("a buff's works", clause);
        for (kind, asked) in pairs(clause).filter(|(kind, _)| *kind != "of") {
            let (fields, others): (Vec<_>, Vec<_>) = asked.as_array().unwrap().iter().partition(|one| one.is_string());
            others.iter().for_each(|one| fields::ASKED.check("a buff's works", one));
            for field in fields {
                match (kind.as_str(), field.as_str().unwrap()) {
                    ("all", "onField") | ("none", "offField") => ask("OnField".into()),
                    ("all", "offField") | ("none", "onField") => ask("OffField".into()),
                    _ => (),
                }
            }
            let rows: Vec<_> = others.iter().map(|one| givers(one)).collect();
            match kind.as_str() {
                "all" => rows.into_iter().flatten().for_each(|of| ask(format!("Any(&[{of}])"))),
                "none" => rows.into_iter().flatten().for_each(|of| ask(format!("NoneOf(&[{of}])"))),
                "notAll" if let [Some(of)] = &rows[..] => ask(format!("NoneOf(&[{of}])")),
                _ if !rows.is_empty() && rows.iter().all(Option::is_some) => {
                    let what = if kind == "any" { "Any" } else { "NotEvery" };
                    ask(format!("{what}(&[{}])", rows.into_iter().flatten().collect::<Vec<_>>().join(", ")));
                }
                _ => (),
            }
        }
    }
    needs.join(", ")
}
fn line(of: &Value) -> String {
    let stat = of[0].as_str().unwrap();
    format!("(Stat::{stat}, {}, {})", number(of.get(1)), tag(of.get(2).unwrap_or(&Value::Null)))
}
// What goes by level alone: `engine/levels.rs`.
fn levels() {
    let of = data("levels.json");
    let all = |name: &str| of[name].as_array().unwrap().iter();
    let by_level = |to: &str, name: &str| {
        let levels: Vec<_> = all(name).map(|v| number(Some(v))).collect();
        format!("pub const {to}: [f64; {}] = [{}];\n", levels.len(), levels.join(", "))
    };
    let innate = format!("pub const INNATE: &[StatLine] = {};\n", list(all("innate").map(line)));
    let out = innate + &by_level("STATUS", "status") + &by_level("DEF_GROWTH", "enemyDef");
    fs::write(Path::new(&env::var("OUT_DIR").unwrap()).join("levels.rs"), out).unwrap();
}
fn buff(name: &str, v: &Value) -> String {
    // None: it pays by what the file has beside, or was not read.
    let is_once = v["once"].is_object();
    let stats = if is_once { &v["once"]["stats"] } else { &v["stats"] };
    let stats = stats.as_array().map(|stats| list(stats.iter().map(line)));
    let stats = stats.map_or("None".into(), |stats| format!("Some({stats})"));
    format!(
        "({}, Row {{ stats: {stats}, once: {is_once}, raises: {}, lasts: {}, keeps_time: {}, pauses: {}, stacks: {}, expires_by: {}, lost_on_swap: {}, period: {}, \
         ticks_at_once: {}, cooldown: {}, extends: {}, sleeps: {}, stays: &[{}], strain: {}, strain_more: {}, status_now: {} }})",
        row_id(name),
        list(v["raises"].as_array().into_iter().flatten().map(line)),
        or_none(exact(&v["seconds"])),
        v["keepsTime"] == true,
        v["pauses"] == true,
        v["stacks"].as_i64().unwrap_or(1),
        v["expiresBy"].as_i64().unwrap_or(0),
        v["lostOnSwap"] == true,
        or_none(exact(&v["period"])),
        v["ticksAtOnce"] == true,
        cooldown(v),
        or_none(exact(&v["extends"])),
        sleeps(v),
        stays(v),
        number(v["strain"]["rates"].pointer("/0/1")),
        number(v["strainMore"]["adds"].pointer("/0/1")),
        list(v["statusNow"]["rates"].as_array().into_iter().flatten().map(|of| {
            let share = of[1].as_f64().unwrap() * v["statusNow"]["rate"].as_f64().unwrap_or(10000.0) / 1e6;
            format!("({}, {share:?})", of[0])
        })),
    )
}
// What a row hands its handler: `1#2450 | 2#4442`, or one number, and behind them what grows with its level.
fn handed(name: &str, v: &Value) -> String {
    let rung = |of: &str| {
        let (stacks, n) = of.trim().split_once('#').unwrap_or(("0", of));
        format!("({stacks}, {:?})", n.trim().parse::<f64>().unwrap())
    };
    let given = v["given"].as_array().into_iter().flatten().map(|of| list(of.as_str().unwrap().split('|').map(rung)));
    let high = v["high"].as_f64().map(|high| format!("&[(0, {high:?})]"));
    format!("({name}, {})", list(given.chain(high)))
}
// The rows that a status's handler runs, those they name, and those that change a status's time.
fn statuses(buffs: &Tables) -> Tables {
    let is_by = |v: &Value, handler: &str| v["effect"].as_str().is_some_and(|of| of.contains(handler));
    let of = |is: &dyn Fn(&str, &Value) -> bool| -> BTreeMap<String, Value> {
        let rows = buffs.iter().flat_map(|(_, rows)| pairs(rows));
        rows.filter(|(id, v)| is(id, v)).map(|(id, v)| (id.clone(), v.clone())).collect()
    };
    let statuses = of(&|_, v| is_by(v, ":Abnormal"));
    let others = of(&|id, v| {
        statuses.values().any(|of| of["given"].as_array().unwrap().iter().any(|given| given == id))
            || is_by(v, ":ModifyBuffDurationOrPeriod") && statuses.contains_key(v["given"][0].as_str().unwrap())
    });
    vec![(String::new(), statuses.into_iter().chain(others).collect())]
}
fn passive(id: &str, v: &Value) -> String {
    format!("(passive({id}), {})", cooldown(v))
}
fn bullet(id: &str, v: &Value) -> String {
    let fires = list(v["fires"].as_array().into_iter().flatten().map(|of| {
        fields::FIRED.check(id, of);
        format!(
            "Fired {{ bullet: {}, after: {}, hitlag: {:?}, every: {}, at_end: {} }}",
            of["bullet"],
            frames(&of["after"]).unwrap_or(0),
            of["hitlag"].as_i64(),
            ticks(&of["every"]),
            of["atEnd"] == true,
        )
    }));
    format!(
        "({id}, Flight {{ frames: {}, delay: {}, interval: {}, fires: {fires} }})",
        frames(&v["seconds"]).unwrap_or(0),
        frames(&v["delay"]).unwrap_or(0),
        ticks(&v["interval"]),
    )
}
// Each of its plays has its times. Nothing of a play that is no skill's.
fn skill(play: &str, m: &Value) -> String {
    let id = play.split(' ').next().unwrap();
    let (cooldown, next) = (exact(&m["cooldownSeconds"]), span(&m["nextWindow"]));
    if id.parse::<u64>().is_err() || cooldown.is_none() && next == "None" {
        return String::new();
    }
    let (cooldown, charges) = (or_none(cooldown), m["charges"].as_i64().unwrap_or(1));
    format!("({id}, Skill {{ cooldown: {cooldown}, charges: {charges}, next_stage: {next} }})")
}

// A buff's row as a kit writes it: its number, or the `sequence` it is the rates of.
fn row_id(name: &str) -> String {
    let Some(of) = name.strip_prefix('S') else { return name.into() };
    match of.split(' ').collect::<Vec<_>>()[..] {
        [nth] => format!("sequence({nth})"),
        [nth, skill] => format!("sequence_skill({nth}, {skill})"),
        // a buff or a passive deals it: known by the damage row, whose numbers are no skill's
        [nth, "damage", row] => format!("sequence_skill({nth}, {row})"),
        [nth, "bullet", bullet] => format!("sequence_bullet({nth}, {bullet})"),
        _ => panic!("{name} is no row"),
    }
}

fn read_data(path: impl AsRef<Path>) -> Value {
    let from = Path::new(&env::var("CARGO_MANIFEST_DIR").unwrap()).join("../data").join(path);
    serde_json::from_str(&fs::read_to_string(&from).unwrap()).unwrap()
}
// The plays of a resonator are less the dodges that every body has, which are no press of a kit's: `build/dodges.rs`.
fn data(path: impl AsRef<Path>) -> Value {
    let is_plays = path.as_ref().starts_with("actions");
    let mut of = read_data(path);
    if let Some(plays) = of.as_object_mut().filter(|_| is_plays) {
        plays.retain(|key, _| !dodges::is_everybodys(key));
    }
    of
}
type Tables = Vec<(String, Value)>;
fn checked(of: Tables, from: &str, fields: &Fields) -> Tables {
    for (id, rows) in &of {
        pairs(rows).for_each(|(name, v)| fields.check(&format!("{from} {id} {name}"), v));
    }
    of
}
// The keys the engine has a stat for.
const AMPLIFIES: [u64; 9] = [2, 3, 6, 7, 8, 9, 1002, 1311, 3203];
// The subtypes no tag of the data's has a name for, by the engine's.
const SUBTYPES: [(u64, &str); 1] = [(1007, "GlacioChafe")];
// The damage rows that deal nothing themselves, each with those it runs, which are what a hit has.
fn rows_run(plays: &Value) -> HashMap<i64, Vec<i64>> {
    let of = |play: &Value| -> Vec<i64> {
        play["hits"].as_array().into_iter().flatten().filter_map(|hit| hit["damage"].as_i64()).collect()
    };
    let dealt: HashSet<i64> = pairs(plays).flat_map(|(_, play)| of(play)).collect();
    let rows = pairs(plays).filter_map(|(key, play)| Some((key.strip_prefix("damage ")?.parse().ok()?, of(play))));
    rows.filter(|(row, _)| !dealt.contains(row)).collect()
}
// A table whose triggers ask for those in place of what runs them.
fn asked_of_those_run(mut of: Value, run: &HashMap<i64, Vec<i64>>) -> Value {
    match &mut of {
        Value::Array(asked) if asked.first().is_some_and(|word| word == "damage") => {
            let rows = asked[1..].iter().flat_map(|row| match row.as_i64().and_then(|row| run.get(&row)) {
                Some(run) => run.iter().map(|row| Value::from(*row)).collect(),
                None => vec![row.clone()],
            });
            [Value::from("damage")].into_iter().chain(rows).collect()
        }
        Value::Array(all) => all.iter_mut().map(|one| asked_of_those_run(one.take(), run)).collect(),
        Value::Object(fields) => {
            fields.iter_mut().for_each(|(_, field)| *field = asked_of_those_run(field.take(), run));
            of
        }
        _ => of,
    }
}
// An amplify by a key is a stat like any other. One that crits is the Crit of hits that have none: its chance is the rate,
// 100 and its share the Crit DMG.
fn amplified(mut rows: Value) -> Value {
    for row in rows.as_object_mut().into_iter().flat_map(|rows| rows.values_mut()) {
        let Some(amps) = row["amps"].as_array().cloned() else { continue };
        let is_read =
            |amp: &Value| amp[3]["crit"] == true || amp[3].is_null() && AMPLIFIES.iter().any(|key| amp[0] == *key);
        if !amps.iter().all(is_read) {
            continue;
        }
        let row = row.as_object_mut().unwrap();
        let mut asks = row.remove("when").map_or(vec![], |when| when.as_array().unwrap().clone());
        // A subtype says more than the type beside it.
        let subtype = asks.iter().position(|ask| ask[0] == "subtype" && ask.as_array().unwrap().len() == 2);
        let subtype = subtype.map(|at| asks.remove(at)[1].clone());
        if !asks.is_empty() {
            row.insert("when".into(), asks.into());
        }
        let named = |n: &Value| SUBTYPES.iter().find(|(of, _)| n == of).map_or(n.clone(), |(_, tag)| Value::from(*tag));
        let subtype = subtype.as_ref().map(named);
        let lines = |amp: &Value| {
            let tag = subtype.clone().unwrap_or(amp[2].clone());
            let line = |stat: String, amount: &Value| serde_json::json!([stat, amount, tag]);
            if amp[3].is_null() {
                return vec![line(format!("Amp{}", amp[0]), &amp[1])];
            }
            let chance = if amp[3]["chance"].is_null() { 100.into() } else { amp[3]["chance"].clone() };
            let times = Value::from(100.0 + amp[1].as_f64().unwrap());
            vec![line("CritRate".into(), &chance), line("CritDmg".into(), &times)]
        };
        let stats = row.get("stats").and_then(Value::as_array).into_iter().flatten().cloned();
        let stats = Value::Array(stats.chain(amps.iter().flat_map(lines)).collect());
        row.insert("stats".into(), stats);
        row.remove("amps");
    }
    rows
}
// What each resonator's file in `from` has, by its id.
fn resonators(from: &str, fields: &Fields) -> Tables {
    let mut files = files_in(&Path::new("../data").join(from));
    files.retain(|file| !file.ends_with("shared.json"));
    files.sort();
    let named = |file: &PathBuf| file.file_stem().unwrap().to_str().unwrap().to_string();
    let read = |file: &PathBuf| (named(file), read_data(Path::new(from).join(file.file_name().unwrap())));
    checked(files.iter().map(read).collect(), from, fields)
}
fn echo_casts() {
    for (id, echo) in pairs(&data("gear/echoes.json")) {
        for cast in echo["casts"].as_array().into_iter().flatten() {
            fields::ECHO_CAST.check(&format!("echo {id}"), cast);
            cast.get("inAir")
                .into_iter()
                .for_each(|other| fields::ECHO_CAST.check(&format!("echo {id} in the air"), other));
        }
    }
}
// The `rows` or `passives` of each echo, sonata and weapon that has any, by its id.
fn gear(of: &str, fields: &Fields) -> Tables {
    let entries = ["echoes", "sonatas", "weapons"].map(|kind| data(format!("gear/{kind}.json")));
    let has = |(id, entry): (&String, &Value)| Some((id.clone(), entry.get(of)?.clone()));
    checked(entries.iter().flat_map(|entries| pairs(entries).filter_map(has)).collect(), of, fields)
}
// The rows of each token of the Matrix, by its id.
fn tokens() -> Tables {
    let (tokens, cycles) = (data("gear/tokens.json"), data("gear/matrix.json"));
    pairs(&tokens).for_each(|(id, token)| fields::TOKEN.check(&format!("token {id}"), token));
    pairs(&cycles).for_each(|(id, cycle)| fields::CYCLE.check(&format!("cycle {id}"), cycle));
    let rows = pairs(&tokens).filter_map(|(id, token)| Some((id.clone(), token.get("rows")?.clone())));
    checked(rows.collect(), "token", &fields::BUFF)
}
type Wrap = (&'static str, &'static str, &'static str);
fn tables(from: Tables, to: &str, prefix: &str, of: Wrap, row: fn(&str, &Value) -> String) {
    let mut out = String::new();
    for (id, data) in &from {
        writeln!(out, "pub const {prefix}{id}: {} = {}[", of.0, of.1).unwrap();
        let mut rows: Vec<_> = pairs(data).map(|(name, v)| row(name, v)).filter(|row| !row.is_empty()).collect();
        rows.dedup();
        rows.iter().for_each(|row| writeln!(out, "{row},").unwrap());
        writeln!(out, "]{};", of.2).unwrap();
    }
    fs::write(Path::new(&env::var("OUT_DIR").unwrap()).join(to), out).unwrap();
}

fn files_in(path: &Path) -> Vec<PathBuf> {
    if path.is_file() {
        return vec![path.to_path_buf()];
    }
    fs::read_dir(path).unwrap().flat_map(|f| files_in(&f.unwrap().path())).collect()
}
// The text of all that a solve can come from, by its path from `engine/`: `src/site/reach.rs`.
fn sources() {
    let root = env::var("CARGO_MANIFEST_DIR").unwrap();
    let mut out = String::from("static SOURCES: &[(&str, &str)] = &[");
    for from in ["build.rs", "build", "Cargo.toml", "Cargo.lock", "src", "../data"] {
        println!("cargo:rerun-if-changed={from}");
        let mut files = files_in(&Path::new(&root).join(from));
        files.sort();
        for file in &files {
            let name = file.strip_prefix(&root).unwrap().to_str().unwrap().replace('\\', "/");
            writeln!(out, "({name:?}, include_str!({file:?})),").unwrap();
        }
    }
    out.push_str("];\n");
    fs::write(Path::new(&env::var("OUT_DIR").unwrap()).join("sources.rs"), out).unwrap();
    let rustc = Command::new(env::var("RUSTC").unwrap()).arg("-vV").output().unwrap();
    let toolchain = String::from_utf8(rustc.stdout).unwrap().lines().collect::<Vec<_>>().join(", ");
    println!("cargo:rustc-env=TOOLCHAIN={toolchain}");
    let features = env::var("CARGO_CFG_FEATURE").unwrap_or_default();
    let features: Vec<_> = features.split(',').filter(|name| *name != "default").collect();
    println!("cargo:rustc-env=FEATURES={}", features.join(","));
}

// A kit as it is read, and the pieces that it leaves to the data.
fn read(text: &str) -> Kit {
    let mut kit = Kit::read(text);
    if let Some(of) = &kit.pieces_of {
        kit.made = pieces::rows(&data(format!("nodes/{of}.json")), &data(format!("buffs/{of}.json")));
        kit.pieces = kit.made.iter().filter(|(name, _)| !kit.has(name)).cloned().collect();
    }
    kit
}
// What takes long to make of a kit and needs no other kit.
#[derive(Default)]
struct Pressed {
    actions: Vec<String>,
    there: Vec<There>,
    buttons: String,
    dodges: Vec<String>,
    // What `presses!` brings, less what is told ahead of it all.
    head: String,
    lines: Vec<Line>,
}
// One press of the data's as it is written: the lines above it, `static` or `const` or that it is no item, and its struct.
struct Line {
    told: String,
    word: Option<&'static str>,
    handle: String,
    code: String,
    root: Option<String>,
    is_montage: bool,
    // What it is in the kit.
    names: Vec<String>,
}
fn pressed(id: &str, text: &str, resonators: &Value) -> Pressed {
    let kit = read(text);
    let mut of = Pressed { actions: kit.declared("Action").cloned().collect(), ..Default::default() };
    if let Some(from) = &kit.made_of {
        made(from, &kit, &resonators[from]["forte"], &mut of);
    }
    let id = kit.made_of.as_deref().unwrap_or(id);
    of.buttons = tables_of(id, &kit, resonators, &of.actions);
    of.dodges = dodges_of(id, &kit, resonators);
    of
}
// Its dodges that the kit does not have, and its jump.
fn dodges_of(id: &str, kit: &Kit, resonators: &Value) -> Vec<String> {
    let of = |folder: &str| read_data(format!("{folder}/{id}.json"));
    let (plays, inputs, names, tags, buffs) = (of("actions"), of("inputs"), of("names"), of("tags"), of("buffs"));
    let caps = &resonators[id]["forte"];
    let of = Data {
        id,
        plays: &plays,
        inputs: &inputs,
        names: &names,
        tags: &tags,
        buffs: &buffs,
        passives: &Value::Null,
        caps,
    };
    let locks = Locks::of(&read_data("actions/shared.json"));
    let mut all = dodges::dodges(&of, &read_data("inputs/shared.json"), &locks, kit);
    // Who has no montage of a jump has none.
    all.extend(resonators[id]["jumpLock"].as_i64().map(|until| {
        format!(
            "Action {{ end_skill: Some({until}), blocks: [(Block::Common, {until}), BLOCKS[1], BLOCKS[2]], \
             ..$crate::engine::resonator::everybodys::LEAP }}"
        )
    }));
    all
}

// `resonator!`, an arm a kit: its presses as they are declared and then those of the data, its inherents and sequences by
// their names.
fn kits() {
    let mut arms = String::from("macro_rules! resonator {\n");
    let mut listed = String::from("pub(super) static LISTED: &[(&str, u32, &[&str])] = &[\n");
    let mut files = files_in(Path::new("src/resonators"));
    files.sort();
    let resonators = data("resonators.json");
    let texts = files.iter().filter_map(|file| {
        let text = fs::read_to_string(file).unwrap();
        let id = text.split_once("resonator!(")?.1.split_once(',')?.0.to_string();
        Some((file, id, text))
    });
    let texts: Vec<_> = texts.collect();
    let all: Vec<Pressed> = thread::scope(|on| {
        let one = |(_, id, text): &'_ (&PathBuf, String, String)| pressed(id, text, &resonators);
        let each: Vec<_> = texts.iter().map(|of| on.spawn(move || one(of))).collect();
        each.into_iter().map(|one| one.join().expect("a kit's presses")).collect()
    });
    // One by one: a piece that sleeps goes by the rows that the kits before it have named.
    for (nth, ((file, id, text), of)) in texts.iter().zip(all).enumerate() {
        let Pressed { mut actions, mut there, buttons, dodges, head, lines } = of;
        let kit = read(text);
        let (mut named, mut gifts, mut behind) = (Vec::new(), BTreeMap::new(), String::new());
        NAMED.lock().unwrap().extend(kit.pieces.iter().flat_map(|(_, rows)| rows.iter().flat_map(|row| numbers(row))));
        let by_play = kit.plays().into_iter().chain(kit.plays_by_const()).filter_map(|(key, name)| {
            Some(There {
                skill: key.split(' ').next()?.parse().ok()?,
                name: name.to_string(),
                plays: vec![key],
                ..There::default()
            })
        });
        there.extend(by_play);
        let apart = kit.plays_apart().into_iter();
        there.extend(apart.map(|(key, name)| There { name: name.to_string(), plays: vec![key], ..There::default() }));
        let of = |named: fn(&str) -> bool| -> Vec<String> {
            kit.declared("Effect").filter(|name| named(name)).cloned().collect()
        };
        let mut inherents = of(|name| matches!(name, "INHERENT_1" | "INHERENT_2"));
        let mut sequences = of(|name| matches!(name, "S1" | "S2" | "S3" | "S4" | "S5" | "S6"));
        let title = text.split_once("resonator!(").unwrap().1.split('"').nth(1).unwrap();
        let is_counted = env::var("ALL_PIECES").is_ok() && Path::new(&format!("../data/nodes/{id}.json")).exists();
        let to_count = is_counted.then(|| there.clone());
        if let Some(of) = &kit.pieces_of {
            let made = pieces(of, title, &kit, there, Some(text), &taken(&kit, &lines));
            let statics = made.statics;
            actions.extend(made.presses);
            (gifts, behind) = (made.gifts, made.outro);
            let is_sequence = |name: &String| name.len() == 2;
            sequences.extend(statics.iter().filter(|name| is_sequence(name)).cloned());
            inherents.extend(statics.into_iter().filter(|name| !is_sequence(name) && name.len() == "INHERENT_1".len()));
            named.extend([made.named, vec![of.clone(), format!("B{of}"), format!("P{of}")]].concat());
        }
        if let Some(there) = to_count {
            pieces(id, title, &kit, there, None, &HashMap::new());
        }
        if let Some(from) = &kit.made_of {
            let out =
                head + &lines.iter().map(|line| written(line, gifts.get(&line.handle))).collect::<String>() + &behind;
            named.extend(named_in(&out).into_iter().chain([from.clone()]));
            let to = PathBuf::from(env::var("OUT_DIR").unwrap()).join("presses");
            fs::create_dir_all(&to).unwrap();
            fs::write(to.join(format!("{from}.rs")), out).unwrap();
        }
        sequences.sort();
        assert!(matches!(sequences.len(), 0 | 6), "{file:?} declares only {sequences:?}");
        let refs = |of: &[String]| of.iter().map(|name| format!("&{name}")).collect::<Vec<_>>().join(", ");
        let (pieces, presses) = (refs(&sequences), refs(&actions));
        let statics = dodges.iter().enumerate().map(|(nth, code)| format!("static D{nth}: Action = {code};"));
        let statics = statics.collect::<String>();
        let uses = [(&"play(", "frames::play"), (&"BLOCKS", "action::{BLOCKS, Block}")];
        let uses = uses
            .iter()
            .filter(|(word, _)| statics.contains(**word))
            .map(|(_, of)| format!("use $crate::engine::{of}; "));
        let statics = uses.collect::<String>() + &statics;
        let dodges = (0..dodges.len()).map(|nth| format!("&D{nth}")).collect::<Vec<_>>().join(", ");
        writeln!(
            arms,
            "({id}, $name:literal) => {{ {{ use $crate::engine::buttons::*; {statics} static BUTTONS: Buttons = Buttons {{ nth: {nth}, {buttons} }}; Resonator {{ id: {id}, name: $name, effect: Effect {{ name: $name, ..PIECE }}, \
             inherents: [&INHERENT_1, &INHERENT_2], sequences: &[{pieces}], actions: &[{presses}], dodges: &[{dodges}], buttons: &BUTTONS, ..RESONATOR }} }} }};"
        )
        .unwrap();
        let path = file.to_str().unwrap().replace('\\', "/");
        writeln!(listed, "({path:?}, {id}, &{:?}),", [inherents, sequences, named, actions].concat()).unwrap();
    }
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());
    fs::write(out.join("kits.rs"), arms + "}\n").unwrap();
    fs::write(out.join("listed.rs"), listed + "];\n").unwrap();
    let strays = STRAYS.lock().unwrap();
    if !strays.is_empty() {
        println!("cargo::warning=no node of the data lists what these sequences have: {}", strays.join("; "));
    }
}
// What everybody's presses have alike, `engine::resonator::everybodys`.
fn everybodys() {
    let shared = read_data("actions/shared.json");
    let locks = Locks::of(&shared);
    let mut out = String::new();
    for id in &locks.all {
        let row = &shared["rows"][id];
        let spills = row["overflows"][0].as_i64().map_or("None".into(), |to| format!("Some(&B{to})"));
        let name = if row["tags"].is_null() { "" } else { "No Dash/Dodge" };
        let lasts = frames(&row["seconds"]).unwrap_or(0);
        writeln!(out, "pub static B{id}: Effect = Effect {{ name: {name:?}, duration: Duration::Frames({lasts}), spills: {spills}, ..BUFF }};").unwrap();
    }
    let locked = list(locks.up.iter().map(|id| format!("&B{id}")));
    let starts = shared["starts"]["100001"].as_array().unwrap().iter().map(Value::to_string);
    let given = list(starts.filter(|id| locks.all.contains(id)).map(|id| format!("{}(&B{id})", locks.holder(&id))));
    writeln!(out, "pub const LOCKED: &[E] = {locked};").unwrap();
    let landed = list(locks.landed.iter().map(|id| format!("&B{id}")));
    writeln!(out, "pub const LANDED: &[E] = {landed};").unwrap();
    writeln!(out, "pub const LOCKS: Effect = Effect {{ grants: &[Change {{ gives: {given}, ..CHANGE }}], ..BUFF }};")
        .unwrap();
    let held = shared["glide"]["gives"].as_array().unwrap().iter().map(|row| &shared["rows"][row.to_string()]);
    let rate: f64 = held.filter_map(|row| row["staminaRate"].as_f64()).sum();
    writeln!(out, "pub const JUMP_PRIORITY: i32 = {};", shared["jump"]["castPriority"]).unwrap();
    writeln!(out, "pub const GLIDE_PRIORITY: i32 = {};", shared["glide"]["castPriority"]).unwrap();
    writeln!(out, "pub const GLIDE_RATE: f64 = {rate:?};").unwrap();
    fs::write(Path::new(&env::var("OUT_DIR").unwrap()).join("everybodys.rs"), out).unwrap();
}
// The tables of its buttons, for the resonator itself.
fn tables_of(id: &str, kit: &Kit, resonators: &Value, presses: &[String]) -> String {
    let of = |folder: &str| data(format!("{folder}/{id}.json"));
    let (plays, inputs, names, tags, buffs) = (of("actions"), of("inputs"), of("names"), of("tags"), of("buffs"));
    let passives = of("passives");
    let caps = &resonators[id]["forte"];
    let of = Data {
        id,
        plays: &plays,
        inputs: &inputs,
        names: &names,
        tags: &tags,
        buffs: &buffs,
        passives: &passives,
        caps,
    };
    let made = Maker::new(of, kit).tables(&data("inputs/shared.json"), presses);
    let mut told = format!("{id}: {} bits, {} rows\n", made.bits, made.rows);
    made.unknown.iter().for_each(|(why, at)| writeln!(told, "  {why}: {}", at.join(", ")).unwrap());
    let to = PathBuf::from(env::var("OUT_DIR").unwrap()).join("buttons");
    fs::create_dir_all(&to).unwrap();
    fs::write(to.join(format!("{id}.txt")), told).unwrap();
    made.code
}
// What `presses!` brings to a kit, `presses/<id>.rs`: a static for each press the data has whole, a const for one the kit
// builds on or that is not.
fn made(id: &str, kit: &Kit, caps: &Value, to: &mut Pressed) {
    let of = |folder: &str| data(format!("{folder}/{id}.json"));
    let plays = with_late_gains(of("actions"));
    let (inputs, names, tags, buffs) = (of("inputs"), of("names"), of("tags"), of("buffs"));
    pairs(&tags).for_each(|(tag, v)| fields::TAG.check(tag, v));
    let events = pairs(&inputs).filter(|(name, _)| *name != "tags").flat_map(|(_, events)| pairs(events));
    for (event, ways) in events {
        ways.as_array().into_iter().flatten().for_each(|way| fields::WAY.check(&format!("inputs {id} {event}"), way));
    }
    let maker = Maker::new(
        Data {
            id,
            plays: &plays,
            inputs: &inputs,
            names: &names,
            tags: &tags,
            buffs: &buffs,
            passives: &Value::Null,
            caps,
        },
        kit,
    );
    let mut out = String::new();
    for (group, skill) in maker.shared() {
        writeln!(out, "pub static COOLDOWN_{group}: Cooldown = crate::cooldowns::K{id}.cooldown({skill});").unwrap();
    }
    let all = maker.made();
    for (skill, why) in maker.left_out(&all) {
        writeln!(out, "// left out, {skill}: {why}").unwrap();
    }
    for (key, why) in maker.unpicked(&all) {
        writeln!(out, "// not picked, {key}: {why}").unwrap();
    }
    let base = kit.base.as_ref().map_or("..ACTION".into(), |base| format!("..super::{base}"));
    for side in sides::sides(id, &plays, &of("bullets")) {
        writeln!(out, "pub const {}: Action = Action {{ plays: &[{}], {base} }};", side.handle, side.plays).unwrap();
    }
    to.head = out;
    for made in all {
        let (is_built, mut told, mut known) = (maker.is_built(&made.handle), String::new(), Vec::new());
        if made.root.is_none() || made.is_montage || is_built {
            let names = if is_built { maker.built(&made.handle) } else { vec![made.handle.clone()] };
            let names = names.into_iter().filter(|_| is_built || made.unsaid.is_empty() && !maker.is_the_kits(&made));
            let own = made.code.split("play(M").skip(1).filter_map(|of| of.split_once('"')?.1.split_once('"'));
            let own: Vec<(String, Option<i64>)> = own
                .map(|(key, rest)| {
                    let at = rest.strip_prefix(").later(").or(rest.strip_prefix(").comes("));
                    (key.into(), at.and_then(|at| at.split(')').next()?.parse().ok()))
                })
                .collect();
            known = names.collect();
            to.there.extend(known.iter().cloned().map(|name| {
                let own = if kit.plays_another(&name, &made.handle) { &[][..] } else { &own };
                let plays = own.iter().map(|(key, _)| key.clone()).collect();
                let comes = own.iter().filter_map(|(key, at)| Some((key.clone(), (*at)?))).collect();
                There { skill: made.skill, name, plays, comes }
            }));
        }
        for by_hand in maker.by_hand(&made) {
            writeln!(told, "// whole, and by hand in the kit: {by_hand}, which is `{}`", made.handle).unwrap();
        }
        if maker.is_the_kits(&made) && !is_built {
            to.head += &told;
            continue;
        }
        let Made { handle, code, unsaid, is_rooted, is_montage, root, .. } = made;
        let is_static = unsaid.is_empty() && !is_built;
        if !unsaid.is_empty() {
            writeln!(told, "// the kit's to say: {}", unsaid.join("; ")).unwrap();
        }
        let word = is_rooted.then_some(if is_static { "static" } else { "const" });
        to.actions.extend((is_static && is_rooted).then(|| handle.clone()));
        to.lines.push(Line { told, word, handle, code, root, is_montage, names: known });
    }
}
// The data's presses by what the kit has them as.
fn taken(kit: &Kit, lines: &[Line]) -> HashMap<String, Taken> {
    let all = lines.iter().filter(|line| line.word.is_some());
    let named = all.flat_map(|line| line.names.iter().map(move |name| (name, line)));
    let taken = named.map(|(name, Line { handle, root, is_montage, .. })| {
        let (montage_of, root) = if *is_montage { (root.clone(), None) } else { (None, root.clone()) };
        let mut of = Taken { handle: handle.clone(), root, montage_of, is_replaced: false };
        of.is_replaced = of.any(name, |name| kit.has(name) && kit.writes(name, "gifts"));
        (name.clone(), of)
    });
    taken.collect()
}
// With what it gives by its plays.
fn written(Line { told, word, handle, code, .. }: &Line, gifts: Option<&Gifts>) -> String {
    let mut code = code.clone();
    let mut told = told.clone();
    if let Some(Gifts { at_cast, at_end, at_hit, instead, by_hand }) = gifts {
        for given in by_hand {
            writeln!(told, "// {handle} gives by hand what its plays do: {given}").unwrap();
        }
        let base = code.rfind("..").unwrap();
        let hits = at_hit.iter().map(|(nth, all)| format!("({nth}, &[{}])", all.join(", ")));
        let hits = hits.collect::<Vec<_>>().join(", ");
        let changes = [("at_cast", at_cast), ("at_end", at_end), ("instead", instead)]
            .into_iter()
            .filter(|(_, of)| !of.is_empty());
        let changes: String = changes.map(|(field, of)| format!("{field}: &[{}], ", of.join(", "))).collect();
        let hits = if hits.is_empty() { hits } else { format!("at_hit: &[{hits}], ") };
        if !(changes.is_empty() && hits.is_empty()) {
            code.insert_str(base, &format!("gifts: Gifts {{ {changes}{hits}..GIFTS }}, "));
        }
    }
    match word {
        Some(word) => format!("{told}pub {word} {handle}: Action = Action {{ {code} }};\n"),
        None => format!("{told}// {handle}: Action = Action {{ {code} }}\n"),
    }
}

// What `pieces!` brings to a kit, `pieces/<id>.rs`: a static for each sequence, inherent and buff of theirs the data has whole,
// a const for one the kit declares or that is not.
// Without the kit's text they are all made, with none of the kit's own standing in, to be held against those.
struct Brought {
    // The names of the statics, and of what they name in the kit.
    statics: Vec<String>,
    named: Vec<String>,
    // The Outro goes behind the presses: its statics and its code.
    presses: Vec<String>,
    outro: String,
    // What the presses give by their plays.
    gifts: BTreeMap<String, Gifts>,
}
fn pieces(
    id: &str,
    name: &str,
    kit: &Kit,
    mut there: Vec<There>,
    text: Option<&str>,
    taken: &HashMap<String, Taken>,
) -> Brought {
    let alone = text.is_none();
    let of = |folder: &str| {
        let file = format!("{folder}/{id}.json");
        if Path::new("../data").join(&file).exists() { data(file) } else { Value::Null }
    };
    let (plays, bullets, tags, inputs) = (of("actions"), of("bullets"), of("tags"), of("inputs"));
    let run = rows_run(&plays);
    let resonators = data("resonators.json");
    let (nodes, buffs, passives) =
        (of("nodes"), asked_of_those_run(amplified(of("buffs")), &run), asked_of_those_run(of("passives"), &run));
    let of = pieces::Data {
        id,
        name,
        nodes: &nodes,
        buffs: &buffs,
        passives: &passives,
        plays: &plays,
        bullets: &bullets,
        tags: &tags,
        inputs: &inputs,
        caps: &resonators[id]["forte"],
    };
    if !alone {
        STRAYS.lock().unwrap().extend(pieces::strays(&of, kit));
    }
    let is_made = !alone && kit.made_of.is_some();
    let outro = is_made.then(|| pieces::Maker::new(of, kit, &there, alone).its_outro()).flatten();
    there.extend(outro.iter().flat_map(pieces::Outro::there));
    let (made, presses, gifts, unsaid) = pieces::Maker::new(of, kit, &there, alone).made(outro, taken);
    // What something can hold: the rows of the others stand for nothing.
    let takes = |code: &str, name: &str| {
        code.match_indices(name)
            .any(|(at, _)| !code[at + name.len()..].starts_with(|c: char| c == '_' || c.is_alphanumeric()))
    };
    let mut held: Vec<&Piece> = Vec::new();
    for (_, node) in pieces::NODES {
        let is_there = !kit.has(node) || text.is_some_and(|text| takes(text, &format!("pieces::{node}")));
        held.extend(made.iter().filter(|piece| is_there && piece.name == node));
    }
    // What a press gives, but for one whose builders each give something else.
    let is_given = |of: &&pieces::Press| {
        let mut built = kit.built_on().filter(|(built, _)| *built == of.handle).peekable();
        built.peek().is_none()
            || text.is_some_and(|text| text.contains(&format!("presses::{}.effect", of.handle)))
            || built.any(|(_, by)| !kit.writes(by, "effect"))
    };
    for of in presses.iter().filter(is_given) {
        held.extend(made.iter().filter(|piece| takes(&of.code, &format!("&{}", piece.name))));
    }
    let mut next = 0;
    while let Some(&by) = held.get(next) {
        let given = made.iter().filter(|piece| takes(&by.code, &format!("&{}", piece.name)));
        let new: Vec<&Piece> = given.filter(|piece| held.iter().all(|known| known.name != piece.name)).collect();
        held.extend(new);
        next += 1;
    }
    if !alone {
        NAMED.lock().unwrap().extend(held.iter().flat_map(|piece| numbers(&piece.code)));
    }
    let (mut out, mut all, mut statics) = (String::new(), String::new(), Vec::new());
    for Piece { name, code, unsaid, is_idle, left } in made {
        // What is held is one and the same by its place.
        let is_given = !pieces::NODES.iter().any(|(_, node)| *node == name);
        let is_static = alone || !kit.has(&name) && (unsaid.is_empty() || is_given);
        if !unsaid.is_empty() {
            writeln!(out, "// the kit's to say: {}", unsaid.join("; ")).unwrap();
        }
        if !left.is_empty() {
            writeln!(out, "// left out: {}", left.join("; ")).unwrap();
        }
        writeln!(out, "pub {} {name}: Effect = Effect {{ {code} }};", if is_static { "static" } else { "const" })
            .unwrap();
        let told = if is_idle { "nothing a fight counts".into() } else { unsaid.join("; ") };
        writeln!(all, "({name:?}, {told:?}, &{name}),").unwrap();
        statics.extend(is_static.then_some(name));
    }
    let folder = if alone {
        writeln!(out, "pub static ALL: &[(&str, &str, &Effect)] = &[{all}];").unwrap();
        "all_pieces"
    } else {
        "pieces"
    };
    let to = PathBuf::from(env::var("OUT_DIR").unwrap()).join(folder);
    fs::create_dir_all(&to).unwrap();
    let named = named_in(&out);
    fs::write(to.join(format!("{id}.rs")), out).unwrap();
    let (mut out, mut actions) = (String::new(), Vec::new());
    for why in unsaid {
        writeln!(out, "// {why}").unwrap();
    }
    for pieces::Press { handle, code, unsaid } in presses {
        let is_static = unsaid.is_empty() && !kit.built_on().any(|(built, _)| built == handle);
        if !unsaid.is_empty() {
            writeln!(out, "// the kit's to say: {}", unsaid.join("; ")).unwrap();
        }
        writeln!(out, "pub {} {handle}: Action = Action {{ {code} }};", if is_static { "static" } else { "const" })
            .unwrap();
        actions.extend(is_static.then_some(handle));
    }
    Brought { statics, named, presses: actions, outro: out, gifts }
}
// What the kits have in a sequence by their own word alone.
static STRAYS: Mutex<Vec<String>> = Mutex::new(Vec::new());
// What some code of a module takes from the kit around it.
fn named_in(code: &str) -> Vec<String> {
    let named = code.split("super::").skip(1).map(|rest| rest.split([',', ')', ']', ' ']).next().unwrap().to_string());
    named.collect::<BTreeSet<_>>().into_iter().collect()
}

fn main() {
    println!("cargo:rerun-if-env-changed=ALL_PIECES");
    sources();
    everybodys();
    kits();
    let plays: Tables = resonators("actions", &fields::PLAY);
    let plays: Tables = plays.into_iter().map(|(id, plays)| (id, with_late_gains(plays))).collect();
    echo_casts();
    levels();
    let (buffs, gears) = (resonators("buffs", &fields::BUFF), gear("rows", &fields::BUFF));
    let (passives, others) = (resonators("passives", &fields::PASSIVE), gear("passives", &fields::PASSIVE));
    let bullets = resonators("bullets", &fields::BULLET);
    let bullets = with_hitlag(bullets, &plays);
    for (id, parts) in resonators("nodes", &fields::NODE) {
        fields::NODES.check(&format!("nodes {id}"), &parts);
    }
    tables(with_holds(with_names(with_amounts(plays.clone()))), "frames.rs", "M", ("&[(&str, Play)]", "&", ""), play);
    tables(plays, "skills.rs", "K", ("Skills", "Skills(&", ")"), skill);
    let statuses = statuses(&buffs);
    tables(statuses.clone(), "statuses.rs", "STATUSES", ("Table", "Table(&", ")"), buff);
    tables(statuses, "handed.rs", "HANDED", ("&[(u64, &[Ladder])]", "&", ""), handed);
    let paid = [buffs, gears].concat().into_iter().map(|(id, rows)| (id, amplified(rows))).collect();
    tables(paid, "buffs.rs", "B", ("Table", "Table(&", ")"), buff);
    let tokens = tokens().into_iter().map(|(id, rows)| (id, amplified(rows))).collect();
    tables(tokens, "tokens.rs", "T", ("Table", "Table(&", ")"), buff);
    tables(bullets, "bullets.rs", "F", ("Bullets", "Bullets(&", ")"), bullet);
    tables([passives, others].concat(), "passives.rs", "P", ("Passives", "Passives(&", ")"), passive);
}
