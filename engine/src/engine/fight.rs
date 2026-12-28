use super::action::{Action, FULL_CONCERTO, NEVER, P, Shot, Timing};
use super::clock::{Clock, Ticked};
use super::eval::{AsOf, Steady};
use super::frames::Kind;
use super::gauges::{Bars, Regen};
use super::gear::{Change, Duration, G, Held, Holder, Hook, NOTHING, Pool, Stacks, phase};
use super::layers::{FIGHT, Layers};
use super::mechanics::Placed;
use super::resonator::{Moves, Resonator};
use super::room::{Room, emptied, keeps_room};
use super::rotation::{Chain, Step, Steps, WAIT};
use super::rules;
use super::run::Watch;
use super::schedule::Course;
use super::stamina::Stamina;
use super::stats::*;
use super::trace::Trace;
use super::valid::Spent;
use std::fmt;

// Which of a press's moments runs: all of it at once, or its cast, one bullet, its end.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Part {
    #[default]
    Whole,
    Cast,
    Hit(usize),
    End,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Reason {
    NoSwap,
    SwapCooldown,
    Input,
    Cooldown(P),
    Before(P),
    Hit(P),
    Named(&'static str),
}
#[derive(Clone, Copy, PartialEq)]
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
            Reason::NoSwap => write!(to, "No-swap frames"),
            Reason::SwapCooldown => write!(to, "Swap cooldown"),
            Reason::Input => write!(to, "Input"),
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
    // The press it is a part of, where it isn't one of its own.
    pub row: Option<usize>,
    // How much later the hits of one of its own land.
    pub shift: i32,
    // The gear whose hook asked for it.
    pub by: Option<G>,
}
impl Timed {
    // A part of an Outro, with nobody on the field.
    pub fn away(&self) -> bool {
        self.row.is_some() && matches!(self.does, Due::Play(p, _) if p.cast == Cast::Outro)
    }
    pub fn is_end(&self) -> bool {
        matches!(self.does, Due::Play(_, Part::End))
    }
}

const DESPAWN_TIME: i32 = 18;

#[derive(Clone)]
pub struct Played {
    pub press: P,
    pub who: usize,
    pub at: i32,
    pub section: usize,
    // Hits of its own still to land.
    pub pending: usize,
    // Asked for by a hook, not written; and played beside the fight.
    pub queued: bool,
    pub triggered: bool,
    // Plays on behind whoever swapped in.
    pub behind: bool,
    // The next press came out of it, before or as it ended.
    pub cut: bool,
}

#[derive(Clone)]
pub struct Member {
    pub resonator: &'static Resonator,
    pub moves: &'static Moves,
    pub bars: Bars,
    // 0: none.
    pub caps: Bars,
    pub cooldowns: Vec<Spent>,
    // Every Intro its rotation opens a chain on.
    pub intros: Vec<P>,
    pub visit: Option<&'static Chain>,
    // How many presses written for every other visit it came by.
    pub every_other: usize,
    pub last_press: Option<P>,
    pub chain_kept: Option<P>,
    pub position: Position,
    pub playing: Option<usize>,
    pub ends_at: i32,
    pub fades: bool,
    // The frame a swap back to them comes off cooldown.
    pub swap_ready_at: i32,
    // Its transform holds the field until then: nobody may come in.
    pub transform_until: i32,
    pub regen: Regen,
    // Its innate and its main echo's stats, which nothing in a fight changes.
    pub stats: Vec<StatLine>,
    // Those and what constant gear pays, by the tags of the hit.
    pub(super) constants: Vec<AsOf<Row>>,
    pub(super) steady: Vec<AsOf<Steady>>,
    // Everything its hits were ever paid, each once.
    pub paid: Vec<Paid>,
    // The ER of those and its gear that buffs come on top of.
    pub worn_er: f64,
    // Where the fight is shown: its main stats and substats, and all the constant ER its bar fills at.
    pub echoes: Vec<StatLine>,
    pub er: f64,
}
impl Member {
    fn take_room(&mut self, last: Member) {
        self.cooldowns = emptied(last.cooldowns);
        self.constants = emptied(last.constants);
        self.steady = emptied(last.steady);
        self.paid = emptied(last.paid);
    }
    pub fn new(resonator: &'static Resonator, moves: &'static Moves, stats: Vec<StatLine>) -> Member {
        Member {
            resonator,
            moves,
            bars: Bars::of(&[(Kind::Energy, resonator.max_energy())]),
            caps: Bars::of(&[
                (Kind::Energy, resonator.max_energy()),
                (Kind::Concerto, FULL_CONCERTO),
                (Kind::Forte1, resonator.max_forte()[0]),
                (Kind::Forte2, resonator.max_forte()[1]),
                (Kind::Forte3, resonator.max_forte()[2]),
            ]),
            cooldowns: Vec::new(),
            intros: Vec::new(),
            visit: None,
            every_other: 0,
            last_press: None,
            chain_kept: None,
            position: Position::Any,
            playing: None,
            ends_at: -NEVER,
            fades: false,
            swap_ready_at: -NEVER,
            transform_until: -NEVER,
            regen: Regen::default(),
            stats,
            constants: Vec::new(),
            steady: Vec::new(),
            paid: Vec::new(),
            worn_er: 0.0,
            echoes: Vec::new(),
            er: 0.0,
        }
    }
    pub fn stands_at(&self, real: i32) -> bool {
        real < self.ends_at + if rules::FADE && self.fades { DESPAWN_TIME } else { 0 }
    }
}

