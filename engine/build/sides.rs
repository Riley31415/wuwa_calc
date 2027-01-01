use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;

use super::{frames, frames_in, pairs};

// A bullet that deals nothing itself and is fired beside the presses, as a press: the hits it leads to by the clock, counted
// from when it is made. Or one that a play destroys: those of all it fires by it, due or not.
pub struct Side {
    pub handle: String,
    pub destroyed: Option<i64>,
    pub plays: String,
    pub fired: Vec<Fired>,
}
// The play that fires it: its skill and montage, the frame, and all that is asked on the way.
#[derive(Clone, PartialEq)]
pub struct Fired {
    pub by: String,
    pub at: i64,
    pub asks: Vec<Value>,
}
#[derive(Default)]
struct Shots<'a> {
    destroyed: Option<i64>,
    hits: BTreeSet<(i64, &'a str)>,
    fired: Vec<Fired>,
}
pub fn handle(bullet: i64) -> String {
    format!("BULLET_{bullet}")
}
pub fn sides(id: &str, plays: &Value, bullets: &Value) -> Vec<Side> {
    let hits = |play: &Value| play["hits"].as_array().map_or(0, Vec::len);
    let mut all: BTreeMap<String, Shots> = BTreeMap::new();
    // The play of a bullet in a state has the hits that ask for it, which are here by themselves.
    let is_plain = |key: &str, play: &Value| hits(play) > 0 && key.split(' ').count() == 2;
    let plain = pairs(plays).filter(|(key, play)| is_plain(key, play));
    for (key, play) in plain {
        // What the hit alone has to have makes it a press of its own.
        let has = |ask: &Value| ask[0] != "not";
        let alone = key.split(' ').nth(1).filter(|_| play["when"].as_array().into_iter().flatten().any(has));
        let name = |of: String| alone.map_or(of.clone(), |hit| format!("{of}_{hit}"));
        for by in play["playedBy"].as_array().into_iter().flatten() {
            let steps = by["through"].as_array().map_or(&[][..], Vec::as_slice);
            // A bullet that is written has its damage row's hit itself.
            let dealt_by =
                steps.last().filter(|_| key.starts_with("damage ")).map(|step| format!("bullet {}", step["bullet"]));
            if dealt_by.is_some_and(|bullet| is_plain(&bullet, &plays[&bullet])) {
                continue;
            }
            let destroyed = by["destroys"].as_i64();
            // Each on the way leads to it too.
            for (nth, step) in steps.iter().enumerate() {
                let (Some(fired), Some(starts)) = (step["bullet"].as_i64(), starts(key, &steps[nth..], bullets)) else {
                    continue;
                };
                if destroyed.is_none() {
                    let to = all.entry(name(handle(fired))).or_default();
                    to.hits.extend(starts.into_iter().map(|at| (at, key.as_str())));
                }
            }
            let first = if let Some(bullet) = destroyed {
                let Some(starts) = starts(key, steps, bullets) else { continue };
                let to = all.entry(name(format!("DESTROYED_{bullet}"))).or_default();
                to.destroyed = destroyed;
                to.hits.extend(starts.into_iter().map(|at| (at, key.as_str())));
                Some(to)
            } else {
                steps.first().and_then(|step| all.get_mut(&name(handle(step["bullet"].as_i64()?))))
            };
            if let (Some(to), Some(skill), Some(montage), Some(at)) =
                (first, by["skill"].as_i64(), by["montage"].as_str(), by["at"].as_i64())
            {
                let asks = [by, play].into_iter().chain(steps).filter_map(|of| of["when"].as_array()).flatten();
                let mut all_asked: Vec<Value> = Vec::new();
                asks.for_each(|ask| all_asked.extend((!all_asked.contains(ask)).then(|| ask.clone())));
                to.fired_by(Fired { by: format!("{skill} {montage}"), at, asks: all_asked });
            }
        }
    }
    let deals_itself = |name: &str, shots: &Shots| {
        let led_to: usize = shots.hits.iter().map(|(_, key)| hits(&plays[key])).sum();
        name.strip_prefix("BULLET_").is_some_and(|bullet| hits(&plays[format!("bullet {bullet}")]) > led_to)
    };
    let all = all.into_iter().filter(|(name, shots)| !deals_itself(name, shots));
    let play = |(at, key): (i64, &str)| {
        let later = if at > 0 { format!(".later({at})") } else { String::new() };
        format!("play(M{id}, {key:?}).apart(){later}")
    };
    all.map(|(handle, Shots { destroyed, hits, fired })| Side {
        handle,
        destroyed,
        plays: hits.into_iter().map(play).collect::<Vec<_>>().join(", "),
        fired,
    })
    .collect()
}
impl Shots<'_> {
    // Of two ways on one frame, the one that asks for more adds nothing.
    fn fired_by(&mut self, new: Fired) {
        let covers = |of: &Fired, other: &Fired| {
            of.by == other.by && of.at == other.at && of.asks.iter().all(|ask| other.asks.contains(ask))
        };
        if !self.fired.iter().any(|of| covers(of, &new)) {
            self.fired.retain(|of| !covers(&new, of));
            self.fired.push(new);
        }
    }
}
fn wait(seconds: &Value) -> i64 {
    frames(seconds).unwrap_or(0).into()
}
// The frames a hit's play starts on, where the clock alone leads to it.
fn starts(key: &str, steps: &[Value], bullets: &Value) -> Option<Vec<i64>> {
    let mut starts = vec![0];
    for (nth, step) in steps.iter().enumerate() {
        let is_known = |(field, _): (&String, &Value)| {
            matches!(field.as_str(), "bullet" | "after" | "times" | "every" | "when" | "hitlag")
        };
        if !pairs(step).all(is_known) {
            return None;
        }
        // The last deals the hit itself, where that is a row of damage.
        if nth + 1 == steps.len() && key.starts_with("damage ") {
            let delay = wait(&bullets[step["bullet"].to_string()]["delay"]);
            starts.iter_mut().for_each(|at| *at += delay);
            continue;
        }
        // Each shot has its own time asked, so no fraction of a frame adds up.
        let [after, every] = ["after", "every"].map(|of| step[of].as_f64().unwrap_or(0.0));
        let due = |nth: i64| i64::from(frames_in(after + every * nth as f64)) + 1;
        let times = step["times"].as_i64().unwrap_or(1);
        // The shots are each held as long, or as the list says.
        let held = |nth: i64| step["hitlag"].get(nth as usize).unwrap_or(&step["hitlag"]).as_i64().unwrap_or(0);
        starts = starts.iter().flat_map(|at| (0..times).map(move |nth| at + due(nth) + held(nth))).collect();
    }
    Some(starts)
}
