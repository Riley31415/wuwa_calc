use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use std::{env, fs};

use proc_macro2::{Delimiter, Group, TokenStream, TokenTree};
use quote::ToTokens;
use serde_json::{Map, Value};
use syn::{BinOp, Expr, Item, Lit, Member, Type};

#[path = "../src/gear/seconds.rs"]
mod seconds;
const FRAME: i32 = 100;

// By the folder a test runs in and what it is told, as its build's folder may hold another tree by then.
fn generated(folder: &str) -> PathBuf {
    env::var("OUT_DIR").map_or(env!("OUT_DIR").into(), PathBuf::from).join(folder)
}
fn files_in(path: &Path) -> Vec<PathBuf> {
    let entries = fs::read_dir(path).unwrap().map(|file| file.unwrap().path());
    entries.flat_map(|at| if at.is_dir() { files_in(&at) } else { vec![at] }).collect()
}
// Whoever the code reads the data of (`M1105`, `B1105`, `K1105`, `P1105`, `F1105`).
fn named_in(code: TokenStream) -> HashSet<String> {
    let names = |tree: TokenTree| match tree {
        TokenTree::Group(group) => named_in(group.stream()),
        other => {
            let name = other.to_string();
            let id = name.strip_prefix(['M', 'B', 'K', 'P', 'F']).filter(|id| id.parse::<u32>().is_ok());
            id.map(String::from).into_iter().collect()
        }
    };
    code.into_iter().flat_map(names).collect()
}
// Their rows, a skill's from any of its plays.
fn imported(code: TokenStream) -> HashMap<String, Value> {
    let rows = |id: String| {
        let passives = rows_in("passives", &id).map(|(row, of)| (format!("passive {row}"), of));
        let skill = |play: String| format!("skill {}", play.split(' ').next().unwrap());
        let skills = rows_in("actions", &id).map(|(play, of)| (skill(play), of));
        let bullets = rows_in("bullets", &id).map(|(row, of)| (format!("bullet {row}"), of));
        rows_in("buffs", &id).chain(passives).chain(skills).chain(bullets).collect::<Vec<_>>()
    };
    named_in(code).into_iter().flat_map(rows).collect()
}
fn read(file: &str) -> Map<String, Value> {
    let file = Path::new("../data").join(file);
    serde_json::from_str(&fs::read_to_string(file).unwrap_or("{}".into())).unwrap()
}
static GEAR: LazyLock<Map<String, Value>> =
    LazyLock::new(|| ["echoes", "sonatas", "weapons"].iter().flat_map(|of| read(&format!("gear/{of}.json"))).collect());
// A resonator's of that folder, or those a piece has beside its stats.
fn rows_in(folder: &str, id: &str) -> impl Iterator<Item = (String, Value)> + use<> {
    let of_gear = |rows: &str| GEAR.get(id).and_then(|piece| piece[rows].as_object()).cloned().unwrap_or_default();
    let beside = match folder {
        "buffs" => of_gear("rows"),
        "passives" => of_gear("passives"),
        _ => Map::new(),
    };
    read(&format!("{folder}/{id}.json")).into_iter().chain(beside)
}
// Every time here is in the units of `Time`.
fn time_of(row: &Value, time: &str) -> Option<i32> {
    row[time].as_f64().map(seconds::units)
}
// The times a row has that an effect can last, and the reader of each.
fn lasting(row: &Value) -> Vec<(i32, &'static str)> {
    let open =
        row["nextWindow"].as_array().map(|on| (on[1].as_i64().unwrap() - on[0].as_i64().unwrap()) as i32 * FRAME);
    let cooldowns =
        ["cooldown", "cooldownPerTarget", "cooldownPerAttacker"].map(|kind| (time_of(row, kind), "cooldown"));
    let times = [(time_of(row, "seconds"), "lasts"), (time_of(row, "extends"), "extends"), (open, "stays_open")]
        .into_iter()
        .chain(cooldowns);
    times.filter_map(|(time, reader)| Some((time?, reader))).collect()
}

