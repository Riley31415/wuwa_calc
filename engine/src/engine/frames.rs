use super::action::{HOLD_BUFFER, NEVER, Need};
use super::height::{Flight, Knot, LEVEL};
use super::stamina::Rate;
use super::stats::*;
use super::time::Time;
use super::title::{Title, UNNAMED};

// The bars of a member, then what fills others'.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Energy,
    Concerto,
    Forte1,
    Forte2,
    Forte3,
    // What the actor's buildup stats scale.
    Offtune,
    DirectOfftune,
    Forte4,
    Stamina,
    Heal,
    None,
}

#[derive(Clone, Copy)]
pub struct Hit {
    pub at: i32,
    pub commit: i32,
    // The frame it is picked on, where a bar picks it: as it is let go, unless the kit says otherwise.
    pub asked: i32,
    pub mv: f64,
    // The game's row its damage is by.
    pub damage: u64,
    pub element: Tag,
    pub kind: Tag,
    pub subtype: Tag,
    pub scaling: Scaling,
    pub gives: &'static [(Kind, f64)],
}
// One montage of the game's, as the data export writes it to `data/`.
#[derive(Clone, Copy)]
pub struct Play {
    // The skill's id and the montage, as the data names it.
    pub key: &'static str,
    // What the game's text calls it, as the data export has it.
    pub name: Title,
    // `Any` where the game names none: the kit does.
    pub cast: Cast,
    pub button: Input,
    pub cast_priority: i32,
    pub cooldown: Option<Time>,
    pub chain_frame: Option<i32>,
    pub break_point: Option<i32>,
    pub end_skill: i32,
    pub field_frames: Option<i32>,
    pub qte_frames: Option<i32>,
    pub anim_priority: &'static [(i32, i32)],
    pub swap: i32,
    pub input: i32,
    pub dodge: i32,
    pub jump: i32,
    pub echo: i32,
    pub blocked_casts: &'static [(Cast, i32)],
    pub clears_break: Option<Option<i32>>,
    pub timestop: Option<(i32, i32)>,
    pub motion_stop: Option<(i32, i32)>,
    pub hits: &'static [Hit],
    // No amount: the cast empties the bar.
    pub on_cast: &'static [(Kind, Option<f64>)],
    pub effects: &'static [(Kind, &'static [Moved])],
    pub stamina: &'static [(i32, f64)],
    pub stamina_rate: &'static [Rate],
    // How long the resonator's Basic, Skill and Liberation are down before their hold comes out.
    pub holds: [i32; 3],
    // From which frame to which it is in the air, pressed on the ground, and the frame it touches the ground on, pressed in the air.
    pub air: &'static [(i32, i32)],
    pub lands: Option<i32>,
    // Whoever comes in beside it stands on the ground, however high it is.
    pub grounds_arriver: bool,
    pub flight: Flight,
    pub slice: Slice,
}
// What a frame of a play does to a bar.
#[derive(Clone, Copy)]
pub struct Moved {
    pub at: i32,
    pub amount: f64,
    // It takes what there is, of no more than that.
    pub empties: bool,
}
// What a kit makes of a montage: which of its frames it plays, how much later, and how many of its hits land.
#[derive(Clone, Copy)]
pub struct Slice {
    from: i32,
    to: i32,
    by: i32,
    hits: usize,
    apart: bool,
    landing: Option<(i32, i32)>,
    or_hits: Option<(&'static [Hit], Need)>,
    asked: Option<i32>,
}
pub const WHOLE: Slice =
    Slice { from: 0, to: i32::MAX, by: 0, hits: usize::MAX, apart: false, landing: None, or_hits: None, asked: None };
impl Play {
    // Starts so many frames after its press, without the skill's cast.
    pub const fn later(self, by: i32) -> Play {
        Play { on_cast: &[], slice: Slice { by, ..self.slice }, ..self }
    }
    // Goes on from another so many frames after the press, with the gains of its own start there.
    pub const fn comes(self, at: i32) -> Play {
        Play { slice: Slice { by: at, ..self.slice }, ..self }
    }
    // She goes over to it as she touches the ground, where that is from one frame of the press to another, or stands on it at the first.
    pub const fn on_landing(self, from: i32, to: i32) -> Play {
        Play { on_cast: &[], slice: Slice { landing: Some((from, to)), ..self.slice }, ..self }
    }
    // A later part of a skill as a press of its own.
    pub const fn alone(self) -> Play {
        let first = self.anim_priority[0].0;
        self.later(-first)
    }
    // As a press of its own of one the data counts from the press that begins it.
    pub const fn begun(self) -> Play {
        Play { slice: Slice { by: -self.anim_priority[0].0, ..self.slice }, ..self }
    }
    // The press one play makes from one of its frames up to another, where the next goes on.
    pub const fn during(self, from: i32, to: i32) -> Play {
        let on_cast = if from > 0 { &[] } else { self.on_cast };
        Play { on_cast, slice: Slice { from, to, ..self.slice }, ..self }
    }
    pub const fn from(self, from: i32) -> Play {
        let to = self.end_skill;
        self.during(from, to)
    }
    // Let go after its first hits.
    pub const fn first_hits(self, hits: usize) -> Play {
        Play { slice: Slice { hits, ..self.slice }, ..self }
    }
    // Another body deals these, so no cut stops them, and its frames are not the move's.
    pub const fn apart(self) -> Play {
        Play { slice: Slice { apart: true, ..self.slice }, ..self }
    }
    // Each of its hits is another skill row's, the one of these in its place, where a bar meets that as it is let go.
    pub const fn or_hits(self, hits: &'static [Hit], need: Need) -> Play {
        Play { slice: Slice { or_hits: Some((hits, need)), ..self.slice }, ..self }
    }
    // One question on that frame picks all of its hits.
    pub const fn asked_at(self, frame: i32) -> Play {
        Play { slice: Slice { asked: Some(frame), ..self.slice }, ..self }
    }
    pub fn picked_by(&self) -> Option<Need> {
        self.slice.or_hits.map(|(_, need)| need)
    }
    pub fn with_other_hits(self) -> Play {
        self.slice.or_hits.map_or(self, |(hits, _)| Play { hits, ..self })
    }
    pub fn settled(self) -> Play {
        let Slice { from, to, by, hits, apart, asked, .. } = self.slice;
        let mut p = Play { slice: WHOLE, ..self };
        p.hits = &p.hits[..hits.min(p.hits.len())];
        if let Some(asked) = asked {
            p.hits = leak(p.hits.iter().map(|h| Hit { asked, ..*h }));
        }
        if apart {
            p.hits = leak(p.hits.iter().map(|h| Hit { at: h.at + by, commit: 0, asked: h.asked + by, ..*h }));
            return Play { hits: p.hits, holds: p.holds, slice: self.slice, ..NO_PLAY };
        }
        if to < i32::MAX {
            return p.windowed(from, to);
        }
        if by > 0 && !p.on_cast.is_empty() {
            let gains = p
                .on_cast
                .iter()
                .filter_map(|&(kind, n)| Some((kind, leak([Moved { at: 0, amount: n?, empties: false }].into_iter()))));
            p.effects = leak(gains.chain(p.effects.iter().copied()));
        }
        if by == 0 { p } else { p.moved(by) }
    }
    // The frame of the press its first is on: before it where the press takes it up later.
    pub fn begins(&self) -> i32 {
        if self.slice.to < i32::MAX { -self.slice.from } else { self.slice.by }
    }
    // What goes on from this one as she touches the ground on a frame of the press.
    fn landed(self, next: Play, lands: i32) -> Option<Play> {
        let (from, to) = next.slice.landing?;
        let at = lands.max(from);
        let p = Play { slice: WHOLE, ..next }.moved(at);
        (at <= to).then_some(Play {
            chain_frame: p.chain_frame.or(self.chain_frame),
            clears_break: p.clears_break.or(self.clears_break),
            lands: Some(lands),
            flight: Flight { touches: Some(at), ..LEVEL },
            ..p
        })
    }
    fn lands_on(&self) -> Option<i32> {
        let down = self.air.last().map(|&(_, to)| to).filter(|&to| to < self.end_skill);
        self.lands.or(down.map(|to| to + 1))
    }
    // The plays of a press as they go where she touches the ground on a frame, or on the data's.
    pub fn all_settled(plays: &[Play], lands: Option<i32>) -> Vec<Play> {
        let mut out: Vec<Play> = Vec::new();
        for play in plays {
            if play.goes_over() {
                let next = out.last().and_then(|before| before.landed(*play, lands.or(before.lands_on())?));
                out.extend(next);
                continue;
            }
            let p = play.settled();
            let by = lands.zip(p.flight.touches).map_or(0, |(at, touches)| at - touches);
            out.push(if by == 0 { p } else { p.moved(by) });
        }
        out
    }
    pub fn goes_over(&self) -> bool {
        self.slice.landing.is_some()
    }
    pub fn is_apart(&self) -> bool {
        self.slice.apart
    }
    fn moved(self, by: i32) -> Play {
        let on = |n: Option<i32>| n.map(|n| n + by);
        let span = |s: Option<(i32, i32)>| s.map(|(from, to)| (from + by, to + by));
        let block = |n: i32| if n == 0 { 0 } else { n + by };
        Play {
            chain_frame: on(self.chain_frame),
            break_point: on(self.break_point),
            end_skill: self.end_skill + by,
            field_frames: on(self.field_frames),
            qte_frames: on(self.qte_frames),
            anim_priority: leak(self.anim_priority.iter().map(|&(frame, level)| (frame + by, level))),
            swap: block(self.swap),
            input: block(self.input),
            dodge: block(self.dodge),
            jump: block(self.jump),
            echo: block(self.echo),
            blocked_casts: leak(self.blocked_casts.iter().map(|&(cast, until)| (cast, until + by))),
            timestop: span(self.timestop),
            motion_stop: span(self.motion_stop),
            air: leak(self.air.iter().map(|&(from, to)| (from + by, to + by))),
            lands: on(self.lands),
            flight: self.flight.moved(by),
            hits: leak(self.hits.iter().map(|h| Hit {
                at: h.at + by,
                commit: h.commit + by,
                asked: h.asked + by,
                ..*h
            })),
            effects: leak(
                self.effects
                    .iter()
                    .map(|&(kind, rows)| (kind, leak(rows.iter().map(|m| Moved { at: m.at + by, ..*m })))),
            ),
            stamina: leak(self.stamina.iter().map(|&(frame, n)| (frame + by, n))),
            stamina_rate: leak(self.stamina_rate.iter().map(|r| Rate {
                from: r.from + by,
                to: r.to.saturating_add(by),
                ..*r
            })),
            ..self
        }
    }
    fn windowed(self, from: i32, to: i32) -> Play {
        let last = to == self.end_skill;
        let p = self.moved(-from);
        let len = to - from;
        let within = |frame: i32| frame >= 0 && frame < len;
        let opens = p.anim_priority.iter().rfind(|(frame, _)| *frame <= 0).map(|&(_, level)| (0, level));
        let later = p.anim_priority.iter().copied().filter(|&(frame, _)| frame > 0 && within(frame));
        let rows = |rows: &'static [(i32, f64)]| leak(rows.iter().copied().filter(|&(frame, _)| within(frame)));
        let air = p.air.iter().filter(|&&(from, to)| to >= 0 && from <= len);
        let rates = p.stamina_rate.iter().filter(|r| r.to > 0 && r.from < len);
        Play {
            chain_frame: p.chain_frame.filter(|_| last),
            break_point: p.break_point.filter(|_| last),
            field_frames: p.field_frames.filter(|_| last),
            end_skill: len,
            air: leak(air.map(|&(from, to)| (from, to.min(len)))),
            lands: p.lands.filter(|&lands| lands < len),
            anim_priority: leak(opens.into_iter().chain(later)),
            hits: leak(p.hits.iter().copied().filter(|h| within(h.at))),
            effects: leak(
                p.effects.iter().map(|&(kind, of)| (kind, leak(of.iter().copied().filter(|m| within(m.at))))),
            ),
            stamina: rows(p.stamina),
            stamina_rate: leak(rates.map(|r| Rate { from: r.from.max(0), to: r.to.min(len), ..*r })),
            flight: if last { p.flight } else { p.flight.until(len) },
            ..p
        }
    }
}
fn leak<T>(of: impl Iterator<Item = T>) -> &'static [T] {
    Vec::leak(of.collect())
}
const NO_PLAY: Play = Play {
    key: "",
    name: UNNAMED,
    cast: Cast::Any,
    button: Input::Any,
    cast_priority: 0,
    cooldown: None,
    chain_frame: None,
    break_point: None,
    end_skill: 0,
    field_frames: None,
    qte_frames: None,
    anim_priority: &[],
    swap: 0,
    input: 0,
    dodge: 0,
    jump: 0,
    echo: 0,
    blocked_casts: &[],
    clears_break: None,
    timestop: None,
    motion_stop: None,
    hits: &[],
    on_cast: &[],
    effects: &[],
    stamina: &[],
    stamina_rate: &[],
    holds: [HOLD_BUFFER; 3],
    air: &[],
    lands: None,
    grounds_arriver: false,
    flight: LEVEL,
    slice: WHOLE,
};

pub const fn play(of: &[(&str, Play)], name: &str) -> Play {
    let mut i = 0;
    while i < of.len() {
        let (a, b) = (of[i].0.as_bytes(), name.as_bytes());
        let mut same = a.len() == b.len();
        let mut k = 0;
        while same && k < a.len() {
            same = a[k] == b[k];
            k += 1;
        }
        if same {
            return of[i].1;
        }
        i += 1;
    }
    panic!("data/ has no such move")
}

include!(concat!(env!("OUT_DIR"), "/frames.rs"));
