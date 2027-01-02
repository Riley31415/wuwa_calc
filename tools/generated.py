"""Holds each press of the kits against the one that build.rs makes of the data (docs/engine/data.md # presses): what a kit gains by
`presses!`, and what its mover has to say or settle.

    python -I tools/generated.py count [--top N]        # presses whole and not over all kits, and what stops the rest
    python -I tools/generated.py list [id ...]          # by kit: the joins to say, and every difference (kit / game). no id: with
                                                                 # the ranking, the kits already moved left out
    python -I tools/generated.py why [id ...]           # every press that is not whole, counted by its first cause, then under all that stop
                                                                 # it: what the kit has / what the game has. --width N: of each line
    python -I tools/generated.py compare <before> <after> [id ...]   # two answers of the `kits` command, field by field: what
                                                                 # moving a kit changed. `made` is what a fight plays
    python -I tools/generated.py pieces count [--top N]      # the same of the sequences and inherents that `pieces!` makes: which are as
                                                                 # the kit's, field by field through all they give, and what stops the rest
    python -I tools/generated.py pieces list [id ...]        # by kit: each piece, what its rows say that has no word, and each
                                                                 # difference (kit / game)
    python -I tools/generated.py gives count                 # where the data has what the kits' presses give and take: on the press's own
                                                                 # plays, in what those launch, set off or lead to, or nowhere
    python -I tools/generated.py gives list [id ...]         # by kit: each of them, the row and the moment the data has for it
    python -I tools/generated.py lines [id ...]              # what the lines of the kits are: loadouts, joins, presses, states, ...
    python -I tools/generated.py same [before] [after]       # whether two commits write the same: every file of the build's OUT_DIR, with
                                                                 # ALL_PIECES too, and its warnings. without them: the last commit and the tree
    python -I tools/generated.py clean                  # deletes the copy and its build

`compare` holds the effects against each other as well. `count` and `list` build a copy of the engine, in which every kit has all its generated presses beside its own, outside the repo (the
folder `clean` names); --again reads what the copy last said in place of building it, --cores N (default all). They print, and write
nothing in the repo; `lines` reads the kits alone and builds nothing. `same` runs `build.rs` alone, in copies beside that one, and ends with 1
where a file differs; `sources.rs` is left out, as it holds the generator's own text. A give is matched by its row alone, so its stacks and its condition are
still to be compared. "With the joins" is the most the joins can give: a state said may still differ from the kit's."""
import argparse
import itertools
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
import zlib
from collections import Counter, defaultdict
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SCRATCH = Path(tempfile.gettempdir()) / "phrololab_generated" / f"{ROOT.name}_{zlib.crc32(str(ROOT).encode()):08x}"


def swap(path, *pairs):
    text = path.read_text(encoding="utf-8")
    for old, new in pairs:
        assert old in text, (path, old)
        text = text.replace(old, new, 1)
    path.write_text(text, encoding="utf-8", newline="\n")

def make(to):
    """The copy: each kit file given a module `counted` of all the generator makes for it, and `kits` told to print them."""
    shutil.rmtree(to, ignore_errors=True)
    shutil.copytree(ROOT / "engine", to / "engine", ignore=shutil.ignore_patterns("target"))
    shutil.copytree(ROOT / "data", to / "data")
    root = to / "engine"
    rows, pieces = [], []
    for file in sorted((root / "src/resonators").glob("*/*.rs")):
        text = file.read_text(encoding="utf-8")
        got = re.search(r"resonator!\((\d+)", text)
        if got and (to / f"data/nodes/{got[1]}.json").exists():
            text += ("\n#[allow(dead_code, unused_imports)]\npub(crate) mod all_pieces {\n    use super::*;\n"
                     f'    include!(concat!(env!("OUT_DIR"), "/all_pieces/{got[1]}.rs"));\n}}\n')
            file.write_text(text, encoding="utf-8", newline="\n")
            pieces.append(f"({got[1]}, crate::resonators::{file.parent.name}::{file.stem}::all_pieces::ALL)")
        played = Counter(re.findall(r"\bM(\d{4,5})\b|presses!\(\s*(\d{4,5})", text))
        if not played or not got: continue
        own = "".join(max(played, key=played.get))
        if not (to / f"data/inputs/{own}.json").exists(): continue
        text += ("\n#[allow(dead_code, unused_imports)]\npub(crate) mod counted {\n    use super::*;\n"
                 f'    include!(concat!(env!("OUT_DIR"), "/counted/{own}.rs"));\n}}\n')
        file.write_text(text, encoding="utf-8", newline="\n")
        rows.append(f"({got[1]}, crate::resonators::{file.parent.name}::{file.stem}::counted::ALL)")
    for file in (root / "src/resonators").rglob("mod.rs"):
        file.write_text(re.sub(r"^mod ", "pub(crate) mod ", file.read_text(encoding="utf-8"), flags=re.M), encoding="utf-8", newline="\n")
    swap(root / "build.rs",
        ("        let kit = read(text);\n", "        let kit = read(text);\n        let bare: String = text.split_whitespace().collect();\n        let played = |of: &str| text.matches(&format!(\"M{of},\")).count() + bare.matches(&format!(\"presses!({of}\")).count();\n        let ids: Vec<&String> = resonators.as_object().unwrap().keys().collect();\n        let data_id = ids.into_iter().max_by_key(|of| played(of)).unwrap().as_str();\n        if Path::new(&format!(\"../data/inputs/{data_id}.json\")).exists() {\n            counted(data_id, text, &resonators[data_id][\"forte\"]);\n        }\n"),
        ("fn main() {", '''fn counted(id: &str, text: &str, caps: &Value) {
    let mut code = String::new();
    for part in text.split("/*") {
        code += part.split_once("*/").map_or(part, |(_, after)| after);
    }
    let text = code.as_str();
    let mut kit = read(text);
    if kit.base.is_none() {
        kit.base = kit.renaming();
    }
    let of = |folder: &str| data(format!("{folder}/{id}.json"));
    let (plays, inputs, names, tags, buffs, passives) = (of("actions"), of("inputs"), of("names"), of("tags"), of("buffs"), of("passives"));
    let maker = Maker::new(Data { id, plays: &plays, inputs: &inputs, names: &names, tags: &tags, buffs: &buffs, passives: &passives, caps }, &kit);
    let (mut out, mut all) = (String::new(), String::new());
    for (group, skill) in maker.shared() {
        writeln!(out, "pub static COOLDOWN_{group}: Cooldown = crate::cooldowns::K{id}.cooldown({skill});").unwrap();
    }
    let local = |code: String| {
        let mut parts = code.split("super::");
        let mut out = parts.next().unwrap().to_string();
        for part in parts {
            let name = part.split(|c: char| !c.is_alphanumeric() && c != '_').next().unwrap();
            let is_item = |line: &str| {
                let line = line.trim_start_matches("pub ").trim_start_matches("pub(crate) ");
                ["static", "const"].iter().any(|word| line.starts_with(&format!("{word} {name}: ")))
            };
            out += if text.lines().any(is_item) { "super::" } else { "" };
            out += part;
        }
        out
    };
    for made in maker.made() {
        let (handle, code) = (&made.handle, local(if made.unsaid.iter().any(|of| of.starts_with("its handle")) { made.code.replace("form_on(&super::", "form_on(&").replace("form_of: Some(&super::", "form_of: Some(&") } else { made.code.clone() }));
        writeln!(out, "pub static {handle}: Action = Action {{ {code} }};").unwrap();
        writeln!(all, "({handle:?}, {}, {:?}, &{handle}),", made.skill, made.unsaid.join("; ")).unwrap();
    }
    let of = pieces::Data { id, name: "", nodes: &data(format!("nodes/{id}.json")), buffs: &buffs, passives: &passives, plays: &plays, bullets: &of("bullets"), tags: &tags, inputs: &inputs, caps };
    let outro = kit.made_of.as_ref().and_then(|_| pieces::Maker::new(of, &kit, &[], false).its_outro());
    let base = kit.base.as_ref().map_or("ACTION".into(), |base| format!("super::{base}"));
    for There { skill, name, plays, .. } in outro.iter().flat_map(pieces::Outro::there).filter(|of| of.skill != 0) {
        let why = outro.as_ref().unwrap().unsaid.join("; ");
        writeln!(out, "pub static {name}: Action = Action {{ input: Input::SwapOut, cast: Cast::Outro, plays: &[play(M{id}, {:?})], ..{base} }};", plays[0]).unwrap();
        writeln!(all, "({name:?}, {skill}, {why:?}, &{name}),").unwrap();
    }
    writeln!(out, "pub static ALL: &[(&str, i64, &str, &Action)] = &[{all}];").unwrap();
    let to = PathBuf::from(env::var("OUT_DIR").unwrap()).join("counted");
    fs::create_dir_all(&to).unwrap();
    fs::write(to.join(format!("{id}.rs")), out).unwrap();
}

fn main() {'''))
    swap(root / "build/kit.rs", ("    pub fn declared(", '''    pub fn renaming(&self) -> Option<String> {
        let of = self.items.iter().find(|item| !item.is_static && item.name.ends_with("_ACTION") && item.field("renames").is_some());
        of.map(|item| item.name.clone())
    }
    pub fn declared('''))
    kits = root / "src/site/kits.rs"
    swap(kits, ('    json!({ "own": own, ', '''    let made = ALL_PIECES.iter().find(|(id, _)| *id == r.id).map_or(&[][..], |(_, all)| *all);
    let made: Vec<Value> = made.iter().map(|(name, unsaid, e)| json!([name, unsaid, of.named(e)])).collect();
    json!({ "made": made, "own": own, '''),
        ("// What a kit wears, what", "static ALL_PIECES: &[(u32, &[(&str, &str, &Effect)])] = &[" + ", ".join(pieces) + "];\n// What a kit wears, what"))
    swap(kits, ('                "presses": pressed(&all, r, &all),', '''                "counted": counted(r),
                "presses": pressed(&all, r, &all),'''),
        ('        "made": made(p, all),', '''        "made": made(p, all),
        "instead": a.gifts.instead.iter().map(|(at, kind, n)| json!([at, format!("{kind:?}"), number(*n)])).collect::<Value>(),
        "given": {
            "hooks": set(&[("at_cast", !a.gifts.at_cast.is_empty() && a.effect.at_cast.is_empty()), ("at_end", !a.gifts.at_end.is_empty() && a.effect.at_end.is_empty())]),
            "hits": p.shots.iter().map(|s| a.gifts.at_hit.iter().any(|(_, all)| all.len() == s.at_hit.len())).collect::<Value>(),
        },'''),
        ("// Every press that hits, for", '''static COUNTED: &[(u32, &[(&str, i64, &str, &Action)])] = &[''' + ", ".join(rows) + '''];
fn counted(r: &Resonator) -> Value {
    let Some((_, all)) = COUNTED.iter().find(|(id, _)| *id == r.id) else { return json!([]) };
    let press = |a: &'static Action| std::panic::catch_unwind(|| a.press()).ok();
    let presses: Vec<P> = all.iter().filter_map(|(.., a)| press(a)).collect();
    all.iter().map(|(handle, skill, unsaid, a)| {
        let of = press(a).map(|p| asked(p, r, &presses));
        json!({ "handle": handle, "skill": skill, "unsaid": unsaid, "also": a.also.iter().map(|input| format!("{input:?}")).collect::<Value>(), "press": of })
    }).collect()
}

// Every press that hits, for'''))


