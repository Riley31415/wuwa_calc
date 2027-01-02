use super::action::{NEVER, P};
use super::stats::{Cast, Position};

const GRAVITY: f64 = 1960.0;
const SECOND: f64 = 60.0;
// The body rides so high over the floor, and has come down where it is that far under its height.
const RIDE: f64 = 2.15;
// Who leaves goes back to walking where the ground is within a step of her feet, and so much more.
const REACH: f64 = 2.4;
// Who comes in beside a leaver still in the air falls from so far below them, but with her body's radius over the floor.
const BELOW: f64 = 100.0;
const RADIUS: f64 = 25.0;
// Who takes a leaver's place takes no more speed than that along.
const HANDED: f64 = 1000.0;

// Where a member is: cm over the ground, and cm a second upwards.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Stance {
    pub position: Position,
    pub height: f64,
    pub speed: f64,
}
pub const NOWHERE: Stance = Stance { position: Position::Any, height: 0.0, speed: 0.0 };
pub const STANDING: Stance = Stance { position: Position::Grounded, ..NOWHERE };
// Half the height of a body, and how high it steps.
#[derive(Clone, Copy, Debug)]
pub struct Build {
    pub half: f64,
    pub step: f64,
}
impl Stance {
    // Her height in whole cm, upwards: over a whole number where that is.
    pub fn cm(self) -> i16 {
        self.height.ceil() as i16
    }
    // How the next member stands where she takes this one's place, and where she comes in beside them.
    pub fn handed(self, left: Build, comes: Build) -> Stance {
        match self.position {
            Position::Midair => {
                let height = (self.height + left.half - comes.half).max(0.0);
                Stance { height, speed: self.speed.clamp(-HANDED, HANDED), ..self }
            }
            _ => self,
        }
    }
    pub fn beside(self, left: Build, comes: Build) -> Stance {
        if self.position != Position::Midair || self.height + RIDE <= left.step + REACH {
            return STANDING;
        }
        let height = self.height - BELOW + left.half - comes.half;
        Stance { height: height.max(RADIUS - RIDE), speed: 0.0, ..self }
    }
}

// The height on a frame. It goes straight on to the next of its path, or with a speed by gravity alone from there. Who
// flies does not land: the ground holds them up.
#[derive(Clone, Copy, Debug)]
pub struct Knot {
    pub at: i32,
    pub height: f64,
    pub speed: Option<f64>,
    pub flies: bool,
}

