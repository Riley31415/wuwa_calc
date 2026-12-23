use std::fmt;

use super::action::{Action, DESPAWN_TIME, NEVER, P, Shot};
use super::clock::Clock;
use super::cooldowns::Spent;
use super::gauges::Regen;
use super::gear::{Change, Duration, G, GAIN, Gain, Holder, Hook, NOTHING, Stacks, phase};
use super::pool::{Held, Pool};
use super::resonator::{Moves, Resonator};
use super::rotation::Chain;
use super::stamina::Stamina;
use super::stats::*;
use super::steps::{Does, Steps, WAIT};
use super::ticks::Ticked;
use super::trace::Trace;
use super::tunebreak::Placed;
use super::watch::Watch;

// Which of a press's moments runs: all of it at once, or its cast, one bullet, its end.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Part {
    Whole,
    Cast,
    Hit(usize),
    End,
}

#[derive(Clone, Copy)]
pub enum Reason {
    Swap,
    NoSwap,
    SwapCooldown,
    Input,
    Concerto,
    Cooldown(P),
    Before(P),
    Hit(P),
    Named(&'static str),
}
#[derive(Clone, Copy)]
pub struct Wait {
    pub frames: i32,
    pub why: Reason,
    // Counted on the game clock, not the real one.
    pub game: bool,
    // Whose hooks run as it starts.
    pub press: P,
}
impl Wait {
    pub fn real(frames: i32, why: Reason) -> Wait {
        Wait { frames, why, game: false, press: WAIT.press() }
    }
    pub fn game(frames: i32, why: Reason) -> Wait {
        Wait { game: true, ..Wait::real(frames, why) }
    }
}
impl fmt::Display for Reason {
    fn fmt(&self, to: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Reason::Swap => write!(to, "Swap"),
            Reason::NoSwap => write!(to, "No-swap frames"),
            Reason::SwapCooldown => write!(to, "Swap cooldown"),
            Reason::Input => write!(to, "Input"),
            Reason::Concerto => write!(to, "Concerto"),
            Reason::Cooldown(p) => write!(to, "{}'s cooldown", p.action.label),
            Reason::Before(p) => write!(to, "{}", p.name),
            Reason::Hit(p) => write!(to, "{} to hit", p.name),
            Reason::Named(what) => write!(to, "{what}"),
        }
    }
}

#[derive(Clone, Copy)]
pub enum Due {
    Play(P, Part),
    Do(Hook),
    Qte,
}
// Something set to happen at a frame of the real clock.
#[derive(Clone, Copy)]
pub struct Timed {
    pub due: i32,
    pub does: Due,
    pub who: usize,
    pub row: Option<usize>,
    pub away: bool,
    pub triggered: bool,
    // Its press plays on behind whoever swapped in.
    pub behind: bool,
    pub cast_at: i32,
    // The gear whose hook asked for it.
    pub by: Option<G>,
}
// Set to play behind the next press, moved by the motion stop that one makes.
#[derive(Clone, Copy)]
pub struct Behind {
    pub action: &'static Action,
    pub who: usize,
    pub at: i32,
    pub by: G,
}
#[derive(Clone, Copy)]
pub struct Handoff {
    pub from: Option<&'static Chain>,
    pub real: i32,
    pub game: i32,
}

pub struct Played {
    pub press: P,
    pub who: usize,
    pub at: i32,
    pub section: usize,
    // Hits of its own still to land.
    pub pending: usize,
    // Queued by a hook, not written.
    pub queued: bool,
    // The next press came out of it, before or as it ended.
    pub cut: bool,
}
pub struct Damage {
    pub at: i32,
    pub row: usize,
    pub who: usize,
    pub avg: f64,
    // Where what it comes to on each of their other builds starts in `Fight::rated`.
    pub rated: usize,
}

