use super::action::{ACTION, Action, At, BLOCKS, BULLET, Blocks, Bullet, Need, P};
use super::body::is_plain_dodge;
use super::fight::Fight;
use super::frames::Kind;
use super::gear::*;
use super::stats::*;
use super::steps::{Does, Step};
use super::valid::{Verdict, View};

pub const MAX_OFFTUNE: f64 = 392_000.0;
const RES: f64 = -20.0;

pub static BASE_RESISTANCE: Gear = Gear {
    name: "Base Resistance",
    stats: &[
        (Stat::ResReduce, RES, AERO),
        (Stat::ResReduce, RES, ELECTRO),
        (Stat::ResReduce, RES, FUSION),
        (Stat::ResReduce, RES, GLACIO),
        (Stat::ResReduce, RES, SPECTRO),
        (Stat::ResReduce, RES, HAVOC),
        (Stat::ResReduce, RES, PHYSICAL),
    ],
    ..PIECE
};
static BREAK_COOLDOWN: Gear = Gear {
    name: "Tune Break Cooldown",
    duration: Duration::Frames(180),
    // Last of the stats, to cancel every Buildup Rate; direct off-tune still lands.
    converts: &[Convert {
        from: Stat::OfftuneBuildup,
        per: -1.0,
        to: (Stat::OfftuneBuildup, ANY),
        late: true,
        ..CONVERT
    }],
    ..BUFF
};
static BREAK_QUEUED: Gear = BUFF;
// Where a kit can lay a Shifting, no break goes ahead of one.
pub static TUNE_SHIFTABLE: Gear = BUFF;
// A plan for the fight's breaks: how many presses that could have cut into one to let pass before each.
#[derive(Default)]
pub struct Placed {
    pub holds: Vec<usize>,
    pub at: Vec<i32>,
    pub shifted: bool,
    passed: usize,
    passed_at: Option<usize>,
    presses: usize,
}
impl Placed {
    pub fn new(holds: &[usize]) -> Placed {
        Placed { holds: holds.to_vec(), ..Placed::default() }
    }
    fn holds_off(&mut self) -> bool {
        if self.passed_at == Some(self.presses) {
            return true;
        }
        if self.passed >= self.holds.get(self.at.len()).copied().unwrap_or(0) {
            return false;
        }
        self.passed += 1;
        self.passed_at = Some(self.presses);
        true
    }
}
static BREAK_BUTTON: Gear = Gear { duration: Duration::Frames(300), ..BUFF };

// The enemy's own gear.
pub static TUNE_BREAK_ENEMY: Gear = Gear {
    name: "Tune Break",
    on_cast: Some(|f| {
        let (enemy, press) = (f.enemy(), f.press);
        let (breaks, real) = (f.runs(&TUNE_BREAK), f.clock.real);
        if let Some(placed) = &mut f.placed {
            placed.presses += usize::from(!f.triggered);
            if breaks {
                placed.at.push(real);
                (placed.passed, placed.passed_at) = (0, None);
            }
        }
        if press.clears_break.is_some() {
            f.revoke_on(enemy, &BREAK_BUTTON);
        } else if press.cast == Cast::PerfectDodge || press.swap_out && f.stacks_on(enemy, &BREAK_BUTTON) > 0 {
            f.show_button();
        }
        if breaks {
            f.revoke_on(enemy, &BREAK_QUEUED);
            f.apply_on(enemy, &BREAK_COOLDOWN, 1);
        }
    }),
    on_hit: Some(|f| {
        if f.is_active() && f.bullet.is_some_and(|n| f.press.shots[n].gives[Kind::Offtune] > 0.0) {
            f.show_button();
        }
    }),
    ..PIECE
};

pub static TUNE_BREAK: Action = ANY_BREAK;
pub const ANY_BREAK: Action = Action {
    label: "Auto Generated",
    element: PHYSICAL,
    scaling: Scaling::Tune,
    cast: Cast::TuneBreak,
    kind: BREAK_TYPE,
    input: Input::TuneBreak,
    needs: &[BREAK_FILLED],
    cast_priority: 11,
    casts: &[(Kind::Offtune, -MAX_OFFTUNE)],
    end_position: Position::Grounded,
    gear: Gear {
        on_cast: Some(|f| {
            let press = f.press;
            f.members[f.who].chain_kept = Some(press);
        }),
        ..BUFF
    },
    ..ACTION
};
const BREAK_TYPE: Tag = super::stats::BREAK;

