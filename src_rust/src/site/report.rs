use serde_json::{Value, json};

use super::pack::number;
use super::scored::substat_values;
use crate::engine::action::{NEVER, P, Shot, Timing};
use crate::engine::fight::{Fight, Part, Played, Wait};
use crate::engine::frames::Kind;
use crate::engine::gauges::Bars;
use crate::engine::gear::G;
use crate::engine::mechanics::TUNE_BREAK;
use crate::engine::stats::{Input, Position};
use crate::engine::trace::{Moment, Moved, Pressed, Rosters, Shown, Source, Trace, When};
use crate::solve::loadout::Pick;
use crate::solve::team::{Build, Run};

// Everything said more than once, by its place in a list.
#[derive(Default)]
struct Said {
    texts: Vec<String>,
    presses: Vec<P>,
}
impl Said {
    fn text(&mut self, of: &str) -> usize {
        self.texts.iter().position(|text| text == of).unwrap_or_else(|| {
            self.texts.push(of.into());
            self.texts.len() - 1
        })
    }
    fn press(&mut self, of: P) -> usize {
        self.presses.iter().position(|p| std::ptr::eq(*p, of)).unwrap_or_else(|| {
            self.presses.push(of);
            self.presses.len() - 1
        })
    }
    fn source(&mut self, of: &Source) -> [Value; 2] {
        [json!(self.text(&of.name)), json!(of.owner)]
    }
}
fn numbers(of: &[f64]) -> Value {
    of.iter().map(|&n| number(n)).collect()
}

// One line of the log: a press, the stages of a move, or all that one field or one repeating summon dealt.
struct Line {
    name: String,
    // Everything it opens into, and those of them it adds up.
    parts: Vec<usize>,
    rows: Vec<usize>,
    shown: usize,
    // Queued while the stages above it played.
    spills: bool,
    field: Option<usize>,
    sums_field: bool,
}

struct Report<'a> {
    f: &'a Fight,
    trace: &'a Trace,
    // Each press's cast and hits, in order.
    moments: Vec<Vec<usize>>,
}

const HALF: f64 = 1e-9;
fn wait_name(wait: &Wait) -> String {
    format!("Wait {:.2}s for {}", wait.frames as f64 / 60.0, wait.why)
}
// Energy, Concerto, the three Forte bars and Offtune.
const SHOWN: usize = Kind::Offtune as usize + 1;
// What a moment did to the bars: a gain on one below 0 starts from 0.
fn moved(m: &Moment) -> Bars {
    let of = |(before, after): (f64, f64)| if before < 0.0 && after > before { after } else { after - before };
    Bars(std::array::from_fn(|k| of((m.before.0[k], m.after.0[k]))))
}

