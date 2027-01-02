use super::action::{ACTION, Action, At, BULLET, Bullet, Need, P, no_swap};
use super::effect::*;
use super::fight::Fight;
use super::frames::Kind;
use super::levels::ENEMY;
use super::resonator::is_plain_dodge;
use super::rotation::{Does, STEP, Step};
use super::run::Watch;
use super::stats::*;
use super::time::Time;
use super::title::named;
use super::valid::{Verdict, View};
use crate::buffs::{Ladder, STATUSES, handed};
use std::rc::Rc;
use std::sync::LazyLock;

// How many heals, HP losses and shields its holder has given: a kit asks whether one was, by `Applied`.
pub static HEALS: Effect = Effect { name: "Healed", max_stacks: 9999, ..BUFF };
pub static HP_LOSS: Effect = Effect { name: "Lost HP", max_stacks: 9999, ..BUFF };
pub static SHIELD: Effect = Effect { name: "Shield", max_stacks: 9999, ..BUFF };
static SHIELD_PAID: Effect = Effect { duration: Duration::Frames(30), ..BUFF };
static HEAL: Action = Action { name: named("Heal"), ..ACTION };
static LOSE_HP: Action = Action { name: named("Lose HP"), ..ACTION };
pub fn heal(f: &mut Fight) {
    f.moment(&HEAL, &HEALS);
}
pub fn lose_hp(f: &mut Fight) {
    f.moment(&LOSE_HP, &HP_LOSS);
}
pub fn gain_shield(f: &mut Fight) {
    if !f.is_held(&SHIELD_PAID) {
        f.apply(&SHIELD, 1);
        f.apply(&SHIELD_PAID, 1);
    }
}