def answered(again, cores):
    file = SCRATCH / "kits.json"
    if not again:
        make(SCRATCH / "tree")
        flags = subprocess.BELOW_NORMAL_PRIORITY_CLASS if os.name == "nt" else 0
        args = ["cargo", "run", "--quiet", "--jobs", str(cores), "--target-dir", str(SCRATCH / "target"), "--", "kits"]
        env = {**os.environ, "ALL_PIECES": "1", "CARGO_PROFILE_DEV_DEBUG": "0", "RUSTFLAGS": "-Awarnings"}
        done = subprocess.run(args, cwd=SCRATCH / "tree/engine", env=env, stdout=subprocess.PIPE, creationflags=flags)
        if done.returncode:
            sys.exit("the copy did not build or run: its error is above")
        file.write_bytes(done.stdout)
    return json.loads(file.read_text(encoding="utf-8"))["kits"]


def generated(side, commit):
    """What `build.rs` writes at a commit, or in the tree for None, by name: made from nothing, for a crate with no code to compile."""
    from count import put, sources
    tree = SCRATCH / "same" / side
    put(tree, sources(commit))
    swap(tree / "engine/Cargo.toml", ("[lib]\n", '[lib]\npath = "none.rs"\n'))
    (tree / "engine/none.rs").touch()
    def with_(pieces):
        target, out = SCRATCH / "same" / f"target_{side}_{pieces.strip()}", {}
        for old in target.glob("debug/build/phrololab-*/out"):
            shutil.rmtree(old.parent)
        args = ["cargo", "check", "--quiet", "--offline", "--locked", "--lib", "--target-dir", str(target)]
        env = {name: value for name, value in os.environ.items() if name != "ALL_PIECES"} | ({"ALL_PIECES": "1"} if pieces else {})
        if (done := subprocess.run(args, cwd=tree / "engine", env=env, stderr=subprocess.PIPE, encoding="utf-8")).returncode:
            sys.exit(f"{commit or 'the tree'}: build.rs did not run\n{done.stderr[-4000:]}")
        [made] = target.glob("debug/build/phrololab-*/out")
        for file in made.rglob("*"):
            if file.is_file() and file.name != "sources.rs":
                out[pieces + file.relative_to(made).as_posix()] = file.read_bytes().decode().split("\n")
        said = (made.parent / "output").read_text(encoding="utf-8").splitlines()
        return out | {f"{pieces}warnings": [line for line in said if line.startswith(("cargo:warning", "cargo::warning"))]}
    with ThreadPoolExecutor() as on:
        plain, more = on.map(with_, ("", "ALL_PIECES "))
    return plain | more


def same(before="HEAD", after=None):
    # not there under -I
    sys.path.insert(0, str(ROOT / "tools"))
    with ThreadPoolExecutor() as on:
        a, b = on.map(generated, ("before", "after"), (before, after))
    apart = [name for name in sorted(a.keys() | b.keys()) if a.get(name) != b.get(name)]
    for name in apart:
        if name not in a or name not in b:
            print(f"{name}: only {'before' if name in a else 'after'}")
            continue
        lines = [(nth, *of) for nth, of in enumerate(itertools.zip_longest(a[name], b[name], fillvalue="no such line"), 1) if of[0] != of[1]]
        nth, was, now = lines[0]
        at = max(0, len(os.path.commonprefix([was, now])) - 40)
        print(f"{name}: {len(lines)} lines, the first {nth}\n  - {short(was[at:])}\n  + {short(now[at:])}")
    print(f"{len(apart)} of {len(a.keys() | b.keys())} files differ" if apart else f"the same: {len(a)} files")
    return not apart