fn is_gear(of: &Type) -> bool {
    match of {
        Type::Path(path) => path.path.is_ident("Effect"),
        Type::Array(list) => is_gear(&list.elem),
        Type::Tuple(parts) => parts.elems.iter().any(is_gear),
        _ => false,
    }
}
// A row of a kind of its own, as `data/` names it.
fn formed(kind: &str, of: &[String]) -> Option<String> {
    match (kind, of) {
        ("buff", [id]) => Some(id.clone()),
        ("passive" | "skill" | "bullet" | "tag", [id]) => Some(format!("{kind} {id}")),
        ("sequence", [nth]) => Some(format!("S{nth}")),
        ("sequence_skill", [nth, id]) => Some(format!("S{nth} {id}")),
        ("sequence_bullet", [nth, id]) => Some(format!("S{nth} bullet {id}")),
        _ => None,
    }
}
// The rows some code writes.
fn texts(code: TokenStream) -> Vec<String> {
    let trees: Vec<TokenTree> = code.into_iter().collect();
    let mut rows = Vec::new();
    let mut at = 0;
    while at < trees.len() {
        let formed = match (&trees[at], trees.get(at + 1)) {
            (TokenTree::Ident(kind), Some(TokenTree::Group(of))) => formed(&kind.to_string(), &texts(of.stream())),
            _ => None,
        };
        match (&trees[at], formed) {
            (_, Some(row)) => {
                rows.push(row);
                at += 1;
            }
            (TokenTree::Literal(id), _) => rows.push(id.to_string()),
            (TokenTree::Group(group), _) => rows.extend(texts(group.stream())),
            _ => (),
        }
        at += 1;
    }
    rows
}

// What an effect says it is, its own file's consts and functions read as part of it.
#[derive(Default)]
struct Says {
    rows: Option<Vec<String>>,
    read: Vec<String>,
    lasts: Vec<i32>,
    ticks: Vec<i32>,
    names_no_kind: bool,
    asks_the_field: bool,
    leaves_on_swap: bool,
    heard: HashSet<String>,
}
// What a sum of numbers and the file's own consts comes to.
fn worth(sum: &Expr, consts: &HashMap<String, TokenStream>) -> Option<i32> {
    match sum {
        Expr::Lit(of) => match &of.lit {
            Lit::Int(number) => number.base10_parse().ok(),
            _ => None,
        },
        Expr::Paren(of) => worth(&of.expr, consts),
        Expr::Path(of) => worth(&syn::parse2(consts.get(&of.path.get_ident()?.to_string())?.clone()).ok()?, consts),
        Expr::Binary(of) => {
            let (left, right) = (worth(&of.left, consts)?, worth(&of.right, consts)?);
            match of.op {
                BinOp::Add(_) => Some(left + right),
                BinOp::Sub(_) => Some(left - right),
                BinOp::Mul(_) => Some(left * right),
                _ => None,
            }
        }
        _ => None,
    }
}
// What `Time::frames` of such a sum is.
fn frames(time: &Expr, consts: &HashMap<String, TokenStream>) -> Option<i32> {
    let Expr::Call(call) = time else { return None };
    let of_frames = call.func.to_token_stream().to_string() == "Time :: frames";
    worth(call.args.first().filter(|_| of_frames)?, consts).map(|frames| frames * FRAME)
}
// The numbers a closure's branches come to.
fn worths(code: TokenStream, consts: &HashMap<String, TokenStream>) -> Vec<i32> {
    if let Some(frames) = syn::parse2(code.clone()).ok().and_then(|sum| worth(&sum, consts)) {
        return vec![frames];
    }
    let groups = code.into_iter().filter_map(|tree| match tree {
        TokenTree::Group(group) => Some(group.stream()),
        _ => None,
    });
    groups.flat_map(|group| worths(group, consts)).collect()
}
// A number written in a list with no kind around it.
fn is_bare(code: TokenStream) -> bool {
    code.into_iter().any(|tree| match tree {
        TokenTree::Group(list) if list.delimiter() == Delimiter::Bracket => {
            list.stream().into_iter().any(|tree| matches!(tree, TokenTree::Literal(_)))
        }
        TokenTree::Group(group) => is_bare(group.stream()),
        _ => false,
    })
}
impl Says {
    fn hear(&mut self, code: TokenStream, consts: &HashMap<String, TokenStream>) {
        let trees: Vec<TokenTree> = code.into_iter().collect();
        for (at, tree) in trees.iter().enumerate() {
            let asked = || match trees.get(at + 1) {
                Some(TokenTree::Group(asked)) if asked.delimiter() == Delimiter::Parenthesis => texts(asked.stream()),
                _ => Vec::new(),
            };
            let is_of = |kind: &str| at > 2 && matches!(&trees[at - 3], TokenTree::Ident(of) if of == kind);
            let of_a_table = at > 0 && matches!(&trees[at - 1], TokenTree::Punct(dot) if dot.as_char() == '.');
            match tree {
                TokenTree::Group(group) => self.hear(group.stream(), consts),
                TokenTree::Ident(name) => match name.to_string().as_str() {
                    "rows" if let Some(TokenTree::Group(list)) = trees.get(at + 1) => {
                        self.rows.get_or_insert_default().extend(asked());
                        self.names_no_kind |= is_bare(list.stream());
                    }
                    "buff" if of_a_table => {
                        self.rows.get_or_insert_default();
                        self.read.extend(asked());
                    }
                    "line" if of_a_table => self.read.extend(asked()),
                    "buffs" => {
                        self.rows.get_or_insert_default();
                    }
                    "Active" | "is_active" => self.asks_the_field = true,
                    "lost_on_swap" => {
                        self.leaves_on_swap |= trees.get(at + 2).is_some_and(|value| value.to_string() == "true");
                    }
                    "Frames" | "By"
                        if is_of("Every")
                            && let Some(TokenTree::Group(ticks)) = trees.get(at + 1) =>
                    {
                        self.ticks.extend(worths(ticks.stream(), consts).iter().map(|frames| frames * FRAME));
                    }
                    "Frames"
                        if is_of("Duration")
                            && let Some(TokenTree::Group(sum)) = trees.get(at + 1) =>
                    {
                        self.lasts.extend(
                            syn::parse2(sum.stream())
                                .ok()
                                .and_then(|sum| worth(&sum, consts))
                                .map(|frames| frames * FRAME),
                        );
                    }
                    "frames"
                        if is_of("Time")
                            && let Some(TokenTree::Group(sum)) = trees.get(at + 1) =>
                    {
                        self.lasts.extend(worths(sum.stream(), consts).iter().map(|frames| frames * FRAME));
                    }
                    other => {
                        if let Some(code) = consts.get(other)
                            && self.heard.insert(other.into())
                        {
                            self.hear(code.clone(), consts);
                        }
                    }
                },
                _ => (),
            }
        }
    }
}
// Whether where its holder stands is all it takes for the game to put it to sleep, or to wake it.
fn sleeps_by_field(row: &Value) -> bool {
    let clauses = row["works"].as_array().into_iter().flatten().filter(|clause| clause.get("of").is_none());
    let asked = clauses.flat_map(|clause| ["all", "none"].map(|kind| clause[kind].as_array())).flatten().flatten();
    asked.into_iter().any(|one| one == "onField" || one == "offField")
}
fn does_nothing(effect: &Expr) -> bool {
    let Expr::Struct(effect) = effect else { return false };
    let is_named = |field: &Member| matches!(field, Member::Named(name) if name == "name");
    let rest = effect.rest.as_ref().map(|rest| rest.to_token_stream().to_string());
    effect.fields.iter().all(|field| is_named(&field.member)) && rest.as_deref() == Some("PIECE")
}

