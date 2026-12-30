use std::collections::HashMap;

use proc_macro2::{Delimiter, TokenStream, TokenTree};

// Something a kit declares at its top level.
pub struct Item {
    pub is_static: bool,
    pub name: String,
    pub kind: String,
    value: Vec<TokenTree>,
}
// What `presses!` says a thing the data asks for is in the kit.
#[derive(Clone, PartialEq)]
pub enum Join {
    Never,
    Always,
    Effect(String),
    // So much of a bar or more, or no more than so much.
    Least(String, f64),
    Most(String, f64),
}
#[derive(Default)]
pub struct Kit {
    pub items: Vec<Item>,
    pub joins: HashMap<String, Join>,
    // What each press of the data is built on, in place of `ACTION`.
    pub base: Option<String>,
    // Whose data its presses are made from: a Rover's kit may play the other body's.
    pub made_of: Option<String>,
}

fn is(tree: &TokenTree, sign: char) -> bool {
    matches!(tree, TokenTree::Punct(p) if p.as_char() == sign)
}
fn text(of: &[TokenTree]) -> String {
    of.iter().map(|tree| tree.to_string()).collect::<String>().replace([' ', '\n'], "")
}
fn group(tree: Option<&TokenTree>, delimiter: Delimiter) -> Option<Vec<TokenTree>> {
    match tree {
        Some(TokenTree::Group(of)) if of.delimiter() == delimiter => Some(of.stream().into_iter().collect()),
        _ => None,
    }
}
fn numbers(of: &str) -> Vec<i64> {
    let digits = |c: char| !c.is_ascii_digit() && c != '-';
    of.replace('_', "").split(digits).filter_map(|n| n.parse().ok()).collect()
}

impl Item {
    // A field's value where the struct writes it, and the item of the file it is built on.
    fn field(&self, name: &str) -> Option<Vec<TokenTree>> {
        let fields = group(self.value.last(), Delimiter::Brace)?;
        let own = fields.split(|tree| is(tree, ','));
        let of = own.into_iter().find(|field| field.len() > 1 && field[0].to_string() == name && is(&field[1], ':'))?;
        Some(of[2..].to_vec())
    }
    fn base(&self) -> Option<String> {
        let fields = group(self.value.last(), Delimiter::Brace)?;
        let rest = fields.rsplit(|tree| is(tree, ',')).find(|field| !field.is_empty())?;
        text(rest).strip_prefix("..").map(String::from)
    }
}