def skills(press): return {int(p.split()[0]) for p in press["plays"] if p.split()[0].isdigit()}
def names(of): return sorted("+".join(p["plays"]) or p["name"] for p in of)
def states(of): return sorted("+".join(map(str, e["rows"])) or e["name"] for e in of)
def asked(press): return states(press["holds"]) + [f"{states(of['of'])[0]} {of['sign']} {of['n']}" for of in press["stacks"]], states(press["lacks"])
FRAMES = ["chainFrame", "breakPoint", "endSkill", "fieldFrames", "qteFrames", "castPriority", "animPriority", "clearsBreak", "blocks", "timestop", "motionStop"]
DEALT = ["mv", "scaling", "type", "subtype", "element"]

def montages(press, of=None):
    out = [p.replace(" midair", "") for p in press["plays"] if "Loop" not in p]
    # What a run-up of the generated one adds is told by its frames.
    return out[-len(montages(of)):] if of and montages(of) else out
def levels(of):
    out = []
    for frame, level in of:
        if not out or out[-1][1] != level: out.append([frame, level])
    return out
def whole_gains(press):
    """What a press is made of, with the gains that its `gifts` give in a state back among the plain ones of its plays."""
    made = {**press["made"], "gives": dict(press["made"]["gives"]), "shots": [{**shot, "gives": dict(shot["gives"])} for shot in press["made"]["shots"]]}
    for at, bar, n in press["instead"]:
        to = made["gives"] if at == 0 else next((shot["gives"] for shot in made["shots"] if shot["at"] == at), {})
        bar = dict(made["renames"]).get(bar, bar)
        to[bar] = to.get(bar, 0) + n
        if not to[bar]: del to[bar]
    return made


def differences(kit, gen, added_by=None):
    """What the kit's press has otherwise than the generated one: (cause, field) each."""
    out = []
    added_by = [] if added_by is None else added_by
    a, b = whole_gains(kit), whole_gains(gen)
    a, b = ({**x, "animPriority": levels(x["animPriority"])} for x in (a, b))
    alike = lambda f: a[f] == b[f] or f == "animPriority" and [x for x in a[f] if x[0]] == [x for x in b[f] if x[0]]
    if montages(kit) != montages(gen, kit) and not (len(a["shots"]) == len(b["shots"]) and all(x["at"] == y["at"] and x["mv"] == y["mv"] for x, y in zip(a["shots"], b["shots"])) and all(map(alike, FRAMES))):
        out.append(("other montages of the skill", f"{kit['plays']} / {gen['plays']}"))
    if kit["cast"] != gen["cast"]: out.append(("cast", f"{kit['cast']} / {gen['cast']}"))
    if a["node"] != b["node"]: out.append(("node", f"{a['node']} / {b['node']}"))
    renamed = {bar for x in (a, b) for pair in x["renames"] for bar in pair} if a["renames"] != b["renames"] else set()
    of = lambda x: [{bar: n for bar, n in gives.items() if bar in renamed} for gives in [x["gives"], *(shot["gives"] for shot in x["shots"])]]
    if of(a) != of(b) and len(a["shots"]) == len(b["shots"]):
        out.append(("renames", f"{a['renames']} / {b['renames']}"))
        a, b = ({**x, "gives": {k: n for k, n in x["gives"].items() if k not in renamed}, "shots": [{**shot, "gives": {k: n for k, n in shot["gives"].items() if k not in renamed}} for shot in x["shots"]]} for x in (a, b))
    frames = [f for f in FRAMES if a[f] != b[f]]
    if frames: out.append(("frames by hand", ", ".join(f"{f} {a[f]} / {b[f]}" for f in frames)))
    markers = lambda of: [x for x in of["shots"] if x["mv"] or x["scaling"] and x["type"]]
    own = lambda x, y: {k: v for k, v in x.items() if k not in y and not k.startswith(("Concerto", "Energy", "Stamina", "Offtune"))}
    plain = lambda x, y: {k: v for k, v in x.items() if k not in own(x, y)}
    more = len(markers(a)) == len(markers(b)) and len(b["shots"]) == len(markers(b)) != len(a["shots"])
    mine = a["shots"]
    a = {**a, "shots": markers(a) if more else mine}
    if more: added_by.append("a marker or a gain of its own among the hits")
    if len(a["shots"]) == len(b["shots"]):
        shots = [{**x, "gives": plain(x["gives"], y["gives"])} for x, y in zip(a["shots"], b["shots"])]
        if shots != a["shots"]: added_by.append("a bar of its own on a hit")
        a = {**a, "shots": shots}
    if own(a["gives"], b["gives"]):
        added_by.append("a bar of its own at the cast")
        a = {**a, "gives": plain(a["gives"], b["gives"])}
    if len(a["shots"]) != len(b["shots"]): out.append(("hits", f"{len(a['shots'])} / {len(b['shots'])}"))
    else:
        for x, y in zip(a["shots"], b["shots"]):
            if x["at"] != y["at"] or x["commit"] != y["commit"]: out.append(("hits", "at")); break
        if any(x[f] != y[f] for x, y in zip(a["shots"], b["shots"]) for f in DEALT): out.append(("what a hit deals", ""))
        if any(x["gives"] != y["gives"] for x, y in zip(a["shots"], b["shots"])): out.append(("bars given", "on a hit"))
    if a["gives"] != b["gives"] or a["empties"] != b["empties"]: out.append(("bars given", f"at the cast {a['gives']} / {b['gives']}"))
    if a["stamina"] != b["stamina"] or a["staminaRate"] != b["staminaRate"]: out.append(("stamina by hand", ""))
    x, y = a["cooldown"], b["cooldown"]
    if bool(x) != bool(y) or x and any(x[f] != y[f] for f in ("seconds", "charges", "upgrade")): out.append(("cooldown", f"{x} / {y}"))
    if a["subcast"] != b["subcast"]: out.append(("subcast", a["subcast"]))
    if a["pace"] != b["pace"]: out.append(("pace", a["pace"]))
    if set(a["is"]) - set(b["is"]): out.append(("field", str(a["is"])))
    at = lambda of: of["position"] if of["position"] != "Any" else "Grounded"
    if at(kit) != at(gen): out.append(("where it is pressed", f"{kit['position']} / {gen['position']}"))
    end = lambda of: of["ends"] if of["ends"] != "Any" else at(of)
    if end(kit) != end(gen): out.append(("where it ends", f"{end(kit)} / {end(gen)}"))
    if names(kit["after"]) != names(gen["after"]) or sorted(kit["afterCasts"]) != sorted(gen["afterCasts"]):
        out.append(("what it comes after", f"{names(kit['after'])} / {names(gen['after'])}"))
    if asked(kit) != asked(gen): out.append(("states asked", "{} {} / {} {}".format(*asked(kit), *asked(gen))))
    if sorted(map(str, kit["needs"])) != sorted(map(str, gen["needs"])): out.append(("bars asked", f"{kit['needs']} / {gen['needs']}"))
    return out