pub struct Member {
    pub resonator: &'static Resonator,
    pub moves: &'static Moves,
    pub energy: f64,
    pub concerto: f64,
    pub forte: [f64; 3],
    pub cooldowns: Vec<Spent>,
    // Every Intro its rotation opens a chain on.
    pub intros: Vec<P>,
    pub visit: Option<&'static Chain>,
    // How many presses written for every other visit it came by.
    pub every_other: usize,
    pub last_press: Option<P>,
    pub chain_kept: Option<P>,
    pub position: Option<Position>,
    pub playing: Option<usize>,
    pub ends_at: i32,
    pub fades: bool,
    pub handoff_at: i32,
    // Its transform holds the field until then: nobody may come in.
    pub transform_until: i32,
    pub swap_ready_at: i32,
    pub er: Regen,
    // Its innate, echo and other stats that nothing in a fight changes.
    pub stats: Vec<StatLine>,
    // Those and what constant gear pays, by the tags of the hit.
    pub constants: Vec<Row>,
    // Other stats to rate every hit on, which play the same fight, and what they change by those tags.
    pub others: Vec<Vec<StatLine>>,
    pub changes: Vec<(u32, Vec<Row>)>,
}
impl Member {
    pub fn new(resonator: &'static Resonator, moves: &'static Moves, stats: Vec<StatLine>) -> Member {
        Member {
            resonator,
            moves,
            energy: resonator.max_energy,
            concerto: 0.0,
            forte: [0.0; 3],
            cooldowns: Vec::new(),
            intros: Vec::new(),
            visit: None,
            every_other: 0,
            last_press: None,
            chain_kept: None,
            position: None,
            playing: None,
            ends_at: -NEVER,
            fades: false,
            handoff_at: -1,
            transform_until: -NEVER,
            swap_ready_at: -NEVER,
            er: Default::default(),
            stats,
            constants: Vec::new(),
            others: Vec::new(),
            changes: Vec::new(),
        }
    }
    pub fn stands_at(&self, real: i32) -> bool {
        real < self.ends_at + if self.fades { DESPAWN_TIME } else { 0 }
    }
}

// Why a fight can't be played on.
#[derive(Clone, Debug)]
pub enum Stop {
    // A Liberation came up short: this member wants this much constant ER.
    Energy { who: usize, need: f64 },
    Invalid(String),
}

// Lists a fight fills over and over.
#[derive(Default)]
pub(super) struct Scratch {
    pub hooks: Vec<Held>,
    pub ends: Vec<Held>,
    pub gone: Vec<G>,
    pub ticks: Vec<Ticked>,
    pub due: Vec<Timed>,
    pub frames: Vec<u8>,
}
struct Count {
    gear: G,
    by: usize,
    n: i32,
}
fn total(of: &[Count], met: impl Fn(&Count) -> bool) -> i32 {
    of.iter().filter(|c| met(c)).map(|c| c.n).sum()
}

pub struct Fight {
    pub members: Vec<Member>,
    // Each member's, then the team's, then the enemy's.
    pub pools: Vec<Pool>,
    pub clock: Clock,
    pub plays_to: i32,
    pub wait_until: i32,
    pub next_expiry: i32,
    pub timed: Vec<Timed>,
    pub steps: Steps,
    pub rows: Vec<Played>,
    // Those pressed after the frame the fight ends on.
    pub past_end: std::ops::Range<usize>,
    pub damage: Vec<Damage>,
    pub rated: Vec<f64>,
    pub section: usize,
    pub offtune: f64,
    pub stamina: Stamina,
    pub outro_queue: Vec<G>,
    pub qte_queue: Vec<G>,
    pub qte_team_queue: Vec<G>,
    pub(super) behind: Vec<Behind>,
    pub stop: Option<Stop>,
    pub log: Option<Vec<String>>,
    pub trace: Option<Box<Trace>>,

    // Whose turn it is, who holds the field, who pressed last.
    pub active: usize,
    pub on_field: Option<usize>,
    pub presser: Option<usize>,
    pub last_actor: Option<usize>,
    pub last_own: Option<usize>,
    pub swap_paid: bool,
    pub break_cut: bool,
    pub(super) watch: Option<Box<Watch>>,
    pub wait_cut: Option<(Wait, i32)>,
    // How much later the last press's motion stop left everybody off field.
    pub(super) shifted: i32,
    pub neutral: bool,
    pub no_swap_until: i32,
    // Who comes in on the next swap, and which way round the team an Outro hands over.
    pub swap_to: Option<usize>,
    pub hands_back: bool,
    // In the presses before the first visit, and in the last of them.
    pub in_start: bool,
    pub to_opener: bool,
    pub(super) handoff: Option<Handoff>,
    // Which visit came after which, where a double Intro makes that more than going round the team.
    pub successors: Option<Successors>,
    pub successor_missed: bool,
    pub placed: Option<Placed>,

