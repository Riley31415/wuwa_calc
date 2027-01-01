use std::collections::{BTreeMap, BTreeSet, HashMap};

use serde_json::{Value, json};

use super::super::kind;
use super::takes::{ALWAYS_SO, written};
use super::{Act, At, GIVING, Gifts, Maker, NEVER_SO, Taken, any_of, mentions, pairs, short, tag_of};

// What a play gains by a row that asks for a state, and the plain gain of the play it comes in place of.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Term {
    at: At,
    asks: Vec<String>,
    gains: Vec<String>,
    instead: Vec<String>,
}

impl Maker<'_> {
    // What the presses of the data gain only in a state, which their plays have as if it always came.
    pub(super) fn terms(
        &self,
        made: &HashMap<String, Taken>,
        out: &mut BTreeMap<String, Gifts>,
        told: &mut Vec<String>,
    ) {
        let mut by_handle: BTreeMap<&String, Vec<&String>> = BTreeMap::new();
        for (press, of) in made.iter().filter(|(_, of)| !of.is_replaced) {
            by_handle.entry(&of.handle).or_default().push(press);
        }
        for (handle, presses) in by_handle {
            let all: BTreeSet<_> = presses.iter().map(|press| self.terms_of(press)).collect();
            let [(terms, whys)] = &all.into_iter().collect::<Vec<_>>()[..] else {
                told.push(format!("gained in a state by the plays of {handle}: not the same of all its presses"));
                continue;
            };
            told.extend(whys.iter().map(|why| format!("gained in a state by the plays of {handle}: {why}")));
            for Term { at, asks, gains, instead } in terms.iter().cloned() {
                let to = out.entry(handle.clone()).or_default();
                to.instead.extend(instead);
                if asks.iter().any(|ask| ask == NEVER_SO) {
                    continue;
                }
                let (at, code) = written(&at, &Act { asks, gains, ..Act::default() });
                match at {
                    At::Hit(nth, _) => to.at_hit.entry(nth as usize).or_default().push(code),
                    _ => to.at_cast.push(code),
                }
            }
        }
    }
    fn terms_of(&self, press: &str) -> (Vec<Term>, BTreeSet<String>) {
        let plays: BTreeSet<&String> =
            self.there.iter().filter(|of| of.name == press).flat_map(|of| &of.plays).collect();
        let (mut out, mut whys): (Vec<Term>, _) = (Vec::new(), BTreeSet::new());
        let list = |of: &Value| of.as_array().cloned().unwrap_or_default();
        for key in plays {
            let (play, Some(from)) = (&self.of.plays[key], self.begins(press, key)) else { continue };
            let mut rows: Vec<(i64, Option<i64>, Value)> = Vec::new();
            if play["starts"].as_i64().unwrap_or(0) == 0 && from == 0 {
                rows.extend(list(&play["gives"]["start"]).into_iter().map(|row| (0, None, row)));
            }
            for of in list(&play["gives"]["at"]).into_iter().filter(|of| of.get(2).is_none()) {
                rows.extend(of[0].as_i64().filter(|frame| *frame > from).map(|frame| (frame, None, of[1].clone())));
            }
            for hit in list(&play["hits"]) {
                let nth = self.hit_on(press, key, &hit["hitFrame"]);
                let frame = hit["hitFrame"].as_i64().unwrap();
                rows.extend(list(&hit["gives"]["self"]).into_iter().map(|row| (frame, nth, row)));
            }
            // What its montage was picked by is so as it begins.
            let sure: Vec<String> = list(&play["when"])
                .iter()
                .filter_map(|asked| self.asked(asked.as_array()?, "cast", &[]).ok())
                .collect();
            let gained = |row: i64| {
                let of = &self.of.buffs[row.to_string()];
                let gains = if of["period"].is_null() { list(&of["gains"]) } else { Vec::new() };
                let gains = gains.into_iter().filter(|gain| gain.get(2).is_none());
                gains.filter_map(|gain| Some((gain[0].as_str()?.to_string(), gain[1].as_f64()?))).collect::<Vec<_>>()
            };
            let rows: Vec<(i64, Option<i64>, i64)> =
                rows.into_iter().filter_map(|(frame, nth, row)| Some((frame, nth, row.as_i64()?))).collect();
            // A play has no gain of a row whose state it knows she is not in.
            let has = |frame: i64, bar: &str, n: f64| {
                let effects = || play["effects"][bar].as_array().into_iter().flatten();
                let own = match frame {
                    0 => play["onCast"][bar].as_f64(),
                    _ => effects().find(|of| of[0] == frame).and_then(|of| of[1].as_f64()),
                };
                let asks_none =
                    |row: i64| ["needs", "ends"].iter().all(|of| self.of.buffs[row.to_string()][of].is_null());
                let plain = rows.iter().filter(|of| of.0 == frame && asks_none(of.2)).flat_map(|of| gained(of.2));
                let plain: f64 = plain.filter(|of| of.0 == bar).map(|of| of.1).sum();
                own.is_some_and(|own| (own - plain) / n >= 1.0)
            };
            for &(frame, nth, row) in &rows {
                let (mut gains, mut instead) = (Vec::new(), Vec::new());
                for (bar, n) in gained(row) {
                    let Some(kind) = kind(&bar).filter(|kind| !matches!(*kind, "Stamina" | "Heal")) else { continue };
                    let mine = self.kit.bar(kind);
                    let is_there = has(frame, &bar, n);
                    if mine == "None" || !is_there && asks_a_node(&self.of.buffs[row.to_string()]) {
                        continue;
                    }
                    gains.push(format!("(Kind::{mine}, {n:?})"));
                    if is_there {
                        instead.push(format!("({}, Kind::{kind}, {n:?})", frame - from));
                    }
                }
                if gains.is_empty() {
                    continue;
                }
                let mut asks = match self.asks_of(row) {
                    Ok(asks) => asks,
                    Err(why) => {
                        whys.insert(why);
                        continue;
                    }
                };
                if frame == 0 {
                    asks.retain(|ask| !sure.contains(ask));
                }
                if asks.is_empty() {
                    continue;
                }
                let at = nth.map_or(At::frame(frame - from), |nth| At::Hit(nth, false));
                match out.iter_mut().find(|of| of.at == at && of.asks == asks) {
                    Some(of) => {
                        of.gains.extend(gains);
                        of.instead.extend(instead);
                    }
                    None => out.push(Term { at, asks, gains, instead }),
                }
            }
        }
        out.sort();
        (out, whys)
    }
    // What a row asks for that is not always so, as triggers that all have to hold.
    fn asks_of(&self, row: i64) -> Result<Vec<String>, String> {
        let mut out = BTreeSet::new();
        let of = &self.of.buffs[row.to_string()];
        // The game refuses a row that would end at once.
        for (clause, is_end) in [("needs", false), ("ends", true)]
            .iter()
            .flat_map(|(field, is_end)| of[*field].as_array().into_iter().flatten().map(move |of| (of, *is_end)))
        {
            for (kind, asked) in pairs(clause).filter(|(kind, _)| *kind != "of") {
                let parts = asked.as_array().unwrap().iter().map(|one| self.worded(one));
                let parts: Vec<String> =
                    parts.collect::<Option<_>>().ok_or_else(|| format!("{row} asks {}", short(clause)))?;
                let turned = |parts: &[String]| parts.iter().map(|part| turned(part)).collect::<Vec<_>>();
                match (kind.as_str(), is_end) {
                    ("all", false) | ("notAll", true) => out.extend(parts),
                    ("none", false) | ("any", true) => out.extend(turned(&parts)),
                    ("any", false) | ("none", true) => out.extend([either(parts)]),
                    _ => out.extend([either(turned(&parts))]),
                }
            }
        }
        out.retain(|ask| !ALWAYS_SO.contains(&ask.as_str()));
        Ok(out.into_iter().collect())
    }
    fn worded(&self, one: &Value) -> Option<String> {
        let always = |is: bool| if is { "Trigger::Always" } else { NEVER_SO }.to_string();
        if let Some(is) = self.answered(one, &[]) {
            return Some(always(is));
        }
        match one.as_str() {
            Some("onField") => return Some("Trigger::Active".into()),
            Some("offField") => return Some("Trigger::Not(&Trigger::Active)".into()),
            Some(_) => return None,
            None => (),
        }
        let name = tag_of(one);
        let tags = || pairs(self.of.tags).filter(|(_, of)| !name.is_empty() && of["name"] == name);
        let by_tag =
            tags().find_map(|(tag, _)| self.asked(&[json!("tag"), json!(tag.parse::<i64>().ok()?)], "cast", &[]).ok());
        if by_tag.is_some() {
            return by_tag;
        }
        let rows = one["buffs"].as_array().map_or(std::slice::from_ref(one), Vec::as_slice);
        let rows: Vec<i64> = rows.iter().filter_map(Value::as_i64).collect();
        let named: BTreeSet<String> =
            self.every_standing(&rows.iter().map(|row| format!("buff({row})")).collect::<Vec<_>>()).collect();
        if !named.is_empty() {
            return Some(either(named.iter().map(|of| format!("Trigger::Held(&{of})")).collect()));
        }
        if let Some(of) = self.by_a_bar(&rows) {
            return Some(of);
        }
        let gives = |(_, of): (&String, &Value)| GIVING.iter().any(|field| mentions(&of[*field], &rows));
        let is_given = pairs(self.of.buffs).any(gives)
            || pairs(self.of.passives).any(gives)
            || pairs(self.of.plays).any(|(_, of)| mentions(&of["gives"], &rows) || mentions(&of["hits"], &rows));
        let is_more = ["skills", "plays", "abilities", "elsewhere"].iter().any(|of| one.get(of).is_some());
        (!is_given && !is_more).then(|| NEVER_SO.into())
    }
    // A state that a bar puts up as it fills: how full it is then.
    fn by_a_bar(&self, rows: &[i64]) -> Option<String> {
        let of = pairs(self.of.passives).find(|(_, of)| of["on"] == "bar" && mentions(&of["gives"], rows))?.1;
        let [asked] = &of["when"].as_array()?[..] else { return None };
        let [bar, sign, n] = &asked.as_array()?[..] else { return None };
        let bar = self.kit.bar(kind(bar.as_str()?)?).strip_prefix("Forte")?.to_string();
        Some(format!("Trigger::If(|f| f.forte({bar}) {} {:?})", sign.as_str()?, n.as_f64()?))
    }
}
// A sequence or an inherent pays what it adds to a play itself.
fn asks_a_node(row: &Value) -> bool {
    let clauses = row["needs"].as_array().into_iter().flatten();
    clauses.flat_map(pairs).filter_map(|(_, asked)| asked.as_array()).flatten().any(|one| one["node"].is_string())
}
fn turned(ask: &str) -> String {
    match ask {
        "Trigger::Always" => NEVER_SO.into(),
        NEVER_SO => "Trigger::Always".into(),
        _ => format!("Trigger::Not(&{ask})"),
    }
}
fn either(mut parts: Vec<String>) -> String {
    if parts.iter().any(|part| ALWAYS_SO.contains(&part.as_str())) {
        return "Trigger::Always".into();
    }
    parts.retain(|part| part != NEVER_SO);
    if parts.is_empty() { NEVER_SO.into() } else { any_of(parts) }
}