ASKS = ("states asked", "bars asked", "what it comes after", "where it is pressed", "unsaid: comes in more ways than one", "unsaid: its place among the others of its input")
PLAYED = ("hits", "what a hit deals", "bars given", "frames by hand", "stamina by hand", "cooldown", "where it ends", "cast", "node", "unsaid: which of its montages it plays")
UNREAD = ("tag", "count", "buff", "skill", "forteN", "form", "unread", "one of several states", "aiming", "moving", "above", "distance", "trace", "gauge")
def rooted(causes):
    """Without what only follows from another cause: a state that is not joined leaves its press short of it, another montage has other hits."""
    out = []
    for cause, why in causes:
        word = re.sub(r"\(.*", "", cause.removeprefix("unsaid: ").removeprefix("no "))
        out.append((f"a state of the game with no join: {word}", why) if cause.startswith("unsaid: ") and word in UNREAD else (cause, why))
    kinds = {c for c, _ in out}
    if any(c.startswith("a state of the game") for c in kinds): out = [x for x in out if x[0] not in ASKS]
    if "other montages of the skill" in kinds: out = [x for x in out if x[0] not in PLAYED]
    return out
def added(kit, gen):
    a, b = whole_gains(kit), whole_gains(gen)
    given = kit["given"]
    hooks = [hook for hook in a["hooks"] if hook not in given["hooks"]]
    on_hit = (set(shot["hooks"]) - ({"at_hit"} if by_data else set()) for shot, by_data in zip(a["shots"], given["hits"]))
    return hooks != [hook for hook in b["hooks"] if hook not in gen["given"]["hooks"]] or a["effect"] != b["effect"] or any(on_hit)


def pressed(kit):
    for press in kit["presses"]:
        if skills(press) and press["input"] not in ("Dodge", "PerfectDodge", "TuneBreak"):
            yield press


def matched(kit):
    """Each press of the kit with the generated one that is most like it, or None."""
    for press in pressed(kit):
        near = [g for g in kit["counted"] if g["press"] and press["input"] in [g["press"]["input"], *g["also"]]
                and skills(press) & (skills(g["press"]) | {g["skill"]})]
        like = lambda g: (montages(press) != montages(g["press"], press), len(differences(press, g["press"])), len(g["unsaid"]))
        yield press, min(near, key=like) if near else None


def is_made(kit, press):
    return any(g["press"] and skills(press) & skills(g["press"]) for g in kit["counted"])


def stopped(kit, press, gen):
    """Why the press is not whole, and what the kit adds to it."""
    adds = []
    if not gen:
        return [("the generator gives it on no such input" if is_made(kit, press) else "the inputs never give the skill", "")], adds
    causes = differences(press, gen["press"], adds)
    causes += [("unsaid: " + re.sub(r"forte\d", "forteN", re.sub(r"\(.*", "", said)), said) for said in gen["unsaid"].split("; ") if said]
    if added(press, gen["press"]):
        adds.append("a hook or an effect")
    return rooted(causes), adds


def count(kits, top):
    tally, alone, states, by_kit = Counter(), Counter(), Counter(), {}
    for kit in filter(lambda kit: kit["counted"], kits.values()):
        mine = by_kit[kit["name"]] = Counter()
        for press, gen in matched(kit):
            causes, adds = stopped(kit, press, gen)
            kinds = {cause for cause, _ in causes}
            mine["not whole" if kinds else "whole but for what the kit adds" if adds else "whole"] += 1
            tally.update(kinds)
            if len(kinds) == 1:
                alone.update(kinds)
    print(len(by_kit), "kits:", dict(sum(by_kit.values(), Counter())))
    print("\npresses it stops, presses it alone stops")
    for cause, n in tally.most_common(top):
        print(f"{n:5} {alone[cause]:5}  {cause}")
    print()
    for name, mine in sorted(by_kit.items(), key=lambda of: of[1]["not whole"] / of[1].total()):
        print(f"{name:18}", dict(mine))


JOIN = "a state of the game with no join: "
HAND = {"unsaid: which Intro the game casts", "unsaid: which of its montages it plays", "unsaid: its cast", "unsaid: its handle, which the kit has for another press", "subcast", "field"}
short = lambda s, n=170: s if len(s) <= n else s[:n - 3] + "..."
eff = lambda es: {e["name"] or "+".join(map(str, e["rows"])) for e in es}
labels = lambda of: sorted({"/".join(sorted({p.split(" ")[0] for p in x["plays"]})) + " " + x["name"] if x["plays"] else x["name"] for x in of})
bars = lambda x, y: ", ".join(f"{b} {x.get(b, 0)} / {y.get(b, 0)}" for b in sorted({*x, *y}) if x.get(b, 0) != y.get(b, 0))
def token(u): return u.removeprefix("no ").strip()


