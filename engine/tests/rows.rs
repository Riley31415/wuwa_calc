use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use proc_macro2::{Delimiter, TokenStream, TokenTree};
use quote::ToTokens;
use serde_json::{Map, Value};
use syn::{Expr, Item, Member, Type};

fn files_in(path: &Path) -> Vec<PathBuf> {
    let entries = fs::read_dir(path).unwrap().map(|file| file.unwrap().path());
    entries.flat_map(|at| if at.is_dir() { files_in(&at) } else { vec![at] }).collect()
}
// The rows of whoever the code reads the data of (`M1105`, `B1105`), and the stats each pays.
fn imported(code: TokenStream) -> HashMap<String, Value> {
    let buffs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../extract/data/buffs");
    let rows = |tree: TokenTree| match tree {
        TokenTree::Group(group) => imported(group.stream()),
        other => fs::read_to_string(buffs.join(format!("{}.json", other.to_string().trim_start_matches(['M', 'B']))))
            .map(|file| {
                let rows = serde_json::from_str::<Map<String, Value>>(&file).unwrap();
                rows.into_iter().map(|(id, row)| (id, row["stats"].clone())).collect()
            })
            .unwrap_or_default(),
    };
    code.into_iter().flat_map(rows).collect()
}

fn is_gear(of: &Type) -> bool {
    match of {
        Type::Path(path) => path.path.is_ident("Effect"),
        Type::Array(list) => is_gear(&list.elem),
        Type::Tuple(parts) => parts.elems.iter().any(is_gear),
        _ => false,
    }
}
// A row of a kind of its own, as `extract/data/` names it.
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
    names_no_kind: bool,
    heard: HashSet<String>,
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
fn does_nothing(effect: &Expr) -> bool {
    let Expr::Struct(effect) = effect else { return false };
    let is_named = |field: &Member| matches!(field, Member::Named(name) if name == "name");
    let rest = effect.rest.as_ref().map(|rest| rest.to_token_stream().to_string());
    effect.fields.iter().all(|field| is_named(&field.member)) && rest.as_deref() == Some("PIECE")
}

fn wrong_with(
    effect: &Expr,
    consts: &HashMap<String, TokenStream>,
    imported: &HashMap<String, Value>,
) -> Option<String> {
    if does_nothing(effect) {
        return None;
    }
    let mut says = Says::default();
    says.hear(effect.to_token_stream(), consts);
    let Some(rows) = says.rows else {
        return Some("names no `rows`".into());
    };
    if says.names_no_kind {
        return Some("names a row without its kind: `buff(..)`, `passive(..)`, `tag(..)`".into());
    }
    // A stat the import has is read from it: from the row, or from another that pays the very same.
    let paid = |row: &String| imported.get(row).filter(|stats| stats.as_array().is_some_and(|stats| !stats.is_empty()));
    let is_read = |stats: &Value| says.read.iter().any(|read| imported.get(read) == Some(stats));
    let row = rows.iter().find(|row| paid(row).is_some_and(|stats| !is_read(stats)))?;
    Some(format!("writes {row} by hand, whose stat `extract/data/` has: read it with `buff`, `buffs!` or `line`"))
}

#[test]
fn every_gear_says_what_it_stands_for() {
    let mut wrong = Vec::new();
    for path in files_in(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src/resonators")) {
        let file = syn::parse_file(&fs::read_to_string(&path).unwrap()).unwrap();
        let (imported, items) = (imported(file.to_token_stream()), file.items);
        let named = |item: &Item| match item {
            Item::Const(of) => Some((of.ident.to_string(), of.expr.to_token_stream())),
            Item::Fn(of) => Some((of.sig.ident.to_string(), of.block.to_token_stream())),
            _ => None,
        };
        let consts = items.iter().filter_map(named).collect();
        for item in &items {
            if let Item::Static(of) = item
                && is_gear(&of.ty)
                && let Some(why) = wrong_with(&of.expr, &consts, &imported)
            {
                wrong.push(format!("{} {} {why}", path.file_name().unwrap().display(), of.ident));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
