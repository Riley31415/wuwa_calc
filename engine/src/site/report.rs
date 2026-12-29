use std::collections::HashMap;

use super::json::{self, Each, IfAny, Json, Number, Say, json};
use super::scored::substat_values;
use crate::engine::action::{NEVER, P, Shot, Timing};
use crate::engine::effect::{Duration, E, Rows, row_text};
use crate::engine::fight::{Fight, Part, Played, Wait};
use crate::engine::frames::Kind;
use crate::engine::gauges::Bars;
use crate::engine::mechanics::TUNE_BREAK;
use crate::engine::stats::{Input, Position};
use crate::engine::time::Time;
use crate::engine::trace::{Moment, Moved, Name, Pressed, Rosters, Shown, Source, Trace, When};
use crate::solve::loadout::Pick;
use crate::solve::team::{Build, Run};

// Everything said more than once, by its place in a list.
#[derive(Default)]
struct Said {
    texts: Vec<String>,
    // The game's rows behind each text, where what it names has any.
    game_rows: Vec<Rows>,
    known: HashMap<Name, usize>,
    presses: Vec<P>,
}
impl Said {
    fn text(&mut self, of: &Name) -> usize {
        if let Some(&place) = self.known.get(of) {
            return place;
        }
        let name = of.to_string();
        let place = self.texts.iter().position(|text| *text == name).unwrap_or_else(|| {
            self.texts.push(name);
            self.texts.len() - 1
        });
        self.known.insert(of.clone(), place);
        place
    }
    fn press(&mut self, of: P) -> usize {
        self.presses.iter().position(|p| std::ptr::eq(*p, of)).unwrap_or_else(|| {
            self.presses.push(of);
            self.presses.len() - 1
        })
    }
    fn source(&mut self, of: &Source) -> (usize, Option<usize>) {
        let place = self.text(&of.name);
        self.game_rows.resize(self.texts.len(), &[]);
        if self.game_rows[place].is_empty() {
            self.game_rows[place] = of.rows;
        }
        (place, of.owner)
    }
}
fn numbers(of: &[f64]) -> impl Say + '_ {
    Each(of.iter().map(|&n| Number(n)))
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