def section(id, kit):
    tags = json.loads((ROOT / f"data/tags/{id}.json").read_text(encoding="utf-8"))
    rows, asks, extra, missing, hand, fields = [], defaultdict(list), [], [], [], defaultdict(list)
    n = Counter()
    for press, gen in matched(kit):
        n["all"] += 1
        if not gen:
            also = is_made(kit, press)
            hand.append(f"`{press['item']}` ({press['input']}): " + ("made, but on another input" if also else "no input gives") + f" {press['plays'][-1]}")
            n["by hand"] += 1
            continue
        said = [u for u in gen["unsaid"].split("; ") if u]
        causes, _ = stopped(kit, press, gen)
        kinds = {c for c, _ in causes}
        open_ = {c for c in kinds if not c.startswith(JOIN)}
        n["whole"] += not kinds
        n["after"] += not open_
        n["alone"] += bool(kinds) and not open_
        kit_holds, gen_holds = eff(press["holds"]), eff(gen["press"]["holds"])
        kit_lacks, gen_lacks = eff(press["lacks"]), eff(gen["press"]["lacks"])
        tokens = [u for u in said if re.sub(r"\(.*", "", token(u)) in UNREAD]
        for u in tokens: asks[token(u)].append((press, u.startswith("no "), kit_holds - gen_holds, kit_lacks - gen_lacks, [x for x in press["needs"] if x not in gen["press"]["needs"]]))
        for c, why in causes:
            if c.startswith(JOIN): continue
            if c in HAND or c.startswith("unsaid"): hand.append(f"`{press['item']}`: {c.removeprefix('unsaid: ')}" + (f" ({short(why, 90)})" if c == "subcast" or c == "field" else ""))
            elif c == "states asked":
                a = [f"asks {', '.join(sorted(kit_holds - gen_holds))}"] if kit_holds - gen_holds else []
                a += [f"refuses {', '.join(sorted(kit_lacks - gen_lacks))}"] if kit_lacks - gen_lacks else []
                b = [f"asks {', '.join(sorted(gen_holds - kit_holds))}"] if gen_holds - kit_holds else []
                b += [f"refuses {', '.join(sorted(gen_lacks - kit_lacks))}"] if gen_lacks - kit_lacks else []
                extra.append(((" and ".join(a) and "kit " + " and ".join(a)), (" and ".join(b) and "game " + " and ".join(b)), press["item"]))
            elif c == "what it comes after":
                a, b = set(labels(press["after"])), set(labels(gen["press"]["after"]))
                cut = lambda s: ", ".join(sorted(s)[:5]) + (f" and {len(s) - 5} more" if len(s) > 5 else "") or "nothing more"
                fields[c].append(f"`{press['item']}`: " + ("kit asks for none; game's: " + cut(b) if not a else "game asks for none; kit's: " + cut(a) if not b else f"only the kit: {cut(a - b)}; only the game: {cut(b - a)}"))
            elif c == "bars given":
                x, y = press["made"], gen["press"]["made"]
                if why == "on a hit":
                    at = [f"hit {i}: " + bars(k["gives"], g["gives"]) for i, (k, g) in enumerate(zip(x["shots"], y["shots"]), 1) if bars(k["gives"], g["gives"])]
                    fields[c].append(f"`{press['item']}`: " + short("; ".join(at), 200))
                else:
                    said_ = [bars(x["gives"], y["gives"])] + ([f"empties {x['empties'] or 'nothing'} / {y['empties'] or 'nothing'}"] if x["empties"] != y["empties"] else [])
                    fields[c].append(f"`{press['item']}`: at the cast " + ", ".join(s for s in said_ if s))
            else: fields[c].append(f"`{press['item']}`: {short(why, 200) if why else 'see it'}")
    # joins
    out = [f"## {kit['name']} ({id})", f"{n['all']} presses of the data's: {n['whole']} whole now, {n['after']} once the joins are said, {n['by hand']} that no input gives here.", ""]
    if asks:
        out += ["**Joins to say**", "", "| the data asks | the game's name, and what gives it | asked by | likely the kit's |", "| --- | --- | --- | --- |"]
        everything = list(matched(kit))
        for u, got in sorted(asks.items(), key=lambda x: -len(x[1])):
            m = re.search(r"-?\d+", u)
            tag = tags.get(m[0], {}) if m and u.startswith(("tag", "count")) else {}
            who = "; ".join(f"{k} " + ", ".join(list(map(str, tag[k]))[:4]) + (f" and {len(tag[k]) - 4} more" if len(tag[k]) > 4 else "") if not isinstance(tag[k], str) else f"{k} {tag[k]}" for k in ("skills", "plays", "added", "cooldowns", "buffs", "abilities", "blueprints", "code", "elsewhere") if tag.get(k))
            votes, total = Counter(), Counter()
            for press, no, holds, lacks, needs in got:
                for e in lacks if no else holds: votes[e] += 1
                for x in needs: votes[f"`{x[0]} {x[1]} {x[2]}`"] += 1
            for press, gen in everything:
                if not gen: continue
                for e in eff(press["holds"]) | eff(press["lacks"]): total[e] += 1
                for x in press["needs"]: total[f"`{x[0]} {x[1]} {x[2]}`"] += 1
            best = sorted(votes, key=lambda e: -2 * votes[e] / (len(got) + total[e]))[:2]
            likely = ", ".join(f"{e} ({votes[e]} of {len(got)})" for e in best) or ("`never`, if nothing of the kit's gives it" if tag and not who or set(tag) == {"name", "elsewhere"} else "no state of the kit's: look it up")
            items = sorted({p["item"] for p, *_ in got})
            out.append(f"| `{u}` | {tag.get('name', '')}{': ' if who and tag.get('name') else ''}{short(who, 200)} | {', '.join(items[:4])}{f' and {len(items) - 4} more' if len(items) > 4 else ''} | {likely} |")
        out.append("")
    if extra:
        by = defaultdict(list)
        for a, b, item in extra: by[a, b].append(item)
        out += ["**States one side asks and the other does not** (no join missing on these)", ""]
        out += [f"- {'; '.join(x for x in key if x)}: {', '.join(f'`{i}`' for i in dict.fromkeys(items))}" for key, items in sorted(by.items(), key=lambda x: -len(x[1]))] + [""]
    if fields:
        out += ["**Where the kit and the data differ** (kit / game)", ""]
        for c, lines in fields.items():
            out += [f"- {c}:"] + [f"  - {line}" for line in dict.fromkeys(lines)]
        out.append("")
    if hand: out += ["**By hand, or to settle**", ""] + [f"- {line}" for line in dict.fromkeys(hand)] + [""]
    return "\n".join(out), (n["after"] / n["all"], n["whole"] / n["all"], id, kit["name"], n, len(asks), len(extra), len(hand))


def detail(press, gen, cause, why):
    """What the kit's press has in place of the generated one's, kit / game, for a cause."""
    if not gen: return " ".join(press["plays"][-1:])
    x, y = press["made"], gen["press"]["made"]
    if cause == "states asked":
        said = [(who, word, sorted(eff(mine[of]) - eff(other[of]))) for who, mine, other in (("kit", press, gen["press"]), ("game", gen["press"], press)) for word, of in (("asks", "holds"), ("refuses", "lacks"))]
        return "; ".join(f"{who} {word} {', '.join(of)}" for who, word, of in said if of) or why
    if cause == "bars given":
        hits = [f"hit {i}: {bars(k['gives'], g['gives'])}" for i, (k, g) in enumerate(zip(x["shots"], y["shots"]), 1) if bars(k["gives"], g["gives"])]
        cast = [f"cast: {bars(x['gives'], y['gives'])}"] if bars(x["gives"], y["gives"]) else []
        return "; ".join(cast + hits + ([f"empties {x['empties']} / {y['empties']}"] if x["empties"] != y["empties"] else []))
    if cause == "stamina by hand": return f"{x['stamina']} {x['staminaRate']} / {y['stamina']} {y['staminaRate']}"
    if cause == "hits": return f"{[(h['at'], h['mv']) for h in x['shots']]} / {[(h['at'], h['mv']) for h in y['shots']]}"
    if cause == "renames": return f"{x['renames']} / {y['renames']}"
    return why


# From what makes a press another one to what it only gives or asks otherwise.
FIRST = ["the generator gives it on no such input", "the inputs never give the skill", *(JOIN + word for word in UNREAD), "unsaid: which Intro the game casts", "other montages of the skill",
         "unsaid: which of its montages it plays", "unsaid: its cast", "cast", "unsaid: forteN as each hit asks it", "hits", "renames", "bars given", "stamina by hand", "cooldown"]


def why(kits, ids, width):
    """Each press that is not whole under the causes that stop it, and how many have each as the first that the rest may follow from."""
    sets, first = defaultdict(list), defaultdict(list)
    for id, kit in kits.items():
        if not kit["counted"] or ids and id not in ids: continue
        for press, gen in matched(kit):
            causes, _ = stopped(kit, press, gen)
            if not causes: continue
            kinds = {c for c, _ in causes}
            first[next((c for c in FIRST if c in kinds), min(kinds))].append(kit["name"])
            sets[" + ".join(sorted({c for c, _ in causes}))].append((kit["name"], press, gen, dict.fromkeys((c, detail(press, gen, c, w)) for c, w in causes)))
    for cause, of in sorted(first.items(), key=lambda x: -len(x[1])):
        print(f"{len(of):4}  {cause}: " + ", ".join(f"{name} {n}" if n > 1 else name for name, n in Counter(of).most_common()))
    print(f"{sum(map(len, first.values())):4}  not whole")
    for causes, of in sorted(sets.items(), key=lambda x: -len(x[1])):
        print(f"\n## {len(of)}  {causes}")
        for name, press, gen, lines in of:
            print(f"{name} {press['item'] or press['name']} ({gen['handle'] if gen else 'none'}): " + " | ".join(short(f"{text}", width) for _, text in lines))


