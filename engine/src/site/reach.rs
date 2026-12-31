use std::collections::{BTreeSet, HashMap, HashSet};
use std::hash::{DefaultHasher, Hash, Hasher};

use proc_macro2::{Delimiter, Spacing, TokenStream, TokenTree};
use quote::ToTokens;
use serde_json::Value;
use syn::{Item, Type, UseTree, Visibility};

use crate::solve::search::{Member, Team};

include!(concat!(env!("OUT_DIR"), "/sources.rs"));
include!(concat!(env!("OUT_DIR"), "/listed.rs"));

// Read item by item, each counting only for who names it. The rest of `src/` counts for everybody, whole.
const BY_ITEM: [&str; 3] = ["src/resonators/", "src/weapons/", "src/echoes/"];
// What answers a page, but for what the precompute runs of it.
const PAGES: [&str; 3] = ["src/site/", "src/main.rs", "src/wasm.rs"];
const SOLVES: [&str; 3] = ["states", "kept", "reach"];
// Macros whose every entry declares what it starts with.
const DECLARING: [&str; 5] = ["loaded", "echoes", "readies_outro", "presses", "pieces"];

type Names = BTreeSet<String>;

// What some code names, numbers included, and what it calls with a number first: `sonata 8`.
#[derive(Default)]
struct Refs {
    names: Names,
    // Whom an echo set `requires` on the team, who are only compared with who is there (`EchoSet::fits`), so they are
    // not followed. Anything else that reads `requires` in a solve has to be followed here.
    required: Names,
    // Each two in a row in a path or a `use`: anything of another file is named so, by its module, unless that is in
    // `globs`.
    paths: Names,
    globs: Names,
    // What such a path can't be told by: what `as` renames, a macro's `$name::`, and what stands before a `::$name`.
    unclear: Names,
}
#[derive(Clone, Copy, Default)]
struct Within<'a> {
    requires: bool,
    uses: bool,
    path: &'a str,
}
impl Refs {
    fn of(code: TokenStream) -> Refs {
        let mut refs = Refs::default();
        refs.read(code, Within::default());
        refs
    }
    fn read(&mut self, code: TokenStream, within: Within) {
        let Within { requires, mut uses, .. } = within;
        let (mut last, mut path) = (String::new(), within.path.to_string());
        // Whether a macro fills in the next word, and the last one.
        let mut filled = [false; 2];
        for tree in code {
            let word = match tree {
                TokenTree::Ident(name) => {
                    filled = [false, filled[0]];
                    name.to_string().trim_start_matches("r#").to_string()
                }
                TokenTree::Literal(n) => n.to_string().replace('_', ""),
                TokenTree::Punct(sign) => {
                    match sign.as_char() {
                        ':' if sign.spacing() == Spacing::Joint => {
                            self.unclear.extend((filled[1] && last != "crate").then(|| format!("${last}")));
                            path = last.clone();
                        }
                        ':' => {}
                        '*' if uses => _ = self.globs.insert(path.clone()),
                        end => {
                            filled = [end == '$', false];
                            self.unclear.extend(filled[0].then(|| path.clone()));
                            uses &= end != ';';
                            path = if uses { within.path.into() } else { String::new() };
                        }
                    }
                    String::new()
                }
                TokenTree::Group(group) => {
                    let asks = last == "requires" && group.delimiter() == Delimiter::Parenthesis;
                    if let Some(TokenTree::Literal(first)) = group.stream().into_iter().next() {
                        self.names.insert(format!("{last} {first}"));
                    }
                    self.read(group.stream(), Within { requires: requires || asks, uses, path: &path });
                    String::new()
                }
            };
            uses |= word == "use";
            if uses && word == "as" {
                self.unclear.insert(last);
            }
            if !word.is_empty() {
                if !path.is_empty() {
                    self.paths.insert(format!("{path}::{word}"));
                }
                if requires { &mut self.required } else { &mut self.names }.insert(word.clone());
                path.clear();
            }
            last = word;
        }
    }
    fn goes_by(&self, module: &str) -> bool {
        self.paths.iter().any(|path| path.split("::").any(|part| part == module))
    }
}