    // What the running hook reads: its holder, its gear and stacks, the press and which part of it.
    pub who: usize,
    pub gear: G,
    pub stacks: i32,
    pub press: P,
    pub part: Part,
    pub bullet: Option<usize>,
    pub word: u32,
    pub triggered: bool,
    // The press it lands for, when that was cast, and the wait it is.
    pub row: usize,
    pub cast_at: i32,
    pub waited: i32,
    pub dropped: Option<Cast>,
    pub tick_at: Option<i32>,
    pub tick_nth: i32,
    pub gain: Gain,
    pub gaining: bool,
    pub in_hit: bool,
    // Each on a member, or on whoever holds the field.
    pub queued: Vec<(Does, Option<usize>, Option<G>)>,
    pub(super) scratch: Scratch,
    inflicted: Vec<Count>,
    consumed: Vec<Count>,
    // How much each gear lets the enemy hold of another past its own cap.
    raises: Vec<(G, &'static str, i32)>,
    source: Vec<u8>,
    // The echoes each record a holder has counts as cast.
    echoes: Vec<(usize, G, &'static Action)>,
}
const NOBODY: u8 = u8::MAX;
pub type Successors = Vec<(&'static Chain, usize)>;

impl Fight {
    pub fn new(members: Vec<Member>) -> Fight {
        let pools = vec![Pool::new(); members.len() + 2];
        Fight {
            members,
            pools,
            clock: Clock::default(),
            plays_to: 0,
            wait_until: 0,
            next_expiry: NEVER,
            timed: Vec::new(),
            steps: Steps::default(),
            rows: Vec::with_capacity(256),
            past_end: 0..0,
            damage: Vec::with_capacity(512),
            rated: Vec::new(),
            section: 0,
            offtune: 0.0,
            stamina: Stamina::new(),
            outro_queue: Vec::new(),
            qte_queue: Vec::new(),
            qte_team_queue: Vec::new(),
            behind: Vec::new(),
            stop: None,
            log: None,
            trace: None,
            active: 0,
            on_field: Some(0),
            presser: None,
            last_actor: None,
            last_own: None,
            swap_paid: false,
            break_cut: false,
            watch: None,
            wait_cut: None,
            shifted: 0,
            neutral: false,
            no_swap_until: -NEVER,
            swap_to: None,
            hands_back: false,
            in_start: false,
            to_opener: false,
            handoff: None,
            successors: None,
            successor_missed: false,
            placed: None,
            who: 0,
            gear: &NOTHING,
            stacks: 0,
            press: WAIT.press(),
            part: Part::Whole,
            bullet: None,
            word: 0,
            triggered: false,
            row: 0,
            cast_at: 0,
            waited: 0,
            dropped: None,
            tick_at: None,
            tick_nth: 0,
            gain: GAIN,
            gaining: false,
            in_hit: false,
            queued: Vec::new(),
            scratch: Scratch::default(),
            inflicted: Vec::new(),
            consumed: Vec::new(),
            raises: Vec::new(),
            source: Vec::new(),
            echoes: Vec::new(),
        }
    }
    pub fn team(&self) -> usize {
        self.members.len()
    }
    pub fn enemy(&self) -> usize {
        self.members.len() + 1
    }
    // Worn from the start: a member's as themselves, the enemy's as the first of the team.
    pub fn equip(&mut self, on: usize, gear: G) {
        self.who = if on < self.team() { on } else { 0 };
        self.trace_worn(on, gear);
        self.apply_on(on, gear, 1);
        self.source[gear.index()] = on as u8;
        self.gear = gear;
        gear.start(self);
        self.gear = &NOTHING;
        self.next_moment();
    }
    pub fn fail(&mut self, why: impl FnOnce(&Fight) -> String) {
        if self.stop.is_none() {
            self.stop = Some(Stop::Invalid(why(self)));
        }
    }
    pub fn name(&self, who: usize) -> &'static str {
        self.members[who].resonator.name
    }

    pub fn me(&self) -> &Member {
        &self.members[self.who]
    }
    pub fn casting(&self, cast: Cast) -> bool {
        self.dropped != Some(cast) && self.press.casts(cast)
    }
    // Whether the running press is this one or a form of it.
    pub fn runs(&self, action: &'static Action) -> bool {
        self.press.is(action)
    }
    pub fn runs_any(&self, actions: &[&'static Action]) -> bool {
        actions.iter().any(|a| self.runs(a))
    }
    pub fn on_bullet(&self, n: i32) -> bool {
        let count = self.press.shots.len() as i32;
        self.bullet.is_some_and(|at| at as i32 == if n < 0 { count + n } else { n })
    }
    pub fn is_type(&self, tag: Tag) -> bool {
        self.bullet.is_some() && tag.tags(self.word)
    }
    // Makes the running hit this type or subtype, for all that asks and pays after.
    pub fn retype(&mut self, tag: Tag) {
        self.word = tag.over(self.word);
    }
    pub fn hit(&self) -> Option<&'static Shot> {
        self.bullet.map(|n| &self.press.shots[n])
    }
    pub fn last_hit(&self) -> bool {
        self.bullet.is_some() && (self.part == Part::Whole || self.rows[self.row].pending <= 1)
    }
    // The frames the running part holds the clock when nothing cuts it: its own, and those past its end.
    pub(super) fn cast_cost(&self) -> (i32, i32) {
        if self.part == Part::Cast && self.press.casts_instantly() { (0, 0) } else { self.press.cost(None) }
    }
    // Whether the running cast holds the clock at all.
    pub fn takes_time(&self) -> bool {
        let (own, past) = self.cast_cost();
        own + past > self.press.timestop.1.max(self.clock.frozen_within(self.clock.real, NEVER))
    }
    // Whether whoever acts holds the field.
    pub fn is_active(&self) -> bool {
        self.on_field == Some(self.active)
    }
    // A whole press's bullet lands with its cast, so its own moment comes after.
    pub fn hits_as_cast(&self) -> bool {
        self.part == Part::Whole && !self.press.shots.is_empty()
    }
    // When the last press is played out.
    pub fn free_at(&self) -> i32 {
        self.clock.real.max(self.plays_to)
    }
    pub fn press_cut(&self) -> bool {
        self.rows[self.row].cut
    }
    // The press before this one, on their own field time.
    pub fn after(&self, action: &'static Action) -> bool {
        self.me().last_press.is_some_and(|p| p.is(action))
    }
    // What their next press takes this one for.
    pub fn chain_as(&mut self, press: P) {
        self.members[self.who].chain_kept = Some(press);
    }
    pub fn forte(&self, bar: usize) -> f64 {
        self.me().forte[bar - 1]
    }
    pub fn set_forte(&mut self, bar: usize, to: f64) {
        let was = self.traced_bars();
        self.members[self.who].forte[bar - 1] = to;
        self.trace_loose(was);
    }
    pub fn add_stamina(&mut self, n: f64) {
        self.stamina.add(self.clock.game, n);
    }
    pub fn next_out(&self) -> usize {
        let n = self.team();
        (self.active + if self.hands_back { n - 1 } else { 1 }) % n
    }

    pub fn stacks_on(&self, on: usize, gear: G) -> i32 {
        self.pools[on].stacks(gear)
    }
    pub fn stacks_of(&self, gear: G) -> i32 {
        self.stacks_on(self.who, gear)
    }
    pub fn is_held(&self, gear: G) -> bool {
        self.pools[self.who].has(gear)
    }

    // On them, the team or the enemy.
    pub fn holds(&self, who: usize, gear: G) -> bool {
        [who, self.team(), self.enemy()].iter().any(|&on| self.pools[on].has(gear))
    }
    pub fn held(&self, on: usize, gear: G) -> Option<Held> {
        self.pools[on].get(gear)
    }
    // Game frames until it runs out.
    pub fn left(&self, on: usize, gear: G) -> i32 {
        self.held(on, gear).filter(|h| h.expires < NEVER).map_or(0, |h| h.expires - self.clock.game)
    }

    pub fn source_of(&self, gear: G) -> Option<usize> {
        self.source.get(gear.index()).filter(|&&who| who != NOBODY).map(|&who| who as usize)
    }
    // What gear puts up is its source's, not its holder's.
    fn attribute(&mut self, gear: G) {
        let by = self.source_of(self.gear).unwrap_or(self.who);
        gear.register();
        let k = gear.index();
        if k >= self.source.len() {
            self.source.resize(k + 128, NOBODY);
        }
        self.source[k] = by as u8;
    }
    pub fn applied(&self, gear: G) -> i32 {
        total(&self.inflicted, |c| std::ptr::eq(c.gear, gear))
    }
    pub fn applied_by(&self, gear: G, who: usize) -> i32 {
        total(&self.inflicted, |c| c.by == who && std::ptr::eq(c.gear, gear))
    }
    pub(super) fn put_up(&self) -> impl Iterator<Item = G> {
        self.inflicted.iter().map(|c| c.gear)
    }
    pub fn consumed_any(&self) -> i32 {
        total(&self.consumed, |_| true)
    }
    pub fn consumed_by(&self, gear: G, who: usize) -> i32 {
        total(&self.consumed, |c| c.by == who && std::ptr::eq(c.gear, gear))
    }
    pub(super) fn next_moment(&mut self) {
        self.inflicted.clear();
        self.consumed.clear();
    }

    fn raiser(&self) -> &'static str {
        let own = std::ptr::eq(self.gear, &self.press.action.gear);
        if own { &self.press.name } else { self.gear.name }
    }
    // Each gear once, by its name.
    pub fn raise_max(&mut self, gear: G, n: i32) {
        let by = self.raiser();
        if !self.raises.iter().any(|(of, who, _)| std::ptr::eq(*of, gear) && *who == by) {
            self.raises.push((gear, by, n));
        }
    }
    pub fn drop_max(&mut self, gear: G) {
        let by = self.raiser();
        self.raises.retain(|(of, who, _)| !(std::ptr::eq(*of, gear) && *who == by));
        let over = self.enemy_stacks(gear) - self.enemy_max(gear);
        if over > 0 {
            self.remove_on(self.enemy(), gear, over);
        }
    }
    pub fn enemy_max(&self, gear: G) -> i32 {
        gear.max_stacks + self.raises.iter().filter(|(of, ..)| std::ptr::eq(*of, gear)).map(|(.., n)| n).sum::<i32>()
    }
    pub fn enemy_stacks(&self, gear: G) -> i32 {
        self.stacks_on(self.enemy(), gear)
    }
    pub fn team_stacks(&self, gear: G) -> i32 {
        self.stacks_on(self.team(), gear)
    }
    // Spends the enemy's.
    pub fn consume(&mut self, gear: G, n: i32) {
        let n = n.min(self.enemy_stacks(gear));
        if n > 0 {
            self.consumed.push(Count { gear, by: self.who, n });
            self.remove_on(self.enemy(), gear, n);
        }
    }

    // Counted as applied ahead of any cap: putting up what is already full still inflicts it.
    fn put(&mut self, on: usize, gear: G, n: i32) {
        if n > 0 {
            let by = self.source_of(gear).unwrap_or(usize::MAX);
            self.inflicted.push(Count { gear, by, n });
        }
        let held = self.stacks_on(on, gear);
        let max = if on == self.enemy() { self.enemy_max(gear) } else { gear.max_stacks };
        let stacks = (held + n).min(max);
        self.set_stacks(on, gear, stacks, held);
        self.next_expiry = self.next_expiry.min(self.pools[on].next_expiry);
    }
    fn set_stacks(&mut self, on: usize, gear: G, stacks: i32, held: i32) {
        let frames = match gear.duration {
            Duration::Frames(frames) => frames,
            Duration::By(frames) => frames(self, stacks),
        };
        let pool = &mut self.pools[on];
        if self.in_hit && stacks != held {
            pool.keep();
        }
        pool.set(gear, stacks, (frames > 0).then_some(self.clock.game + frames));
        if held == 0 && gear.phases() & phase::CONSTANT != 0 {
            self.constants_changed();
        }
    }
    fn constants_changed(&mut self) {
        for m in &mut self.members {
            m.constants.clear();
        }
    }
    pub fn apply_on(&mut self, on: usize, gear: G, n: i32) {
        if on == self.enemy() && gear.barred_by.is_some_and(|by| self.stacks_on(on, by) > 0) {
            return;
        }
        self.attribute(gear);
        self.put(on, gear, n);
    }
    pub fn apply(&mut self, gear: G, n: i32) {
        self.apply_on(self.who, gear, n);
    }
    // Sets the holder's to a number of stacks, whatever they held.
    pub fn hold(&mut self, gear: G, n: i32) {
        self.hold_on(self.who, gear, n);
    }
    pub fn hold_on(&mut self, on: usize, gear: G, n: i32) {
        let held = self.stacks_on(on, gear);
        if n <= 0 {
            self.revoke_on(on, gear);
        } else if n >= held {
            self.apply_on(on, gear, n - held);
        } else {
            self.attribute(gear);
            self.set_stacks(on, gear, n, held);
            self.next_expiry = self.next_expiry.min(self.pools[on].next_expiry);
        }
    }
    pub fn extend(&mut self, gear: G, frames: i32) {
        self.pools[self.who].extend(gear, frames);
    }
    pub fn revoke_on(&mut self, on: usize, gear: G) {
        if !self.pools[on].has(gear) {
            return;
        }
        if self.in_hit {
            self.pools[on].keep();
        }
        self.pools[on].remove(gear);
        if gear.phases() & phase::CONSTANT != 0 {
            self.constants_changed();
        }
        for lost in gear.lost_with_it {
            self.revoke_on(on, lost);
        }
    }
    pub fn revoke(&mut self, gear: G) {
        self.revoke_on(self.who, gear);
    }
    // Whether the running echo is not in that record of theirs yet: it is from here on, while they hold the record.
    pub fn first_echo_on(&mut self, on: usize, record: G) -> bool {
        if self.stacks_on(on, record) == 0 {
            self.echoes.retain(|e| e.0 != on || !std::ptr::eq(e.1, record));
            self.apply_on(on, record, 1);
        }
        // Every press of a multi-press echo is that one echo, and a kit's own counts by its press.
        let cast = self.press.action.root();
        let same = |of: &'static Action| match (of.mainslot, cast.mainslot) {
            (Some(of), Some(cast)) => std::ptr::eq(of, cast),
            _ => std::ptr::eq(of, cast),
        };
        let first = !self.echoes.iter().any(|e| e.0 == on && std::ptr::eq(e.1, record) && same(e.2));
        if first {
            self.echoes.push((on, record, cast));
        }
        first
    }
    pub fn first_echo(&mut self, record: G) -> bool {
        self.first_echo_on(self.who, record)
    }
    pub fn remove_on(&mut self, on: usize, gear: G, n: i32) {
        let left = self.stacks_on(on, gear) - n;
        if left <= 0 {
            self.revoke_on(on, gear);
            return;
        }
        if self.in_hit {
            self.pools[on].keep();
        }
        self.pools[on].set(gear, left, None);
    }
    pub fn remove(&mut self, gear: G, n: i32) {
        self.remove_on(self.who, gear, n);
    }