def listed(kits, ids):
    moved = set()
    for file in (ROOT / "engine/src/resonators").glob("*/*.rs"):
        moved |= set(re.findall(r"^presses!\(\s*(\d+)", file.read_text(encoding="utf-8"), re.M))
    wanted = [id for id, kit in kits.items() if kit["counted"] and (id in ids if ids else id not in moved)]
    made = sorted((section(id, kits[id]) for id in wanted), key=lambda of: of[1][:3], reverse=True)
    if not ids:
        print("## Ranking\n\n| | kit | presses | whole now | with the joins | no input gives | joins to say | state differences | by hand or to settle |\n| --- | --- | --- | --- | --- | --- | --- | --- | --- |")
        for i, (score, _, id, name, n, joins, extra, hand) in enumerate((of for _, of in made), 1): print(f"| {i} | {name} ({id}) | {n['all']} | {n['whole']} | {n['after']} ({score:.0%}) | {n['by hand']} | {joins} | {extra} | {hand} |")
        print()
    print("\n".join(text for text, _ in made))


def flat(of, above=""):
    out = {}
    for key, value in of.items():
        out.update(flat(value, f"{above}{key}.") if isinstance(value, dict) else {above + key: value})
    return out


PARTS = ["S1", "S2", "S3", "S4", "S5", "S6", "INHERENT_1", "INHERENT_2"]
# What no fight goes by.
SHOWN = ("name", "rows", "shows")
# Whose order says nothing.
LOOSE = ("stats", "pays", "gains", "at_cast", "at_hit", "after_hit", "at_end")


class Effects:
    """Two effects of a kit, or of it before and after, held against each other by all they lead to."""
    def __init__(self, every, later=None): self.every, self.later, self.held = every, every if later is None else later, set()
    def apart(self):
        """The same with what is held so far, for a look that is not to count."""
        other = Effects(self.every, self.later)
        other.held = set(self.held)
        return other
    def against(self, a, b, at=""):
        """Each field that differs, by its path: (path, a's, b's)."""
        if (a, b) in self.held or a == b and self.every is self.later: return []
        self.held.add((a, b))
        x, y = self.every[a], self.later[b]
        return [of for field in sorted(x.keys() | y.keys()) if field not in SHOWN for of in self.fields(x.get(field), y.get(field), f"{at}{field}")]
    def fields(self, x, y, at):
        if x == y and x != "fn" and self.every is self.later: return []
        if x == y == "fn" and self.every is not self.later: return []
        if isinstance(x, str) and isinstance(y, str) and x in self.every and y in self.later: return self.against(x, y, at + " > ")
        if isinstance(x, dict) and isinstance(y, dict) and x.keys() == y.keys():
            return [of for key in x for of in self.fields(x[key], y[key], f"{at}.{key}")]
        if isinstance(x, list) and isinstance(y, list) and len(x) == len(y):
            if at.endswith(".gives") or at.endswith(".takes"):
                n = lambda of: [[holder, effect, n or 1] if at.endswith(".gives") else [holder, effect, n] for holder, effect, n in of]
                x, y = n(x), list(n(y))
                out = []
                for one in x:
                    found = min(y, key=lambda of: len(self.apart().fields(one[1], of[1], "")) + 100 * (one[0] != of[0]))
                    y.remove(found)
                    out += [of for i in range(3) for of in self.fields(one[i], found[i], at)]
                return out
            if at.split(".")[-1].split(" ")[-1] in LOOSE:
                x, y = (sorted(of, key=lambda one: json.dumps(one.get("stats", one) if isinstance(one, dict) else one)) for of in (x, y))
            return [of for i, (p, q) in enumerate(zip(x, y)) for of in self.fields(p, q, at if len(x) == 1 else f"{at}[{i}]")]
        return [] if x == y else [(at, x, y)]


# What the build says of a piece that is whole and empty, as its rows have only what no fight counts.
IDLE = "nothing a fight counts"

def held_pieces(kit):
    """Each sequence and inherent: its name, what its rows say that has no word, and what the kit's has otherwise."""
    of = kit["effects"]
    worn = dict(zip(PARTS, [*of["sequences"], *of["inherents"]] if of["sequences"] else [*[None] * 6, *of["inherents"]]))
    for name, unsaid, key in of["made"]:
        if name in worn and worn[name]:
            yield name, unsaid, worn[name], Effects(of["all"]).against(worn[name], key)


def pieces(kits, what, ids, top):
    tally, alone, by_kit, idle = Counter(), Counter(), {}, Counter()
    for id, kit in kits.items():
        if ids and id not in ids: continue
        mine = by_kit[f"{kit['name']} ({id})"] = Counter()
        lines = []
        for name, unsaid, key, differs in held_pieces(kit):
            if unsaid == IDLE:
                idle[not differs] += 1
                unsaid = ""
            state = "alike" if not differs else "not said" if unsaid else "otherwise"
            if unsaid and not differs: state = "alike, not said"
            mine[state] += 1
            kinds = {re.sub(r"^(passive )?-?\d+ ", "", re.sub(r"\d{5,}", "N", why))[:60] for why in unsaid.split("; ") if why}
            tally.update(kinds)
            if len(kinds) == 1: alone.update(kinds)
            if state != "alike" or what == "list" and ids:
                lines.append(f"- {name}: {state}" + (f"; to say: {short(unsaid, 400)}" if unsaid else ""))
                lines += [f"  - {at}: {short(json.dumps(x, ensure_ascii=False), 200)} / {short(json.dumps(y, ensure_ascii=False), 200)}" for at, x, y in differs[:12]]
        if what == "list": print(f"## {kit['name']} ({id})\n" + "\n".join(lines) + "\n")
    if what == "count":
        print(len(by_kit), "kits:", dict(sum(by_kit.values(), Counter())))
        print(f"{IDLE}: {idle[True] + idle[False]} of those said whole, {idle[False]} of them otherwise in the kit")
        print("\npieces it stops, pieces it alone stops")
        for cause, n in tally.most_common(top): print(f"{n:5} {alone[cause]:5}  {cause}")
        print()
        for name, mine in by_kit.items(): print(f"{name:26}", dict(mine))


def read(folder, id):
    file = ROOT / f"data/{folder}/{id}.json"
    return json.loads(file.read_text(encoding="utf-8")) if file.exists() else {}
def mentioned(of):
    """The ids of a list of gifts, whatever stands beside each."""
    return [one if isinstance(one, int) else one[0] for one in of or [] if not isinstance(one, dict)]


# The engine's statuses by their names here.
STATUSES = {"Glacio Chafe": 10011000, "Fusion Burst": 10021000, "Electro Flare": 10031000, "Aero Erosion": 10041000, "Spectro Frazzle": 10051000, "Havoc Bane": 10061000}
LEADS = ("gives", "runsOut", "cutShort", "overflows", "summon", "passives", "also")
FOUND = ("the play's own", "a bullet it launches", "a row its own lead to", "the Outro's rows", "a row it sets off", "a tag its skill holds", "a heal of its play", "what the play ends", "asleep by the play", "not found")