pub const BREAK_FILLED: Need = Need::Least(Kind::Offtune, MAX_OFFTUNE);
pub const fn break_hit(at: i32, commit: i32, mv: f64) -> Bullet {
    Bullet { at: At::Frame(at), commit: Some(commit), mv: Some(mv), ..BULLET }
}
pub const SWORD_BREAK: &[Bullet] = &[
    break_hit(30, 30, 10000.0),
    break_hit(36, 30, 10000.0),
    break_hit(42, 30, 10000.0),
    break_hit(48, 30, 10000.0),
    break_hit(72, 72, 120000.0),
];
pub const BROADBLADE_BREAK: &[Bullet] =
    &[break_hit(4, 4, 17334.0), break_hit(26, 26, 22666.0), break_hit(66, 66, 120000.0)];

// Nobody else swaps in or acts while it plays: `frames` is its length, its no-swap frames and its time stop.
pub const fn tune_break(frames: i32, motion_stop: i32, bullets: &'static [Bullet]) -> Action {
    Action {
        form_of: Some(&TUNE_BREAK),
        end_skill: Some(frames),
        blocks: Blocks { swap: Some(frames), ..BLOCKS },
        timestop: Some((0, frames)),
        motion_stop: Some((0, motion_stop)),
        bullets,
        ..ANY_BREAK
    }
}
static SWORD: Action = tune_break(90, 70, SWORD_BREAK);
static BROADBLADE: Action = tune_break(94, 64, BROADBLADE_BREAK);
static RECTIFIER: Action = tune_break(90, 54, &[break_hit(56, 56, 160000.0)]);
static PISTOLS: Action = tune_break(96, 70, &[break_hit(72, 72, 160000.0)]);
static GAUNTLETS: Action = tune_break(92, 70, &[break_hit(72, 72, 160000.0)]);
pub fn class_break(weapon: WeaponType) -> &'static Action {
    match weapon {
        WeaponType::Sword => &SWORD,
        WeaponType::Broadblade => &BROADBLADE,
        WeaponType::Rectifier => &RECTIFIER,
        WeaponType::Pistols => &PISTOLS,
        WeaponType::Gauntlets => &GAUNTLETS,
    }
}

impl Fight {
    fn show_button(&mut self) {
        if self.offtune < MAX_OFFTUNE {
            return;
        }
        let playing = self.me().playing.map(|row| &self.rows[row]);
        if playing.is_some_and(|row| self.clock.real < row.at + row.press.clears_break.unwrap_or(0)) {
            return;
        }
        self.apply_on(self.enemy(), &BREAK_BUTTON, 1);
    }
    // The Tune Break the active member can cut into behind this press, every press after it still valid.
    pub(super) fn break_for(&mut self, behind: P) -> Option<P> {
        let tb = self.break_ready(behind)?;
        let holds_off = self.placed.as_mut().is_some_and(Placed::holds_off);
        (!holds_off).then_some(tb)
    }
    fn break_ready(&self, behind: P) -> Option<P> {
        let who = self.active;
        let held = |g| self.stacks_on(self.enemy(), g) > 0;
        if self.offtune < MAX_OFFTUNE
            || held(&BREAK_QUEUED)
            || !held(&BREAK_BUTTON)
            || held(&TUNE_SHIFTABLE) && !SHIFTINGS.iter().any(|s| held(s))
            || behind.action.waits.is_some()
            || behind.cast.is_dodge()
            || behind.cast == Cast::Jump
            || self.clock.frozen_from(self.clock.real) != 0
        {
            return None;
        }
        let view = self.view(who);
        let tb = self.pick(who, Input::TuneBreak, view)?;
        let at = tb.end_position.or(view.position);
        let (mut skipped, mut first) = (false, true);
        for (next, _) in self.written(view) {
            if !skipped && next.cast.is_dodge() && is_plain_dodge(next) {
                skipped = true;
                continue;
            }
            let after = View { after: Some(tb), position: at, opening: false };
            if first && self.verdict(next, who, after) == Verdict::Missed {
                return None;
            }
            let keeps = first && next.action.keeps_chain;
            first = keeps;
            if next.swap_out {
                return (at == view.position).then_some(tb);
            }
            let stand = next.action.cast_position;
            if stand != Position::Any && stand != at {
                return None;
            }
            if !keeps && (stand != Position::Any || next.end_position != Position::Any) {
                break;
            }
        }
        Some(tb)
    }
    // Plays it ahead of a written step; a plain dodge written there is what it stood in for.
    pub(super) fn take_break(&mut self, step: Step, p: P) {
        (self.who, self.gear) = (self.active, &NOTHING);
        self.apply_on(self.enemy(), &BREAK_QUEUED, 1);
        if matches!(step.does, Does::Dodge) && is_plain_dodge(p) {
            self.members[self.active].last_press = Some(p);
        } else {
            self.steps.put_back(step);
        }
        self.queued.push((Does::Break, None, Some(&TUNE_BREAK_ENEMY)));
        self.take_queued(None);
    }
}

