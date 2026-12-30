use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::LazyLock;
use std::{collections::HashSet, env, fmt::Write, fs};

use kit::Kit;
use presses::{Data, Made, Maker};
use serde_json::Value;

#[path = "build/kit.rs"]
mod kit;
#[path = "build/presses.rs"]
mod presses;
#[path = "src/gear/seconds.rs"]
mod seconds;

fn option(v: &Value) -> String {
    v.as_i64().map_or("None".into(), |n| format!("Some({n})"))
}
// The frame a bullet's time acts on: the first at or past it.
fn frames(v: &Value) -> Option<i32> {
    v.as_f64().map(|seconds| (f64::from(seconds::units(seconds)) / 100.0).ceil() as i32)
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
    // `7101.json` is from before the seconds, and has frames.
    let cooldown =
        exact(&m["cooldownSeconds"]).or(m["cooldown"].as_i64().map(|frames| format!("Time::frames({frames})")));
    let cooldown = cooldown.map_or("None".into(), |time| format!("Some({time})"));
    let hits = list(m["hits"].as_array().into_iter().flatten().map(|h| {
        let at = &h["hitFrame"];
        let commit = h.get("commitFrame").unwrap_or(at);
        let gives =
            list(pairs(h).filter_map(|(name, n)| Some(format!("(Kind::{}, {})", kind(name)?, number(Some(n))))));
        let tags =
            format!("element: {}, kind: {}, subtype: {}", tag(&h["element"]), tag(&h["type"]), tag(&h["subtype"]));
        let scaling = variant("Scaling", &h["scaling"], "None");
        let mv = number(h.get("mv"));
        format!("Hit {{ at: {at}, commit: {commit}, mv: {mv}, {tags}, scaling: {scaling}, gives: {gives} }}")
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
        "({name:?}, Play {{ key: {name:?}, name: {}, cast: {}, button: {}, cast_priority: {}, cooldown: {cooldown}, chain_frame: {}, break_point: {}, end_skill: {}, field_frames: {}, \
         qte_frames: {}, anim_priority: {}, swap: {}, input: {}, dodge: {}, jump: {}, echo: {}, clears_break: {clears}, timestop: {}, \
         motion_stop: {}, hits: {hits}, on_cast: {on_cast}, effects: {effects}, stamina: {stamina}, \
         stamina_rate: {rates}, slice: WHOLE }})",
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
        block("swap"),
        block("input"),
        block("dodge"),
        block("jump"),
        block("echo"),
        span(&m["timestop"]),
        span(&m["motionStop"]),
    )
}

// Each `all` a play takes later than its cast as what the gauge can hold: a bar goes no lower than empty.
fn with_amounts(mut plays: Tables) -> Tables {
    let caps = data("resonators.json");
    for (id, plays) in &mut plays {
        for (key, play) in plays.as_object_mut().unwrap() {
            for (gauge, rows) in play.get_mut("effects").and_then(Value::as_object_mut).into_iter().flatten() {
                for amount in
                    rows.as_array_mut().unwrap().iter_mut().filter_map(|row| row.get_mut(1)).filter(|n| *n == "all")
                {
                    let nth = gauge.strip_prefix("forte").and_then(|nth| nth.parse::<usize>().ok());
                    let cap = nth.and_then(|nth| caps[&*id]["forte"][nth - 1].as_f64()).filter(|cap| *cap > 0.0);
                    *amount = (-cap.unwrap_or_else(|| panic!("{id} {key}: all of {gauge}, which has no most"))).into();
                }
            }
        }
    }
    plays
}
// Each play with what `extract/data/names/` calls it, or its skill.
fn with_names(mut plays: Tables) -> Tables {
    let names: std::collections::HashMap<String, Value> = resonators("names").into_iter().collect();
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
static NAMED: LazyLock<HashSet<String>> = LazyLock::new(|| {
    let files = ["src/resonators", "src/weapons", "src/echoes"].iter().flat_map(|from| files_in(Path::new(from)));
    let numbers = |file: PathBuf| {
        let text = fs::read_to_string(file).unwrap();
        text.split(|c: char| !c.is_ascii_digit()).filter(|n| n.len() > 7).map(String::from).collect::<Vec<_>>()
    };
    files.flat_map(numbers).collect()
});
// The rows by which the calculator knows what a row asks after. None where they don't say all of it: a sequence's own is
// the kit's, and what a press holds, or something no kit has, is nobody's.
fn givers(asked: &Value) -> Option<String> {
    let is_more = ["node", "skills", "plays", "abilities", "elsewhere"].iter().any(|of| asked.get(of).is_some());
    let of = asked["buffs"].as_array().map_or(std::slice::from_ref(asked), Vec::as_slice);
    let rows: Vec<_> = of.iter().map(Value::to_string).filter(|row| NAMED.contains(row)).collect();
    (!is_more && !rows.is_empty()).then(|| rows.join(", "))
}
fn sleeps(v: &Value) -> String {
    let mut needs = Vec::new();
    for clause in v["works"].as_array().into_iter().flatten() {
        let of_giver = clause.get("of").is_some();
        let mut ask = |what: String| needs.push(format!("Ask {{ what: Asks::{what}, of_giver: {of_giver} }}"));
        for (kind, asked) in pairs(clause).filter(|(kind, _)| *kind != "of") {
            let (fields, others): (Vec<_>, Vec<_>) = asked.as_array().unwrap().iter().partition(|one| one.is_string());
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
    let waking = match v["waking"].as_str() {
        Some("restarts") => "Restarts",
        Some("atOnce") => "AtOnce",
        _ => "RunsOn",
    };
    format!("Sleeps {{ needs: &[{}], waking: Waking::{waking} }}", needs.join(", "))
}
fn buff(name: &str, v: &Value) -> String {
    // None: it pays by what the file has beside, or was not read.
    let line = |s: &Value| {
        let of = s[0].as_str().unwrap();
        format!("(Stat::{of}, {}, {})", number(s.get(1)), tag(s.get(2).unwrap_or(&Value::Null)))
    };
    let stats = v["stats"].as_array().map(|stats| list(stats.iter().map(line)));
    let stats = stats.map_or("None".into(), |stats| format!("Some({stats})"));
    format!(
        "({}, Row {{ stats: {stats}, raises: {}, lasts: {}, stacks: {}, expires_by: {}, lost_on_swap: {}, period: {}, \
         ticks_at_once: {}, cooldown: {}, extends: {}, sleeps: {} }})",
        row_id(name),
        list(v["raises"].as_array().into_iter().flatten().map(line)),
        or_none(exact(&v["seconds"])),
        v["stacks"].as_i64().unwrap_or(1),
        v["expiresBy"].as_i64().unwrap_or(0),
        v["lostOnSwap"] == true,
        or_none(exact(&v["period"])),
        v["ticksAtOnce"] == true,
        cooldown(v),
        or_none(exact(&v["extends"])),
        sleeps(v),
    )
}
fn passive(id: &str, v: &Value) -> String {
    format!("(passive({id}), {})", cooldown(v))
}
fn bullet(id: &str, v: &Value) -> String {
    let fires = list(v["fires"].as_array().into_iter().flatten().map(|of| {
        format!(
            "Fired {{ bullet: {}, after: {}, every: {}, at_end: {} }}",
            of["bullet"],
            frames(&of["after"]).unwrap_or(0),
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
        [nth, "bullet", bullet] => format!("sequence_bullet({nth}, {bullet})"),
        _ => panic!("{name} is no row"),
    }
}

fn data(path: impl AsRef<Path>) -> Value {
    let from = Path::new(&env::var("CARGO_MANIFEST_DIR").unwrap()).join("../extract/data").join(path);
    serde_json::from_str(&fs::read_to_string(from).unwrap()).unwrap()
}
type Tables = Vec<(String, Value)>;
// What each resonator's file in `from` has, by its id.
fn resonators(from: &str) -> Tables {
    let mut files = files_in(&Path::new("../extract/data").join(from));
    files.sort();
    let named = |file: &PathBuf| file.file_stem().unwrap().to_str().unwrap().to_string();
    files.iter().map(|file| (named(file), data(Path::new(from).join(file.file_name().unwrap())))).collect()
}
// The `rows` or `passives` of each echo, sonata and weapon that has any, by its id.
fn gear(of: &str) -> Tables {
    let entries = ["echoes", "sonatas", "weapons"].map(|kind| data(format!("gear/{kind}.json")));
    let has = |(id, entry): (&String, &Value)| Some((id.clone(), entry.get(of)?.clone()));
    entries.iter().flat_map(|entries| pairs(entries).filter_map(has)).collect()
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
    for from in ["build.rs", "build", "Cargo.toml", "Cargo.lock", "src", "../extract/data"] {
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
}

// `resonator!`, an arm a kit: its presses as they are declared and then those of the data, its inherents and sequences by
// their names.
fn kits() {
    let mut arms = String::from("macro_rules! resonator {\n");
    let mut listed = String::from("pub(super) static LISTED: &[(&str, u32, &[&str])] = &[\n");
    let mut files = files_in(Path::new("src/resonators"));
    files.sort();
    let resonators = data("resonators.json");
    for file in files {
        let text = fs::read_to_string(&file).unwrap();
        let Some((id, _)) = text.split_once("resonator!(").and_then(|(_, of)| of.split_once(',')) else { continue };
        let kit = Kit::read(&text);
        let of = |kind: &str, named: fn(&str) -> bool| -> Vec<String> {
            kit.declared(kind).filter(|name| named(name)).cloned().collect()
        };
        let mut actions = of("Action", |_| true);
        let mut named = Vec::new();
        if let Some(of) = &kit.made_of {
            let (statics, others) = made(of, &kit, &resonators[of]["forte"]);
            actions.extend(statics);
            named = [others, vec![of.clone()]].concat();
        }
        let inherents = of("Effect", |name| matches!(name, "INHERENT_1" | "INHERENT_2"));
        let mut sequences = of("Effect", |name| matches!(name, "S1" | "S2" | "S3" | "S4" | "S5" | "S6"));
        sequences.sort();
        assert!(matches!(sequences.len(), 0 | 6), "{file:?} declares only {sequences:?}");
        let refs = |of: &[String]| of.iter().map(|name| format!("&{name}")).collect::<Vec<_>>().join(", ");
        let (pieces, presses) = (refs(&sequences), refs(&actions));
        writeln!(
            arms,
            "({id}, $name:literal) => {{ Resonator {{ id: {id}, name: $name, effect: Effect {{ name: $name, ..PIECE }}, \
             inherents: [&INHERENT_1, &INHERENT_2], sequences: &[{pieces}], actions: &[{presses}], ..RESONATOR }} }};"
        )
        .unwrap();
        let path = file.to_str().unwrap().replace('\\', "/");
        writeln!(listed, "({path:?}, {id}, &{:?}),", [inherents, sequences, named, actions].concat()).unwrap();
    }
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());
    fs::write(out.join("kits.rs"), arms + "}\n").unwrap();
    fs::write(out.join("listed.rs"), listed + "];\n").unwrap();
}
// What `presses!` brings to a kit, `presses/<id>.rs`: a static for each press the data has whole, a const for one the kit
// builds on or that is not. It gives the statics' names, and those of what they name in the kit.
fn made(id: &str, kit: &Kit, caps: &Value) -> (Vec<String>, Vec<String>) {
    let of = |folder: &str| data(format!("{folder}/{id}.json"));
    let (plays, inputs, names, tags, buffs) = (of("actions"), of("inputs"), of("names"), of("tags"), of("buffs"));
    let maker =
        Maker::new(Data { id, plays: &plays, inputs: &inputs, names: &names, tags: &tags, buffs: &buffs, caps }, kit);
    let (mut out, mut statics) = (String::new(), Vec::new());
    for (group, skill) in maker.shared() {
        writeln!(out, "pub static COOLDOWN_{group}: Cooldown = crate::cooldowns::K{id}.cooldown({skill});").unwrap();
    }
    for made in maker.made() {
        let is_built = maker.is_built(&made.handle);
        for by_hand in maker.by_hand(&made) {
            writeln!(out, "// whole, and by hand in the kit: {by_hand}").unwrap();
        }
        if maker.is_the_kits(&made) && !is_built {
            continue;
        }
        let Made { handle, code, unsaid, root, .. } = made;
        let is_static = unsaid.is_empty() && !is_built;
        if !unsaid.is_empty() {
            writeln!(out, "// the kit's to say: {}", unsaid.join("; ")).unwrap();
        }
        if root.is_some() && !is_static {
            writeln!(out, "// {handle}: Action = Action {{ {code} }}").unwrap();
            continue;
        }
        let word = if is_static { "static" } else { "const" };
        writeln!(out, "pub {word} {handle}: Action = Action {{ {code} }};").unwrap();
        statics.extend(is_static.then_some(handle));
    }
    let to = PathBuf::from(env::var("OUT_DIR").unwrap()).join("presses");
    fs::create_dir_all(&to).unwrap();
    let named = out.split("super::").skip(1).map(|rest| rest.split([',', ')', ']', ' ']).next().unwrap().to_string());
    let named = named.collect::<BTreeSet<_>>().into_iter().collect();
    fs::write(to.join(format!("{id}.rs")), out).unwrap();
    (statics, named)
}

fn main() {
    sources();
    kits();
    tables(with_names(with_amounts(resonators("actions"))), "frames.rs", "M", ("&[(&str, Play)]", "&", ""), play);
    tables(resonators("actions"), "skills.rs", "K", ("Skills", "Skills(&", ")"), skill);
    tables([resonators("buffs"), gear("rows")].concat(), "buffs.rs", "B", ("Table", "Table(&", ")"), buff);
    tables(resonators("bullets"), "bullets.rs", "F", ("Bullets", "Bullets(&", ")"), bullet);
    tables(
        [resonators("passives"), gear("passives")].concat(),
        "passives.rs",
        "P",
        ("Passives", "Passives(&", ")"),
        passive,
    );
}
