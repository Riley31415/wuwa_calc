use std::collections::HashMap;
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
// The rows of whoever the code reads the data of (`M1105`, `B1105`), and whether each pays a stat: one that pays none
// may be named alone.
fn imported(code: TokenStream) -> HashMap<String, bool> {
    let buffs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../import/buffs");
    let pays = |row: &Value| row["stats"].as_array().is_some_and(|stats| !stats.is_empty());
    let rows = |tree: TokenTree| match tree {
        TokenTree::Group(group) => imported(group.stream()),
        other => fs::read_to_string(buffs.join(format!("{}.json", other.to_string().trim_start_matches(['M', 'B']))))
            .map(|file| {
                let rows = serde_json::from_str::<Map<String, Value>>(&file).unwrap();
                rows.into_iter().map(|(id, row)| (id, pays(&row))).collect()
            })
            .unwrap_or_default(),
    };
    code.into_iter().flat_map(rows).collect()
}

fn is_gear(of: &Type) -> bool {
    match of {
        Type::Path(path) => path.path.is_ident("Gear"),
        Type::Array(list) => is_gear(&list.elem),
        Type::Tuple(parts) => parts.elems.iter().any(is_gear),
        _ => false,
    }
}
fn texts(code: TokenStream) -> Vec<String> {
    let of = |tree: TokenTree| match tree {
        TokenTree::Group(group) => texts(group.stream()),
        other => other
            .to_string()
            .strip_prefix('"')
            .and_then(|s| s.strip_suffix('"'))
            .map(String::from)
            .into_iter()
            .collect(),
    };
    code.into_iter().flat_map(of).collect()
}
fn is_id(row: &str) -> bool {
    let number = ["bullet ", "skill ", "passive "].iter().find_map(|kind| row.strip_prefix(kind)).unwrap_or(row);
    let is_number = !number.is_empty() && number.bytes().all(|c| c.is_ascii_digit());
    is_number || matches!(row.as_bytes(), [b'S', b'1'..=b'6'])
}

// What a gear says it is, its own file's consts read as part of it.
#[derive(Default)]
struct Says {
    rows: Option<Vec<String>>,
    read: Vec<String>,
    is_marker: bool,
}
impl Says {
    fn hear(&mut self, code: TokenStream, consts: &HashMap<String, TokenStream>) {
        let trees: Vec<TokenTree> = code.into_iter().collect();
        for (at, tree) in trees.iter().enumerate() {
            let asked = || match trees.get(at + 1) {
                Some(TokenTree::Group(asked)) if asked.delimiter() == Delimiter::Parenthesis => texts(asked.stream()),
                _ => Vec::new(),
            };
            match tree {
                TokenTree::Group(group) => self.hear(group.stream(), consts),
                TokenTree::Ident(name) => match name.to_string().as_str() {
                    "rows" if matches!(trees.get(at + 1), Some(TokenTree::Group(_))) => {
                        self.rows.get_or_insert_default().extend(asked());
                    }
                    "buff" => {
                        self.rows.get_or_insert_default();
                        self.read.extend(asked());
                    }
                    "line" => self.read.extend(asked()),
                    "buffs" => {
                        self.rows.get_or_insert_default();
                    }
                    "MARKER" => self.is_marker = true,
                    other => {
                        if let Some(code) = consts.get(other) {
                            self.hear(code.clone(), consts);
                        }
                    }
                },
                _ => (),
            }
        }
    }
}
fn does_nothing(gear: &Expr) -> bool {
    let Expr::Struct(gear) = gear else { return false };
    let is_named = |field: &Member| matches!(field, Member::Named(name) if name == "name");
    let rest = gear.rest.as_ref().map(|rest| rest.to_token_stream().to_string());
    gear.fields.iter().all(|field| is_named(&field.member)) && rest.as_deref() == Some("PIECE")
}

fn wrong_with(gear: &Expr, consts: &HashMap<String, TokenStream>, imported: &HashMap<String, bool>) -> Option<String> {
    if does_nothing(gear) {
        return None;
    }
    let mut says = Says::default();
    says.hear(gear.to_token_stream(), consts);
    let Some(rows) = says.rows else {
        return (!says.is_marker).then(|| "names no `rows` and isn't a `MARKER`".into());
    };
    if says.is_marker {
        return Some("is a `MARKER` and names `rows`".into());
    }
    if let Some(row) = rows.iter().find(|row| !is_id(row)) {
        return Some(format!("{row:?} is no row"));
    }
    let pays = |row: &&String| imported.get(*row) == Some(&true);
    let row = rows.iter().find(|row| pays(row) && !says.read.contains(row))?;
    Some(format!("writes {row} by hand, whose stat `import/` has: read it with `buff`, `buffs!` or `line`"))
}

#[test]
fn every_gear_says_what_it_stands_for() {
    let mut wrong = Vec::new();
    for path in files_in(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src/resonators")) {
        let file = syn::parse_file(&fs::read_to_string(&path).unwrap()).unwrap();
        let (imported, items) = (imported(file.to_token_stream()), file.items);
        let gear_const = |item: &Item| match item {
            Item::Const(of) if is_gear(&of.ty) => Some((of.ident.to_string(), of.expr.to_token_stream())),
            _ => None,
        };
        let consts = items.iter().filter_map(gear_const).collect();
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