    pub fn change(&mut self, changes: &[Change]) {
        for c in changes {
            if !c.when.met(self) {
                continue;
            }
            for &Stacks { gear, n, on } in c.takes {
                let on = self.holder(on);
                if n == 0 { self.revoke_on(on, gear) } else { self.remove_on(on, gear, n) }
            }
            for given @ &Stacks { gear, on, .. } in c.gives {
                let n = given.given(&c.when, self);
                match on {
                    Holder::Next | Holder::Qte | Holder::QteTeam => {
                        self.attribute(gear);
                        let queue = match on {
                            Holder::Next => &mut self.outro_queue,
                            Holder::Qte => &mut self.qte_queue,
                            _ => &mut self.qte_team_queue,
                        };
                        queue.extend((0..n).map(|_| gear));
                    }
                    _ => self.apply_on(self.holder(on), gear, n),
                }
            }
            if let Some(gain) = &c.gains {
                self.add_gain(gain);
            }
            for action in c.plays {
                self.queue(action);
            }
        }
    }
    fn holder(&self, on: Holder) -> usize {
        match on {
            Holder::Own => self.who,
            Holder::Team => self.team(),
            Holder::Enemy => self.enemy(),
            _ => unreachable!("a buff on its way to the next resonator can't be taken"),
        }
    }
    pub(super) fn hand_over(&mut self, qte: bool) {
        for gear in std::mem::take(if qte { &mut self.qte_queue } else { &mut self.outro_queue }) {
            self.put(self.who, gear, 1);
        }
        if qte {
            for gear in std::mem::take(&mut self.qte_team_queue) {
                self.put(self.team(), gear, 1);
            }
        }
    }
    pub fn to_next(&mut self, gear: G) {
        self.attribute(gear);
        self.outro_queue.push(gear);
    }