// Something declared at the top of a file, or an entry of `data/`.
struct Declared {
    // None: of `data/`, which every file sees.
    file: Option<usize>,
    refs: Refs,
    is_macro: bool,
    is_resonator: bool,
    text: String,
}
struct File {
    path: &'static str,
    refs: Refs,
    // What its `use` lines make of other names, and the lines themselves, which count for all of its items.
    renames: Refs,
    uses: String,
}
impl File {
    // The name its module goes by, and the folder it is the `mod.rs` of.
    fn module(&self) -> (&'static str, Option<&'static str>) {
        let (folder, name) = self.path.rsplit_once('/').unwrap_or(("", self.path));
        match name.trim_end_matches(".rs") {
            "mod" => (folder.rsplit('/').next().unwrap(), Some(folder)),
            module => (module, None),
        }
    }
    // Whether `name` can be what the other file has by it.
    fn sees(&self, name: &str, other: &File, is_macro: bool) -> bool {
        let (module, folder) = other.module();
        let above = folder.is_some_and(|folder| self.path.starts_with(folder));
        let Refs { paths, globs, .. } = &self.refs;
        let by = |module: &str| paths.contains(&format!("{module}::{name}")) || globs.contains(module);
        self.path == other.path || by(module) || above && (is_macro || by("super"))
    }
}

// What each loadout's solves come from, told from the sources the program was built with (`SOURCES`). It panics at
// what it can't tell, as a guess would keep a solve that is stale.
#[derive(Default)]
pub struct Reach {
    files: Vec<File>,
    all: Vec<Declared>,
    by_name: HashMap<String, Vec<usize>>,
    // What nothing has to name to be reached, and a hash of what counts for everybody.
    everybody: Vec<(usize, usize)>,
    shared: u64,
}

fn hash(of: impl Hash) -> u64 {
    let mut hasher = DefaultHasher::new();
    of.hash(&mut hasher);
    hasher.finish()
}
fn source(path: &str) -> &'static str {
    SOURCES.iter().find(|(name, _)| *name == path).unwrap_or_else(|| panic!("no {path}")).1
}
fn read(data: &str) -> Value {
    serde_json::from_str(data).unwrap()
}
fn renames(of: &UseTree) -> bool {
    match of {
        UseTree::Path(path) => renames(&path.tree),
        UseTree::Group(group) => group.items.iter().any(renames),
        UseTree::Name(_) => false,
        UseTree::Rename(_) | UseTree::Glob(_) => true,
    }
}
fn entries(code: TokenStream) -> Vec<Vec<TokenTree>> {
    let trees: Vec<TokenTree> = code.into_iter().collect();
    let ends = |tree: &TokenTree| matches!(tree, TokenTree::Punct(p) if p.as_char() == ';');
    trees.split(ends).filter(|entry| !entry.is_empty()).map(<[_]>::to_vec).collect()
}
// All before its `=`, or its first name where it has none.
fn declared_by(entry: &[TokenTree]) -> Names {
    let equals = entry.iter().position(|tree| matches!(tree, TokenTree::Punct(p) if p.as_char() == '='));
    Refs::of(entry[..equals.unwrap_or(1)].iter().cloned().collect()).names
}

