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
            for Term { at, mut asks, gains, instead } in terms.iter().cloned() {
                let to = out.entry(handle.clone()).or_default();
                let frame = if let At::Later(frame, _) = at { frame } else { 0 };
                asks.retain(|ask| !to.at_cast.iter().any(|by| is_given_by(ask, by, frame)));
                if asks.is_empty() && !instead.is_empty() {
                    continue;
                }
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
            for gain in list(&play["gainsIf"]) {
                let (Some(frame), Some(row)) = (gain["at"].as_i64(), gain["row"].as_i64()) else { continue };
                let of = &self.of.buffs[row.to_string()];
                let kind = gain["gain"].as_str().and_then(kind).filter(|kind| !matches!(*kind, "Stamina" | "Heal"));
                let Some((kind, mine)) = kind.map(|kind| (kind, self.kit.bar(kind))) else { continue };
                let is_in_it = frame > from || frame == 0 && from == 0 && play["starts"].as_i64().unwrap_or(0) == 0;
                let is_counted = gain["counted"] == true;
                // What a state pays by the clock is its own to say.
                if !is_in_it || mine == "None" || !of["period"].is_null() || !is_counted && asks_a_node(of) {
                    continue;
                }
                let Some(n) = gain["amount"].as_f64() else {
                    whys.insert(format!("{row} is {} of {kind}", gain["amount"]));
                    continue;
                };
                let asks = match self.asks_of(row) {
                    Ok(asks) => asks,
                    Err(why) => {
                        whys.insert(why);
                        continue;
                    }
                };
                if asks.is_empty() && is_counted {
                    continue;
                }
                let is_its = |hit: &Value| hit["hitFrame"] == frame && mentions(&hit["gives"], &[row]);
                let nth =
                    list(&play["hits"]).iter().any(is_its).then(|| self.hit_on(press, key, &gain["at"])).flatten();
                let at = nth.map_or(At::frame(frame - from), |nth| At::Hit(nth, false));
                let instead = is_counted.then(|| format!("({}, Kind::{kind}, {n:?})", frame - from));
                let gains = vec![format!("(Kind::{mine}, {n:?})")];
                match out.iter_mut().find(|of| of.at == at && of.asks == asks) {
                    Some(of) => {
                        of.gains.extend(gains);
                        of.instead.extend(instead);
                    }
                    None => out.push(Term { at, asks, gains, instead: instead.into_iter().collect() }),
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
// A later change is asked as its press starts, so what the press itself gives by then is not there yet.
fn is_given_by(ask: &str, change: &str, frame: i64) -> bool {
    let Some(state) = ask.strip_prefix("Trigger::Held(&") else { return false };
    let at = change.split(" at: ").nth(1).and_then(|of| of.split(',').next()).map_or(0, |at| at.parse().unwrap_or(0));
    change.contains("when: Trigger::Always")
        && !change.contains("then: ")
        && at <= frame
        && change.contains(&format!("(&{state}"))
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