impl Kit {
    pub fn read(code: &str) -> Kit {
        let trees: Vec<TokenTree> = code.parse::<TokenStream>().unwrap_or_default().into_iter().collect();
        let mut kit = Kit::default();
        for (at, tree) in trees.iter().enumerate() {
            match tree.to_string().as_str() {
                word @ ("static" | "const") => {
                    let of: Vec<TokenTree> =
                        trees[at + 1..].iter().take_while(|tree| !is(tree, ';')).cloned().collect();
                    let Some(equals) = of.iter().position(|tree| is(tree, '=')) else { continue };
                    if equals > 2 && is(&of[1], ':') {
                        kit.items.push(Item {
                            is_static: word == "static",
                            name: of[0].to_string(),
                            kind: text(&of[2..equals]),
                            value: of[equals + 1..].to_vec(),
                        });
                    }
                }
                "presses" if trees.get(at + 1).is_some_and(|tree| is(tree, '!')) => {
                    let said = group(trees.get(at + 2), Delimiter::Parenthesis).unwrap_or_default();
                    kit.made_of = said.first().map(|id| id.to_string());
                    said.split(|tree| is(tree, ','))
                        .skip(1)
                        .filter(|join| !join.is_empty())
                        .for_each(|join| kit.join(join));
                }
                _ => (),
            }
        }
        kit
    }
    fn join(&mut self, said: &[TokenTree]) {
        if let Some(base) = text(said).strip_prefix("..") {
            self.base = Some(base.into());
            return;
        }
        let colon =
            said.iter().position(|tree| is(tree, ':')).expect("presses!: `what the data asks: what it is here`");
        let (of, to) = (text(&said[..colon]), text(&said[colon + 1..]));
        let join = match to.as_str() {
            "never" => Join::Never,
            "always" => Join::Always,
            need if need.starts_with("Need::") => {
                let (word, of) = need["Need::".len()..].trim_end_matches(')').split_once('(').unwrap();
                let (bar, amount) = of.split_once(',').unwrap();
                let amount = amount.parse().unwrap();
                if word == "Most" { Join::Most(bar.into(), amount) } else { Join::Least(bar.into(), amount) }
            }
            effect => Join::Effect(effect.into()),
        };
        self.joins.insert(of, join);
    }
    pub fn declared(&self, kind: &str) -> impl Iterator<Item = &String> {
        self.items.iter().filter(move |item| item.is_static && item.kind == kind).map(|item| &item.name)
    }
    pub fn has(&self, name: &str) -> bool {
        self.item(name).is_some()
    }
    fn item(&self, name: &str) -> Option<&Item> {
        self.items.iter().find(|item| item.name == name)
    }
    // Its own field, or that of what it is built on in its file.
    fn field(&self, of: &Item, name: &str) -> Option<Vec<TokenTree>> {
        of.field(name).or_else(|| self.field(self.item(&of.base()?)?, name))
    }
    // The presses of the kit by the keys of what they play, but for forms on another button.
    pub fn plays(&self) -> Vec<(String, &str)> {
        let keys = |item: &Item| self.field(item, "plays").map(|plays| played(&plays)).unwrap_or_default();
        let presses = self.items.iter().filter(|item| item.is_static && item.kind == "Action");
        presses.flat_map(|item| keys(item).into_iter().map(|key| (key, item.name.as_str()))).collect()
    }
    // Whether a press is a form of one of these others.
    pub fn is_form(&self, name: &str, of: &[String]) -> bool {
        let Some(item) = self.item(name) else { return false };
        let base = item.base().unwrap_or_default();
        let said = item.field("form_of").map(|form| text(&form));
        let from = said.as_deref().and_then(|form| form.strip_prefix("Some(&")).or(base.strip_prefix("on_input(&"));
        let Some(from) = from else { return false };
        let from = from.split([',', ')']).next().unwrap();
        from != name && (of.iter().any(|other| other == from) || self.is_form(from, of))
    }
    // The presses built on what the data makes, by its handle there.
    pub fn built_on(&self) -> impl Iterator<Item = (String, &str)> {
        let presses = self.items.iter().filter(|item| item.is_static && item.kind == "Action");
        presses.flat_map(|item| {
            let whole = text(&item.value);
            let named = |rest: &str| rest.split(|c: char| !c.is_alphanumeric() && c != '_').next().unwrap().to_string();
            whole.split("presses::").skip(1).map(|rest| (named(rest), item.name.as_str())).collect::<Vec<_>>()
        })
    }
    // The presses that are one of the data's with nothing added.
    pub fn taken_whole<'a>(&'a self, handle: &str) -> impl Iterator<Item = &'a str> + use<'a> {
        let whole = format!("presses::{handle}");
        let presses = self.items.iter().filter(|item| item.is_static && item.kind == "Action");
        presses.filter(move |item| text(&item.value) == whole).map(|item| item.name.as_str())
    }
    // The one effect that says it stands for one of these rows: `tag(..)`, `buff(..)`, `skill(..)`.
    pub fn stands_for(&self, rows: &[String]) -> Option<&str> {
        let effects = self.items.iter().filter(|item| item.is_static && item.kind == "Effect");
        let mut named = effects.filter(|item| self.rows(item).iter().any(|row| rows.contains(row)));
        named.next().filter(|_| named.next().is_none()).map(|item| item.name.as_str())
    }
    // As the effect writes it, or as the row it is built on has it.
    pub fn max_stacks(&self, effect: &str, of_row: &dyn Fn(&str) -> Option<i64>) -> i64 {
        let Some(item) = self.item(effect) else { return 1 };
        if let Some(own) = self.field(item, "max_stacks") {
            return text(&own).parse().unwrap_or(1);
        }
        let base = item.base().unwrap_or_default();
        if base.contains(".buff(") || base.contains("buffs!(") {
            return self.rows(item).iter().find_map(|row| of_row(row)).unwrap_or(1);
        }
        self.max_stacks(&base, of_row)
    }
    fn rows(&self, item: &Item) -> Vec<String> {
        let whole = text(&item.value);
        let base = item.base().unwrap_or_default();
        let read = if whole.contains("rows:rows(") {
            let of = whole.split_once("rows:rows(&[").unwrap().1.split(']').next().unwrap();
            let kinds = of.split(')').filter_map(|row| row.trim_start_matches(',').split_once('('));
            kinds.map(|(kind, id)| format!("{kind}({id})")).collect()
        } else if let Some((_, id)) = base.split_once(".buff(") {
            numbers(id.split(')').next().unwrap()).iter().map(|id| format!("buff({id})")).collect()
        } else if let Some((_, ids)) = base.split_once("buffs!(") {
            numbers(ids.split(')').next().unwrap()).iter().skip(1).map(|id| format!("buff({id})")).collect()
        } else {
            self.item(&base).map(|of| self.rows(of)).unwrap_or_default()
        };
        read
    }
    // The game's gauge, as the kit counts it.
    pub fn bar(&self, gauge: &str) -> String {
        let renames = self.base.as_ref().and_then(|base| self.field(self.item(base)?, "renames")).unwrap_or_default();
        let whole = text(&renames);
        let pairs = whole.split('(').filter_map(|pair| pair.split(')').next()?.split_once(','));
        let to = pairs.into_iter().find(|(from, _)| *from == gauge).map(|(_, to)| to.trim_start_matches("Kind::"));
        to.unwrap_or(gauge).into()
    }
}
// The keys of a list of plays, less those that stand apart from the press.
fn played(plays: &[TokenTree]) -> Vec<String> {
    let list = group(plays.last(), Delimiter::Bracket).unwrap_or(plays.to_vec());
    list.split(|tree| is(tree, ',')).filter(|play| !text(play).contains(".apart()")).flat_map(literals).collect()
}
fn literals(of: &[TokenTree]) -> Vec<String> {
    let of_tree = |tree: &TokenTree| match tree {
        TokenTree::Group(group) => literals(&group.stream().into_iter().collect::<Vec<_>>()),
        TokenTree::Literal(said) => vec![said.to_string().trim_matches('"').to_string()],
        _ => vec![],
    };
    of.iter().flat_map(of_tree).collect()
}
