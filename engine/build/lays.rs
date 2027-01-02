use std::collections::{BTreeMap, BTreeSet, HashMap};

use serde_json::{Value, json};

use super::takes::written;
use super::{
    Act, At, Gifts, Holder, Maker, NEVER_SO, Node, STATUSES, Taken, by_formula, ids, is_unnamed, mentions, status,
};

// How many of a status a press lays on the target, by the moment, what that asks and what answers the hit, where a cooldown
// holds that.
type Lays = BTreeMap<(At, Vec<String>, Option<Answer>), i64>;
// A passive or a row by its table.
type Answer = (&'static str, i64);
// A row that a hit or a bullet gives and that comes to so many of a status, with the rows it goes through.
struct Source {
    row: i64,
    n: i64,
    through: Vec<i64>,
}
// What is worn from birth and lays as many of a status on what a hit of hers lands on, and the mode it is worn in.
struct Worn<'a> {
    answer: Answer,
    row: &'a Value,
    mode: Option<&'a Value>,
    n: i64,
    through: Vec<i64>,
}

impl<'a> Maker<'a> {
    // The Negative Statuses that the presses of the data lay on what they hit. Those the kit's press lays itself stay the
    // kit's, and so do those that hang on what has no word here.
    pub(super) fn lays(
        &mut self,
        made: &HashMap<String, Taken>,
        out: &mut BTreeMap<String, Gifts>,
        told: &mut Vec<String>,
    ) {
        let handles: BTreeSet<&String> = made.values().filter(|of| of.root.is_none()).map(|of| &of.handle).collect();
        for (row, name) in &STATUSES {
            let sources = self.sources(*row);
            let worn = self.worn_laying(&sources);
            let mut whys = BTreeSet::new();
            let lays: BTreeMap<&String, Result<Lays, String>> =
                made.keys().map(|press| (press, self.laid_by(&sources, &worn, press, &mut whys))).collect();
            told.extend(whys.into_iter().map(|why| format!("{name} not laid: {why}")));
            for handle in &handles {
                // A form has what its root has, and one of its own frames lays none where its root does not hit.
                let is_its = |(_, of): &(&String, &Taken)| {
                    let root = of.root.as_ref().map(|root| made.get(root).map_or(root, |of| &of.handle));
                    !of.is_replaced && (of.handle == **handle && of.root.is_none() || root == Some(*handle))
                };
                let theirs: BTreeSet<&String> = made.iter().filter(is_its).map(|(press, _)| press).collect();
                let Some(first) = theirs.first() else { continue };
                if theirs.iter().all(|press| lays[press].as_ref().is_ok_and(BTreeMap::is_empty)) {
                    continue;
                }
                let why = theirs.iter().find_map(|press| lays[press].as_ref().err().cloned());
                let differs = || theirs.iter().any(|press| lays[press] != lays[first]);
                if let Some(why) = why.or_else(|| differs().then(|| "not in all its forms".into())) {
                    told.push(format!("{name} not laid by the plays of {handle}: {why}"));
                    continue;
                }
                let by_hand = theirs.iter().any(|press| made[*press].any(press, |of| self.kit.is_given_on(of, name)));
                let to = out.entry(handle.to_string()).or_default();
                for ((at, asks, answer), n) in lays[first].as_ref().unwrap() {
                    let n = if *n > 1 { format!(".n({n})") } else { String::new() };
                    let mut act = Act { asks: asks.clone(), ..Act::default() };
                    act.gives.push(format!("{}(&{}){n}", Holder::Enemy.word(false), status(*row).unwrap()));
                    if let Some((table, id)) = answer.filter(|_| !by_hand) {
                        let cooldown = format!("super::pieces::{}", self.cooldown("PRESS", id, table));
                        act.asks.push(format!("Trigger::Not(&Trigger::Held(&{cooldown}))"));
                        act.gives.insert(0, format!("own(&{cooldown})"));
                    }
                    let (at, code) = written(at, &act);
                    match at {
                        At::Hit(nth, _) if by_hand => to.by_hand.push(format!("hit {nth} {code}")),
                        _ if by_hand => to.by_hand.push(format!("at_cast {code}")),
                        At::Hit(nth, _) => to.at_hit.entry(nth as usize).or_default().push(code),
                        _ => to.at_cast.push(code),
                    }
                }
            }
        }
    }
    // The status itself, and each row that does nothing but lead to it. What a node's row gives is its piece's to say.
    fn sources(&self, of: i64) -> Vec<Source> {
        let is_only = |row: &Value| {
            let is_known = |field: &String| matches!(field.as_str(), "needs" | "gives" | "ends");
            super::pairs(row).all(|(field, _)| is_known(field)) && !is_unnamed(row)
        };
        let mut all = vec![Source { row: of, n: 1, through: Vec::new() }];
        let mut at = 0;
        while at < all.len() {
            let (to, so_many) = (all[at].row, all[at].n);
            for (key, row) in super::pairs(self.of.buffs).filter(|(_, row)| is_only(row)) {
                let Some((_, n)) = ids(&row["gives"]).into_iter().find(|(given, _)| *given == to) else { continue };
                let id: i64 = key.parse().unwrap_or(0);
                let is_known = all.iter().any(|of| of.row == id) || by_formula(&row["gives"], to).is_some();
                if is_known || self.is_a_nodes(id) || self.standing(&[format!("buff({id})")]).is_some() {
                    continue;
                }
                let through = [&[id], &all[at].through[..]].concat();
                all.push(Source { row: id, n: n * so_many, through });
            }
            at += 1;
        }
        all
    }
    // What one press lays by its plays: with a hit, or on the frame that it launches a bullet with none.
    fn laid_by(
        &mut self,
        sources: &[Source],
        worn: &[Worn],
        press: &str,
        whys: &mut BTreeSet<String>,
    ) -> Result<Lays, String> {
        let plays = self.of.plays;
        let hits: Vec<(i64, String, &Value)> = self
            .there
            .iter()
            .filter(|of| of.name == press)
            .flat_map(|of| of.plays.iter().map(|key| (of.skill, key)))
            .flat_map(|(skill, key)| {
                let hits = plays[key]["hits"].as_array().into_iter().flatten();
                hits.map(move |hit| (skill, key.clone(), hit))
            })
            .collect();
        let mut out = Lays::new();
        for Source { row, n, through } in sources {
            let mut moments: Vec<(At, Vec<String>, i64)> = Vec::new();
            for (nth, (_, key, hit)) in hits.iter().enumerate() {
                let gives = &hit["gives"];
                let Some((_, times)) = ids(&gives["target"]).into_iter().find(|(given, _)| given == row) else {
                    if mentions(gives, &[*row]) {
                        whys.insert(format!("{row} on hit {} of {press}, not to its target", nth + 1));
                    }
                    continue;
                };
                match self.asks_beside(&gives["when"], key, &hit["hitFrame"], &[]) {
                    Some(Some(asks)) => moments.push((At::Hit(nth as i64 + 1, true), asks, times)),
                    Some(None) => return Err(format!("{row} when {}", gives["when"])),
                    None => (),
                }
            }
            moments.extend(self.launched_on(*row, press, whys)?);
            if moments.is_empty() {
                continue;
            }
            let Some(own) = self.asks_through(through)? else { continue };
            for (at, mut asks, times) in moments {
                asks.extend(own.iter().cloned());
                asks.sort();
                asks.dedup();
                if !asks.iter().any(|ask| ask == NEVER_SO) {
                    *out.entry((at, asks, None)).or_default() += n * times;
                }
            }
        }
        for of in worn {
            for (nth, (skill, key, hit)) in hits.iter().enumerate() {
                let Some(when) = self.asked_past(&of.row["when"], *skill, hit) else { continue };
                let at = At::Hit(nth as i64 + 1, true);
                let who = format!("{} on hit {} of {press}", of.answer.1, nth + 1);
                // An older way to lay what the hit's own bullet does by now.
                if out.keys().any(|(known, _, answer)| *known == at && answer.is_none()) {
                    whys.insert(format!("{who}, which lays it itself"));
                    continue;
                }
                let asks = match (self.asks_beside(&when, key, &hit["hitFrame"], &[]), self.asks_worn(of)) {
                    (None, _) | (_, Ok(None)) => continue,
                    (Some(Some(asks)), Ok(Some(own))) => BTreeSet::from_iter(asks.into_iter().chain(own)),
                    (Some(None), _) => return Err(format!("{who} when {when}")),
                    (_, Err(why)) => return Err(format!("{who} {why}")),
                };
                let holds = ["cooldown", "cooldownPerTarget"].iter().any(|field| !of.row[*field].is_null());
                let answer = holds.then_some(of.answer);
                *out.entry((at, asks.into_iter().collect(), answer)).or_default() += of.n;
            }
        }
        Ok(out)
    }
    // The bullets with no hit of their own that a press launches, by the frame each comes at.
    fn launched_on(
        &self,
        row: i64,
        press: &str,
        whys: &mut BTreeSet<String>,
    ) -> Result<Vec<(At, Vec<String>, i64)>, String> {
        let mut out = Vec::new();
        for key in self.there.iter().filter(|of| of.name == press).flat_map(|of| &of.plays) {
            let play = &self.of.plays[key];
            for launch in play["launches"].as_array().into_iter().flatten() {
                let (Some(frame), of) = (launch[0].as_i64(), &self.of.bullets[launch[1].to_string()]) else { continue };
                let gives = &of["gives"];
                let Some((_, n)) = ids(&gives["target"]).into_iter().find(|(given, _)| *given == row) else { continue };
                // Each hit of a longer one gives again.
                let is_plain = ["delay", "interval", "hits"].iter().all(|field| of[*field].is_null());
                let is_in_it = frame > 0 && Some(frame) <= play["endSkill"].as_i64();
                let (true, Some(from)) = (is_plain && is_in_it && gives["hits"].is_null(), self.comes_at(key)) else {
                    whys.insert(format!("{row} by bullet {} at {frame} of {key}", launch[1]));
                    continue;
                };
                let when = [&launch[2], &gives["when"]].into_iter().flat_map(|of| of.as_array().into_iter().flatten());
                match self.asks_beside(&when.cloned().collect(), key, &launch[0], &[]) {
                    Some(Some(asks)) => out.push((At::Later(from + frame, true), asks, n)),
                    Some(None) => return Err(format!("{row} by bullet {} when {}", launch[1], launch[2])),
                    None => (),
                }
            }
        }
        Ok(out)
    }
    // The rows and passives worn from birth that answer a hit with one of these.
    fn worn_laying(&self, sources: &[Source]) -> Vec<Worn<'a>> {
        let (born, buffs, passives) = (&self.of.nodes["born"], self.of.buffs, self.of.passives);
        let modes = super::pairs(&born["branches"]).map(|(_, rows)| (Some(rows), rows));
        let mut out = Vec::new();
        for (mode, rows) in [(None, &born["rows"])].into_iter().chain(modes) {
            let worn = ids(rows).into_iter().map(|(id, _)| id);
            let all = worn.flat_map(|id| {
                let taught = ids(&buffs[id.to_string()]["passives"]).into_iter().map(|(id, _)| ("passive", id));
                [("buff", id)].into_iter().chain(taught)
            });
            for (table, id) in all {
                let row = &if table == "buff" { buffs } else { passives }[id.to_string()];
                let is_answer = matches!(row["on"].as_str(), Some("hit" | "damage")) && row["by"].is_null();
                let is_the_kits = self.kit.names_row(&format!("{table}({id})"));
                // One that asks nothing would lay on every hit there is: it is an older way that nobody is given.
                if !is_answer || is_the_kits || row["to"] != "target" || row["when"].is_null() || is_unnamed(row) {
                    continue;
                }
                let given = ids(&row["gives"]);
                let lays = sources.iter().filter_map(|of| Some((of, given.iter().find(|(id, _)| *id == of.row)?.1)));
                out.extend(lays.map(|(of, n)| Worn {
                    answer: (table, id),
                    row,
                    mode,
                    n: n * of.n,
                    through: of.through.clone(),
                }));
            }
        }
        out
    }
    // What a hit does not answer itself of what is asked of it: `None` where it is not the one asked for.
    fn asked_past(&self, when: &Value, skill: i64, hit: &Value) -> Option<Value> {
        let asked = when.as_array().into_iter().flatten().map(|ask| (ask, self.is_hit(ask, skill, hit)));
        let left: Vec<_> = asked.filter(|(_, is)| *is != Some(true)).collect();
        left.iter().all(|(_, is)| is.is_none()).then(|| left.into_iter().map(|(ask, _)| ask.clone()).collect())
    }
    fn is_hit(&self, ask: &Value, skill: i64, hit: &Value) -> Option<bool> {
        // One that only runs others is those.
        let deals = |row: &Value| {
            let mut runs = self.of.plays[format!("damage {row}")]["hits"].as_array().into_iter().flatten();
            hit["damage"] == *row || runs.any(|of| of["damage"] == hit["damage"])
        };
        let all = ask.as_array().map_or(&[][..], |all| &all[1..]);
        match ask[0].as_str()? {
            "damage" => Some(all.iter().any(deals)),
            "skill" => Some(all.iter().any(|of| *of == skill)),
            "value" if all == [json!("DamageValue"), json!(">="), json!(1)] => Some(hit["mv"].as_f64() > Some(0.0)),
            "any" => {
                let parts: Vec<_> = all.iter().map(|ask| self.is_hit(ask, skill, hit)).collect();
                (parts.contains(&Some(true)) || !parts.contains(&None)).then(|| parts.contains(&Some(true)))
            }
            _ => None,
        }
    }
    fn asks_worn(&mut self, of: &Worn) -> Result<Option<Vec<String>>, String> {
        let node = Node { part: "press", name: "PRESS", family: &[] };
        let Some(mut asks) = self.asks_through(&of.through)? else { return Ok(None) };
        if let Some(mode) = of.mode {
            let rows = ids(mode).into_iter().map(|(id, _)| [format!("buff({id})")]);
            let named = rows.into_iter().find_map(|row| self.standing(&row));
            let Some(named) = named else { return Err("is a mode's that the kit has not".into()) };
            asks.push(format!("Trigger::Held(&{named})"));
        }
        let mut unsaid = Vec::new();
        for clause in of.row["works"].as_array().into_iter().flatten() {
            let Some(own) = self.clause(of.answer.1, "works", clause, Holder::Own, &node, &mut unsaid) else {
                return Ok(None);
            };
            asks.extend(own);
        }
        unsaid.first().map_or(Ok(Some(asks)), |why| Err(format!("when {why}")))
    }
    // What all the rows that one goes through ask, and `None` where they never let it.
    fn asks_through(&mut self, rows: &[i64]) -> Result<Option<Vec<String>>, String> {
        let node = Node { part: "press", name: "PRESS", family: &[] };
        let (made, mut unsaid, mut out) = (self.out.len(), Vec::new(), Vec::new());
        for row in rows {
            let is_the_givers = |clause: &Value| clause["of"] == "giver";
            if !self.of.buffs[row.to_string()]["ends"].as_array().into_iter().flatten().all(is_the_givers) {
                return Err(format!("{row} `ends`"));
            }
            let (needs, stays) =
                (self.needs(*row, Holder::Enemy, &node, &mut unsaid), self.stays(*row, &node, &mut unsaid));
            let (Some(needs), Some(stays)) = (needs, stays) else { return Ok(None) };
            out.extend(needs.into_iter().chain(stays));
        }
        if self.out.len() > made {
            self.out.truncate(made);
            return Err(format!("{rows:?} asks what no effect of the kit's is"));
        }
        match unsaid.first() {
            Some(why) => Err(format!("when {why}")),
            None => Ok(Some(out)),
        }
    }
}
