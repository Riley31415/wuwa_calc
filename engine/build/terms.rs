use std::collections::{BTreeMap, BTreeSet, HashMap};

use serde_json::{Value, json};

use super::super::{frames_in, kind};
use super::takes::{ALWAYS_SO, written};
use super::{Act, At, GIVING, Gifts, Maker, NEVER_SO, Taken, any_of, ids, mentions, pairs, short, tag_of};

// What a play gains by a row that asks for a state, and the plain gain of the play it comes in place of.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Term {
    at: At,
    asks: Vec<String>,
    gains: Vec<String>,
    moves: Vec<String>,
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
            for Term { at, mut asks, gains, moves, instead } in terms.iter().cloned() {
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
                let (at, code) = written(&at, &Act { asks, gains, moves, ..Act::default() });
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
                let own = self.asks_of(row).and_then(|own| match own.is_empty() && is_counted {
                    true => self.asks_of_gift(&gain, key),
                    false => Ok(own),
                });
                let asks = match own {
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
                    None => {
                        let instead = instead.into_iter().collect();
                        out.push(Term { at, asks, gains, moves: Vec::new(), instead });
                    }
                }
            }
            let is_moved =
                |of: &Value| !list(&self.of.buffs[of.to_string()]["gains"]).iter().all(|gain| gain[2].is_null());
            let at_start = list(&play["gives"]["start"]).into_iter().map(|row| json!([from, row]));
            let given = at_start.chain(list(&play["gives"]["at"]));
            // What always comes and is no more than an amount, the play has itself.
            for given in given.filter(|given| !given[2].is_null() || is_moved(&given[1])) {
                let (Some(frame), Some(row)) = (given[0].as_i64(), given[1].as_i64()) else { continue };
                let of = &self.of.buffs[row.to_string()];
                let is_only = pairs(of).all(|(field, _)| matches!(field.as_str(), "needs" | "gains"));
                let gains = list(&of["gains"]);
                let is_told = gains.iter().any(|gain| self.is_gained(key, gain, frame))
                    || list(&play["gainsIf"]).iter().any(|gain| gain["row"] == row && gain["at"] == frame);
                if !is_only || gains.is_empty() || is_told || frame < from || asks_a_node(of) {
                    continue;
                }
                let Some(asks) = self.asks_beside(&given[2], key, &given[0], &[]) else { continue };
                let asks = match asks.ok_or_else(|| format!("{row} asks {}", short(&given[2]))) {
                    Ok(asks) => self.asks_of(row).map(|more| [asks, more].concat().into_iter().collect()),
                    Err(why) => Err(why),
                };
                let of_row: Option<Vec<_>> =
                    gains.iter().map(|gain| self.moved(gain, |bar| self.bar_of(bar))).collect();
                let of_row = of_row.ok_or_else(|| format!("{row} moves {}", short(&of["gains"])));
                match asks.and_then(|asks: BTreeSet<String>| Ok((asks, of_row?))) {
                    Ok((asks, of_row)) => {
                        let mut act = Act { asks: asks.into_iter().collect(), ..Act::default() };
                        of_row.into_iter().for_each(|of| act.add(of));
                        if act.is_empty() {
                            continue;
                        }
                        let Act { asks, gains, moves, .. } = act;
                        let at = At::frame(frame - from);
                        // One row moves a bar by what the next one empties.
                        match out.iter_mut().find(|of| of.at == at && of.asks == asks && of.instead.is_empty()) {
                            Some(of) if of.moves.is_empty() || gains.is_empty() => {
                                of.gains.extend(gains);
                                of.moves.extend(moves);
                            }
                            _ => out.push(Term { at, asks, gains, moves, instead: Vec::new() }),
                        }
                    }
                    Err(why) => _ = whys.insert(why),
                }
            }
            for (row, frames) in self.rows_of(play) {
                match self.left_by(row, key, play, &frames) {
                    Ok(None) => (),
                    Ok(Some((Act { asks, gains, moves, .. }, frames))) => {
                        let hits = frames.iter().filter_map(|frame| self.hit_on(press, key, &json!(frame)));
                        out.extend(hits.map(|nth| {
                            let (asks, gains, moves) = (asks.clone(), gains.clone(), moves.clone());
                            Term { at: At::Hit(nth, false), asks, gains, moves, instead: Vec::new() }
                        }));
                    }
                    Err(why) => _ = whys.insert(format!("{row} as it runs out: {why}")),
                }
            }
        }
        out.sort();
        (out, whys)
    }
    // The rows a play gives her, each with the frames of the hits that do: none where it comes otherwise.
    fn rows_of(&self, play: &Value) -> BTreeMap<i64, Vec<i64>> {
        let mut out = BTreeMap::<i64, Vec<i64>>::new();
        for hit in play["hits"].as_array().into_iter().flatten() {
            let Some(frame) = hit["hitFrame"].as_i64() else { continue };
            for (row, _) in ["self", "once"].iter().flat_map(|to| ids(&hit["gives"][*to])) {
                out.entry(row).or_default().push(frame);
            }
        }
        let later = play["gives"]["at"].as_array().into_iter().flatten().filter_map(|of| of[1].as_i64());
        for row in ids(&play["gives"]["start"]).into_iter().map(|(row, _)| row).chain(later) {
            out.entry(row).or_default().clear();
        }
        out
    }
    // What a row with no state in the kit does to the bars as it runs out, and the hits that bring it. One that lasts a
    // frame does it with its hit, and not again while a state it leaves beside it refuses the next.
    fn left_by(&self, row: i64, key: &str, play: &Value, frames: &[i64]) -> Result<Option<(Act, Vec<i64>)>, String> {
        let of = &self.of.buffs[row.to_string()];
        let left: Vec<i64> = ids(&of["runsOut"]).into_iter().map(|(id, _)| id).collect();
        let gains_of = |id: &i64| self.of.buffs[id.to_string()]["gains"].as_array().into_iter().flatten();
        let is_counted = |gain: &Value| gain[0].as_str().and_then(kind).is_some_and(|bar| self.bar_of(bar) != "None");
        // A play's own gains can have it, as its cast empties a bar.
        let is_left = |gain: &Value| is_counted(gain) && !(frames.is_empty() && self.is_gained(key, gain, 0));
        let moving: Vec<i64> = left.iter().copied().filter(|id| gains_of(id).any(is_left)).collect();
        if moving.is_empty() || self.standing(&[format!("buff({row})")]).is_some() {
            return Ok(None);
        }
        let told = || {
            let gains: Vec<&Value> = moving.iter().flat_map(gains_of).collect();
            format!("{} gains {}", short(&json!(moving)), short(&json!(gains)))
        };
        let lasts = |row: &Value, field: &str| row[field].as_f64().map(|seconds| i64::from(frames_in(seconds)));
        if frames.is_empty() || lasts(of, "seconds") != Some(1) || !of["period"].is_null() {
            return Err(told());
        }
        let (mut of, mut refused) = (of.clone(), 0);
        for clause in of["needs"].as_array_mut().into_iter().flatten() {
            let by: Vec<i64> = ids_of(&clause["none"]).collect();
            let is_own = pairs(clause).all(|(field, _)| matches!(field.as_str(), "none" | "of"));
            if !is_own || by.is_empty() || !by.iter().all(|id| left.contains(id)) {
                continue;
            }
            for id in by {
                let state = lasts(&self.of.buffs[id.to_string()], "seconds");
                refused = refused.max(state.filter(|_| self.asks_of(id) == Ok(Vec::new())).ok_or_else(told)?);
            }
            *clause = json!({});
        }
        // No other cast finds it still refused.
        if lasts(play, "cooldownSeconds").unwrap_or(0) < refused {
            return Err(told());
        }
        let mut act = Act { asks: self.asks_in(row, &of)?, ..Act::default() };
        for id in &moving {
            let of = &self.of.buffs[id.to_string()];
            if !pairs(of).all(|(field, _)| matches!(field.as_str(), "needs" | "gains")) || asks_a_node(of) {
                return Err(told());
            }
            act.asks.extend(self.asks_of(*id)?);
            for gain in gains_of(id) {
                act.add(self.moved(gain, |bar| self.bar_of(bar)).ok_or_else(told)?);
            }
        }
        let mut brings: Vec<i64> = Vec::new();
        for &frame in frames {
            if brings.last().is_none_or(|last| frame > last + refused) {
                brings.push(frame);
            }
        }
        Ok(Some((act, brings)))
    }
    // What a row does to a bar, as a change: nothing where the kit holds none of it, `None` where there is no word.
    pub(super) fn moved(&self, gain: &Value, bar: impl Fn(&str) -> String) -> Option<Act> {
        let (moved, n) = (bar(gain[0].as_str().and_then(kind)?), gain[1].as_f64()?);
        let mut act = Act::default();
        match (gain[2].as_str(), gain[3].as_str().map(kind)) {
            (None, None) if gain[2].is_null() => act.gains.push(format!("(Kind::{moved}, {n:?})")),
            (Some("set"), None) => act.moves.push(format!("BarMove::Set(Kind::{moved}, {n:?})")),
            (Some("of"), Some(Some(of))) => {
                let of = bar(of);
                if of == "None" {
                    return None;
                }
                act.moves.push(format!("BarMove::Each(Kind::{moved}, {n:?}, Kind::{of})"));
            }
            _ => return None,
        }
        Some(if moved == "None" { Act::default() } else { act })
    }
    // The kit's bar of a gauge: none where it holds nothing.
    fn bar_of(&self, gauge: &str) -> String {
        let bar = self.kit.bar(gauge);
        let Some(nth) = gauge.strip_prefix("Forte").and_then(|nth| nth.parse::<usize>().ok()) else { return bar };
        let holds = || self.kit.most_of(&bar).or(self.of.caps[nth - 1].as_f64()).unwrap_or(0.0);
        if bar == "None" || holds() > 0.0 { bar } else { "None".into() }
    }
    // Whether a play has a gain of that bar on that frame already, or another way of its montage that a press has.
    fn is_gained(&self, key: &str, gain: &Value, frame: i64) -> bool {
        let bar = gain[0].as_str().unwrap_or_default();
        let has = |play: &Value| {
            let mut later = play["effects"][bar].as_array().into_iter().flatten();
            frame == 0 && !play["onCast"][bar].is_null() || later.any(|of| of[0] == frame)
        };
        let named = |key: &str| key.split(' ').take(2).collect::<Vec<_>>().join(" ");
        let is_way = |of: &String| of == key || self.there.iter().any(|press| press.plays.contains(of));
        pairs(self.of.plays).any(|(of, play)| named(of) == named(key) && is_way(of) && has(play))
    }
    // What the gift of a gain asks, where its row asks nothing.
    fn asks_of_gift(&self, gain: &Value, key: &str) -> Result<Vec<String>, String> {
        let asks = self.asks_beside(&gain["when"], key, &gain["at"], &[]).flatten();
        asks.ok_or_else(|| format!("{} asks {}", gain["row"], short(&gain["when"])))
    }
    // What a row asks for that is not always so, as triggers that all have to hold.
    fn asks_of(&self, row: i64) -> Result<Vec<String>, String> {
        self.asks_in(row, &self.of.buffs[row.to_string()])
    }
    fn asks_in(&self, row: i64, of: &Value) -> Result<Vec<String>, String> {
        let mut out = BTreeSet::new();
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
        self.by_how_full(asked.as_array()?)
    }
    pub(super) fn by_how_full(&self, asked: &[Value]) -> Option<String> {
        if let [bar, of, sign, share] = asked
            && *of == "of its most"
        {
            let gauge = kind(bar.as_str()?)?;
            let nth = gauge.strip_prefix("Forte")?.parse::<usize>().ok()?;
            let bar = self.kit.bar(gauge);
            let most = self.kit.most_of(&bar).or(self.of.caps[nth - 1].as_f64())? * share.as_f64()?;
            return Some(format!(
                "Trigger::If(|f| f.forte({}) {} {most:?})",
                bar.strip_prefix("Forte")?,
                sign.as_str()?
            ));
        }
        let [bar, sign, n] = asked else { return None };
        let bar = self.kit.bar(kind(bar.as_str()?)?).strip_prefix("Forte")?.to_string();
        Some(format!("Trigger::If(|f| f.forte({bar}) {} {:?})", sign.as_str()?, n.as_f64()?))
    }
}
// The rows behind what is asked, where each is given by rows alone.
fn ids_of(asked: &Value) -> impl Iterator<Item = i64> {
    let asked: Vec<&Value> = asked.as_array().into_iter().flatten().collect();
    let is_rows = |one: &&Value| pairs(one).all(|(field, _)| matches!(field.as_str(), "tag" | "buffs"));
    let asked = if asked.iter().all(is_rows) { asked } else { Vec::new() };
    asked.into_iter().flat_map(|one| ids(&one["buffs"])).map(|(id, _)| id)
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