// One the data makes has the rows of its node.
fn is_from_the_data(effect: &Expr) -> bool {
    let of = match effect {
        Expr::Struct(effect) => effect.rest.as_deref(),
        whole => Some(whole),
    };
    matches!(of, Some(Expr::Path(of)) if of.path.segments.len() == 2 && of.path.segments[0].ident == "pieces")
}

fn wrong_with(
    effect: &Expr,
    consts: &HashMap<String, TokenStream>,
    imported: &HashMap<String, Value>,
    of_a_piece: bool,
) -> Option<String> {
    if does_nothing(effect) {
        return None;
    }
    let mut says = Says::default();
    says.hear(effect.to_token_stream(), consts);
    let writes_a_time = says.lasts.iter().chain(&says.ticks).any(|time| *time > 0);
    let Some(rows) = says.rows else {
        return (writes_a_time || !(of_a_piece || is_from_the_data(effect))).then(|| "names no `rows`".into());
    };
    if says.names_no_kind {
        return Some("names a row without its kind: `buff(..)`, `passive(..)`, `tag(..)`".into());
    }
    for (row, of) in rows.iter().filter_map(|row| Some((row, imported.get(row)?))) {
        if let Some((_, reader)) = lasting(of).iter().find(|(time, _)| says.lasts.contains(time)) {
            return Some(format!("writes by hand a time of {row}, which `data/` has: read it with `{reader}`"));
        }
        let by_hand = |time: &str| time_of(of, time).is_some_and(|every| says.ticks.contains(&every));
        if by_hand("period") || by_hand("interval") {
            return Some(format!("writes by hand how often {row} ticks: read it with `ticks`, `period` or `interval`"));
        }
        if sleeps_by_field(of) && (says.asks_the_field || says.leaves_on_swap && of["lostOnSwap"] != true) {
            return Some(format!("writes by hand where {row} works: read it with `buff`, `sleeps` or `works`"));
        }
    }
    // A stat the import has is read from it: from the row, or from another that pays the very same.
    let stats = |row: &String| imported.get(row).map(|row| &row["stats"]);
    let paid = |row: &String| stats(row).filter(|stats| stats.as_array().is_some_and(|stats| !stats.is_empty()));
    let is_read = |paid: &Value| says.read.iter().any(|read| stats(read) == Some(paid));
    let row = rows.iter().find(|row| paid(row).is_some_and(|stats| !is_read(stats)))?;
    Some(format!("writes {row} by hand, whose stat `data/` has: read it with `buff`, `buffs!` or `line`"))
}