    // Plays beside the fight, on whoever holds the gear that asks.
    pub fn queue(&mut self, action: &'static Action) {
        self.queue_on(self.who, action);
    }
    pub fn queue_on(&mut self, who: usize, action: &'static Action) {
        match self.tick_at {
            Some(at) => self.schedule(at, Due::Play(action.press(), Part::Whole), who),
            None => self.queued.push((Does::Press(action), Some(who), Some(self.gear))),
        }
    }
    // So many frames after its cast, or after the tick that asks.
    pub fn queue_after(&mut self, action: &'static Action, frames: i32) {
        self.schedule(self.tick_at.unwrap_or(self.cast_at) + frames, Due::Play(action.press(), Part::Whole), self.who);
    }
    // On whoever holds the field once the last press is done.
    pub fn queue_on_field(&mut self, action: &'static Action) {
        self.queued.push((Does::Press(action), None, Some(self.gear)));
    }
    pub fn queue_behind_next(&mut self, who: usize, action: &'static Action) {
        self.behind.push(Behind { action, who, at: self.tick_at.unwrap_or(self.cast_at), by: self.gear });
    }
    // Runs as this resonator: at once, or as a moment of its own where a tick asks.
    pub fn do_as(&mut self, who: usize, hook: Hook) {
        match self.tick_at {
            Some(at) => self.schedule(at, Due::Do(hook), who),
            None => self.as_member(who, hook),
        }
    }
    pub fn as_member<T>(&mut self, who: usize, run: impl FnOnce(&mut Fight) -> T) -> T {
        let was = std::mem::replace(&mut self.who, who);
        let out = run(self);
        self.who = was;
        out
    }
    // What it puts up is this gear's.
    pub fn as_gear<T>(&mut self, gear: G, run: impl FnOnce(&mut Fight) -> T) -> T {
        let was = (self.gear, self.stacks);
        (self.gear, self.stacks) = (gear, self.stacks_of(gear));
        let out = run(self);
        (self.gear, self.stacks) = was;
        out
    }
    // Whatever of these presses is still to land never does.
    pub fn cancel(&mut self, presses: &[&'static Action]) {
        let cut = |t: &mut Timed| matches!(t.does, Due::Play(p, _) if presses.iter().any(|a| p.is(a)));
        for t in self.timed.extract_if(.., cut) {
            if let (Due::Play(_, Part::Hit(_)), Some(row)) = (t.does, t.row) {
                self.rows[row].pending -= 1;
            }
        }
    }
    // Everybody else leaves the field where they are.
    pub fn send_others_off(&mut self) {
        let (now, who) = (self.clock.real, self.who);
        for other in (0..self.team()).filter(|&i| i != who) {
            let ends = |t: &Timed| t.behind && t.who == other && t.due > now;
            let rows: Vec<_> = self.timed.iter().filter(|t| ends(t)).map(|t| t.row).collect();
            for row in rows {
                self.drop_unspawned(row, now);
            }
            self.timed.iter_mut().filter(|t| ends(t)).for_each(|t| t.due = now);
            self.timed.sort_by_key(|t| t.due);
            let m = &mut self.members[other];
            m.ends_at = m.ends_at.min(now);
            m.transform_until = m.transform_until.min(now);
            let r = m.resonator;
            if let Some(hook) = r.sent_off {
                self.as_member(other, |f| f.as_gear(&r.gear, hook));
            }
        }
    }

    pub(super) fn schedule(&mut self, due: i32, does: Due, who: usize) {
        let by = Some(self.gear);
        self.insert(Timed {
            due,
            does,
            who,
            row: None,
            away: false,
            triggered: false,
            behind: false,
            cast_at: due,
            by,
        });
    }
    pub(super) fn insert(&mut self, timed: Timed) {
        let at = self.timed.partition_point(|t| t.due <= timed.due);
        self.timed.insert(at, timed);
    }
    pub fn member_of(&self, resonator: &'static Resonator) -> usize {
        self.members.iter().position(|m| std::ptr::eq(m.resonator, resonator)).expect("a teammate")
    }

    // A moment of its own, outside any press: what is held answers it as if cast.
    pub fn moment(&mut self, action: &'static Action, gear: G) {
        let was = std::mem::replace(&mut self.press, action.press());
        self.next_moment();
        self.apply(gear, 1);
        let by = self.gear;
        let mut held = std::mem::take(&mut self.scratch.hooks);
        held.extend(self.pools[self.who].held());
        for g in held.drain(..).map(|h| h.gear) {
            if !g.grants.is_empty() && self.is_held(g) {
                self.gear = g;
                g.grant(self, false);
                g.grant(self, true);
            }
        }
        self.scratch.hooks = held;
        self.gear = by;
        self.press = was;
    }
}