#[derive(Clone)]
struct Count {
    gear: G,
    by: usize,
    n: i32,
    layer: usize,
}

#[derive(Clone, Default)]
pub struct Fight {
    pub members: Vec<Member>,
    // Each member's, then the team's, then the enemy's.
    pub pools: Vec<Pool>,
    pub clock: Clock,
    pub plays_to: i32,
    pub wait_until: i32,
    pub(super) ticked_to: i32,
    pub next_expiry: i32,
    // Of what the fight itself holds.
    pub next_own_expiry: i32,
    pub timed: Vec<Timed>,
    pub steps: Steps,
    pub rows: Vec<Played>,
    // Those pressed after the frame the fight ends on.
    pub past_end: std::ops::Range<usize>,
    pub hits: Vec<Landed>,
    pub alike: Vec<Alike>,
    // What turns one of the running hit's stats into another.
    pub(super) converts: Converts,
    pub section: usize,
    pub offtune: f64,
    pub stamina: Stamina,
    // On their way to who comes in next.
    handed: Vec<(Holder, G, usize)>,
    // To play behind the next press, moved by the motion stop that one makes.
    pub(super) behind: Vec<Timed>,
    // Why it can't be played on.
    pub stop: Option<String>,
    pub log: Option<Vec<String>>,
    pub trace: Option<Box<Trace>>,

    // Whose turn it is, who holds the field, who pressed last.
    pub active: usize,
    pub on_field: Option<usize>,
    pub presser: Option<usize>,
    pub last_actor: Option<usize>,
    pub last_own: Option<usize>,
    pub break_cut: bool,
    pub(super) watch: Option<Box<Watch>>,
    pub wait_cut: Option<Wait>,
    pub neutral: bool,
    pub no_swap_until: i32,
    // Who comes in once whoever is active leaves.
    pub next: usize,
    // In the presses before the first visit.
    pub in_start: bool,
    pub placed: Placed,
    pub(super) course: Course,