// A field of a struct, or of the struct of its file it is built on.
fn field<'a>(of: &'a Expr, name: &str, items: &HashMap<String, &'a Expr>) -> Option<&'a Expr> {
    let Expr::Struct(of) = of else { return None };
    let own = of.fields.iter().find(|field| matches!(&field.member, Member::Named(member) if member == name));
    own.map(|field| &field.expr).or_else(|| {
        let Expr::Path(base) = &**of.rest.as_ref()? else { return None };
        field(items.get(&base.path.get_ident()?.to_string())?, name, items)
    })
}
// A press's cooldown and charges, its own and the one it shares, against those of the skills it plays.
fn wrong_with_press(
    press: &Expr,
    items: &HashMap<String, &Expr>,
    consts: &HashMap<String, TokenStream>,
    imported: &HashMap<String, Value>,
) -> Option<String> {
    let number = |of: &Expr| match of {
        Expr::Call(some) => worth(some.args.first()?, consts),
        other => worth(other, consts),
    };
    let time = |of: &Expr| match of {
        Expr::Call(call) if call.func.to_token_stream().to_string() == "Some" => frames(call.args.first()?, consts),
        other => frames(other, consts),
    };
    let shared = field(press, "shared_cooldown", items).and_then(|some| {
        let Expr::Call(some) = some else { return None };
        let Expr::Reference(shared) = some.args.first()? else { return None };
        let Expr::Path(shared) = &*shared.expr else { return None };
        items.get(&shared.path.get_ident()?.to_string())
    });
    let of_shared = |name: &str| field(shared?, name, items);
    let cooldowns = [field(press, "cooldown", items).and_then(time), of_shared("time").and_then(time)];
    let charges = [field(press, "charges", items).and_then(number), of_shared("charges").and_then(number)];
    let plays = texts(field(press, "plays", items)?.to_token_stream());
    let skills = plays.iter().filter_map(|play| {
        let id = play.trim_matches('"').split(' ').next()?;
        Some((id, imported.get(&format!("skill {id}"))?))
    });
    skills.into_iter().find_map(|(id, skill)| {
        let cooldown = time_of(skill, "cooldownSeconds");
        let count = skill["charges"].as_i64().map(|charges| charges as i32);
        let by_hand =
            cooldown.is_some() && cooldowns.contains(&cooldown) || count.is_some() && charges.contains(&count);
        by_hand.then(|| {
            format!("writes by hand the cooldown of skill {id}: its play has it, a shared one reads `cooldown`")
        })
    })
}

fn of_item(item: &Item) -> Option<(String, &Expr)> {
    match item {
        Item::Const(of) => Some((of.ident.to_string(), &of.expr)),
        Item::Static(of) => Some((of.ident.to_string(), &of.expr)),
        _ => None,
    }
}