// How a play moves whoever makes it.
#[derive(Clone, Copy, Debug)]
pub struct Flight {
    // Over the ground, pressed there; and over where it began, pressed in the air.
    pub rise: &'static [Knot],
    pub fall: &'static [Knot],
    // From here on where it began no longer counts: `fall` is over the ground.
    pub bound: i32,
    // Begins on touching the ground, which the data has on this frame.
    pub touches: Option<i32>,
}
// Nothing but gravity.
pub const FALLING: Flight = Flight { fall: &[Knot { at: 0, height: 0.0, speed: Some(0.0), flies: false }], ..LEVEL };
pub const LEVEL: Flight = Flight { rise: &[], fall: &[], bound: NEVER, touches: None };
impl Flight {
    pub fn moved(self, by: i32) -> Flight {
        let path = |path: &[Knot]| {
            let base = if by < 0 && self.bound + by > 0 { at(path, 0.0, -by).0 } else { 0.0 };
            let on = path.partition_point(|knot| knot.at + by <= 0);
            let moved = |knot: &Knot| Knot { at: knot.at + by, height: knot.height - base, ..*knot };
            let cuts = by < 0 && on > 0;
            // What falls there already comes with its speed.
            let first = cuts.then(|| {
                let (height, _) = at(path, 0.0, -by);
                Knot { at: 0, height: height - base, speed: path[on - 1].speed.map(|_| 0.0), ..path[on - 1] }
            });
            &*Vec::leak(first.into_iter().chain(path[if cuts { on } else { 0 }..].iter().map(moved)).collect())
        };
        Flight {
            rise: Vec::leak(self.rise.iter().map(|knot| Knot { at: knot.at + by, ..*knot }).collect()),
            fall: path(self.fall),
            bound: if self.bound < NEVER { self.bound + by } else { NEVER },
            touches: self.touches.map(|at| at + by).filter(|&at| at > 0),
        }
    }
    // Cut short, its end goes on level: what comes behind takes the height from there.
    pub fn until(self, end: i32) -> Flight {
        if self.fall.last().is_none_or(|knot| knot.at < end) {
            return self;
        }
        let height = at(self.fall, 0.0, end).0;
        let held = [end, end + 1].map(|at| Knot { at, height, speed: None, flies: true });
        let kept = self.fall.iter().copied().take_while(|knot| knot.at < end);
        Flight { fall: Vec::leak(kept.chain(held).collect()), ..self }
    }
    // The parts of a press, each going on from where the one before it is as it begins.
    pub fn joined(parts: impl Iterator<Item = (Flight, bool)>) -> Flight {
        let (mut rise, mut fall): (Vec<Knot>, Vec<Knot>) = Default::default();
        let mut out = LEVEL;
        for (part, apart) in parts {
            rise.retain(|knot| part.rise.first().is_none_or(|first| knot.at < first.at));
            rise.extend(part.rise);
            if let Some(first) = part.fall.first() {
                let base = if apart { at(&fall, 0.0, first.at).0 - first.height } else { 0.0 };
                fall.retain(|knot| knot.at < first.at);
                fall.extend(part.fall.iter().map(|knot| Knot { height: knot.height + base, ..*knot }));
            }
            out.bound = out.bound.min(part.bound);
            out.touches = out.touches.or(part.touches);
        }
        Flight { rise: Vec::leak(rise), fall: Vec::leak(fall), ..out }
    }
    pub fn is_level(&self) -> bool {
        self.rise.is_empty() && self.fall.is_empty()
    }
    // The first frame she is down on, out of the air from there. `said`: the data's own, for what brings her to a set height.
    pub fn lands(&self, from: Stance, said: i32) -> i32 {
        if self.fall.is_empty() || self.bound < NEVER {
            return said;
        }
        lands(self.fall, from.height, from.speed).unwrap_or(NEVER)
    }
}

