use std::collections::{BTreeSet, HashMap};
use std::ptr;

use serde_json::{Map, Value, json};

use super::kits::{item, number, tag_text};
use crate::engine::action::P;
use crate::engine::effect::*;
use crate::engine::resonator::Resonator;
use crate::engine::stats::*;
use crate::engine::time::Time;

// Casts no press of the kit's may have, which a condition can still ask for.
const OTHERS: [Cast; 6] =
    [Cast::Echo, Cast::TuneBreak, Cast::Outro, Cast::ConcordResponse, Cast::RuptureResponse, Cast::HackResponse];

// All that a kit's effects say, each once and under a name of its own: what is asked, given and paid as data, a function as `fn`.
pub struct Effects<'a> {
    r: &'a Resonator,
    presses: Vec<(String, P)>,
    names: HashMap<*const Effect, String>,
    out: Map<String, Value>,
}

fn seconds(time: Time) -> Value {
    number(f64::from(time.in_units()) / 6000.0)
}
fn lines(of: &[StatLine]) -> Value {
    of.iter().map(|(stat, n, tag)| json!([format!("{stat:?}"), number(*n), tag_text(*tag)])).collect()
}

impl<'a> Effects<'a> {
    pub fn new(r: &'a Resonator, all: &[P]) -> Effects<'a> {
        let named = |p: &P| item(p, r).map_or_else(|| p.name.clone(), String::from);
        let presses = all.iter().map(|p| (named(p), *p)).collect();
        Effects { r, presses, names: HashMap::new(), out: Map::new() }
    }
    // The presses a condition of nothing but presses is met by, and the casts it is met by where the kit has none.
    fn met_by(&self, of: &Trigger) -> Option<BTreeSet<String>> {
        let presses = |is: &dyn Fn(P) -> bool| {
            let of = self.presses.iter().filter(|(_, p)| is(p));
            of.map(|(name, _)| name.clone()).collect::<Vec<_>>().into_iter()
        };
        let others = |is: &dyn Fn(Cast) -> bool| {
            let has = |cast: Cast| self.presses.iter().any(|(_, p)| p.casts(cast));
            let of = OTHERS.into_iter().filter(|&cast| is(cast) && !has(cast));
            of.map(|cast| format!("a cast of {cast:?}")).collect::<Vec<_>>()
        };
        let every = |parts: &[Trigger]| parts.iter().map(|part| self.met_by(part)).collect::<Option<Vec<_>>>();
        Some(match *of {
            Trigger::Always => presses(&|_| true).chain(others(&|_| true)).collect(),
            Trigger::Never => BTreeSet::new(),
            Trigger::Cast(casts) => presses(&|p| casts.iter().any(|&cast| p.casts(cast)))
                .chain(others(&|cast| casts.contains(&cast)))
                .collect(),
            // One the kit lists nowhere, as a bullet that only another plays, by its own name.
            Trigger::Action(actions) => {
                let apart = actions.iter().filter(|a| !self.presses.iter().any(|(_, p)| p.is(a)));
                presses(&|p| actions.iter().any(|a| p.is(a))).chain(apart.map(|a| a.press().name.clone())).collect()
            }
            // Where a press has one of its hits by them, all are.
            Trigger::Deals(rows) => {
                let deals = |p: P, by: bool| p.shots.iter().any(|s| s.mv > 0.0 && rows.contains(&s.damage) == by);
                if self.presses.iter().any(|(_, p)| deals(p, true) && deals(p, false)) {
                    return None;
                }
                presses(&|p| deals(p, true)).collect()
            }
            Trigger::SwapOut => presses(&|p| p.swap_out).chain(others(&|cast| cast == Cast::Outro)).collect(),
            Trigger::Not(part) => {
                let met = self.met_by(part)?;
                self.met_by(&Trigger::Always)?.difference(&met).cloned().collect()
            }
            Trigger::All(parts) => {
                every(parts)?.into_iter().reduce(|a, b| a.intersection(&b).cloned().collect()).unwrap_or_default()
            }
            Trigger::Any(parts) => every(parts)?.into_iter().flatten().collect(),
            _ => return None,
        })
    }
    fn trigger(&mut self, of: &Trigger) -> Value {
        if let Some(met) = self.met_by(of) {
            let always = self.met_by(&Trigger::Always).unwrap();
            return if met == always { json!("always") } else { json!({ "presses": met }) };
        }
        let refs = |this: &mut Self, of: &[E]| of.iter().map(|e| json!(this.named(e))).collect::<Value>();
        match *of {
            Trigger::Bullet(action, n) => {
                let p = action.press();
                json!({ "hit": [item(p, self.r).unwrap_or(&p.name), p.nth_hit(n)] })
            }
            Trigger::Deals(rows) => {
                let nth =
                    |p: P| p.shots.iter().enumerate().filter(|(_, s)| rows.contains(&s.damage)).map(|(nth, _)| nth);
                let hits =
                    self.presses.iter().flat_map(|(name, p)| nth(p).map(move |nth| json!({ "hit": [name, nth] })));
                json!({ "any": hits.collect::<Value>() })
            }
            Trigger::Type(tags) => json!({ "type": tags.iter().map(|&tag| tag_text(tag)).collect::<Value>() }),
            Trigger::Inflicts(of) => json!({ "inflicts": refs(self, of) }),
            Trigger::Applied(of) => json!({ "applied": refs(self, of) }),
            Trigger::Held(of) => json!({ "held": self.named(of) }),
            Trigger::Team(of) => json!({ "team": self.named(of) }),
            Trigger::Enemy(of) => json!({ "enemy": self.named(of) }),
            Trigger::Stacks(n) => json!({ "stacks": n }),
            Trigger::Active => json!("active"),
            Trigger::Works(needs) => json!({ "works": needs.iter().map(ask).collect::<Value>() }),
            Trigger::Not(part) => json!({ "not": self.trigger(part) }),
            Trigger::All(parts) => json!({ "all": self.parts(parts, true) }),
            Trigger::Any(parts) => json!({ "any": self.parts(parts, false) }),
            _ => json!("fn"),
        }
    }
    // What a list of conditions comes to, those of nothing but presses as one and the rest in an order of their own.
    fn parts(&mut self, of: &[Trigger], all: bool) -> Vec<Value> {
        let mut presses: Option<BTreeSet<String>> = None;
        let mut out = Vec::new();
        for part in of {
            match self.met_by(part) {
                Some(met) => {
                    presses = Some(match presses {
                        Some(so_far) if all => so_far.intersection(&met).cloned().collect(),
                        Some(so_far) => so_far.union(&met).cloned().collect(),
                        None => met,
                    });
                }
                None => match (part, all) {
                    (Trigger::All(parts), true) | (Trigger::Any(parts), false) => out.extend(self.parts(parts, all)),
                    _ => out.push(self.trigger(part)),
                },
            }
        }
        out.extend(presses.map(|met| json!({ "presses": met })));
        out.sort_by_key(Value::to_string);
        out
    }
    pub fn changes(&mut self, of: &[Change]) -> Value {
        of.iter()
            .map(|change| {
                let stacks = |this: &mut Self, of: &[Stacks]| -> Value {
                    of.iter().map(|one| json!([holder(one.on), this.named(one.effect), one.n])).collect()
                };
                let presses = change.plays.iter().map(|a| json!(item(a.press(), self.r).unwrap_or(&a.press().name)));
                less(json!({
                    "plays": presses.collect::<Value>(),
                    "when": self.trigger(&change.when),
                    "at": if change.at == HANDOFF { json!("handoff") } else { json!(change.at) },
                    "takes": stacks(self, change.takes),
                    "gives": stacks(self, change.gives),
                    "gains": change.gains.iter().map(|(kind, n)| json!([format!("{kind:?}"), number(*n)])).collect::<Value>(),
                    "moves": change.moves.iter().map(moved).collect::<Value>(),
                }))
            })
            .collect()
    }
    fn tick(&mut self, of: &Tick) -> Value {
        let every = match of.every {
            Every::Frames(n) => json!({ "frames": n }),
            Every::Time(time) => seconds(time),
            Every::By(_) => json!("fn"),
        };
        let fires = match of.fire {
            Fire::Play(action) => json!({ "plays": item(action.press(), self.r).unwrap_or(&action.press().name) }),
            Fire::Change(of) => self.changes(of),
            Fire::Do(_) | Fire::Now(_) => json!("fn"),
        };
        json!({
            "every": every, "first": of.first.map(seconds), "fires": fires, "hits": of.hits, "then": of.then.map(|_| "fn"),
            "spends": of.spends, "field": of.field, "owner": of.owner.map(|r| r.name),
        })
    }
    // What it writes that is not as a plain buff has it.
    pub fn fields(&mut self, e: &Effect) -> Value {
        let pays = |this: &mut Self| -> Value {
            let of = |pay: &Pay| {
                less(json!({
                    "stats": lines(pay.stats), "when": this.trigger(&pay.when), "per_stack": pay.per_stack,
                    "by": pay.by.map(|by| this.named(by)),
                }))
            };
            e.pays.iter().map(of).collect()
        };
        let converts = |this: &mut Self| -> Value {
            let of = |c: &Convert| {
                less(json!({
                    "when": this.trigger(&c.when), "from": format!("{:?}", c.from), "over": number(c.over), "step": number(c.step),
                    "per": number(c.per), "most": c.most.is_finite().then(|| number(c.most)),
                    "to": [format!("{:?}", c.to.0), tag_text(c.to.1)], "each": c.each.map(|each| this.named(each)), "late": c.late,
                }))
            };
            e.converts.iter().map(of).collect()
        };
        let ends = |this: &mut Self, of: &Trigger| match of {
            Trigger::Never => Value::Null,
            of => this.trigger(of),
        };
        let function = |is: bool| is.then_some("fn");
        let mut out = json!({
            "name": e.name,
            "rows": e.rows.iter().map(|&row| row_text(row)).collect::<BTreeSet<_>>(),
            "max_stacks": (e.max_stacks != 1).then_some(e.max_stacks),
            "duration": match e.duration {
                Duration::Frames(0) => Value::Null,
                Duration::Frames(n) => number(f64::from(n) / 60.0),
                Duration::Time(time) | Duration::Kept(time) | Duration::Pausing(time) => {
                    if time.is_some() { seconds(time) } else { Value::Null }
                }
                Duration::By(_) => json!("fn"),
            },
            "expires_by": e.expires_by,
            "pauses": e.phases() & phase::PAUSES != 0,
            "stats": lines(e.stats),
            "when": self.trigger(&e.when),
            "per_stack": e.per_stack && !e.stats.is_empty(),
            "worn": e.worn,
            "pays": pays(self),
            "retypes": e.retypes.map(|(when, tag)| json!([self.trigger(&when), tag_text(tag)])),
            "at_start": self.changes(e.at_start),
            "at_cast": self.changes(e.at_cast),
            "grants": self.changes(e.grants),
            "at_hit": self.changes(e.at_hit),
            "after_hit": self.changes(e.after_hit),
            "at_end": self.changes(e.at_end),
            "at_every_cast": self.changes(e.at_every_cast),
            "at_every_hit": self.changes(e.at_every_hit),
            "converts": converts(self),
        });
        let more = json!({
            "on_start": function(e.on_start.is_some()),
            "on_cast": function(e.on_cast.is_some()),
            "on_hit": function(e.on_hit.is_some()),
            "on_after_hit": function(e.on_after_hit.is_some()),
            "on_end": function(e.on_end.is_some()),
            "every_cast": function(e.every_cast.is_some()),
            "every_hit": function(e.every_hit.is_some()),
            "apply": function(e.apply.is_some()),
            "shows": function(!matches!(e.shows, Shows::Count)),
            "lost_at_cast": ends(self, &e.lost_at_cast),
            "lost_at_end": ends(self, &e.lost_at_end),
            "lost_on_swap": e.lost_on_swap,
            "lost_with_it": e.lost_with_it.iter().map(|of| json!(self.named(of))).collect::<Value>(),
            "barred_by": e.barred_by.map(|of| self.named(of)),
            "sleeps": e.sleeps.needs.iter().map(ask).collect::<Value>(),
            "stays": e.stays.iter().map(ask).collect::<Value>(),
            "waking": match e.sleeps.waking {
                Waking::RunsOn => Value::Null,
                Waking::Restarts => json!("restarts"),
                Waking::AtOnce => json!("at once"),
            },
            "tick": e.tick.map(|tick| self.tick(&tick)),
        });
        out.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
        less(out)
    }
    // What it goes by here, with all it leads to beside it.
    pub fn named(&mut self, e: E) -> String {
        if let Some(name) = self.names.get(&ptr::from_ref(e)) {
            return name.clone();
        }
        let rows = e.rows.iter().map(|&row| row_text(row)).collect::<Vec<_>>().join(", ");
        let mut name = format!("{} [{rows}]", e.name);
        while self.names.values().any(|of| *of == name) {
            name.push('\'');
        }
        self.names.insert(ptr::from_ref(e), name.clone());
        let fields = self.fields(e);
        self.out.insert(name.clone(), fields);
        name
    }
    pub fn all(self) -> Value {
        Value::Object(self.out)
    }
}
fn holder(of: Holder) -> &'static str {
    match of {
        Holder::Own => "own",
        Holder::Team => "team",
        Holder::Each => "each",
        Holder::Enemy => "enemy",
        Holder::Next => "next",
        Holder::Qte => "qte",
        Holder::Actor => "actor",
        Holder::QteTeam => "qte team",
    }
}
fn moved(of: &BarMove) -> Value {
    match of {
        BarMove::Each(bar, n, each) => json!([format!("{bar:?}"), number(*n), format!("{each:?}")]),
        BarMove::Set(bar, to) => json!([format!("{bar:?}"), number(*to)]),
    }
}
fn ask(of: &Ask) -> Value {
    let rows = |rows: Rows| rows.iter().map(|&row| row_text(row)).collect::<BTreeSet<_>>();
    let what = match of.what {
        Asks::OnField => json!("on field"),
        Asks::OffField => json!("off field"),
        Asks::Any(of) => json!({ "any": rows(of) }),
        Asks::Every(of) => json!({ "every": rows(of) }),
        Asks::NoneOf(of) => json!({ "none": rows(of) }),
        Asks::NotEvery(of) => json!({ "not every": rows(of) }),
    };
    if of.of_giver { json!({ "giver": what }) } else { what }
}
// Without what is as a plain one has it.
fn less(mut of: Value) -> Value {
    let is_plain = |v: &Value| match v {
        Value::Null | Value::Bool(false) => true,
        Value::Array(of) => of.is_empty(),
        Value::String(of) => of.is_empty() || of == "always",
        Value::Number(n) => n.as_f64() == Some(0.0),
        _ => false,
    };
    of.as_object_mut().unwrap().retain(|_, v| !is_plain(v));
    of
}