#[test]
fn every_gear_says_what_it_stands_for() {
    let mut wrong = Vec::new();
    for path in files_in(Path::new("src/resonators")) {
        let file = syn::parse_file(&fs::read_to_string(&path).unwrap()).unwrap();
        let (imported, items) = (imported(file.to_token_stream()), file.items);
        let named = |item: &Item| match item {
            Item::Const(of) => Some((of.ident.to_string(), of.expr.to_token_stream())),
            Item::Fn(of) => Some((of.sig.ident.to_string(), of.block.to_token_stream())),
            _ => None,
        };
        let consts = items.iter().filter_map(named).collect();
        let exprs = items.iter().filter_map(of_item).collect();
        for item in &items {
            if let Item::Static(of) = item
                && is_gear(&of.ty)
                && let Some(why) = wrong_with(&of.expr, &consts, &imported, false)
            {
                wrong.push(format!("{} {} {why}", path.file_name().unwrap().display(), of.ident));
            }
            if let Item::Static(of) = item
                && let Type::Path(kind) = &*of.ty
                && kind.path.is_ident("Action")
                && let Some(why) = wrong_with_press(&of.expr, &exprs, &consts, &imported)
            {
                wrong.push(format!("{} {} {why}", path.file_name().unwrap().display(), of.ident));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn no_kit_writes_a_press_the_data_has_whole() {
    let files = files_in(&generated("presses"));
    assert!(!files.is_empty());
    let mut wrong = Vec::new();
    for path in files {
        let text = fs::read_to_string(&path).unwrap();
        let by_hand = text.lines().filter_map(|line| line.strip_prefix("// whole, and by hand in the kit: "));
        wrong.extend(by_hand.map(|name| format!("{} {name}", path.file_stem().unwrap().display())));
    }
    assert!(wrong.is_empty(), "leave these to `presses!`, or build them on `presses::<handle>`:\n{}", wrong.join("\n"));
}

// Without the `$` of a macro's names, so that they read as any, and without what it repeats.
#[test]
fn no_piece_drops_a_row_without_a_word() {
    let made = files_in(&generated("pieces"));
    assert!(!made.is_empty(), "no pieces to read");
    let dropped = |at: &PathBuf| {
        let code = fs::read_to_string(at).unwrap();
        // As `DROPPED` in `build/pieces.rs` has it.
        let lines = code.lines().filter(|line| line.starts_with("//") && line.contains("is dropped without a word"));
        lines.map(|line| format!("{}: {line}", at.display())).collect::<Vec<_>>()
    };
    let all: Vec<String> = made.iter().flat_map(dropped).collect();
    assert!(all.is_empty(), "\n{}", all.join("\n"));
}
fn plain(code: TokenStream) -> TokenStream {
    let is = |tree: &TokenTree, signs: &str| matches!(tree, TokenTree::Punct(p) if signs.contains(p.as_char()));
    let mut trees = code.into_iter().peekable();
    let mut out = Vec::new();
    while let Some(tree) = trees.next() {
        match tree {
            sign if is(&sign, "$") => {
                if matches!(trees.peek(), Some(TokenTree::Group(_))) {
                    trees.find(|tree| is(tree, "*+?"));
                }
            }
            TokenTree::Group(group) => out.push(Group::new(group.delimiter(), plain(group.stream())).into()),
            other => out.push(other),
        }
    }
    out.into_iter().collect()
}
// What some code declares by that word, inside macros too: its name, type and value.
fn declared(word: &str, code: TokenStream) -> Vec<(String, TokenStream, TokenStream)> {
    let is = |tree: &TokenTree, sign: char| matches!(tree, TokenTree::Punct(p) if p.as_char() == sign);
    let trees: Vec<TokenTree> = code.into_iter().collect();
    let within = trees.iter().filter_map(|tree| match tree {
        TokenTree::Group(group) => Some(group.stream()),
        _ => None,
    });
    let mut found: Vec<_> = within.flat_map(|code| declared(word, code)).collect();
    for (at, _) in trees.iter().enumerate().filter(|(_, tree)| tree.to_string() == word) {
        let of: Vec<TokenTree> = trees[at + 1..].iter().take_while(|tree| !is(tree, ';')).cloned().collect();
        if let Some(equals) = of.iter().position(|tree| is(tree, '='))
            && of.get(1).is_some_and(|tree| is(tree, ':'))
        {
            let part = |trees: &[TokenTree]| trees.iter().cloned().collect();
            found.push((of[0].to_string(), part(&of[2..equals]), part(&of[equals + 1..])));
        }
    }
    found
}
#[test]
fn every_piece_reads_its_times() {
    let (mut wrong, mut read) = (Vec::new(), 0);
    let source = Path::new("src");
    for path in ["weapons", "echoes"].iter().flat_map(|of| files_in(&source.join(of))) {
        let code = plain(fs::read_to_string(&path).unwrap().parse().unwrap());
        let imported = imported(code.clone());
        let consts = declared("const", code.clone()).into_iter().map(|(name, _, value)| (name, value)).collect();
        for (name, of, value) in declared("static", code) {
            if !syn::parse2(of).is_ok_and(|of| is_gear(&of)) {
                continue;
            }
            read += 1;
            let effect = syn::parse2(value).unwrap_or_else(|why| panic!("{name}: {why}"));
            if let Some(why) = wrong_with(&effect, &consts, &imported, true) {
                wrong.push(format!("{} {name} {why}", path.file_name().unwrap().display()));
            }
        }
    }
    assert!(read > 0 && wrong.is_empty(), "{read} read\n{}", wrong.join("\n"));
}