// A status's damage for each number of stacks, one first.
pub type Rungs = LazyLock<Vec<&'static Action>>;
fn rungs(name: &str, element: Tag, subtype: Tag, mvs: Ladder) -> Vec<&'static Action> {
    let rung = |(i, &(_, mv)): (usize, &(i32, f64))| -> &'static Action {
        let label = format!("{name} - {} Stack{}", i + 1, if i > 0 { "s" } else { "" }).leak();
        let bullets = vec![Bullet { mv: Some(mv), ..BULLET }].leak();
        let kind = STATUS;
        Box::leak(Box::new(Action {
            name: named(label),
            element,
            kind,
            subtype,
            scaling: Scaling::Dot,
            bullets,
            ..ACTION
        }))
    };
    mvs.iter().enumerate().map(rung).collect()
}
// None where no stack is left; the last one where a kit raised the cap past them.
pub fn rung(of: &[&'static Action], stacks: i32) -> Option<&'static Action> {
    if stacks < 1 { None } else { Some(of[(stacks as usize).min(of.len()) - 1]) }
}
pub fn mv_of(action: &'static Action) -> f64 {
    action.press().shots[0].mv
}
impl Fight {
    pub fn queue_on_applier(&mut self, status: E, rung: &'static Action) {
        self.queue_on(self.source_of(status).unwrap_or(self.who), rung);
    }
}

const fn status(name: &'static str, id: u64) -> Effect {
    Effect { name, ..STATUSES.buff(id) }
}
// Its period under a row that changes it, by a share.
const fn period_by(id: u64, by: u64) -> Time {
    STATUSES.period(id).times(1.0 + handed(by, 1)[0].1 / 10000.0)
}
pub static HAVOC_BANE: Effect =
    Effect { stats: &[(Stat::DefReduce, handed(10061000, 0)[0].1 / -100.0, ANY)], ..status("Havoc Bane", 10061000) };

pub static CHAFE_RUNGS: Rungs = LazyLock::new(|| rungs("Glacio Chafe", GLACIO, GLACIO_CHAFE, handed(10011000, 2)));
// In ms, by the stacks it comes at.
const FREEZES: Ladder = handed(10011000, 1);
static FROZEN: Effect = Effect {
    name: "Frozen",
    duration: Duration::By(|f, _| {
        let reached = FREEZES.iter().rfind(|(stacks, _)| *stacks <= f.enemy_max(&CHAFE));
        reached.map_or(Time::NONE, |&(_, ms)| Time::units(ms as i32 * 6))
    }),
    ..BUFF
};
pub static CHAFE: Effect = Effect {
    barred_by: Some(&FROZEN),
    asks_given: true,
    every_hit: Some(|f| {
        let held = f.enemy_stacks(&CHAFE);
        let applier = f.source_of(&CHAFE).unwrap_or(f.who);
        let own = f.members[applier].resonator.chafe.filter(|_| f.on_field == Some(applier));
        for n in (held - f.applied(&CHAFE) + 1).max(1)..=held {
            let k = n as usize - 1;
            f.queue_on(applier, own.map_or(CHAFE_RUNGS[k], |own| &own[k]));
        }
        if held >= f.enemy_max(&CHAFE) {
            f.revoke_on(f.enemy(), &CHAFE);
            f.apply_on(f.enemy(), &FROZEN, 1);
        }
    }),
    ..status("Glacio Chafe", 10011000)
};

pub static BURST_RUNGS: Rungs = LazyLock::new(|| rungs("Fusion Burst", FUSION, FUSION_BURST, handed(10021000, 0)));
// Whether the running hit is a kit's own of this status: with no value written, it is worth a rung.
fn worth_a_rung(f: &Fight, status: Tag) -> bool {
    f.is_type(status) && f.hit().is_some_and(|hit| hit.mv == 0.0)
}
static BURST_COOLDOWN: Effect = Effect { duration: STATUSES.cooldown(10021000), ..BUFF };
pub static BURST: Effect = Effect {
    apply: Some(|f, row| {
        if worth_a_rung(f, FUSION_BURST)
            && let Some(rung) = BURST_RUNGS.get(f.enemy_max(&BURST) as usize - 1)
        {
            row.add(Stat::AddMv, mv_of(rung), ANY);
        }
    }),
    asks_given: true,
    every_hit: Some(|f| {
        let held = f.enemy_stacks(&BURST);
        if f.applied(&BURST) > 0
            && held >= f.enemy_max(&BURST)
            && f.enemy_stacks(&BURST_COOLDOWN) == 0
            && let Some(rung) = rung(&BURST_RUNGS, held)
        {
            f.queue_on_applier(&BURST, rung);
            f.consume(&BURST, held);
            f.apply_on(f.enemy(), &BURST_COOLDOWN, 1);
        }
    }),
    ..status("Fusion Burst", 10021000)
};

pub static EROSION_RUNGS: Rungs = LazyLock::new(|| rungs("Aero Erosion", AERO, AERO_EROSION, handed(10041000, 0)));
pub static EROSION: Effect = Effect {
    tick: Some(Tick {
        every: Every::By(|f| if f.enemy_stacks(&EROSION_HASTE) > 0 { EROSION_HASTENED } else { EROSION_PERIOD }),
        fire: Fire::Now(|f| {
            if let Some(rung) = rung(&EROSION_RUNGS, f.enemy_stacks(&EROSION)) {
                f.queue_on_applier(&EROSION, rung);
            }
        }),
        ..STATUSES.ticks(10041000)
    }),
    ..status("Aero Erosion", 10041000)
};
pub static EROSION_HASTE: Effect = BUFF;
const EROSION_PERIOD: Time = STATUSES.period(10041000);
const EROSION_HASTENED: Time = period_by(10041000, 1409201022);

pub static FRAZZLE_RUNGS: Rungs =
    LazyLock::new(|| rungs("Spectro Frazzle", SPECTRO, SPECTRO_FRAZZLE, handed(10051000, 0)));
pub static FRAZZLE_SLOWED: Effect = BUFF;
const FRAZZLE_PERIOD: Time = STATUSES.period(10051000);
const SLOWED_PERIOD: Time = period_by(10051000, 1506000112);
pub static SHIMMER: Effect = Effect { name: "Shimmer", duration: Duration::Frames(60 * 9), ..BUFF };
pub static FRAZZLE: Effect = Effect {
    duration: BUFF.duration,
    expires_by: 0,
    tick: Some(Tick {
        every: Every::By(|f| if f.enemy_stacks(&FRAZZLE_SLOWED) > 0 { SLOWED_PERIOD } else { FRAZZLE_PERIOD }),
        fire: Fire::Now(|f| {
            let held = f.enemy_stacks(&FRAZZLE);
            if let Some(rung) = rung(&FRAZZLE_RUNGS, held) {
                f.queue_on_applier(&FRAZZLE, rung);
                // The game asks what keeps them only where a stack would be left.
                if held == 1 || f.enemy_stacks(&SHIMMER) == 0 {
                    f.remove_on(f.enemy(), &FRAZZLE, 1);
                }
            }
        }),
        ..TICK
    }),
    ..status("Spectro Frazzle", 10051000)
};
// What a Spectro Frazzle turned into, no Negative Status itself.
pub static EMBER: Effect = Effect {
    name: "Heliacal Ember",
    max_stacks: 60,
    tick: Some(Tick { every: Every::Frames(360), fire: Fire::Now(|f| f.remove_on(f.enemy(), &EMBER, 1)), ..TICK }),
    ..BUFF
};
pub static EMBER_RUNGS: Rungs =
    LazyLock::new(|| rungs("Heliacal Ember", SPECTRO, SPECTRO_FRAZZLE, handed(150721001, 0)));

pub static FLARE_RUNGS: Rungs = LazyLock::new(|| rungs("Electro Flare", ELECTRO, ELECTRO_FLARE, handed(10031000, 3)));
pub static RAGE_RUNGS: Rungs = LazyLock::new(|| rungs("Electro Rage", ELECTRO, ELECTRO_FLARE, handed(10031000, 4)));
pub static RAGE: Effect = status("Electro Rage", 10035000);
pub static FLARE_RETAINED: Effect = BUFF;
// What share of its stacks a tick takes.
const FLARE_SPENT: f64 = handed(10031000, 0)[0].1 / 10000.0;
pub static FLARE: Effect = Effect {
    spills: Some(&RAGE),
    apply: Some(|f, row| {
        if worth_a_rung(f, ELECTRO_FLARE)
            && let Some(rung) = rung(&FLARE_RUNGS, f.stacks)
        {
            row.add(Stat::AddMv, mv_of(rung), ANY);
        }
    }),
    tick: Some(Tick {
        fire: Fire::Now(|f| {
            let (enemy, held) = (f.enemy(), f.enemy_stacks(&FLARE));
            let Some(own) = rung(&FLARE_RUNGS, held) else { return };
            f.queue_on_applier(&FLARE, own);
            if let Some(rage) = rung(&RAGE_RUNGS, f.enemy_stacks(&RAGE)) {
                f.queue_on_applier(&FLARE, rage);
                f.revoke_on(enemy, &RAGE);
            }
            if f.enemy_stacks(&FLARE_RETAINED) == 0 {
                f.remove_on(enemy, &FLARE, (held as f64 * FLARE_SPENT).ceil() as i32);
            }
        }),
        ..STATUSES.ticks(10031000)
    }),
    ..status("Electro Flare", 10031000)
};
pub const NEGATIVE_STATUSES: [E; 6] = [&HAVOC_BANE, &CHAFE, &FLARE, &BURST, &EROSION, &FRAZZLE];
impl Fight {
    pub fn has_negative_status(&self) -> bool {
        NEGATIVE_STATUSES.iter().any(|g| self.enemy_stacks(g) > 0)
    }
}

pub const MAX_OFFTUNE: f64 = 392_000.0;
const RES: f64 = -ENEMY.res;

pub static BASE_RESISTANCE: Effect = Effect {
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
static BREAK_COOLDOWN: Effect = Effect {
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
static BREAK_QUEUED: Effect = BUFF;
// Where a kit can lay a Shifting, no break goes ahead of one.
pub static TUNE_SHIFTABLE: Effect = BUFF;
// A plan for the fight's breaks: how many presses that could have cut into one to let pass before each.
#[derive(Clone, Default)]
pub struct Placed {
    pub holds: Vec<usize>,
    pub breaks: Vec<PlacedBreak>,
    pub shifted: bool,
    keeps_forks: bool,
    fork: Option<Rc<Fight>>,
    presses: usize,
    could_cut: usize,
    last_it_could_cut: Option<usize>,
    came_out_of: Option<usize>,
}
#[derive(Clone)]
pub struct PlacedBreak {
    pub at: i32,
    pub out_of: usize,
    pub fork: Option<Rc<Fight>>,
}
impl Placed {
    pub fn new(holds: &[usize], keeps_forks: bool) -> Placed {
        Placed { holds: holds.to_vec(), keeps_forks, ..Placed::default() }
    }
    pub fn forget_forks(&mut self) {
        self.breaks.iter_mut().for_each(|placed| placed.fork = None);
        self.fork = None;
    }
    pub(super) fn cuts(&mut self) {
        self.came_out_of = self.came_out_of.or(Some(self.could_cut));
    }
    fn held(&self) -> usize {
        self.holds.get(self.breaks.len()).copied().unwrap_or(0)
    }
    fn holds_off(&mut self) -> bool {
        if self.last_it_could_cut.replace(self.presses) != Some(self.presses) {
            self.could_cut += 1;
        }
        self.could_cut <= self.held()
    }
    fn may_cut_next(&self) -> bool {
        self.came_out_of.is_none() && self.last_it_could_cut != Some(self.presses) && self.could_cut >= self.held()
    }
    fn came_out(&mut self, at: i32) {
        let out_of = self.came_out_of.take().unwrap_or(self.could_cut).max(self.held() + 1);
        self.breaks.push(PlacedBreak { at, out_of, fork: self.fork.take() });
        (self.could_cut, self.last_it_could_cut) = (0, None);
    }
}
static BREAK_BUTTON: Effect = Effect { duration: Duration::Frames(300), ..BUFF };

// The enemy's own effect.
pub static TUNE_BREAK_ENEMY: Effect = Effect {
    name: "Tune Break",
    on_cast: Some(|f| {
        let (enemy, press) = (f.enemy(), f.press);
        let (breaks, real) = (f.runs(&TUNE_BREAK), f.clock.real);
        f.placed.presses += usize::from(!f.triggered);
        if breaks {
            f.placed.came_out(real);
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
    name: named("Auto Generated"),
    element: PHYSICAL,
    scaling: Scaling::Tune,
    cast: Cast::TuneBreak,
    kind: BREAK_TYPE,
    input: Input::TuneBreak,
    needs: &[BREAK_FILLED],
    cast_priority: 11,
    casts: &[(Kind::Offtune, -MAX_OFFTUNE)],
    end_position: Position::Grounded,
    effect: Effect {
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
        blocks: no_swap(frames),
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
        if !self.is_offtune_full() {
            return;
        }
        let playing = self.me().playing.map(|row| &self.rows[row]);
        if playing.is_some_and(|row| self.clock.real < row.at + row.press.clears_break.unwrap_or(0)) {
            return;
        }
        self.apply_on(self.enemy(), &BREAK_BUTTON, 1);
    }
    pub(super) fn keep_fork(&mut self, watch: &Watch) {
        if !self.placed.keeps_forks || !self.placed.may_cut_next() || self.in_start {
            return;
        }
        if watch.takes_break && self.ready_break(watch.press).is_some() {
            self.fork(watch);
        }
    }
    // Apart: a whole fight on the stack of what runs on every frame is over a page of it, which is checked at each call.
    #[cold]
    #[inline(never)]
    fn fork(&mut self, watch: &Watch) {
        self.placed.fork = None;
        let mut fork = self.clone();
        fork.watch = Some(Box::new(watch.asking_afresh()));
        self.placed.fork = Some(Rc::new(fork));
    }
    fn ready_break(&self, behind: P) -> Option<P> {
        if !self.is_offtune_full() {
            return None;
        }
        let same = |a: &Option<P>, b: &Option<P>| a.map(std::ptr::from_ref) == b.map(std::ptr::from_ref);
        self.hedged(self.active, |f| f.break_ready(behind), same)
    }
    // The Tune Break the active member can cut into behind this press, every press after it still valid.
    pub(super) fn break_for(&mut self, behind: P) -> Option<P> {
        let tb = self.ready_break(behind)?;
        (!self.placed.holds_off()).then_some(tb)
    }
    fn break_ready(&self, behind: P) -> Option<P> {
        let who = self.active;
        let held = |g| self.stacks_on(self.enemy(), g) > 0;
        if held(&BREAK_QUEUED)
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
        for (next, _) in self.written(View { position: at, ..view }) {
            if !skipped && next.cast.is_dodge() && is_plain_dodge(next) {
                skipped = true;
                continue;
            }
            let after = View { after: Some(tb), position: at, ..View::default() };
            if first && self.verdict(next, who, after) == Verdict::Missed {
                return None;
            }
            let keeps = first && next.action.keeps_chain;
            first = keeps;
            if next.swap_out {
                // The Intro behind an Outro has a stand of its own; a plain swap hands on the one she leaves in.
                return (next.cast == Cast::Outro || at == view.position).then_some(tb);
            }
            let stand = next.action.cast_position;
            if stand != Position::Any && stand != at {
                return None;
            }
            if !keeps && (stand != Position::Any || next.moves_from(at)) {
                break;
            }
        }
        Some(tb)
    }
    // Plays it ahead of a written step; a plain dodge written there is what it stood in for.
    pub(super) fn take_break(&mut self, step: Step, p: P) {
        (self.who, self.effect) = (self.active, &NOTHING);
        self.apply_on(self.enemy(), &BREAK_QUEUED, 1);
        if matches!(step.does, Does::Dodge) && is_plain_dodge(p) {
            self.members[self.active].last_press = Some(p);
        } else {
            self.steps.put_back(step);
        }
        self.steps.put_back(Step { does: Does::Break, effect: Some(&TUNE_BREAK_ENEMY), ..STEP });
    }
}

const INTERFERED: Effect = Effect { duration: Duration::Frames(60 * 8), ..BUFF };
pub static RUPTURE_INTERFERED: Effect = Effect { name: "Tune Rupture - Interfered", ..INTERFERED };
pub static STRAIN_INTERFERED: Effect =
    Effect { name: "Tune Strain - Interfered", duration: Duration::Frames(60 * 30), ..BUFF };
pub static HACK_INTERFERED: Effect = Effect { name: "Tune Hack - Interfered", ..INTERFERED };
pub static CONCORD_INTERFERED: Effect =
    Effect { name: "Tune Concord - Interfered", max_stacks: 5, duration: Duration::Frames(60 * 30), ..BUFF };
const INTERFEREDS: [E; 4] = [&RUPTURE_INTERFERED, &STRAIN_INTERFERED, &HACK_INTERFERED, &CONCORD_INTERFERED];
static CONCORD_MARKER: Effect = Effect { duration: Duration::Frames(60), ..BUFF };

pub static RUPTURE_SHIFTING: Effect = shifting("Tune Rupture - Shifting", |f| shift(f, &RUPTURE_INTERFERED, 1));
pub static STRAIN_SHIFTING: Effect = shifting("Tune Strain - Shifting", |f| shift(f, &STRAIN_INTERFERED, 1));
pub static HACK_SHIFTING: Effect = shifting("Tune Hack - Shifting", |f| shift(f, &HACK_INTERFERED, 1));
pub static CONCORD_SHIFTING: Effect =
    shifting("Tune Concord - Shifting", |f| shift(f, &CONCORD_INTERFERED, f.enemy_max(&CONCORD_INTERFERED)));
static SHIFTINGS: [E; 4] = [&RUPTURE_SHIFTING, &STRAIN_SHIFTING, &HACK_SHIFTING, &CONCORD_SHIFTING];
const fn shifting(name: &'static str, on_hit: Hook) -> Effect {
    Effect { name, duration: Duration::Frames(60 * 25), on_hit: Some(on_hit), replaces: &SHIFTINGS, ..BUFF }
}
// On the break's last hit alone: a Shifting its own hits lay waits for the next break.
fn shift(f: &mut Fight, interfered: E, stacks: i32) {
    if !f.runs(&TUNE_BREAK) || !f.last_hit() {
        return;
    }
    let enemy = f.enemy();
    f.revoke_on(enemy, f.effect);
    INTERFEREDS.iter().filter(|g| !std::ptr::eq(**g, interfered)).for_each(|g| f.revoke_on(enemy, g));
    f.apply_on(enemy, interfered, stacks);
    // The break's time stop holds the game timer, so an older marker would outlast it.
    f.revoke_on(enemy, &CONCORD_MARKER);
}
pub fn lay_shifting(f: &mut Fight, shifting: E) {
    f.apply_on(f.enemy(), shifting, 1);
}
impl Fight {
    pub(super) fn replace_with(&mut self, effect: E) {
        let others = effect.replaces.iter().filter(|other| !std::ptr::eq(**other, effect));
        others.for_each(|other| self.revoke_on(self.enemy(), other));
        self.placed.shifted |= std::ptr::eq(effect, &RUPTURE_SHIFTING) || std::ptr::eq(effect, &STRAIN_SHIFTING);
    }
}

// Asked on every hit: whether a break just laid this Interfered.
pub fn broke_into(f: &Fight, interfered: E) -> bool {
    f.runs(&TUNE_BREAK) && f.applied(interfered) > 0
}
// The payout of who has one while the enemy is in Tune Strain - Interfered.
pub const STRAIN_CONVERT: Convert = Convert {
    when: Trigger::Not(&Trigger::Type(&[BREAK_TYPE])),
    from: Stat::TBB,
    to: (Stat::AmpStrain, ANY),
    each: Some(&STRAIN_INTERFERED),
    late: true,
    ..CONVERT
};
pub static CONCORD_RESPONDER: Effect = BUFF;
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
        f.remove_on(enemy, &CONCORD_INTERFERED, 1);
    }
    f.queue(response);
}

// Spent by its holder's Outro, for the next resonator's Intro to pay out.
pub static UNISON: Effect = Effect {
    name: "Unison",
    on_cast: Some(|f| {
        if f.casting(Cast::Outro) {
            f.revoke(&UNISON);
            f.to_next(&UNISON_INTRO);
        }
    }),
    ..BUFF
};
pub static UNISON_INTRO: Effect = UNTIL_INTRO;
pub static UNISON_RESPONSE: Effect = UNTIL_INTRO;
const UNTIL_INTRO: Effect = Effect {
    on_hit: Some(|f| {
        if f.casting(Cast::Intro) && f.last_hit() && f.hit().is_some_and(|hit| hit.mv == 0.0) {
            f.revoke(f.effect);
        }
    }),
    on_after_hit: Some(|f| {
        if f.casting(Cast::Intro) && f.last_hit() {
            f.revoke(f.effect);
        }
    }),
    on_end: Some(|f| {
        if f.casting(Cast::Intro) && f.press.nth_hit(0).is_none() {
            f.revoke(f.effect);
        }
    }),
    ..BUFF
};
pub const GAINED_UNISON: Trigger = Trigger::Applied(&[&UNISON]);
pub const UNISON_RESPONDED: Trigger = Trigger::Applied(&[&UNISON_RESPONSE]);
pub fn respond_to_unison(f: &mut Fight) {
    if f.is_held(&UNISON_INTRO) {
        f.apply(&UNISON_RESPONSE, 1);
    }
}
// Asked on a cast.
pub fn consumed_concerto(f: &Fight) -> bool {
    !f.casting(Cast::Outro) && f.press.gives[Kind::Concerto] + f.gained_of(Kind::Concerto) < 0.0
}

// Whoever wears this takes part in Unison Boon.
pub static BOON_REACTOR: Effect = BUFF;
pub static UNISON_BOON: Effect = Effect {
    name: "Unison Boon",
    max_stacks: 4,
    duration: Duration::Frames(60 * 30),
    stats: &[(Stat::Amp3203, 3.0, ANY)],
    per_stack: true,
    ..BUFF
};
fn reactors(f: &Fight) -> Vec<usize> {
    (0..f.team()).filter(|&who| f.stacks_on(who, &BOON_REACTOR) > 0).collect()
}
// A stack for everybody the first time under each marker, and a fresh timer after.
pub fn grant_boon(f: &mut Fight, marker: E) {
    let standing = (0..f.team()).any(|who| f.stacks_on(who, &UNISON_BOON) > 0);
    let known = standing && f.is_held(marker);
    let hook: Hook = if known { |f| f.apply(&UNISON_BOON, 0) } else { |f| f.apply(&UNISON_BOON, 1) };
    for who in reactors(f) {
        f.do_as(who, hook);
    }
    if !known {
        f.apply(marker, 1);
    }
}
pub fn take_boon(f: &mut Fight) {
    for who in reactors(f) {
        f.do_as(who, |f| f.remove(&UNISON_BOON, 1));
    }
}