const INTERFERED: Gear = Gear { duration: Duration::Frames(60 * 8), ..BUFF };
pub static RUPTURE_INTERFERED: Gear = Gear { name: "Tune Rupture - Interfered", ..INTERFERED };
pub static STRAIN_INTERFERED: Gear =
    Gear { name: "Tune Strain - Interfered", duration: Duration::Frames(60 * 30), ..BUFF };
pub static HACK_INTERFERED: Gear = Gear { name: "Tune Hack - Interfered", ..INTERFERED };
pub static CONCORD_INTERFERED: Gear =
    Gear { name: "Tune Concord - Interfered", max_stacks: 5, duration: Duration::Frames(60 * 30), ..BUFF };
const INTERFEREDS: [G; 4] = [&RUPTURE_INTERFERED, &STRAIN_INTERFERED, &HACK_INTERFERED, &CONCORD_INTERFERED];
static CONCORD_MARKER: Gear = Gear { duration: Duration::Frames(60), ..BUFF };

pub static RUPTURE_SHIFTING: Gear = shifting("Tune Rupture - Shifting", |f| shift(f, &RUPTURE_INTERFERED, 1));
pub static STRAIN_SHIFTING: Gear = shifting("Tune Strain - Shifting", |f| shift(f, &STRAIN_INTERFERED, 1));
pub static HACK_SHIFTING: Gear = shifting("Tune Hack - Shifting", |f| shift(f, &HACK_INTERFERED, 1));
pub static CONCORD_SHIFTING: Gear =
    shifting("Tune Concord - Shifting", |f| shift(f, &CONCORD_INTERFERED, f.enemy_max(&CONCORD_INTERFERED)));
const SHIFTINGS: [G; 4] = [&RUPTURE_SHIFTING, &STRAIN_SHIFTING, &HACK_SHIFTING, &CONCORD_SHIFTING];
const fn shifting(name: &'static str, on_hit: Hook) -> Gear {
    Gear { name, duration: Duration::Frames(60 * 25), on_hit: Some(on_hit), ..BUFF }
}
// On the break's last hit alone: a Shifting its own hits lay waits for the next break.
fn shift(f: &mut Fight, interfered: G, stacks: i32) {
    if !f.runs(&TUNE_BREAK) || !f.last_hit() {
        return;
    }
    let enemy = f.enemy();
    f.revoke_on(enemy, f.gear);
    INTERFEREDS.iter().filter(|g| !std::ptr::eq(**g, interfered)).for_each(|g| f.revoke_on(enemy, g));
    f.apply_on(enemy, interfered, stacks);
    // The break's time stop holds the game timer, so an older marker would outlast it.
    f.revoke_on(enemy, &CONCORD_MARKER);
}
// Lays one of the Shiftings in place of any other.
pub fn lay_shifting(f: &mut Fight, shifting: G) {
    let enemy = f.enemy();
    SHIFTINGS.iter().filter(|g| !std::ptr::eq(**g, shifting)).for_each(|g| f.revoke_on(enemy, g));
    f.apply_on(enemy, shifting, 1);
    if let Some(placed) = &mut f.placed {
        placed.shifted |= std::ptr::eq(shifting, &RUPTURE_SHIFTING) || std::ptr::eq(shifting, &STRAIN_SHIFTING);
    }
}

// Asked on every hit: whether a break just laid this Interfered.
pub fn broke_into(f: &Fight, interfered: G) -> bool {
    f.runs(&TUNE_BREAK) && f.applied(interfered) > 0
}
// Everybody's payout while the enemy is in Tune Strain - Interfered.
pub const STRAIN_CONVERT: Convert = Convert {
    when: Trigger::Not(&Trigger::Type(&[BREAK_TYPE])),
    from: Stat::TBB,
    per: 0.12,
    to: (Stat::UniqueAmp2, ANY),
    each: Some(&STRAIN_INTERFERED),
    late: true,
    ..CONVERT
};
pub const STRAIN_PAYOUT: Gear = Gear { converts: &[STRAIN_CONVERT], ..BUFF };
pub static CONCORD_RESPONDER: Gear = BUFF;
// Asked on every hit: the first to land in a marker's second spends a stack, and everybody responds to it.
pub fn concord_response(f: &mut Fight, response: &'static Action) {
    if f.applied(&CONCORD_MARKER) == 0 {
        let enemy = f.enemy();
        let lands = f.hit().is_some_and(|hit| hit.mv > 0.0);
        if f.enemy_stacks(&CONCORD_INTERFERED) == 0 || f.enemy_stacks(&CONCORD_MARKER) > 0 || !lands {
            return;
        }
        if f.stacks_on(f.active, &CONCORD_RESPONDER) == 0 || f.is_type(CONCORD) {
            return;
        }
        f.apply_on(enemy, &CONCORD_MARKER, 1);
        f.consume(&CONCORD_INTERFERED, 1);
    }
    f.queue(response);
}
