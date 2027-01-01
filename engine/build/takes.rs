use std::collections::{BTreeMap, BTreeSet, HashMap};

use serde_json::Value;

use super::super::pairs;
use super::{
    ANY_MANY, Act, At, Gifts, Holder, Maker, NEVER_SO, Node, Piece, STATUSES, STAYS, Taken, WHEN_ENDS,
    asks_what_is_taken, by_formula, ids, is_handed_over, is_node, is_turn, lists, mentions, so_many, status,
};

pub(super) const ALWAYS_SO: [&str; 2] = ["Trigger::Always", "Trigger::Not(&Trigger::Never)"];
// What one press takes of a state by its plays: when, of whom and how many, and what that asks.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Take {
    at: At,
    // All of them without.
    n: Option<i64>,
    on_enemy: bool,
    asks: Vec<String>,
    // What as many as it takes are turned into.
    gives: Vec<String>,
}
// What a change of a press is: when, what it asks, and what it gives for each it takes.
type Moment = (At, Vec<String>, Vec<String>);

impl Maker<'_> {
    // What the presses of the data take of the kit's states, put with what they give. A take that the kit's press makes
    // itself stays the kit's, and so does one that hangs on what has no word here.
    pub(super) fn takes(
        &mut self,
        made: &HashMap<String, Taken>,
        out: &mut BTreeMap<String, Gifts>,
        told: &mut Vec<String>,
    ) {
        let kit = self.kit;
        let mut all: BTreeMap<String, BTreeMap<Moment, Vec<String>>> = BTreeMap::new();
        let statuses: Vec<(String, i64)> = STATUSES.iter().map(|(row, name)| (name.to_string(), *row)).collect();
        let its = kit.declared("Effect").filter(|effect| !is_node(effect)).map(|effect| (effect, None));
        for (effect, status) in its.chain(statuses.iter().map(|(effect, row)| (effect, Some(*row)))) {
            let rows = status.map_or_else(|| self.rows_it_is(effect), |row| vec![row]);
            let named = status.and_then(super::status).unwrap_or_else(|| format!("super::{effect}"));
            let mut by_press: BTreeMap<&String, Result<BTreeSet<Take>, String>> = BTreeMap::new();
            for press in made.keys() {
                let takes = self.takes_of(effect, &rows, press);
                by_press.insert(press, takes);
            }
            let handles: BTreeSet<&String> =
                made.values().filter(|of| of.root.is_none()).map(|of| &of.handle).collect();
            for handle in handles {
                // A form has what its root has.
                let is_its = |(press, of): &(&String, &Taken)| {
                    let root = of.root.as_ref().map(|root| made.get(root).map_or(root, |of| &of.handle));
                    !of.is_replaced
                        && (of.handle == *handle && of.root.is_none() || root == Some(handle))
                        && !by_press[press].as_ref().is_ok_and(BTreeSet::is_empty)
                        || of.handle == *handle && of.root.is_none() && !of.is_replaced
                };
                let theirs: BTreeSet<&String> = made.iter().filter(is_its).map(|(press, _)| press).collect();
                if theirs.iter().all(|press| by_press[press].as_ref().is_ok_and(BTreeSet::is_empty)) {
                    continue;
                }
                let why = theirs.iter().find_map(|press| by_press[press].as_ref().err().cloned());
                let differs = || theirs.iter().any(|press| by_press[press] != by_press[theirs.first().unwrap()]);
                let elsewhere = || kit.takes(effect).then(|| "other effects of the kit take it by hand".into());
                let gives =
                    || theirs.iter().find(|press| made[**press].any(press, |press| kit.is_given_on(press, effect)));
                let why = why
                    .or_else(|| differs().then(|| "not in all its forms".into()))
                    .or_else(elsewhere)
                    .or_else(|| gives().map(|press| format!("{press} gives it by hand")));
                if let Some(why) = why {
                    told.push(format!("not taken by the plays of {handle}, {effect}: {why}"));
                    continue;
                }
                let takes = by_press[theirs.first().unwrap()].as_ref().unwrap();
                let by_hand =
                    theirs.iter().any(|press| made[*press].any(press, |press| kit.is_taken_on(press, effect)));
                let is_team =
                    kit.is_on_team(effect) || rows.iter().any(|row| self.of.buffs[row.to_string()]["team"] == true);
                let counted = format!("(&{named}).n(");
                let is_a_pieces =
                    self.out.iter().any(|piece| lists(&piece.code, "takes").any(|list| list.contains(&counted)));
                for Take { at, n, on_enemy, asks, gives } in takes {
                    if n.is_some() && is_a_pieces {
                        told.push(format!("not taken by the plays of {handle}, {effect}: by hand, {n:?} at once"));
                        continue;
                    }
                    let holder = if *on_enemy { Holder::Enemy } else { Holder::Own }.word(is_team);
                    let n = n.map_or(String::new(), |n| format!(".n({n})"));
                    let take = format!("{holder}(&{named}){n}");
                    if by_hand {
                        let (asks, gives) = (asks.clone(), gives.clone());
                        let act = Act { asks, takes: vec![take], gives, ..Act::default() };
                        out.entry(handle.clone()).or_default().by_hand.push(written(at, &act).1);
                    } else {
                        all.entry(handle.clone())
                            .or_default()
                            .entry((at.clone(), asks.clone(), gives.clone()))
                            .or_default()
                            .push(take);
                    }
                }
            }
        }
        for (handle, moments) in all {
            let to = out.entry(handle).or_default();
            for ((at, asks, gives), takes) in moments {
                let held: Vec<String> = takes
                    .iter()
                    .filter_map(|take| Some(take.split_once('(')?.1.split(')').next()?.to_string()))
                    .collect();
                let act = Act { asks, takes, gives, ..Act::default() };
                let (at, code) = written(&at, &act);
                let to = match at {
                    At::Hit(nth, _) => to.at_hit.entry(nth as usize).or_default(),
                    At::End => &mut to.at_end,
                    _ => &mut to.at_cast,
                };
                // What is given at that moment is given behind it, but where that asks for what goes.
                let asks_for = |gift: &String| {
                    held.iter().any(|of| {
                        let gift = gift.replace(&format!("Not(&Trigger::Held({of}))"), "");
                        gift.contains(&format!("Held({of})")) || gift.contains(&format!("stacks_of({of})"))
                    })
                };
                let place = to.iter().rposition(asks_for).map_or(0, |nth| nth + 1);
                to.insert(place, code);
            }
        }
    }
    // The buffs an effect stands for alone.
    pub(super) fn rows_it_is(&self, effect: &str) -> Vec<i64> {
        let rows = self.kit.rows_of(effect).into_iter();
        let its = rows.filter(|row| self.kit.stands_for(std::slice::from_ref(row)) == Some(effect));
        its.filter_map(|row| row.strip_prefix("buff(")?.trim_end_matches(')').parse().ok()).collect()
    }
    fn takes_of(&mut self, effect: &str, rows: &[i64], press: &str) -> Result<BTreeSet<Take>, String> {
        let (mut out, mut asleep, mut stays): (Option<BTreeSet<Take>>, _, _) = (None, BTreeSet::new(), None);
        for row in rows {
            let takes = self.takes_of_row(effect, rows, *row, press, &mut asleep)?;
            if takes.is_empty() {
                let of = &self.of.buffs[row.to_string()];
                let is_held = pairs(of).any(|(field, _)| STAYS.contains(&field.as_str()));
                let is_kept = is_held && !asleep.contains(row) && !self.goes_along(rows, *row);
                stays = stays.or(is_kept.then_some(row));
                continue;
            }
            if out.as_ref().is_some_and(|known| *known != takes) {
                return Err("its rows go at different times".into());
            }
            out = Some(takes);
        }
        // A row that only sleeps comes back by itself, which the kit's has to say where no other of them is up. Where
        // another goes all of it does.
        let is_told = |row: &i64| self.kit.sleeps(effect) && self.sleeps(&self.of.buffs[row.to_string()]);
        match (out, asleep.iter().find(|row| !is_told(row)), stays) {
            (None, Some(row), None) => Err(format!("{row} sleeps")),
            (Some(_), _, Some(row)) => Err(format!("{row} stays")),
            (out, ..) => Ok(out.unwrap_or_default()),
        }
    }
    // Whether a row is there only through another of an effect's rows, or while a play runs.
    fn goes_along(&self, rows: &[i64], row: i64) -> bool {
        let (buffs, plays) = (self.of.buffs, self.of.plays);
        let gives = |other: &Value| {
            let cleared = other["clearsBullets"].as_array().into_iter().flatten();
            other["on"] == "tick" && mentions(&other["gives"], &[row])
                || cleared.into_iter().any(|of| mentions(&self.of.bullets[of.to_string()]["gives"], &[row]))
        };
        let counted = &buffs[row.to_string()]["stacksOf"]["buff"];
        let mut others = rows.iter().filter(|other| **other != row);
        let is_through = others.any(|other| *counted == *other || gives(&buffs[other.to_string()]));
        let is_held = |(field, of): (&String, &Value)| {
            let is_this = |held: &Value| held[2] == row;
            field == "while" || field == "held" && of.as_array().into_iter().flatten().any(is_this)
        };
        let of_play = pairs(plays).flat_map(|(_, play)| pairs(&play["gives"]));
        let mut of_play = of_play.filter(|(_, of)| mentions(of, &[row])).peekable();
        is_through || of_play.peek().is_some() && of_play.all(is_held)
    }
    fn takes_of_row(
        &mut self,
        effect: &str,
        rows: &[i64],
        row: i64,
        press: &str,
        asleep: &mut BTreeSet<i64>,
    ) -> Result<BTreeSet<Take>, String> {
        let node = Node { part: "", name: "", family: &[] };
        let (plays, buffs) = (self.of.plays, self.of.buffs);
        let of_row = |row: &str| buffs[row.split_once('(')?.1.trim_end_matches(')')]["stacks"].as_i64();
        let most = if status(row).is_some() { ANY_MANY } else { self.kit.max_stacks(effect, &of_row) };
        let theirs = self.there.iter().filter(|of| of.name == press).flat_map(|of| &of.plays);
        let keys: BTreeSet<&String> = theirs.collect();
        let mut out = BTreeSet::new();
        let mut by_pieces = BTreeMap::new();
        for key in keys {
            let (play, gives) = (&plays[key], &plays[key]["gives"]);
            let all = |of: &Value| of.as_array().cloned().unwrap_or_default();
            let mut ends: Vec<Value> = all(&play["ends"]).into_iter().filter(|of| of["row"] == row).collect();
            for (field, at) in [("startRemoves", 0.into()), ("endRemoves", Value::from("end"))] {
                let its = all(&gives[field]).into_iter().filter(|of| *of == row);
                ends.extend(its.map(|_| serde_json::json!({ "at": at })));
            }
            let removes = all(&gives["removes"]).into_iter().filter(|of| of[1] == row);
            ends.extend(removes.map(|of| serde_json::json!({ "at": of[0], "when": of[2] })));
            let from = self.begins(press, key);
            'ends: for end in ends {
                let why = |what: String| format!("{row} {what}");
                // By a passive that only the server runs, and that nothing found gives.
                if end["server"] == "open" {
                    continue;
                }
                if end["asleep"] == true {
                    asleep.insert(row);
                    continue;
                }
                // An Outro's wait on who comes in is never on the one who played it.
                let by = end["by"].as_array().into_iter().flatten().filter_map(Value::as_i64);
                if by.into_iter().any(|by| is_handed_over(&buffs[by.to_string()])) {
                    continue;
                }
                let mut unsaid = Vec::new();
                // What a bullet takes as it lands with a hit of the press is that hit's.
                let is_shot = end["to"] == "target" && end["by"][0][0] == "bullet";
                let lands = is_shot.then(|| self.hit_on(press, key, &end["at"])).flatten();
                let nth = lands.or_else(|| self.hit_on(press, key, &end["at"][1]));
                let frame = end["at"].as_i64().filter(|_| nth.is_none());
                let (at, on) = match (frame.map(|frame| (frame, from.unwrap_or(i64::MAX))), nth) {
                    (Some((0, 0..)), _) if play["starts"].as_i64().unwrap_or(0) == 0 => (At::Cast, "cast"),
                    (Some((frame, from)), _) if frame == from => (At::Cast, "cast"),
                    // The press may be left on its last frame, ahead of what that frame does.
                    (Some((frame, from)), _) if frame > from && play["endSkill"] == frame => (At::End, "end"),
                    (Some((frame, from)), _) if frame > from => (At::Later(frame - from, false), "cast"),
                    (None, None) if end["at"] == "end" => (At::End, "end"),
                    (_, Some(nth)) => (At::Hit(nth, false), "hit"),
                    _ => return Err(why(format!("at {}", end["at"]))),
                };
                // The tag a row gives is there as long as there is some of it to take.
                let is_its_own =
                    |ask: &Value| ask[0] == "tag" && mentions(&self.of.tags[ask[1].to_string()]["buffs"], &[row]);
                let by = end["by"].as_array().into_iter().flatten().filter_map(Value::as_i64).last();
                let by = by.map_or(&Value::Null, |by| &buffs[by.to_string()]);
                let is_turned = is_turn(by);
                let is_told = |ask: &Value| is_its_own(ask) || is_turned && asks_what_is_taken(by, ask);
                let when = all(&end["when"]).into_iter().filter(|ask| !is_told(ask)).collect();
                let asks = self.when(&Value::Array(when), on, &[], &mut unsaid);
                if let Some(of) = unsaid.first() {
                    return Err(why(format!("when {of}")));
                }
                if asks.iter().any(|ask| ask == NEVER_SO) {
                    continue;
                }
                // What a node's row does is its piece's to say, but for one the kit has as a state of its own.
                let is_its_piece = |by: &i64| {
                    let row = format!("buff({by})");
                    let given = format!("(&super::{effect})");
                    let is_said = |piece: &Piece| {
                        piece.code.contains(&row) && lists(&piece.code, "takes").any(|list| list.contains(&given))
                    };
                    let is_said = self.out.iter().any(is_said);
                    let is_its_state = || self.kit.stands_for(&[row.clone()]).is_some_and(|of| !is_node(of));
                    (self.is_a_nodes(*by) || is_said) && !is_its_state()
                };
                let by_piece = end["by"].as_array().into_iter().flatten().filter_map(Value::as_i64).find(is_its_piece);
                // What ends with a tag of the play is there as long as anything else has that tag.
                let ends_with = end["by"].as_array().and_then(|by| by.last()).filter(|by| by[0] == "tag");
                if ends_with.is_some() && at == At::End {
                    return Err(why("as a tag goes that others may have".into()));
                }
                let mut asks = asks;
                for by in end["by"].as_array().into_iter().flatten().filter_map(Value::as_i64) {
                    let Some(of) = self.needs(by, Holder::Own, &node, &mut unsaid) else { continue 'ends };
                    asks.extend(of);
                }
                if let Some(of) = unsaid.first() {
                    return Err(why(format!("when {of}")));
                }
                asks.sort();
                asks.dedup();
                // That it is there is no matter.
                let held = format!("Trigger::Held(&super::{effect})");
                let is_open = |ask: &String| *ask != held && !ALWAYS_SO.contains(&ask.as_str());
                let others: Vec<i64> = rows.iter().copied().filter(|other| *other != row).collect();
                if end["at"].as_i64().is_some_and(|at| is_handed_on(gives, &others, at)) {
                    continue;
                }
                // One that turns it into as many of another may read it and leave it.
                if by["asMany"] == true && by["keeps"] == true {
                    continue;
                }
                let is_all = by["takes"].as_array().is_some_and(|takes| takes.contains(&row.into()));
                let n = end["stacks"].as_i64().filter(|_| most > 1 && !is_all);
                let on_enemy = end["to"] == "target";
                let mut gives = Vec::new();
                for (given, n) in ids(&by["gives"]).into_iter().filter(|_| is_turned) {
                    if let Some(many) = by_formula(&by["gives"], given) {
                        return Err(why(format!("gives {given} as many as {many}")));
                    }
                    let given = status(given).or_else(|| self.standing(&[format!("buff({given})")]));
                    let holder = if on_enemy { Holder::Enemy } else { Holder::Own }.word(by["team"] == true);
                    gives.extend(given.map(|given| format!("{holder}(&{given}){}", so_many(by, n))));
                }
                let take = Take { at, n, on_enemy, gives, asks: asks.into_iter().filter(is_open).collect() };
                if let Some(by) = by_piece {
                    by_pieces.insert(take.clone(), why(format!("by {by}, its node's")));
                }
                out.insert(take);
            }
        }
        // One that goes by this row or by that one goes either way.
        while let Some((one, other, ask)) = out.iter().find_map(|one| either_way(one, &out)) {
            out.remove(&other);
            out.remove(&one);
            let of_both = by_pieces.get(&one).filter(|_| by_pieces.contains_key(&other)).cloned();
            let take = Take { asks: one.asks.iter().filter(|of| **of != ask).cloned().collect(), ..one };
            by_pieces.extend(of_both.map(|why| (take.clone(), why)));
            out.insert(take);
        }
        if let Some(why) = out.iter().find_map(|take| by_pieces.get(take)) {
            return Err(why.clone());
        }
        // Behind one that takes all of it there is nothing left to take, but of the enemy's statuses: others lay those meanwhile.
        let is_whole = |take: &Take| take.n.is_none() && take.asks.is_empty();
        let is_given = pairs(plays).any(|(key, play)| {
            self.there.iter().any(|of| of.name == press && of.plays.contains(key))
                && (pairs(&play["gives"]).any(|(field, of)| !field.ends_with("emoves") && gives_it(of, row))
                    || mentions(&play["hits"], &[row]))
        });
        if is_given && !out.is_empty() && self.is_by_hand(effect) {
            return Err(format!("{row} is given by the same play, which the kit does by hand"));
        }
        if let Some(first) =
            out.iter().find(|take| is_whole(take)).cloned().filter(|_| !is_given && status(row).is_none())
        {
            out.retain(|take| take.at < first.at || *take == first);
        }
        Ok(out)
    }
    // The frame that a press begins on, as a play of it counts them: of its skill's, or of its own.
    pub(super) fn begins(&self, press: &str, key: &String) -> Option<i64> {
        let of = self.there.iter().find(|of| of.name == press && of.plays.contains(key))?;
        if let Some(at) = of.comes.get(key) {
            return Some(-at);
        }
        // Each play that a press has by hand is listed by itself.
        let is_its = |of: &&String| of.split(' ').next() == key.split(' ').next();
        let first = is_its(&&of.plays[0]).then(|| self.plays_of(press).find(is_its))??;
        Some(self.of.plays[first]["starts"].as_i64().unwrap_or(0))
    }
    fn plays_of(&self, press: &str) -> impl Iterator<Item = &String> {
        self.there.iter().filter(move |of| of.name == press).flat_map(|of| &of.plays)
    }
    // Which hit of a press lands on a frame of one of its plays, from 1.
    pub(super) fn hit_on(&self, press: &str, of: &String, frame: &Value) -> Option<i64> {
        let hits = |key| self.of.plays[key]["hits"].as_array().into_iter().flatten().map(move |hit| (key, hit));
        self.plays_of(press)
            .flat_map(hits)
            .position(|(key, hit)| key == of && frame.is_i64() && hit["hitFrame"] == *frame)
            .map(|nth| nth as i64 + 1)
    }
}
// Another that asks the same as one but for an ask turned round, and that ask.
fn either_way(one: &Take, all: &BTreeSet<Take>) -> Option<(Take, Take, String)> {
    one.asks.iter().find_map(|ask| {
        let turned = format!("Trigger::Not(&{ask})");
        let mut asks: Vec<String> = one.asks.iter().map(|of| if of == ask { &turned } else { of }).cloned().collect();
        asks.sort();
        let other = Take { asks, ..one.clone() };
        all.contains(&other).then(|| (one.clone(), other, ask.clone()))
    })
}
pub(super) fn written(at: &At, act: &Act) -> (At, String) {
    let code = act.code(&[]);
    let At::Later(frame, _) = at else { return (at.clone(), code.replacen(WHEN_ENDS, ", ", 1)) };
    // What a later frame asks is asked then.
    let (when, rest) = code.split_once(WHEN_ENDS).unwrap();
    let asks = when.strip_prefix("Change { when: ").unwrap();
    let then = if asks == "Trigger::Always" { String::new() } else { format!("then: {asks}, ") };
    (at.clone(), format!("Change {{ when: Trigger::Always, at: {frame}, {then}{rest}"))
}
// Whether a field of a play's gives has the row, and not only asks for it.
fn gives_it(of: &Value, row: i64) -> bool {
    of.as_array().into_iter().flatten().any(|one| *one == row || one[1] == row || one[2] == row)
}
// Whether a play has one of some rows there as another goes.
pub(super) fn is_handed_on(gives: &Value, rows: &[i64], at: i64) -> bool {
    let all = |field: &str| gives[field].as_array().into_iter().flatten();
    let is_at = |frame: &Value, is: fn(&i64, &i64) -> bool| frame.as_i64().is_some_and(|frame| is(&frame, &at));
    all("held").any(|of| is_at(&of[0], i64::le) && is_at(&of[1], i64::ge) && mentions(&of[2], rows))
        || all("at").any(|of| is_at(&of[0], i64::eq) && mentions(&of[1], rows))
}
