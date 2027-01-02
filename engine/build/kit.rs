use std::collections::{BTreeSet, HashMap, HashSet};

use proc_macro2::{Delimiter, Group, TokenStream, TokenTree};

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
    // No state of the kit's: there only behind the skill whose own play gives it.
    Own,
    // So for who stands on the ground.
    Grounded,
    Effect(String),
    // None of it.
    Lacks(String),
    // The same press as this other skill, for the row of a button that gives it.
    Skill(i64),
    // So much of a bar or more, or no more than so much.
    Least(String, f64),
    Most(String, f64),
    // All of these at once.
    Every(Vec<Join>),
}
#[derive(Default)]
pub struct Kit {
    pub items: Vec<Item>,
    // All its code, without spaces.
    code: String,
    // Every string of the file.
    written: Vec<String>,
    // What it gives otherwise than on a press of its own or as the fight starts, in a `gives` or by `apply` and `hold` in a
    // hook: each with the items that do, and no name for a function.
    given: HashMap<String, BTreeSet<String>>,
    // What it takes so: in a `takes`, or by `remove` and `revoke` in a hook.
    taken: HashMap<String, BTreeSet<String>>,
    // What its changes and hooks play, by every word there.
    played_by_hand: HashSet<String>,
    pub joins: HashMap<String, Join>,
    // What each press of the data is built on, in place of `ACTION`.
    pub base: Option<String>,
    // Whose data its presses are made from: a Rover's kit may play the other body's.
    pub made_of: Option<String>,
    // Whose data its sequences and inherents are made from, and those it leaves to it: each name with the rows it stands for.
    pub pieces_of: Option<String>,
    pub pieces: Vec<(String, Vec<String>)>,
    // The rows of each piece of the data's, what the kit builds on among them.
    pub made: Vec<(String, Vec<String>)>,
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
        let mut kit = Kit { written: literals(&trees), ..Kit::default() };
        let mut joins: Vec<Vec<TokenTree>> = Vec::new();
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
                word @ ("presses" | "pieces") if trees.get(at + 1).is_some_and(|tree| is(tree, '!')) => {
                    let said = group(trees.get(at + 2), Delimiter::Parenthesis).unwrap_or_default();
                    let of = if word == "presses" { &mut kit.made_of } else { &mut kit.pieces_of };
                    *of = said.first().map(|id| id.to_string());
                    joins.extend(said.split(|tree| is(tree, ',')).skip(1).map(<[_]>::to_vec));
                }
                _ => (),
            }
        }
        kit.code = text(&trees);
        kit.given = kit.done_beside_presses(&GIVES, &trees);
        kit.taken = kit.done_beside_presses(&TAKES, &trees);
        played_in(&trees, &mut kit.played_by_hand);
        joins.iter().filter(|join| !join.is_empty()).for_each(|join| kit.join(join));
        kit
    }
    fn join(&mut self, said: &[TokenTree]) {
        if let Some(base) = text(said).strip_prefix("..") {
            self.base = Some(base.into());
            return;
        }
        let colon =
            said.iter().position(|tree| is(tree, ':')).expect("presses!: `what the data asks: what it is here`");
        let join = self.read_join(&said[colon + 1..]);
        self.joins.insert(text(&said[..colon]), join);
    }
    fn read_join(&self, said: &[TokenTree]) -> Join {
        if let Some(all) = group(said.first(), Delimiter::Bracket) {
            return Join::Every(all.split(|tree| is(tree, ',')).map(|one| self.read_join(one)).collect());
        }
        match text(said).as_str() {
            "never" => Join::Never,
            "always" => Join::Always,
            "own" => Join::Own,
            "grounded" => Join::Grounded,
            need if need.starts_with("Need::") => {
                let (word, of) = need["Need::".len()..].trim_end_matches(')').split_once('(').unwrap();
                let (bar, amount) = of.split_once(',').unwrap();
                let amount = self.amount(amount);
                if word == "Most" { Join::Most(bar.into(), amount) } else { Join::Least(bar.into(), amount) }
            }
            twin if twin.starts_with("skill(") => {
                Join::Skill(twin["skill(".len()..].trim_end_matches(')').parse().unwrap())
            }
            effect => effect.strip_prefix('!').map_or(Join::Effect(effect.into()), |of| Join::Lacks(of.into())),
        }
    }
    // A number as it is written, or a const of the kit's.
    fn amount(&self, said: &str) -> f64 {
        let of = self.item(said).map_or(said.into(), |item| text(&item.value));
        of.parse().unwrap_or_else(|_| panic!("presses!: {said} is no number, nor a const of this file that is one"))
    }
    // How much one of a bar of the game's is in the kit's, where both are full at once.
    pub fn share(&self, bar: &str, cap: f64) -> f64 {
        self.most_of(bar).map_or(1.0, |own| own / cap)
    }
    // What a Forte bar holds, where the kit says so itself.
    pub fn most_of(&self, bar: &str) -> Option<f64> {
        let resonator = self.items.iter().find(|item| item.is_static && item.kind == "Resonator")?;
        let caps = group(resonator.field("max_forte")?.last(), Delimiter::Parenthesis)?;
        let caps = group(caps.first(), Delimiter::Bracket)?;
        let nth = bar.trim_start_matches("Forte").parse::<usize>().unwrap() - 1;
        caps.split(|tree| is(tree, ',')).nth(nth).map(|own| self.amount(&text(own)))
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
    fn done_beside_presses(&self, deed: &Deed, trees: &[TokenTree]) -> HashMap<String, BTreeSet<String>> {
        let mut out = HashMap::<String, BTreeSet<String>>::new();
        let mut add = |by: &str, all: HashSet<String>| {
            all.into_iter().for_each(|of| _ = out.entry(of).or_default().insert(by.to_string()));
        };
        for item in self.items.iter().filter(|item| item.is_static && item.kind != "Action") {
            add(&item.name, self.done_by(deed, vec![item]));
        }
        // Its functions: what stands outside its items.
        let word = |at: usize| trees.get(at).map(ToString::to_string).unwrap_or_default();
        for at in (0..trees.len()).filter(|at| word(*at) == "fn") {
            let body = trees[at..].iter().position(|tree| group(Some(tree), Delimiter::Brace).is_some());
            let mut all = HashSet::new();
            body.into_iter().for_each(|end| done(deed, &trees[at..=at + end], &mut all));
            add("", all);
        }
        out
    }
    // What some items give or take, with the consts they name and the presses they queue.
    fn done_by<'a>(&'a self, deed: &Deed, mut asked: Vec<&'a Item>) -> HashSet<String> {
        let (mut out, mut next) = (HashSet::new(), 0);
        while let Some(item) = asked.get(next).copied() {
            let value = past_start(&item.value);
            done(deed, &value, &mut out);
            let (mut named, mut queued) = (HashSet::new(), HashSet::new());
            words(&value, &mut named);
            queues(&value, &mut queued);
            let is_led_to = |of: &&Item| if of.is_static { &queued } else { &named }.contains(&of.name);
            let new: Vec<&Item> = self
                .items
                .iter()
                .filter(is_led_to)
                .filter(|of| asked.iter().all(|known| known.name != of.name))
                .collect();
            asked.extend(new);
            next += 1;
        }
        out
    }
    // Whether a press of the kit's own gives it.
    pub fn is_given_on(&self, press: &str, effect: &str) -> bool {
        self.item(press).is_some_and(|item| self.done_by(&GIVES, vec![item]).contains(effect))
    }
    pub fn is_taken_on(&self, press: &str, effect: &str) -> bool {
        self.item(press).is_some_and(|item| self.done_by(&TAKES, vec![item]).contains(effect))
    }
    pub fn givers(&self, effect: &str) -> impl Iterator<Item = &String> {
        self.given.get(effect).into_iter().flatten()
    }
    pub fn takes(&self, effect: &str) -> bool {
        self.taken.contains_key(effect)
    }
    // Whether the kit has the team hold it, whoever holds its row.
    pub fn is_on_team(&self, effect: &str) -> bool {
        ["team(&", "team(),&"].iter().any(|of| {
            self.code
                .match_indices(&format!("{of}{effect}"))
                .any(|(at, of)| self.code[at + of.len()..].starts_with([')', ',']))
        })
    }
    // Whether it falls asleep as its row does.
    pub fn sleeps(&self, effect: &str) -> bool {
        let Some(item) = self.item(effect) else { return false };
        self.field(item, "sleeps").is_some() || {
            let base = item.base().unwrap_or_default();
            base.contains(".buff(") || self.sleeps(&base)
        }
    }
    // Whether it writes plays that are not a part of those of this press of the data's.
    pub fn plays_another(&self, name: &str, handle: &str) -> bool {
        let plays = self.item(name).and_then(|item| self.field(item, "plays"));
        plays.is_some_and(|plays| !text(&plays).contains(&format!("presses::{handle}.plays")))
    }
    // Whether a change or a hook of its own plays the press.
    pub fn plays_by_hand(&self, press: &str) -> bool {
        self.played_by_hand.contains(press)
    }
    pub fn writes(&self, name: &str, field: &str) -> bool {
        self.item(name).is_some_and(|item| self.field(item, field).is_some())
    }
    // Its own field, or that of what it is built on in its file.
    fn field(&self, of: &Item, name: &str) -> Option<Vec<TokenTree>> {
        of.field(name).or_else(|| self.field(self.item(&of.base()?)?, name))
    }
    // Whether it has an Outro by hand, but for one that only picks another press.
    pub fn has_outro(&self) -> bool {
        let is_one = |item: &&Item| self.field(item, "cast").is_some_and(|cast| text(&cast) == "Cast::Outro");
        let mut outros = self.items.iter().filter(|item| item.kind == "Action").filter(is_one);
        outros.any(|item| self.field(item, "resolve").is_none())
    }
    // The presses of the kit by the keys of what they play, but for forms on another button.
    pub fn plays(&self) -> Vec<(String, &str)> {
        self.played(false, false)
    }
    // Those of what stands apart from them: hits of another body.
    pub fn plays_apart(&self) -> Vec<(String, &str)> {
        self.played(true, false)
    }
    // Those a press has by a const of the kit's.
    pub fn plays_by_const(&self) -> Vec<(String, &str)> {
        self.played(false, true)
    }
    fn played(&self, apart: bool, by_const: bool) -> Vec<(String, &str)> {
        let is_play = |item: &&Item| item.kind == "Play" || item.kind.starts_with("[Play;");
        let consts: HashMap<&str, &[TokenTree]> =
            self.items.iter().filter(is_play).map(|item| (item.name.as_str(), &item.value[..])).collect();
        let written = |plays: Vec<TokenTree>| -> Vec<String> {
            let list = group(plays.last(), Delimiter::Bracket).unwrap_or(plays);
            let of = list.split(|tree| is(tree, ',')).filter(|play| text(play).contains(".apart()") == apart);
            let named = |play: &[TokenTree]| consts.get(play.first()?.to_string().as_str()).map(|of| literals(of));
            of.flat_map(|play| if by_const { named(play).unwrap_or_default() } else { literals(play) }).collect()
        };
        let keys = |item: &Item| self.field(item, "plays").map(&written).unwrap_or_default();
        let presses = self.items.iter().filter(|item| item.is_static && item.kind == "Action");
        presses.flat_map(|item| keys(item).into_iter().map(|key| (key, item.name.as_str()))).collect()
    }
    // Whether a row is written anywhere in it: `buff(..)`, `passive(..)`.
    pub fn names_row(&self, row: &str) -> bool {
        self.code.contains(row)
    }
    // Whether a play is written anywhere in it.
    pub fn names_play(&self, key: &str) -> bool {
        self.written.iter().any(|said| said == key)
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
        let Some(first) = named.next() else {
            let mut pieces = self.pieces.iter().filter(|(_, of)| of.iter().any(|row| rows.contains(row)));
            return pieces.next().filter(|_| pieces.next().is_none()).map(|(name, _)| name.as_str());
        };
        named.next().is_none().then_some(first.name.as_str())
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
    // The rows one it declares says it is of.
    pub fn rows_of(&self, name: &str) -> Vec<String> {
        self.item(name).map(|item| self.rows(item)).unwrap_or_default()
    }
    fn rows(&self, item: &Item) -> Vec<String> {
        let whole = text(&item.value);
        let base = item.base().unwrap_or_else(|| whole.clone());
        let read = if whole.contains("rows:rows(") {
            let of = whole.split_once("rows:rows(&[").unwrap().1.split(']').next().unwrap();
            let kinds = of.split(')').filter_map(|row| row.trim_start_matches(',').split_once('('));
            kinds.map(|(kind, id)| format!("{kind}({id})")).collect()
        } else if let Some((_, id)) = base.split_once(".buff(") {
            numbers(id.split(')').next().unwrap()).iter().map(|id| format!("buff({id})")).collect()
        } else if let Some((_, ids)) = base.split_once("buffs!(") {
            numbers(ids.split(')').next().unwrap()).iter().skip(1).map(|id| format!("buff({id})")).collect()
        } else if let Some(name) = base.strip_prefix("pieces::") {
            let made = self.made.iter().find(|(of, _)| of == name);
            made.map(|(_, rows)| rows.clone()).unwrap_or_default()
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
fn words(of: &[TokenTree], to: &mut HashSet<String>) {
    for tree in of {
        match tree {
            TokenTree::Group(group) => words(&group.stream().into_iter().collect::<Vec<_>>(), to),
            TokenTree::Ident(word) => _ = to.insert(word.to_string()),
            _ => (),
        }
    }
}
fn queues(of: &[TokenTree], to: &mut HashSet<String>) {
    for (at, tree) in of.iter().enumerate() {
        match tree {
            TokenTree::Ident(word) if word.to_string().starts_with("queue") => {
                words(&group(of.get(at + 1), Delimiter::Parenthesis).unwrap_or_default(), to)
            }
            TokenTree::Group(group) => queues(&group.stream().into_iter().collect::<Vec<_>>(), to),
            _ => (),
        }
    }
}
// What is queued, or played by a change.
fn played_in(of: &[TokenTree], to: &mut HashSet<String>) {
    queues(of, to);
    for (at, tree) in of.iter().enumerate() {
        match tree {
            TokenTree::Ident(word) if word == "plays" && of.get(at + 1).is_some_and(|tree| is(tree, ':')) => {
                let value: Vec<TokenTree> = of[at + 2..].iter().take_while(|tree| !is(tree, ',')).cloned().collect();
                words(&value, to);
            }
            TokenTree::Group(group) => played_in(&group.stream().into_iter().collect::<Vec<_>>(), to),
            _ => (),
        }
    }
}
// An item less what it does as the fight starts, where no press is made yet.
fn past_start(of: &[TokenTree]) -> Vec<TokenTree> {
    let mut out: Vec<TokenTree> = Vec::new();
    for field in of.split_inclusive(|tree| is(tree, ',')) {
        let is_start = ["at_start", "on_start"].iter().any(|start| field[0].to_string() == *start);
        if is_start && field.get(1).is_some_and(|tree| is(tree, ':')) {
            continue;
        }
        out.extend(field.iter().map(|tree| match tree {
            TokenTree::Group(group) => {
                let inner = past_start(&group.stream().into_iter().collect::<Vec<_>>());
                TokenTree::Group(Group::new(group.delimiter(), inner.into_iter().collect()))
            }
            tree => tree.clone(),
        }));
    }
    out
}
// The field of a change that does it, and the calls in a hook.
struct Deed(&'static str, &'static [&'static str]);
const GIVES: Deed = Deed("gives", &["apply", "apply_on", "hold", "hold_on"]);
const TAKES: Deed = Deed("takes", &["remove", "remove_on", "revoke", "revoke_on", "consume"]);
fn done(deed: &Deed, of: &[TokenTree], to: &mut HashSet<String>) {
    for (at, tree) in of.iter().enumerate() {
        let is_doing = match tree {
            TokenTree::Ident(word) if word == deed.0 => of.get(at + 1).is_some_and(|tree| is(tree, ':')),
            TokenTree::Ident(word) if deed.1.iter().any(|said| word == said) => {
                group(of.get(at + 1), Delimiter::Parenthesis).is_some()
            }
            // A function of the kit's called in a hook may do it with what it is told of.
            TokenTree::Ident(_) if at == 0 || !is(&of[at - 1], '.') => {
                let args = group(of.get(at + 1), Delimiter::Parenthesis);
                args.is_some_and(|args| args.first().is_some_and(|first| first.to_string() == "f"))
            }
            _ => false,
        };
        if is_doing {
            let next = of[at + 1..].iter().find(|tree| matches!(tree, TokenTree::Group(_)));
            next.into_iter().for_each(|group| words(std::slice::from_ref(group), to));
        }
        if let TokenTree::Group(group) = tree {
            done(deed, &group.stream().into_iter().collect::<Vec<_>>(), to);
        }
    }
}
// The keys of a list of plays, less those that stand apart from the press, or those alone.
fn literals(of: &[TokenTree]) -> Vec<String> {
    let of_tree = |tree: &TokenTree| match tree {
        TokenTree::Group(group) => literals(&group.stream().into_iter().collect::<Vec<_>>()),
        TokenTree::Literal(said) => vec![said.to_string().trim_matches('"').to_string()],
        _ => vec![],
    };
    of.iter().flat_map(of_tree).collect()
}