fn gain<'a>(m: &'a Moved, said: &mut Said) -> impl Say + use<'a> {
    let when = match m.when {
        When::Cast => "cast",
        When::Hit => "hit",
        When::Between => "between",
        When::Shared => "shared",
    };
    let (name, owner) = said.source(&m.by);
    json!([name, owner, when, m.at, numbers(&m.gain.0[..=SHOWN])])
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
// `Move 1 (Hold)` to `("Move 1", " (Hold)")`.
fn noted(name: &str) -> (&str, &str) {
    let note = name.strip_suffix(')').and_then(|name| name.rfind(" ("));
    name.split_at(note.unwrap_or(name.len()))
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

    // `Move 1` to `("Move", 1)`, whatever its note.
    fn stage(&self, row: usize) -> Option<(&'static str, u32)> {
        let (played, press) = (&self.f.rows[row], self.press(row));
        if played.queued || press.triggered || press.wait.is_some() {
            return None;
        }
        let (stem, last) = noted(played.press.action.label).0.rsplit_once(' ')?;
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
            same_member(row)
                && by.is_some_and(|(by, _)| stages.iter().any(|&s| self.f.rows[s].press.name == by.name.to_string()))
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
        let (first, _) = noted(&first);
        let mut notes: Vec<&str> = Vec::new();
        for &row in &stages {
            let note = noted(self.f.rows[row].press.action.label).1;
            if !note.is_empty() && !notes.contains(&note) {
                notes.push(note);
            }
        }
        let note = notes.concat().replace(") (", ", ");
        let digits: String =
            (0..stages.len() as u32).map(|n| (last + 1 + n - stages.len() as u32).to_string()).collect();
        let name = format!("{}{digits}{note}", &first[..first.len() - 1]);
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
    fn is_field(&self, row: usize) -> bool {
        self.f.rows[row].press.action.field
    }
    fn field(&self, line: &Line) -> Option<E> {
        let of = |row: usize| self.press(row).by.as_ref().filter(|_| self.is_field(row)).map(|(_, effect)| *effect);
        let first = of(line.shown)?;
        line.rows.iter().all(|&row| of(row).is_some_and(|effect| std::ptr::eq(effect, first))).then_some(first)
    }
    // All of a field's hits in one line.
    fn sum(&self, field: usize, rows: &[usize]) -> Line {
        let name = self.name(rows[0]);
        let by = self.press(rows[0]).by.as_ref().map_or(String::new(), |(by, _)| by.name.to_string());
        let of = if rows.iter().all(|&row| self.name(row) == name) { &name } else { &by };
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
            effect: E,
            press: P,
            // The line that laid it, or else its section.
            laid_at: Result<usize, usize>,
            under: usize,
            rows: Vec<usize>,
        }
        let mut fields: Vec<Field> = Vec::new();
        let mut put_up: Vec<(E, usize)> = Vec::new();
        for (at, line) in sections.iter_mut().flatten().enumerate() {
            if let Some(effect) = self.field(line) {
                let Played { press, section, .. } = self.f.rows[line.shown];
                let laid = put_up.iter().rev().find(|(of, _)| std::ptr::eq(*of, effect));
                let laid_at = laid.map(|&(_, at)| at).ok_or(section);
                let same = |f: &Field| {
                    f.laid_at == laid_at && (std::ptr::eq(f.effect, effect) || std::ptr::eq(f.press, press))
                };
                let known = fields.iter().position(same).unwrap_or_else(|| {
                    fields.push(Field { effect, press, laid_at, under: laid_at.unwrap_or(at), rows: Vec::new() });
                    fields.len() - 1
                });
                line.field = Some(known);
                fields[known].rows.extend(&line.rows);
            }
            // A press lays what its own effect plays.
            put_up.extend(line.rows.iter().map(|&row| (&self.f.rows[row].press.action.effect, at)));
            let moments = line.rows.iter().flat_map(|&row| self.of(row));
            // One that stands for good is nobody's to lay again.
            let passing = |effect: &&E| effect.tick.is_some() || !matches!(effect.duration, Duration::Frames(0));
            put_up.extend(moments.flat_map(|m| &m.put_up).filter(passing).map(|&effect| (effect, at)));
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

    fn held(&self, of: &Rosters, said: &mut Said) -> Json {
        let mut one = |h: &Shown| {
            let (name, owner) = said.source(&h.by);
            let (left, tick) = (h.left.in_units(), h.tick.map(Time::in_units));
            json!([name, owner, left, tick])
        };
        Each(of.iter().map(|pool| Each(pool.iter().map(&mut one)).json())).json()
    }
    fn row(&self, row: usize, bars: &(Bars, Bars, [bool; SHOWN]), said: &mut Said) -> Json {
        let (played, press) = (&self.f.rows[row], self.press(row));
        let moved = Each(self.of(row).flat_map(|m| &m.moved).map(|m| gain(m, said))).json();
        // The stats of its last hit that dealt anything: a marker behind it changes none of them.
        let landed = |m: &&Moment| matches!(m.part, Part::Hit(_)) || m.dealt.is_some();
        let paid = self.of(row).filter(landed).filter(|m| m.mv > 0.0).last().or(self.of(row).last()).unwrap();
        let hits = Each(self.of(row).filter_map(|m| {
            let bullet = if let Part::Hit(n) = m.part { n } else { 0 };
            let hit = m.dealt.as_ref()?;
            let [average, plain, crit] = [hit.average(), hit.plain(), hit.crit()].map(Number);
            Some(json!([bullet, m.real, m.game, Number(m.mv), average, plain, crit]))
        }));
        let lines = Each(paid.paid.iter().map(|p| {
            let ((name, owner), (stat, value, tag)) = (said.source(&p.by), p.line);
            json!([name, owner, stat as usize, tag.0, Number(value)])
        }))
        .json();
        let end = played.at + press.frames;
        let pressed = said.press(played.press);
        let held = self.held(press.held.as_ref().unwrap_or(&paid.held), said);
        let by = press.by.as_ref().map(|(by, _)| said.source(by)).map(|(name, owner)| json!([name, owner]));
        let cut = press.cut.map(|cut| {
            let into = (cut.into != Input::None).then(|| format!("{:?}", cut.into));
            let timing = (cut.timing != Timing::Implied).then(|| format!("{:?}", cut.timing));
            json!([cut.at, cut.delay, into, timing])
        });
        json!({
            "active": press.active,
            "after": numbers(&bars.1.0[..SHOWN]),
            "at": played.at,
            "before": numbers(&bars.0.0[..SHOWN]),
            "by": IfAny(by),
            "cut": IfAny(cut),
            "frames": press.frames,
            "from": if played.press.is(&TUNE_BREAK) { self.f.team() } else { played.who },
            "frozen": self.f.clock.frozen_within(played.at, end),
            "game": press.game,
            "held": held,
            "hits": hits,
            "moved": moved,
            "opens": press.opens,
            "paid": lines,
            "press": pressed,
            "short": bars.2,
            "stats": numbers(&paid.stats.of),
            "triggered": press.triggered,
            "wait": IfAny(press.wait.as_ref().map(wait_name)),
            "who": played.who,
            "word": paid.stats.word,
        })
        .json()
    }
}

fn bullet(s: &Shot) -> impl Say {
    json!({ "at": s.at, "commit": s.commit, "gives": numbers(&s.gives.0[..SHOWN]), "mv": Number(s.mv), "word": s.word })
}
// What the site says of a press wherever it is played.
fn pressed(p: P) -> impl Say {
    let a = p.action;
    let known = |frame: i32| (frame < NEVER).then_some(frame);
    let span = |(from, frames): (i32, i32)| (frames > 0).then_some([from, from + frames]);
    let others = a.also.iter().filter(|&&input| input != p.input);
    let inputs: Vec<String> = std::iter::once(&p.input).chain(others).map(|input| format!("{input:?}")).collect();
    let empties = [Kind::Forte1, Kind::Forte2, Kind::Forte3].map(|bar| p.empties.contains(&bar));
    let mut gives = p.gives;
    gives[Kind::Offtune] += gives[Kind::DirectOfftune];
    let blocks = json!({
        "arrival": p.arrival, "dodge": p.dodge, "echo": p.echo, "input": p.common, "jump": p.jump, "morph": p.morph,
        "swap": p.swap, "tuneBreak": p.tune_break,
    });
    json!({
        "animPriority": Each(p.anim_priority.iter().map(|&(from, priority)| [from, priority])),
        "blocks": blocks,
        "breakPoint": known(p.break_point),
        "bullets": Each(p.shots.iter().map(bullet)),
        "cast": format!("{:?}", p.cast),
        "castPriority": Some(p.cast_priority).filter(|&n| n != 0),
        "chainFrame": known(p.chain_frame),
        "cutFrame": p.cut_frame,
        "empties": empties,
        "endSkill": p.end_skill,
        "ends": (p.end_position != Position::Any).then(|| format!("{:?}", p.end_position)),
        "field": a.field,
        "gives": Each(gives.0.into_iter().take(SHOWN).map(Number)),
        "inputs": inputs,
        "motionStop": span(p.motion_stop),
        "name": &p.name,
        "node": format!("{:?}", a.node()),
        "opensAt": p.opens_at(),
        "outroBuff": p.qte_frames,
        "pace": format!("{:?}", p.pace),
        "scaling": format!("{:?}", p.scaling()),
        "subcast": format!("{:?}", a.subcast),
        "timeStop": span(p.timestop),
    })
}

// The constant ER a member wears and the least that fills every Liberation, with what filled the one that asks for it.
fn energy(f: &Fight, trace: &Trace, who: usize, (worn, need): (f64, f64)) -> Json {
    let m = &f.members[who];
    let supplied = m.regen.tightest(m.resonator.max_energy()).map(|at| &trace.supplied[who][at]);
    let filled = supplied.map(|by| {
        let [hits, flat, spent] = [by.hits, by.flat, by.spent].map(Number);
        json!({ "flat": flat, "hits": hits, "shared": numbers(&by.shared), "spent": spent })
    });
    json!({ "filled": filled, "need": Number(need), "worn": Number(worn) }).json()
}

// A traced fight, press by press.
pub fn report(run: &Run, team: &[Build], score: Json) -> Json {
    let f = run.traced.as_ref().expect("a traced run");
    let trace = f.trace.as_ref().expect("a traced fight");
    let report = Report::new(f, trace);
    let mut said = Said::default();
    let bars = report.bars();
    let rows = Each((0..f.rows.len()).map(|row| report.row(row, &bars[row], &mut said))).json();
    let line = |l: &Line| {
        json!({
            "field": l.field, "name": &l.name, "parts": &l.parts, "rows": &l.rows, "shown": l.shown,
            "spills": l.spills, "sumsField": l.sums_field,
        })
        .json()
    };
    let sections = Each(report.lines().iter().map(|lines| Each(lines.iter().map(line)).json())).json();
    // How many ER rolls each takes, on their substats and on high ones.
    let rolls = |(&(of, pick), &(_, need)): (&Build, &(f64, f64))| {
        [false, true].map(|high_subs| Pick { high_subs, ..pick }.er_rolls(of, need))
    };
    let value = |&(_, value, damage): &_| [Number(value), Number(damage)];
    let substats = substat_values(f, run, team);
    json!({
        "energy": Each(run.er.iter().enumerate().map(|(who, &er)| energy(f, trace, who, er))),
        "erRolls": Each(team.iter().zip(&run.er).map(rolls)),
        "gameRows": Each(said.game_rows.iter().map(|rows| Each(rows.iter().map(|&row| row_text(row))))),
        "members": Each(f.members.iter().map(|m| m.resonator.name)),
        "presses": Each(said.presses.iter().map(|p| pressed(p))),
        "rows": rows,
        "score": score,
        "sections": sections,
        "substats": Each(substats.iter().map(|own| Each(own.iter().map(value)))),
        "texts": &said.texts,
    })
    .json()
}