    // What the running hook reads: its holder, its gear and stacks, the press and which part of it.
    pub who: usize,
    pub gear: G,
    pub stacks: i32,
    // Whose hook it is: the fight's own, or that of gear it is played beside.
    pub layer: usize,
    pub layers: Layers,
    pub press: P,
    pub part: Part,
    pub bullet: Option<usize>,
    pub word: u32,
    pub triggered: bool,
    // The press it lands for, when that was cast, and the wait it is.
    pub row: usize,
    pub cast_at: i32,
    pub waited: i32,
    pub dropped: Cast,
    pub tick_at: Option<i32>,
    pub tick_nth: i32,
    pub gained: Bars,
    pub gaining: bool,
    pub in_hit: bool,
    // Asked for by the running hooks.
    pub queued: Vec<Timed>,
    // Those still to run, the innermost phase's on top.
    pub(super) hooks: Vec<Held>,
    // Emptied after every use, and kept to be filled again.
    pub(super) ticked: Vec<Ticked>,
    pub(super) landing: Vec<Timed>,
    pub(super) asked: Vec<Timed>,
    pub(super) expired: Vec<(usize, Held)>,
    changing: Vec<usize>,
    pub(super) idle_watch: Option<Box<Watch>>,
    // What the running moment put up, and what it spent of the enemy's, below 0.
    counts: Vec<Count>,
    // How much each gear lets the enemy hold of another past its own cap.
    raises: Vec<(G, &'static str, i32)>,
    // The echoes each record a holder has counts as cast.
    echoes: Vec<(usize, G, &'static Action, usize)>,
}
const NOBODY: u8 = u8::MAX;
keeps_room!(
    Fight: clock, timed, rows, hits, alike, converts, handed, behind, layers, queued, hooks, ticked, landing, asked, expired,
    changing, counts, raises, echoes; each of pools
);

impl Fight {
    // `beside`: how many pieces of gear it is played beside.
    pub fn new(mut members: Vec<Member>, beside: usize, mut last: Fight) -> Fight {
        members.iter_mut().zip(std::mem::take(&mut last.members)).for_each(|(own, last)| own.take_room(last));
        last.empty();
        last.pools.resize_with(members.len() + 2, Pool::default);
        last.layers.make(beside, members.len());
        Fight {
            members,
            press: WAIT.press(),
            next_expiry: NEVER,
            next_own_expiry: NEVER,
            on_field: Some(0),
            no_swap_until: -NEVER,
            ..last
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
        self.layers.of[self.layer].source[gear.index()] = on as u8;
        self.gear = gear;
        gear.start(self);
        self.gear = &NOTHING;
        self.next_moment();
    }
    pub fn equip_beside(&mut self, layer: usize, on: usize, gear: G) {
        self.layer = layer;
        self.equip(on, gear);
        self.layer = FIGHT;
    }
    pub fn fail(&mut self, why: impl FnOnce(&Fight) -> String) {
        if self.stop.is_none() {
            self.stop = Some(why(self));
        }
    }
    pub fn name(&self, who: usize) -> &'static str {
        self.members[who].resonator.name
    }

    pub fn me(&self) -> &Member {
        &self.members[self.who]
    }
    pub fn casting(&self, cast: Cast) -> bool {
        self.dropped != cast && self.press.casts(cast)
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
    pub fn hit(&self) -> Option<&'static Shot> {
        self.bullet.map(|n| &self.press.shots[n])
    }
    pub fn scaling(&self) -> Scaling {
        self.hit().map_or(Scaling::None, |s| s.scaling)
    }
    pub fn last_hit(&self) -> bool {
        self.bullet.is_some() && (self.part == Part::Whole || self.rows[self.row].pending <= 1)
    }
    // The frames the running part holds the clock when nothing cuts it: its own, and those past its end.
    pub(super) fn cast_cost(&self) -> (i32, i32) {
        if self.part == Part::Cast && self.press.casts_instantly() { (0, 0) } else { self.press.cost(Timing::Implied) }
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
        if !self.is_beside() {
            self.members[self.who].chain_kept = Some(press);
        }
    }
    pub fn forte(&self, bar: usize) -> f64 {
        self.me().bars.0[Kind::Concerto as usize + bar]
    }
    pub fn add_stamina(&mut self, n: f64) {
        if rules::STAMINA && !self.is_beside() {
            self.stamina.add(self.clock.game, n);
        }
    }
    pub fn set_forte(&mut self, bar: usize, to: f64) {
        if self.is_beside() {
            return;
        }
        let was = self.traced_bars();
        self.members[self.who].bars.0[Kind::Concerto as usize + bar] = to;
        self.trace_loose(was);
    }

    fn seen(&self, on: usize, gear: G) -> Option<&Held> {
        if self.pools[on].is_beside(gear) {
            if self.layers.asking {
                self.layers.asked.borrow_mut().extend(self.pools[on].beside(gear));
                return self.pools[on].find_with(gear, &self.layers.with);
            }
            self.meet_holders(on, gear);
        }
        self.pools[on].find(gear, self.layer)
    }
    // Whether the running hook may change it: what the fight itself holds, no gear beside it can.
    fn may_change(&self, on: usize, gear: G) -> bool {
        self.layer == FIGHT || !self.pools[on].has(gear) || !self.is_beside()
    }
    pub fn stacks_on(&self, on: usize, gear: G) -> i32 {
        self.seen(on, gear).map_or(0, |h| h.stacks)
    }
    pub fn stacks_of(&self, gear: G) -> i32 {
        self.stacks_on(self.who, gear)
    }
    pub fn is_held(&self, gear: G) -> bool {
        self.seen(self.who, gear).is_some()
    }

    // On them, the team or the enemy.
    pub fn holds(&self, who: usize, gear: G) -> bool {
        [who, self.team(), self.enemy()].iter().any(|&on| self.seen(on, gear).is_some())
    }
    pub fn held(&self, on: usize, gear: G) -> Option<Held> {
        self.seen(on, gear).copied()
    }
    // Game frames until it runs out.
    pub fn left(&self, on: usize, gear: G) -> i32 {
        self.held(on, gear).filter(|h| h.expires < NEVER).map_or(0, |h| h.expires - self.clock.game)
    }

    pub fn source_of(&self, gear: G) -> Option<usize> {
        let by = |layer: usize| self.layers.of[layer].source.get(gear.index()).filter(|&&who| who != NOBODY);
        by(self.layer).or_else(|| by(FIGHT)).map(|&who| who as usize)
    }
    // What gear puts up is its source's, not its holder's.
    fn attribute(&mut self, gear: G) {
        let by = self.source_of(self.gear).unwrap_or(self.who);
        gear.register();
        let (k, source) = (gear.index(), &mut self.layers.of[self.layer].source);
        if k >= source.len() {
            source.resize(k + 128, NOBODY);
        }
        source[k] = by as u8;
    }
    fn counted(&self, met: impl Fn(&Count) -> bool) -> i32 {
        let seen = |c: &&Count| {
            let own = c.layer == FIGHT || c.layer == self.layer;
            if !own {
                self.layers.meet(self.layer, c.layer);
            }
            own
        };
        self.counts.iter().filter(|c| met(c)).filter(seen).map(|c| c.n).sum()
    }
    pub fn applied(&self, gear: G) -> i32 {
        self.counted(|c| c.n > 0 && std::ptr::eq(c.gear, gear))
    }
    pub fn applied_by(&self, gear: G, who: usize) -> i32 {
        self.counted(|c| c.n > 0 && c.by == who && std::ptr::eq(c.gear, gear))
    }
    pub(super) fn put_up(&self) -> impl Iterator<Item = G> {
        self.counts.iter().filter(|c| c.n > 0).map(|c| c.gear)
    }
    pub fn consumed_any(&self) -> i32 {
        -self.counted(|c| c.n < 0)
    }
    pub fn consumed_by(&self, gear: G, who: usize) -> i32 {
        -self.counted(|c| c.n < 0 && c.by == who && std::ptr::eq(c.gear, gear))
    }
    pub(super) fn next_moment(&mut self) {
        self.counts.clear();
    }

    fn raiser(&self) -> &'static str {
        let own = std::ptr::eq(self.gear, &self.press.action.gear);
        if own { &self.press.name } else { self.gear.name }
    }
    // Each gear once, by its name.
    pub fn raise_max(&mut self, gear: G, n: i32) {
        if self.is_beside() {
            return;
        }
        let by = self.raiser();
        if !self.raises.iter().any(|(of, who, _)| std::ptr::eq(*of, gear) && *who == by) {
            self.raises.push((gear, by, n));
        }
    }
    pub fn drop_max(&mut self, gear: G) {
        if self.is_beside() {
            return;
        }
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
        if n > 0 && self.may_change(self.enemy(), gear) {
            self.counts.push(Count { gear, by: self.who, n: -n, layer: self.layer });
            self.remove_on(self.enemy(), gear, n);
        }
    }

    // Counted as applied ahead of any cap: putting up what is already full still inflicts it.
    fn put(&mut self, on: usize, gear: G, n: i32) {
        if !self.may_change(on, gear) {
            return;
        }
        if n > 0 {
            let by = self.source_of(gear).unwrap_or(usize::MAX);
            self.counts.push(Count { gear, by, n, layer: self.layer });
        }
        let held = self.stacks_on(on, gear);
        let max = if on == self.enemy() { self.enemy_max(gear) } else { gear.max_stacks };
        let stacks = (held + n).min(max);
        self.hold_from(on, gear, stacks, self.clock.game);
    }
    fn set_on(&mut self, on: usize, gear: G, stacks: i32, expires: Option<i32>) {
        let clock_from = self.ticks_ran_to();
        self.pools[on].set(gear, stacks, expires, clock_from, self.layer);
    }
    // Its time starting on game frame `from`.
    pub(super) fn hold_from(&mut self, on: usize, gear: G, stacks: i32, from: i32) {
        let frames = match gear.duration {
            Duration::Frames(frames) => frames,
            Duration::By(frames) => frames(self, stacks),
        };
        let expires = (frames > 0).then_some(from + frames);
        self.set_on(on, gear, stacks, expires);
        self.note_expiry(expires.unwrap_or(NEVER), self.layer);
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
        } else if self.may_change(on, gear) {
            self.attribute(gear);
            self.hold_from(on, gear, n, self.clock.game);
        }
    }
    pub fn extend(&mut self, gear: G, frames: i32) {
        if self.is_held(gear) && self.may_change(self.who, gear) {
            self.pools[self.who].extend(gear, frames, self.layer);
        }
    }
    pub fn revoke_on(&mut self, on: usize, gear: G) {
        if self.seen(on, gear).is_none() || !self.may_change(on, gear) {
            return;
        }
        self.pools[on].remove(gear, self.layer);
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
            let layer = self.layer;
            self.echoes.retain(|e| e.0 != on || !std::ptr::eq(e.1, record) || e.3 != layer);
            self.apply_on(on, record, 1);
        }
        // Every press of a multi-press echo is that one echo, and a kit's own counts by its press.
        let cast = self.press.action.root();
        let same = |of: &'static Action| match (of.mainslot, cast.mainslot) {
            (Some(of), Some(cast)) => std::ptr::eq(of, cast),
            _ => std::ptr::eq(of, cast),
        };
        let known = |e: &&(usize, G, &'static Action, usize)| e.0 == on && std::ptr::eq(e.1, record) && same(e.2);
        let first = !self.echoes.iter().filter(known).any(|e| e.3 == FIGHT || e.3 == self.layer);
        if first {
            self.echoes.push((on, record, cast, self.layer));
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
        } else if self.may_change(on, gear) {
            self.set_on(on, gear, left, None);
        }
    }
    pub fn remove(&mut self, gear: G, n: i32) {
        self.remove_on(self.who, gear, n);
    }

    pub fn change(&mut self, changes: &[Change]) {
        for c in changes {
            let mut beside = std::mem::take(&mut self.changing);
            if self.layers_where(&c.when, &mut beside) {
                self.change_by(c);
            }
            for layer in beside.drain(..) {
                self.layer = layer;
                self.change_by(c);
                self.layer = FIGHT;
            }
            self.changing = beside;
        }
    }
    fn change_by(&mut self, c: &Change) {
        for &Stacks { gear, n, on } in c.takes {
            let on = self.holder(on);
            if n == 0 { self.revoke_on(on, gear) } else { self.remove_on(on, gear, n) }
        }
        for given @ &Stacks { gear, on, .. } in c.gives {
            let n = given.given(&c.when, self);
            match on {
                Holder::Next | Holder::Qte | Holder::QteTeam => {
                    self.attribute(gear);
                    self.handed.extend((0..n).map(|_| (on, gear, self.layer)));
                }
                _ => self.apply_on(self.holder(on), gear, n),
            }
        }
        if !c.gains.is_empty() {
            self.gain(c.gains);
        }
        for action in c.plays {
            self.queue(action);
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
        let handed: Vec<_> = self.handed.extract_if(.., |(on, ..)| (*on != Holder::Next) == qte).collect();
        for (on, gear, layer) in handed {
            self.layer = layer;
            self.put(if on == Holder::QteTeam { self.team() } else { self.who }, gear, 1);
        }
        self.layer = FIGHT;
    }
    pub fn is_handed(&self, on: Holder, gear: G) -> bool {
        let coming = self.handed.iter().filter(|(to, g, _)| *to == on && std::ptr::eq(*g, gear));
        let seen = |&(.., layer): &(Holder, G, usize)| {
            let own = layer == FIGHT || layer == self.layer;
            if !own {
                self.layers.meet(self.layer, layer);
            }
            own
        };
        coming.filter(|&handed| seen(handed)).count() > 0
    }
    pub fn to_next(&mut self, gear: G) {
        self.attribute(gear);
        self.handed.push((Holder::Next, gear, self.layer));
    }

    // Plays beside the fight, on whoever holds the gear that asks.
    pub fn queue(&mut self, action: &'static Action) {
        self.queue_on(self.who, action);
    }
    pub fn queue_on(&mut self, who: usize, action: &'static Action) {
        if self.is_beside() {
            return;
        }
        match self.tick_at {
            Some(at) => self.schedule(at, Due::Play(action.press(), Part::Whole), who),
            None => self.queued.push(self.timed(self.clock.real, Due::Play(action.press(), Part::Whole), who)),
        }
    }
    // So many frames after its cast, or after the tick that asks.
    pub fn queue_after(&mut self, action: &'static Action, frames: i32) {
        if self.is_beside() {
            return;
        }
        self.schedule(self.tick_at.unwrap_or(self.cast_at) + frames, Due::Play(action.press(), Part::Whole), self.who);
    }
    // On whoever holds the field once the last press is done.
    pub fn queue_on_field(&mut self, action: &'static Action) {
        if self.is_beside() {
            return;
        }
        self.steps.put_back(Step { gear: Some(self.gear), ..action.step() });
    }
    pub fn queue_behind_next(&mut self, who: usize, action: &'static Action) {
        if self.is_beside() {
            return;
        }
        let at = self.tick_at.unwrap_or(self.cast_at);
        self.behind.push(self.timed(at, Due::Play(action.press(), Part::Whole), who));
    }
    // Runs as this resonator: at once, or as a moment of its own where a tick asks.
    pub fn do_as(&mut self, who: usize, hook: Hook) {
        match self.tick_at {
            Some(at) if !self.is_beside() => self.schedule(at, Due::Do(hook), who),
            Some(_) => {}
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
        if self.is_beside() {
            return;
        }
        let cut = |t: &mut Timed| matches!(t.does, Due::Play(p, _) if presses.iter().any(|a| p.is(a)));
        for t in self.timed.extract_if(.., cut) {
            if let (Due::Play(_, Part::Hit(_)), Some(row)) = (t.does, t.row) {
                self.rows[row].pending -= 1;
            }
        }
    }
    // Everybody else leaves the field where they are.
    pub fn send_others_off(&mut self) {
        if self.is_beside() {
            return;
        }
        let (now, who) = (self.clock.real, self.who);
        for other in (0..self.team()).filter(|&i| i != who) {
            let mut left = Vec::new();
            for t in self.timed.iter_mut().filter(|t| t.is_end() && t.who == other && t.due > now) {
                if self.rows[t.row.unwrap()].behind {
                    left.push(t.row);
                    t.due = now;
                }
            }
            left.into_iter().for_each(|row| self.drop_unspawned(row, now));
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
        self.insert(self.timed(due, does, who));
    }
    fn timed(&self, due: i32, does: Due, who: usize) -> Timed {
        Timed { due, does, who, row: None, shift: 0, by: Some(self.gear) }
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
        if self.is_beside() {
            return;
        }
        let was = std::mem::replace(&mut self.press, action.press());
        self.next_moment();
        self.apply(gear, 1);
        let by = self.gear;
        let from = self.collect(&[self.who], phase::CAST);
        for i in from..self.hooks.len() {
            let h = self.hooks[i];
            self.layer = h.layer;
            if self.is_held(h.gear) {
                self.gear = h.gear;
                h.gear.grant(self, false);
                h.gear.grant(self, true);
            }
        }
        self.hooks.truncate(from);
        (self.gear, self.layer) = (by, FIGHT);
        self.press = was;
    }
}