impl<'a> Report<'a> {
    fn new(f: &'a Fight, trace: &'a Trace) -> Report<'a> {
        let mut moments = vec![Vec::new(); f.rows.len()];
        for (seq, m) in trace.moments.iter().enumerate() {
            moments[m.row].push(seq);
        }
        Report { f, trace, moments }
    }
    fn press(&self, row: usize) -> &Pressed {
        &self.trace.presses[row]
    }
    fn of(&self, row: usize) -> impl Iterator<Item = &'a Moment> {
        let trace = self.trace;
        self.moments[row].iter().map(move |&seq| &trace.moments[seq])
    }
    fn name(&self, row: usize) -> String {
        self.press(row).wait.as_ref().map_or_else(|| self.f.rows[row].press.name.clone(), wait_name)
    }

    // The bars before and after each press, and which of them came up short: as if every press landed whole, in the
    // order they were cast, whenever its hits came.
    fn bars(&self) -> Vec<(Bars, Bars, [bool; SHOWN])> {
        let rows = 0..self.f.rows.len();
        let late: Vec<usize> = rows.clone().filter(|&row| self.moments[row].len() > 1).collect();
        let settled = |row: usize| {
            let (seq, who) = (self.moments[row][0], self.f.rows[row].who);
            let mut before = self.trace.moments[seq].before;
            for &other in late.iter().filter(|&&other| self.moments[other][0] < seq) {
                let same = self.f.rows[other].who == who;
                for &step in self.moments[other].iter().filter(|&&step| step > seq) {
                    let by = moved(&self.trace.moments[step]);
                    (0..SHOWN).filter(|&k| same || k == SHOWN - 1).for_each(|k| before.0[k] += by.0[k]);
                }
            }
            for &bar in &self.f.rows[row].press.empties {
                before[bar] = before[bar].max(0.0);
            }
            let (mut after, mut short) = (before, [false; SHOWN]);
            for by in self.of(row).map(moved) {
                for ((n, by), short) in after.0.iter_mut().zip(by.0).zip(&mut short) {
                    *n = if by > 0.0 { n.max(0.0) } else { *n } + by;
                    *short |= by != 0.0 && *n < -HALF;
                }
            }
            (before, after, short)
        };
        rows.map(settled).collect()
    }

    // `Move 1` to `("Move", 1)`.
    fn stage(&self, row: usize) -> Option<(&'static str, u32)> {
        let (played, press) = (&self.f.rows[row], self.press(row));
        if played.queued || press.triggered || press.wait.is_some() {
            return None;
        }
        let (stem, last) = played.press.action.label.rsplit_once(' ')?;
        Some((stem, last.parse().ok().filter(|n| *n < 10)?))
    }
    // A press by itself, or the stages of one move pressed in a row with what they queued themselves.
    fn line(&self, rows: &[usize], taken: &mut [bool]) -> Vec<Line> {
        let head = rows[0];
        let alone = |row, spills| Line {
            name: self.name(row),
            parts: vec![],
            rows: vec![row],
            shown: row,
            spills,
            field: None,
            sums_field: false,
        };
        let same_member = |row: usize| self.f.rows[row].who == self.f.rows[head].who;
        let own = |row: usize, stages: &[usize]| {
            let by = self.press(row).by.as_ref();
            same_member(row) && by.is_some_and(|(by, _)| stages.iter().any(|&s| self.f.rows[s].press.name == by.name))
        };
        let Some((stem, mut last)) = self.stage(head) else { return vec![alone(head, false)] };
        let (mut stages, mut own_rows, mut spilled) = (vec![head], Vec::new(), Vec::new());
        let (mut parts, mut between) = (vec![head], Vec::new());
        for (at, &row) in rows.iter().enumerate().skip(1) {
            if taken[at] {
                continue;
            }
            if self.f.rows[row].queued {
                between.push((at, row));
            } else if self.stage(row) == Some((stem, last + 1)) && same_member(row) {
                for (at, row) in between.drain(..) {
                    taken[at] = true;
                    parts.push(row);
                    if own(row, &stages) { own_rows.push(row) } else { spilled.push(row) }
                }
                taken[at] = true;
                (stages, last) = ([stages, vec![row]].concat(), last + 1);
                parts.push(row);
            } else {
                break;
            }
        }
        if stages.len() == 1 {
            return vec![alone(head, false)];
        }
        for (at, row) in between.into_iter().filter(|&(_, row)| own(row, &stages)) {
            taken[at] = true;
            parts.push(row);
            own_rows.push(row);
        }
        let first = self.name(head);
        let digits: String =
            (0..stages.len() as u32).map(|n| (last + 1 + n - stages.len() as u32).to_string()).collect();
        let name = format!("{}{digits}", &first[..first.len() - 1]);
        let shown = *stages.last().unwrap();
        let all = Line { name, parts, rows: [stages, own_rows].concat(), shown, ..alone(head, false) };
        std::iter::once(all).chain(spilled.into_iter().map(|row| alone(row, true))).collect()
    }
    // The same summon or tick over and over reads as one.
    fn joined(&self, lines: Vec<Line>) -> Vec<Line> {
        let repeats = |a: &Line, b: &Line| {
            let loose = |l: &Line| l.parts.is_empty() && self.press(l.shown).triggered && !self.is_field(l.shown);
            let (x, y) = (&self.f.rows[a.shown], &self.f.rows[b.shown]);
            loose(a) && loose(b) && a.spills == b.spills && x.who == y.who && std::ptr::eq(x.press, y.press)
        };
        let mut out: Vec<Vec<Line>> = Vec::new();
        for line in lines {
            match out.last_mut().filter(|run| repeats(&run[0], &line)) {
                Some(run) => run.push(line),
                None => out.push(vec![line]),
            }
        }
        let join = |mut run: Vec<Line>| {
            if run.len() == 1 {
                return run.pop().unwrap();
            }
            let rows: Vec<usize> = run.iter().map(|l| l.shown).collect();
            let name = format!("{} x{}", run[0].name, run.len());
            Line { name, parts: rows.clone(), shown: *rows.last().unwrap(), rows, ..run.pop().unwrap() }
        };
        out.into_iter().map(join).collect()
    }
    // Up from the start of the fight, so no press laid it.
    fn is_innate(&self, gear: G) -> bool {
        let given = self.f.members.iter().flat_map(|m| m.resonator.gear.at_start).flat_map(|c| c.gives);
        given.into_iter().any(|g| std::ptr::eq(g.gear, gear))
    }
    fn is_field(&self, row: usize) -> bool {
        self.f.rows[row].press.action.field
    }
    fn field(&self, line: &Line) -> Option<G> {
        let of = |row: usize| self.press(row).by.as_ref().filter(|_| self.is_field(row)).map(|(_, gear)| *gear);
        let first = of(line.shown)?;
        line.rows.iter().all(|&row| of(row).is_some_and(|gear| std::ptr::eq(gear, first))).then_some(first)
    }
    // All of a field's hits in one line.
    fn sum(&self, field: usize, rows: &[usize]) -> Line {
        let name = self.name(rows[0]);
        let by = self.press(rows[0]).by.as_ref().map_or("", |(by, _)| &by.name);
        let of = if rows.iter().all(|&row| self.name(row) == name) { &name } else { by };
        Line {
            name: format!("{of} x{}", rows.len()),
            parts: rows.into(),
            rows: rows.into(),
            shown: rows[0],
            spills: false,
            field: Some(field),
            sums_field: true,
        }
    }
    // What a field dealt goes under the press that laid it as well, added up.
    fn with_fields(&self, mut sections: Vec<Vec<Line>>) -> Vec<Vec<Line>> {
        struct Field {
            gear: G,
            press: P,
            // The line that laid it, or else its section.
            laid_at: Result<usize, usize>,
            under: usize,
            rows: Vec<usize>,
        }
        let mut fields: Vec<Field> = Vec::new();
        let mut put_up: Vec<(G, usize)> = Vec::new();
        for (at, line) in sections.iter_mut().flatten().enumerate() {
            if let Some(gear) = self.field(line) {
                let Played { press, section, .. } = self.f.rows[line.shown];
                let laid = put_up.iter().rev().find(|(of, _)| std::ptr::eq(*of, gear));
                let laid_at = laid.map(|&(_, at)| at).ok_or(section);
                let same =
                    |f: &Field| f.laid_at == laid_at && (std::ptr::eq(f.gear, gear) || std::ptr::eq(f.press, press));
                let known = fields.iter().position(same).unwrap_or_else(|| {
                    fields.push(Field { gear, press, laid_at, under: laid_at.unwrap_or(at), rows: Vec::new() });
                    fields.len() - 1
                });
                line.field = Some(known);
                fields[known].rows.extend(&line.rows);
            }
            // A press lays what its own gear plays.
            put_up.extend(line.rows.iter().map(|&row| (&self.f.rows[row].press.action.gear, at)));
            let moments = line.rows.iter().flat_map(|&row| self.of(row));
            let laid = moments.flat_map(|m| &m.put_up).filter(|&&gear| !self.is_innate(gear));
            put_up.extend(laid.map(|&gear| (gear, at)));
        }
        let mut at = 0;
        let mut placed = |line: Line| {
            let under = fields.iter().enumerate().filter(|(_, f)| f.under == at);
            // One nothing in the fight laid goes ahead of its first hit.
            let (mut out, behind): (Vec<Line>, Vec<Line>) =
                under.map(|(k, f)| self.sum(k, &f.rows)).partition(|sum| sum.field == line.field);
            at += 1;
            out.push(line);
            out.extend(behind);
            out
        };
        sections.into_iter().map(|lines| lines.into_iter().flat_map(&mut placed).collect()).collect()
    }
    fn lines(&self) -> Vec<Vec<Line>> {
        let mut sections: Vec<Vec<usize>> = Vec::new();
        for (row, played) in self.f.rows.iter().enumerate().filter(|(row, _)| !self.f.past_end.contains(row)) {
            sections.resize(sections.len().max(played.section + 1), Vec::new());
            sections[played.section].push(row);
        }
        let lines = |rows: Vec<usize>| {
            let mut taken = vec![false; rows.len()];
            let mut out = Vec::new();
            for at in 0..rows.len() {
                if !taken[at] {
                    out.extend(self.line(&rows[at..], &mut taken[at..]));
                }
            }
            self.joined(out)
        };
        self.with_fields(sections.into_iter().map(lines).collect())
    }

    fn held(&self, of: &Rosters, said: &mut Said) -> Value {
        let mut one = |h: &Shown| {
            let [name, owner] = said.source(&h.by);
            json!([name, owner, h.left, h.tick])
        };
        of.iter().map(|pool| pool.iter().map(&mut one).collect::<Value>()).collect()
    }
    fn row(&self, row: usize, bars: &(Bars, Bars, [bool; SHOWN]), said: &mut Said) -> Value {
        let (played, press) = (&self.f.rows[row], self.press(row));
        let gain = |m: &Moved, said: &mut Said| {
            let when = match m.when {
                When::Cast => "cast",
                When::Hit => "hit",
                When::Between => "between",
                When::Shared => "shared",
            };
            let [name, owner] = said.source(&m.by);
            json!([name, owner, when, m.at, numbers(&m.gain.0[..=SHOWN])])
        };
        let moved: Vec<Value> = self.of(row).flat_map(|m| &m.moved).map(|m| gain(m, said)).collect();
        // The stats of its last hit that dealt anything: a marker behind it changes none of them.
        let landed = |m: &&Moment| matches!(m.part, Part::Hit(_)) || m.dealt.is_some();
        let paid = self.of(row).filter(landed).filter(|m| m.mv > 0.0).last().or(self.of(row).last()).unwrap();
        let hits: Vec<Value> = self
            .of(row)
            .filter_map(|m| {
                let bullet = if let Part::Hit(n) = m.part { n } else { 0 };
                let hit = m.dealt.as_ref()?;
                let [average, plain, crit] = [hit.average(), hit.plain(), hit.crit()].map(number);
                Some(json!([bullet, m.real, m.game, number(m.mv), average, plain, crit]))
            })
            .collect();
        let lines: Vec<Value> = paid
            .paid
            .iter()
            .map(|p| {
                let ([name, owner], (stat, value, tag)) = (said.source(&p.by), p.line);
                json!([name, owner, stat as usize, tag.0, number(value)])
            })
            .collect();
        let end = played.at + press.frames;
        let mut out = json!({
            "press": said.press(played.press),
            "who": played.who,
            "from": if played.press.is(&TUNE_BREAK) { self.f.team() } else { played.who },
            "at": played.at,
            "game": press.game,
            "frames": press.frames,
            "frozen": self.f.clock.frozen_within(played.at, end),
            "active": press.active,
            "opens": press.opens,
            "triggered": press.triggered,
            "before": numbers(&bars.0.0[..SHOWN]),
            "after": numbers(&bars.1.0[..SHOWN]),
            "short": bars.2,
            "moved": moved,
            "hits": hits,
            "word": paid.stats.word,
            "stats": numbers(&paid.stats.of),
            "paid": lines,
            "held": self.held(press.held.as_ref().unwrap_or(&paid.held), said),
        });
        if let Some(wait) = &press.wait {
            out["wait"] = json!(wait_name(wait));
        }
        if let Some((by, _)) = &press.by {
            out["by"] = said.source(by).into_iter().collect();
        }
        if let Some(cut) = press.cut {
            let into = (cut.into != Input::None).then(|| format!("{:?}", cut.into));
            let timing = (cut.timing != Timing::Implied).then(|| format!("{:?}", cut.timing));
            out["cut"] = json!([cut.at, cut.delay, into, timing]);
        }
        out
    }
}