class Gifts:
    """What the data has a resonator's plays give, by row: how it comes to it, and the moments."""
    def __init__(self, id):
        self.plays, self.buffs, self.passives = read("actions", id), read("buffs", id), read("passives", id)
        self.bullets, self.tags, self.outro = read("bullets", id), read("tags", id), read("nodes", id).get("outro", {})

    def leads(self, row):
        of, seen = [row], {row}
        for row in of:
            entry = self.buffs.get(str(row), {})
            for one in [*(x for field in LEADS for x in mentioned(entry.get(field))), *(x for p in mentioned(entry.get("passives")) for x in mentioned(self.passives.get(str(p), {}).get("gives")))]:
                if one not in seen: seen.add(one); of.append(one)
        return of[1:]

    def goes(self, row):
        """Whether a row ends as its holder or giver leaves the field."""
        gone, here = ("offField", "leaving"), ("onField",)
        def met(asks, of):
            went, stayed = any(one in gone for one in of), any(one in here for one in of)
            return went if asks == "any" else went and len(of) == 1 if asks == "all" else stayed if asks == "notAll" else stayed and len(of) == 1
        return any(met(asks, [one for one in of if isinstance(one, str)] if asks in ("any", "notAll") else of) for clause in self.buffs[row].get("ends", []) for asks, of in clause.items() if asks != "of")

    def by(self, press):
        """{row: [(how, moment)]} of one press of the kit's."""
        out = defaultdict(list)
        def add(row, how, at):
            if (how, at) not in out[row]: out[row].append((how, at))
        for row in press["cast"] == "Outro" and self.buffs or ():
            if self.goes(row): add(-int(row), FOUND[7], 0)
        keys = [key.removesuffix(" midair") if key not in self.plays else key for key in press["plays"]]
        plays = [(key, self.plays[key]) for key in keys if key in self.plays]
        for _, play in plays:
            gives, own = play.get("gives", {}), FOUND[0]
            for row in mentioned(gives.get("start")) + mentioned(gives.get("while")): add(row, own, 0)
            for row in mentioned(gives.get("end")): add(row, own, "end")
            for kind in ("at", "incoming", "target", "summon", "summoner"):
                for frame, row, *_ in gives.get(kind, []): add(row, own, frame)
            for frame, _, row, *_ in gives.get("held", []): add(row, own, frame)
            for frame, row, *_ in gives.get("removes", []): add(-row, own, frame)
            for row in mentioned(gives.get("startRemoves")): add(-row, own, 0)
            for row in mentioned(gives.get("endRemoves")): add(-row, own, "end")
            for of in play.get("ends", []):
                at = of["at"] if not isinstance(of["at"], list) else f"hit {of['at'][1]}" if of["at"][0] == "hit" else json.dumps(of["at"])
                add(-of["row"], FOUND[8 if "asleep" in of else 7], at)
            for hit in play.get("hits", []):
                for row in [row for of in hit.get("gives", {}).values() for row in mentioned(of)]: add(row, own, f"hit {hit['hitFrame']}")
                if hit.get("heal"): add("heal", FOUND[6], f"hit {hit['hitFrame']}")
            for at, *_ in play.get("effects", {}).get("heal", []): add("heal", FOUND[6], at)
            for frame, bullet in ((of[0], of[1]) for of in play.get("launches", [])):
                add(f"bullet {bullet}", FOUND[1], frame)
                for row in [row for of in self.bullets.get(str(bullet), {}).get("gives", {}).values() if isinstance(of, list) for row in mentioned(of)]: add(row, FOUND[1], frame)
        for row in [row for row in out if isinstance(row, int) and row > 0]:
            for one in self.leads(row):
                for _, at in list(out[row]): add(one, FOUND[2], at)
        if press["cast"] == "Outro":
            for row in mentioned(self.outro.get("rows")):
                for one in [row, *self.leads(row)]: add(one, FOUND[3], 0)
        skills = {int(key.split()[0]) for key, _ in plays if key.split()[0].isdigit()}
        hits = {hit.get(field) for _, play in plays for hit in play.get("hits", []) for field in ("damage", "bullet")}
        def sets_off(when):
            return isinstance(when, list) and (when[:1] == ["skill"] and skills & set(when[1:]) or when[:1] in (["damage"], ["bullet"]) and hits & set(when[1:]) or any(map(sets_off, when)))
        for table in (self.buffs, self.passives):
            for row in table.values():
                if row.get("on") and sets_off(row.get("when")):
                    for given in mentioned(row.get("gives")):
                        for one in [given, *self.leads(given)]: add(one, FOUND[4], "a hit" if row["on"] in ("hit", "damage") else 0)
                    for taken in mentioned(row.get("takes")): add(-taken, FOUND[4], "a hit" if row["on"] in ("hit", "damage") else 0)
        for tag, of in self.tags.items():
            if skills & set(of.get("skills", [])):
                add(f"tag {tag}", FOUND[5], 0)
                for row in mentioned(of.get("buffs")): add(row, FOUND[5], 0)
        return out


def gifts(kit):
    """Each give and take that the kit's presses have as data, with what of `Gifts` it is and whether the moment is the same."""
    ids = Counter(id for press in kit["presses"] for id in DATA_OF(press))
    of, every, seen = Gifts(ids.most_common(1)[0][0]) if ids else None, kit["effects"]["all"], set()
    for press in kit["presses"] + kit["played"]:
        name = press["item"] or press["name"]
        entry = kit["effects"]["presses"].get(name)
        if not of or not entry or name in seen or press["input"] in ("Dodge", "PerfectDodge", "TuneBreak"): continue
        seen.add(name)
        has, shots = of.by(press), press["made"]["shots"]
        sides = [(side, change, 0 if side != "at_end" else "end") for side in ("at_cast", "grants", "at_hit", "after_hit", "at_end") for change in entry["effect"].get(side, [])]
        sides = [(side, change, "a hit" if side in ("at_hit", "after_hit") else change.get("at", at)) for side, change, at in sides]
        sides += [("hit", change, f"hit {shots[int(nth)]['at']}") for nth, changes in entry["hits"].items() for change in changes]
        for side, change, at in sides:
            for kind in ("gives", "takes"):
                for holder, effect, n in change.get(kind, []):
                    title = every[effect].get("name", "")
                    rows = [STATUSES[title]] if title in STATUSES else ["heal"] if title == "Healed" else [int(row) if row.isdigit() else row for row in every[effect].get("rows", [])]
                    sign = 1 if kind == "gives" else -1
                    found = [(FOUND.index(how), how, row, when) for row in rows for how, when in has.get(row if isinstance(row, str) else row * sign, [])]
                    # Its nearest, and there the one at the kit's moment.
                    how, row, when = min(found, key=lambda of: (of[0], not alike(at, of[3])))[1:] if found else (FOUND[-1], None, None)
                    yield {"press": name, "kind": kind, "effect": effect, "holder": holder, "n": n or 1, "at": at, "if": "when" in change, "how": how, "row": row, "when": when, "rows": rows}


def alike(at, when):
    return at == when or at == "handoff" and when == 0 or "a hit" in (at, when) and "hit" in f"{at} {when}".replace("a hit", "", 1)
OWNERS = {}
def DATA_OF(press):
    """Whose plays it has: a Rover's kit may play the other body's."""
    if not OWNERS:
        for file in (ROOT / "data/actions").glob("*.json"):
            for key in json.loads(file.read_text(encoding="utf-8")): OWNERS.setdefault(key, []).append(file.stem)
    return [id for key in press["plays"] for id in OWNERS.get(key, [])]