fn is_arc(knot: &Knot) -> bool {
    knot.speed.is_some()
}
// How much a frame of the straight piece from this knot rises. Behind the last it goes on as before it.
fn slope(path: &[Knot], nth: usize) -> f64 {
    let nth = if nth + 1 == path.len() { nth.wrapping_sub(1) } else { nth };
    match path.get(nth..).unwrap_or(&[]) {
        [from, to, ..] if !is_arc(from) => (to.height - from.height) / f64::from(to.at - from.at),
        _ => 0.0,
    }
}
// The frames gravity alone has her from the press on, while the speed she came with counts.
fn free(path: &[Knot]) -> i32 {
    match path {
        [first, next, ..] if first.speed == Some(0.0) => next.at,
        [only] if is_arc(only) => NEVER,
        _ => 0,
    }
}
pub fn at(path: &[Knot], speed: f64, frame: i32) -> (f64, f64) {
    let Some(nth) = path.partition_point(|knot| knot.at <= frame).checked_sub(1) else { return (0.0, speed) };
    let (knot, free) = (path[nth], free(path));
    let carried = speed * f64::from(frame.min(free)) / SECOND;
    let on = f64::from(frame - knot.at);
    match knot.speed {
        Some(own) => {
            let t = on / SECOND;
            let left = if frame <= free { speed } else { 0.0 };
            (knot.height + carried + (own - GRAVITY * t / 2.0) * t, own + left - GRAVITY * t)
        }
        None => {
            let slope = slope(path, nth);
            (knot.height + carried + slope * on, slope * SECOND)
        }
    }
}
// The lowest a flight from this knot has them up to a frame.
fn lowest(path: &[Knot], nth: usize, until: i32) -> f64 {
    let (knot, end) = (path[nth], path.get(nth + 1).map_or(until, |next| next.at.min(until)));
    if end == i32::MAX {
        knot.height
    } else {
        knot.height.min(knot.height + slope(path, nth) * f64::from(end - knot.at))
    }
}
// How high she began for all that comes of it: higher where she has flown into the ground.
fn held_up(path: &[Knot], height: f64, frame: i32) -> f64 {
    let flown = |up: f64, nth: usize| if path[nth].flies { up.max(-lowest(path, nth, frame)) } else { up };
    (0..path.partition_point(|knot| knot.at <= frame)).fold(height, flown)
}
// The first frame on which she has come down from there, if any.
pub fn lands(path: &[Knot], mut height: f64, speed: f64) -> Option<i32> {
    let free = free(path);
    (0..path.len()).find_map(|nth| {
        let knot = path[nth];
        if knot.flies {
            height = height.max(-lowest(path, nth, i32::MAX));
            return None;
        }
        let left = height + knot.height + speed * f64::from(knot.at.min(free)) / SECOND + RIDE;
        if left <= 0.0 {
            return Some(knot.at);
        }
        let frames = match knot.speed {
            Some(own) => {
                let up = own + if knot.at < free { speed } else { 0.0 };
                (up + (up * up + 2.0 * GRAVITY * left).sqrt()) / GRAVITY * SECOND
            }
            None => match slope(path, nth) {
                down if down < 0.0 => left / -down,
                _ => return None,
            },
        };
        let at = knot.at + (frames - 1e-6).ceil() as i32;
        (nth + 1 == path.len() || at <= path[nth + 1].at).then_some(at)
    })
}

// A press under way: when it was cast, and from where.
#[derive(Clone, Copy)]
pub struct Moving {
    pub press: P,
    pub cast_at: i32,
    from: Stance,
    flight: &'static Flight,
    pub lands: i32,
}
impl Moving {
    pub fn new(press: P, cast_at: i32, from: Stance, flight: &'static Flight) -> Moving {
        // An Intro always comes in on the ground.
        let from = if press.cast == Cast::Intro { STANDING } else { from };
        Moving { press, cast_at, from, flight, lands: flight.lands(from, press.lands) }
    }
    // So many frames in.
    pub fn stance(&self, frame: i32) -> Stance {
        let (from, flight) = (self.from, self.flight);
        let played = match from.position {
            Position::Midair if self.lands <= frame => STANDING,
            Position::Midair if !flight.fall.is_empty() => {
                let (height, speed) = at(flight.fall, from.speed, frame);
                let base = if frame < flight.bound { held_up(flight.fall, from.height, frame) } else { 0.0 };
                Stance { height: (base + height).max(0.0), speed, ..from }
            }
            Position::Grounded if self.press.air.iter().any(|&(up, down)| up <= frame && frame <= down) => {
                let (height, speed) = at(flight.rise, 0.0, frame);
                Stance { position: Position::Midair, height: height.max(0.0), speed }
            }
            _ => from,
        };
        match self.press.end_position {
            Position::Any => played,
            Position::Midair if played.position != Position::Midair => {
                let (height, speed) = at(flight.rise, 0.0, frame);
                Stance { position: Position::Midair, height: height.max(0.0), speed }
            }
            Position::Midair => played,
            _ => STANDING,
        }
    }
    // The next frame on which she may leave the ground or touch it.
    pub fn stands_until(&self, frame: i32) -> i32 {
        if self.press.end_position != Position::Any {
            return NEVER;
        }
        let sooner = |next: i32, at: i32| if at > frame { next.min(at) } else { next };
        let lands = sooner(NEVER, self.lands);
        self.press.air.iter().fold(lands, |next, &(up, down)| sooner(sooner(next, up), down.saturating_add(1)))
    }
}