fn bullet(s: &Shot) -> Value {
    json!({ "at": s.at, "commit": s.commit, "mv": number(s.mv), "gives": numbers(&s.gives.0[..SHOWN]), "word": s.word })
}
// What the site says of a press wherever it is played.
fn pressed(p: P) -> Value {
    let a = p.action;
    let known = |frame: i32| (frame < NEVER).then_some(frame);
    let span = |(from, frames): (i32, i32)| (frames > 0).then_some([from, from + frames]);
    let inputs: Vec<String> = std::iter::once(&p.input).chain(a.also).map(|input| format!("{input:?}")).collect();
    let empties = [Kind::Forte1, Kind::Forte2, Kind::Forte3].map(|bar| p.empties.contains(&bar));
    let mut gives = p.gives;
    gives[Kind::Offtune] += gives[Kind::DirectOfftune];
    json!({
        "name": p.name,
        "inputs": inputs,
        "node": format!("{:?}", a.node()),
        "cast": format!("{:?}", p.cast),
        "subcast": format!("{:?}", a.subcast),
        "scaling": format!("{:?}", a.scaling),
        "pace": format!("{:?}", p.pace),
        "field": a.field,
        "gives": numbers(&gives.0[..SHOWN]),
        "empties": empties,
        "bullets": p.shots.iter().map(bullet).collect::<Vec<_>>(),
        "ends": (p.end_position != Position::Any).then(|| format!("{:?}", p.end_position)),
        "castPriority": Some(p.cast_priority).filter(|&n| n != 0),
        "animPriority": p.anim_priority,
        "chainFrame": known(p.chain_frame),
        "breakPoint": known(p.break_point),
        "endSkill": p.end_skill,
        "opensAt": p.opens_at(),
        "cutFrame": p.cut_frame,
        "blocks": {
            "swap": p.swap, "morph": p.morph, "arrival": p.arrival, "input": p.common, "dodge": p.dodge,
            "tuneBreak": p.tune_break,
        },
        "outroBuff": p.qte_frames,
        "timeStop": span(p.timestop),
        "motionStop": span(p.motion_stop),
    })
}