def gives(kits, what, ids):
    tally, when, by_kit = {"gives": Counter(), "takes": Counter()}, Counter(), {}
    for id, kit in kits.items():
        if ids and id not in ids: continue
        all_ = list(gifts(kit))
        for of in all_:
            tally[of["kind"]][of["how"]] += 1
            if of["kind"] == "gives" and of["how"] == FOUND[0]:
                when["at the game's moment" if alike(of["at"], of["when"]) else "at the cast, later in the data" if of["at"] == 0 else "otherwise"] += 1
        by_kit[f"{kit['name']} ({id})"] = Counter(f"{of['kind']}{'' if of['how'] != FOUND[-1] else ' not found'}" for of in all_)
        if what == "list":
            print(f"## {kit['name']} ({id})")
            for of in all_:
                data = "not found" if of["row"] is None else f"{of['how']}, {of['row']} at {of['when']}" + ("" if alike(of["at"], of["when"]) else "  <- another moment")
                print(f"- `{of['press']}` {of['kind']} {of['holder']} {of['effect']}" + (f" x{of['n']}" if of["n"] != 1 else "") + f" at {of['at']}" + (", under a condition" if of["if"] else "") + f" / {data}")
            print()
    if what == "count":
        print(f"{'gives':>6} {'takes':>6}")
        for how in FOUND: print(f"{tally['gives'][how]:6} {tally['takes'][how]:6}  {how}")
        print(f"{tally['gives'].total():6} {tally['takes'].total():6}  in all\n\nof the gives on the play's own: {dict(when)}\n")
        for name, mine in by_kit.items(): print(f"{name:26}", dict(mine))


# What a line of a kit is there for, by the item it is of: the first that fits.
GROUPS = [
    ("loadouts and rotations", r"(pub )?(static|const) \w+: (&\[)?(Loadout|Rotation|Step|Block|Line|&?\[?&?Loadout)\b"),
    ("uses", r"(pub )?use |mod "),
    ("joins", r"(presses|pieces)!"),
    ("the resonator", r"(pub )?(static|const) \w+: Resonator\b"),
    ("sequences and inherents", r"(pub )?static (S[1-6]|INHERENT_[12]): Effect\b"),
    ("Outros and their buffs", None),
    ("presses built on the data's", r"(pub )?(static|const) \w+: Action\b[^;]*\bpresses::"),
    ("presses and hits by hand", r"(pub )?(static|const) \w+: Action\b"),
    ("states", r"(pub )?(static|const) \w+: Effect\b"),
    ("functions", r"(pub )?(const )?fn "),
    ("the rest", r""),
]
def items(text):
    """Each item of a file with all its lines, blank ones and comments apart: it goes from a line that is not indented to the next that ends it."""
    out, depth, item = [], 0, []
    for line in text.split("\n"):
        if not line.strip(): continue
        if not item and line.startswith(("//", "/*")):
            out.append(("comments", [line]))
            continue
        item.append(line)
        plain = re.sub(r"//.*|\"(\\.|[^\"])*\"|'.'", "", line)
        depth += sum(map(plain.count, "([{")) - sum(map(plain.count, ")]}"))
        if depth == 0 and plain.rstrip().endswith((";", "}")) and not line.startswith("#"):
            out.append((None, item))
            item = []
    return out + ([(None, item)] if item else [])
def lines(ids):
    tally, count_, by_kit = Counter(), Counter(), {}
    for file in sorted((ROOT / "engine/src/resonators").glob("*/*.rs")):
        text = file.read_text(encoding="utf-8")
        got = re.search(r"resonator!\((\d+)", text)
        if not got or ids and got[1] not in ids: continue
        # What stands in a block comment is one.
        text = re.sub(r"/\*.*?\*/", lambda of: re.sub(r"(?m)^", "// ", of[0]), text, flags=re.S)
        all_, mine = items(text), by_kit.setdefault(f"{file.stem} ({got[1]})", Counter())
        whole = [(group, " ".join(of), of) for group, of in all_]
        outros = [text for _, text, _ in whole if re.match(r"static \w+: Action\b", text) and "Cast::Outro" in text]
        given = {name for text in outros for name in re.findall(r"\b(?:qte|team|qte_team|own|next)\(&(\w+)\)", text)}
        given = {name for name in given if not any(f"(&{name})" in text for _, text, _ in whole if text not in outros)}
        for group, text, of in whole:
            name = re.match(r"static (\w+): Effect", text)
            if group is None: group = GROUPS[5][0] if text in outros or name and name[1] in given else next(name for name, sign in GROUPS if sign is not None and re.match(sign, text))
            tally[group] += len(of)
            count_[group] += 1
            mine[group] += len(of)
    names = [name for name, _ in GROUPS] + ["comments"]
    print(f"{tally.total()} lines in {len(by_kit)} kits\n\nlines items")
    for name in names: print(f"{tally[name]:5} {count_[name]:5}  {name}")
    logic = [name for name in names if name not in (*names[:4], "comments")]
    print(f"\n{sum(tally[name] for name in logic)} of them are kit logic: all but the first four and the comments\n")
    for name, mine in sorted(by_kit.items(), key=lambda of: sum(of[1][name] for name in logic)):
        print(f"{name:26} {sum(mine[name] for name in logic):4}  " + ", ".join(f"{name} {mine[name]}" for name in logic if mine[name]))


def compare(before, after, ids):
    n = 0
    a, b = (json.loads(Path(file).read_text(encoding="utf-8"))["kits"] for file in (before, after))
    def rows(presses):
        out = {}
        for press in presses:
            key = f"{press['item']} {press['input']}"
            while key in out:
                key += "'"
            out[key] = press
        return out
    for id in (id for id in a if id in b and (not ids or id in ids)):
        x, y = (of[id].get("effects") for of in (a, b))
        if x and y:
            sides = Effects(x["all"], y["all"])
            for part in ("own", "matrix", "sequences", "inherents", "presses"):
                for at, was, now in sides.fields(x[part], y[part], part):
                    print(id, "effect", at, json.dumps(was, ensure_ascii=False)[:160], "->", json.dumps(now, ensure_ascii=False)[:160])
                    n += 1
            for was, now in sorted(sides.held):
                lost = [row for row in x["all"][was].get("rows", []) if row not in y["all"][now].get("rows", [])]
                if lost: print(id, "rows no longer said:", was, lost)
        for part in ("presses", "played"):
            x, y = rows(a[id][part]), rows(b[id][part])
            for key in [*x, *(key for key in y if key not in x)]:
                if key not in x or key not in y:
                    print(id, part, "gone" if key in x else "new", key, (x.get(key) or y[key])["plays"])
                    n += 1
                    continue
                p, q = flat(x[key]), flat(y[key])
                for field in sorted(field for field in p.keys() | q.keys() if p.get(field) != q.get(field)):
                    was, now = (json.dumps(of.get(field), ensure_ascii=False)[:160] for of in (p, q))
                    print(id, key, field, was, "->", now)
                    n += 1
    print(n, "differences")


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("command", choices=["count", "list", "why", "compare", "pieces", "gives", "lines", "same", "clean"])
    parser.add_argument("of", nargs="*")
    parser.add_argument("--again", action="store_true")
    parser.add_argument("--cores", type=int, default=os.cpu_count())
    parser.add_argument("--top", type=int)
    parser.add_argument("--width", type=int, default=170)
    args = parser.parse_args()
    if args.command == "clean":
        shutil.rmtree(SCRATCH, ignore_errors=True)
        print("deleted", SCRATCH)
    elif args.command == "compare":
        compare(args.of[0], args.of[1], args.of[2:])
    elif args.command == "same":
        sys.exit(not same(*args.of))
    elif args.command == "pieces":
        what, *ids = args.of or ["count"]
        pieces(answered(args.again, args.cores), what, ids, args.top)
    elif args.command == "gives":
        what, *ids = args.of or ["count"]
        gives(answered(args.again, args.cores), what, ids)
    elif args.command == "lines":
        lines(args.of)
    elif args.command == "why":
        why(answered(args.again, args.cores), args.of, args.width)
    elif args.command == "count":
        count(answered(args.again, args.cores), args.top)
    else:
        listed(answered(args.again, args.cores), args.of)


if __name__ == "__main__":
    main()
