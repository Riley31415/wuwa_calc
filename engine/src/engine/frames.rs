use super::action::{HOLD_BUFFER, NEVER};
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
    pub effects: &'static [(Kind, &'static [(i32, f64)])],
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
// What a kit makes of a montage: which of its frames it plays, how much later, and how many of its hits land.
#[derive(Clone, Copy)]
pub struct Slice {
    from: i32,
    to: i32,
    by: i32,
    hits: usize,
    apart: bool,
}
pub const WHOLE: Slice = Slice { from: 0, to: i32::MAX, by: 0, hits: usize::MAX, apart: false };
impl Play {
    // Starts so many frames after its press, without the skill's cast.
    pub const fn later(self, by: i32) -> Play {
        Play { on_cast: &[], slice: Slice { by, ..self.slice }, ..self }
    }
    // Goes on from another so many frames after the press, with the gains of its own start there.
    pub const fn comes(self, at: i32) -> Play {
        Play { slice: Slice { by: at, ..self.slice }, ..self }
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
    pub fn settled(self) -> Play {
        let Slice { from, to, by, hits, apart } = self.slice;
        let mut p = Play { slice: WHOLE, ..self };
        p.hits = &p.hits[..hits.min(p.hits.len())];
        if apart {
            p.hits = leak(p.hits.iter().map(|h| Hit { at: h.at + by, commit: 0, ..*h }));
            return Play { hits: p.hits, holds: p.holds, slice: self.slice, ..NO_PLAY };
        }
        if to < i32::MAX {
            return p.windowed(from, to);
        }
        if by > 0 && !p.on_cast.is_empty() {
            let gains = p.on_cast.iter().filter_map(|&(kind, n)| Some((kind, leak([(0, n?)].into_iter()))));
            p.effects = leak(gains.chain(p.effects.iter().copied()));
        }
        if by == 0 { p } else { p.moved(by) }
    }
    // The frame of the press its first is on: before it where the press takes it up later.
    pub fn begins(&self) -> i32 {
        if self.slice.to < i32::MAX { -self.slice.from } else { self.slice.by }
    }
    // What touching the ground sets off, so much later.
    pub fn touching(self, by: i32) -> Play {
        if self.flight.touches.is_some() { self.moved(by) } else { self }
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
            hits: leak(self.hits.iter().map(|h| Hit { at: h.at + by, commit: h.commit + by, ..*h })),
            effects: leak(
                self.effects.iter().map(|&(kind, rows)| (kind, leak(rows.iter().map(|&(f, n)| (f + by, n))))),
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
            effects: leak(p.effects.iter().map(|&(kind, of)| (kind, rows(of)))),
            stamina: rows(p.stamina),
            stamina_rate: leak(rates.map(|r| Rate { from: r.from.max(0), to: r.to.min(len), ..*r })),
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