// The constant ER a member wears and the least that fills every Liberation, with what filled the one that asks for it.
fn energy(f: &Fight, trace: &Trace, who: usize, (worn, need): (f64, f64)) -> Value {
    let m = &f.members[who];
    let supplied = m.regen.tightest(m.resonator.max_energy).map(|at| &trace.supplied[who][at]);
    let filled = supplied.map(|by| {
        let [hits, flat, spent] = [by.hits, by.flat, by.spent].map(number);
        json!({ "hits": hits, "flat": flat, "shared": numbers(&by.shared), "spent": spent })
    });
    json!({ "worn": number(worn), "need": number(need), "filled": filled })
}

// A traced fight, press by press.
pub fn report(run: &Run, team: &[Build]) -> Value {
    let f = run.traced.as_ref().expect("a traced run");
    let trace = f.trace.as_ref().expect("a traced fight");
    let report = Report::new(f, trace);
    let mut said = Said::default();
    let bars = report.bars();
    let rows: Vec<Value> = (0..f.rows.len()).map(|row| report.row(row, &bars[row], &mut said)).collect();
    let line = |l: &Line| {
        json!({
            "name": l.name, "parts": l.parts, "rows": l.rows, "shown": l.shown, "spills": l.spills, "field": l.field,
            "sumsField": l.sums_field,
        })
    };
    let sections: Vec<Vec<Value>> = report.lines().iter().map(|lines| lines.iter().map(line).collect()).collect();
    // How many ER rolls each takes, on their substats and on high ones.
    let rolls = |(&(of, pick), &(_, need)): (&Build, &(f64, f64))| {
        json!([false, true].map(|high_subs| Pick { high_subs, ..pick }.er_rolls(of, need)))
    };
    let value = |&(_, value, damage): &_| json!([number(value), number(damage)]);
    let substats = substat_values(f, run, team);
    json!({
        "erRolls": team.iter().zip(&run.er).map(rolls).collect::<Value>(),
        "substats": substats.iter().map(|own| own.iter().map(value).collect::<Value>()).collect::<Value>(),
        "members": f.members.iter().map(|m| m.resonator.name).collect::<Vec<_>>(),
        "energy": run.er.iter().enumerate().map(|(who, &er)| energy(f, trace, who, er)).collect::<Value>(),
        "presses": said.presses.iter().map(|p| pressed(p)).collect::<Vec<_>>(),
        "texts": said.texts,
        "rows": rows,
        "sections": sections,
    })
}