impl Reach {
    pub fn new() -> Reach {
        let mut reach = Reach::default();
        // Counts for every team: the compiler, the features, a file of `data/` not read by entry, what is outside
        // `src/` as text (its comments too), and a file of `src/` not read by item as its tokens.
        let mut whole: Vec<(&str, String)> =
            vec![("toolchain", env!("TOOLCHAIN").into()), ("features", env!("FEATURES").into())];
        for &(path, text) in SOURCES {
            if let Some(file) = path.strip_prefix("../data/") {
                if !reach.declare_data(file, text) {
                    whole.push((path, text.into()));
                }
                continue;
            }
            if !path.starts_with("src/") {
                whole.push((path, text.replace("\r\n", "\n")));
                continue;
            }
            let of: syn::File = syn::parse_str(text).unwrap_or_else(|why| panic!("{path}: {why}"));
            let (at, refs) = (reach.files.len(), Refs::of(of.to_token_stream()));
            if BY_ITEM.iter().any(|folder| path.starts_with(folder)) {
                let includes = ["include", "include_str", "include_bytes"].iter().any(|m| refs.names.contains(*m));
                assert!(!includes, "{path}: what it includes can't be told");
                reach.files.push(File { path, refs, renames: Refs::default(), uses: String::new() });
                of.items.into_iter().for_each(|item| reach.item(at, item));
            } else {
                whole.push((path, of.to_token_stream().to_string()));
                reach.files.push(File { path, refs, renames: Refs::default(), uses: String::new() });
            }
        }
        for file in reach.files.iter().filter(|f| BY_ITEM.iter().any(|folder| f.path.starts_with(folder))) {
            let is_module = |name: &String| name == "self" || reach.files.iter().any(|f| f.module().0 == name);
            let unclear = file.refs.unclear.iter().find(|name| name.starts_with('$') || is_module(name));
            assert!(unclear.is_none(), "{}: what goes by {unclear:?} can't be told", file.path);
        }
        let run = reach.run_of_pages();
        whole.retain(|(path, _)| !PAGES.iter().any(|page| path.starts_with(page)) || run.contains(path));
        let is_whole = |file: &File| whole.iter().any(|(path, _)| *path == file.path);
        let files = reach.files.iter().enumerate().filter(|(_, file)| is_whole(file));
        let named: Vec<_> = files.flat_map(|(at, file)| reach.named(&file.refs, at)).collect();
        reach.everybody.extend(named);
        reach.shared = hash(whole);
        reach
    }
    // The files of `src/site/` a solve goes through: `SOLVES`, and any they name.
    fn run_of_pages(&self) -> HashSet<&'static str> {
        let (pages, others): (Vec<&File>, Vec<&File>) =
            self.files.iter().partition(|f| PAGES.iter().any(|page| f.path.starts_with(page)));
        for other in others.iter().filter(|f| f.path != "src/lib.rs") {
            assert!(!other.refs.goes_by("site"), "{}: nothing a solve goes through is to name `site`", other.path);
        }
        let mut run: Vec<&File> = pages.iter().copied().filter(|f| SOLVES.contains(&f.module().0)).collect();
        let mut next = 0;
        while let Some(&file) = run.get(next) {
            assert!(!file.refs.goes_by("site"), "{}: a solve goes through it, so it is not to name `site`", file.path);
            for above in file.refs.paths.iter().filter_map(|path| path.strip_prefix("super::")) {
                let known = pages.iter().any(|f| f.module().0 == above);
                assert!(known, "{}: what `super::{above}` goes through can't be told", file.path);
            }
            let named = pages.iter().filter(|f| file.refs.goes_by(f.module().0));
            let new: Vec<&File> = named.filter(|f| run.iter().all(|r| r.path != f.path)).copied().collect();
            run.extend(new);
            next += 1;
        }
        run.iter().map(|f| f.path).collect()
    }

    // What has no name to be reached by (an `impl`, a macro not in `DECLARING`) counts for every team.
    fn declare(&mut self, names: Names, declared: Declared) {
        let at = self.all.len();
        if names.is_empty() {
            self.everybody.extend(declared.file.map(|file| (at, file)));
        }
        names.into_iter().for_each(|name| self.by_name.entry(name).or_default().push(at));
        self.all.push(declared);
    }
    // Whether it knows how the file is read: a resonator's by the name of its table, an entry by its id or its tables'
    // names, a token of the Matrix by its table's. A sonata is named as `sonata 8`, and brings the name and cost of each
    // echo that carries it.
    fn declare_data(&mut self, path: &str, text: &str) -> bool {
        let data = |text| Declared { file: None, refs: Refs::default(), is_macro: false, is_resonator: false, text };
        let (folder, name) = path.rsplit_once('/').unwrap_or(("", path));
        let id = name.trim_end_matches(".json");
        match (folder, id) {
            ("actions", _) => self.declare([format!("M{id}"), format!("K{id}"), id.into()].into(), data(text.into())),
            ("names", _) => self.declare([format!("M{id}"), id.into()].into(), data(text.into())),
            ("inputs" | "tags" | "nodes", _) if id != "shared" => self.declare([id.into()].into(), data(text.into())),
            ("buffs", _) => self.declare([format!("B{id}")].into(), data(text.into())),
            ("bullets", _) => self.declare([format!("F{id}")].into(), data(text.into())),
            ("passives", _) => self.declare([format!("P{id}")].into(), data(text.into())),
            ("gear", "echoes" | "sonatas" | "weapons") | ("", "resonators") => {
                let (entries, echoes) = (read(text), read(source("../data/gear/echoes.json")));
                for (entry, value) in entries.as_object().unwrap() {
                    let carried = value["echoes"].as_array().into_iter().flatten().map(|id| &echoes[id.to_string()]);
                    let carriers: Vec<_> = carried.map(|echo| format!("{} {}", echo["name"], echo["cost"])).collect();
                    let name = if id == "sonatas" { format!("sonata {entry}") } else { entry.clone() };
                    let tables = ["B", "P"].map(|of| format!("{of}{entry}")).into_iter().filter(|_| folder == "gear");
                    self.declare(
                        tables.chain([name]).collect(),
                        data(format!("{path} {entry} {value} {}", carriers.join(" "))),
                    );
                }
            }
            ("gear", "tokens") => {
                for (token, value) in read(text).as_object().unwrap() {
                    self.declare([format!("T{token}")].into(), data(format!("{path} {token} {value}")));
                }
            }
            // Which cycle offers which token: no solve goes by it.
            ("gear", "matrix") => self.declare([path.into()].into(), data(text.into())),
            _ => return false,
        }
        true
    }
    fn item(&mut self, file: usize, item: Item) {
        let path = self.files[file].path;
        let code = item.to_token_stream();
        let is_resonator =
            matches!(&item, Item::Static(s) if matches!(&*s.ty, Type::Path(t) if t.path.is_ident("Resonator")));
        // Its kit names none of what `resonator!` lists.
        let listed = LISTED.iter().filter(|(kit, ..)| is_resonator && *kit == path).flat_map(|(.., names)| *names);
        let declared = |code: TokenStream| {
            let mut refs = Refs::of(code.clone());
            refs.names.extend(listed.clone().map(|name| name.to_string()));
            let is_macro = matches!(&item, Item::Macro(m) if m.ident.is_some());
            Declared { file: Some(file), text: format!("{path} {code}"), refs, is_macro, is_resonator }
        };
        let name = match &item {
            Item::Use(of) => {
                let (renamed, refs) = (renames(&of.tree), Refs::of(code.clone()));
                self.files[file].uses += &code.to_string();
                if matches!(of.vis, Visibility::Inherited) {
                    self.files[file].renames.names.extend(refs.names.into_iter().filter(|_| renamed));
                    return;
                }
                assert!(!renamed, "{path}: what `{code}` names can't be told");
                return self.declare(refs.names, declared(code));
            }
            Item::Mod(of) if of.content.is_none() => {
                assert!(of.attrs.is_empty(), "{path}: where `{code}` is can't be told");
                return;
            }
            Item::Macro(of) if of.ident.is_none() => {
                let named = of.mac.path.get_ident().is_some_and(|name| DECLARING.iter().any(|m| name == m));
                if !named {
                    return self.declare(Names::new(), declared(code));
                }
                let mac = of.mac.path.to_token_stream();
                for entry in entries(of.mac.tokens.clone()) {
                    let names = declared_by(&entry);
                    self.declare(names, declared(mac.clone().into_iter().chain(entry).collect()));
                }
                return;
            }
            Item::Macro(of) => of.ident.as_ref(),
            Item::Const(of) => Some(&of.ident),
            Item::Static(of) => Some(&of.ident),
            Item::Fn(of) => Some(&of.sig.ident),
            Item::Type(of) => Some(&of.ident),
            Item::Struct(of) => Some(&of.ident),
            Item::Enum(of) => Some(&of.ident),
            Item::Mod(of) => Some(&of.ident),
            _ => None,
        };
        self.declare(name.map(|name| name.to_string()).into_iter().collect(), declared(code));
    }

    // What these names can stand for in a file, with the file.
    fn named(&self, refs: &Refs, file: usize) -> Vec<(usize, usize)> {
        let from = &self.files[file];
        let every = |names: &Names, required: bool| {
            let of = |name: &String| {
                let seen = |at: &usize| {
                    let on = &self.all[*at];
                    let sees = |other: usize| from.sees(name, &self.files[other], on.is_macro);
                    on.file.is_none_or(sees) && !(required && on.is_resonator)
                };
                self.by_name.get(name).into_iter().flatten().copied().filter(seen).collect::<Vec<_>>()
            };
            names.iter().flat_map(of).map(|at| (at, file)).collect::<Vec<_>>()
        };
        [every(&refs.names, false), every(&refs.required, true)].concat()
    }
    // All that is reached from there. A macro's names are looked up where it is used too.
    fn reached(&self, from: Vec<(usize, usize)>) -> BTreeSet<usize> {
        let mut known: HashSet<(usize, usize)> = HashSet::new();
        let mut next = from;
        while let Some((at, by)) = next.pop() {
            let on = &self.all[at];
            let Some(own) = on.file else {
                known.insert((at, 0));
                continue;
            };
            let places = if on.is_macro { vec![own, by] } else { vec![own] };
            for file in places {
                if known.insert((at, file)) {
                    next.extend(self.named(&on.refs, file));
                    next.extend(self.named(&self.files[file].renames, file));
                }
            }
        }
        known.into_iter().map(|(at, _)| at).collect()
    }
    // A loadout is all that has its id, which no other loadout has.
    fn loadout(&self, id: u32) -> BTreeSet<usize> {
        let id = id.to_string();
        let has_id = |&at: &usize| self.all[at].refs.names.contains(&id);
        let own: Vec<_> = (0..self.all.len()).filter(has_id).filter_map(|at| Some((at, self.all[at].file?))).collect();
        assert!(!own.is_empty(), "loadout {id} is not written with its id");
        self.reached([own, self.everybody.clone()].concat())
    }
    pub fn texts(&self, loadout: u32) -> Vec<(&str, &str)> {
        let text = |at: usize| {
            let on = &self.all[at];
            (on.text.as_str(), on.file.map_or("", |file| self.files[file].uses.as_str()))
        };
        self.loadout(loadout).into_iter().map(text).collect()
    }
    // A name for each team's solves: the same for the same team, sources and compiler. Its members in order, their ids
    // (so no two teams share one), who is the main DPS and whether it is shown count; its place in the list does not.
    pub fn keys<'a>(&self, teams: impl Iterator<Item = (&'a Team, bool)>) -> Vec<String> {
        let mut known: HashMap<u32, u64> = HashMap::new();
        let mut of = |m: &Member| *known.entry(m.of.id).or_insert_with(|| hash(self.texts(m.of.id)));
        let mut key = |(team, shown): (&Team, bool)| {
            let members: Vec<_> = team.iter().map(|m| (m.of.id, of(m), m.main_dps)).collect();
            format!("{:016x}", hash((self.shared, members, shown)))
        };
        teams.map(&mut key).collect()
    }
}
