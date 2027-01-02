use super::action::{Action, FULL_CONCERTO, NEVER, P, Shot, Timing};
use super::clock::{Clock, Ticked};
use super::effect::{BarMove, Change, Duration, E, HANDOFF, Held, Holder, Hook, NOTHING, Pool, Stacks, Trigger, phase};
use super::eval::{AsOf, Steady};
use super::facts::{Changes, Facts, TOLD_BARS, Told};
use super::frames::Kind;
use super::gauges::{Bars, Regen};
use super::height::{Moving, Stance};
use super::layers::{FIGHT, Layers};
use super::mechanics::{NEGATIVE_STATUSES, Placed};
use super::picks::LeftBehind;
use super::resonator::{Moves, Resonator};
use super::room::{Room, emptied, keeps_room};
use super::rotation::{Chain, Chains, Step, Steps, Until, WAIT};
use super::rules;
use super::run::Watch;
use super::schedule::Course;
use super::stamina::Stamina;
use super::stats::*;
use super::time::Time;
use super::trace::Trace;
use super::valid::Spent;
use std::cell::Cell;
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
// A wait for something to be seen, which ends where it is.
#[derive(Clone, Copy)]
pub struct Awaited {
    pub until: Until,
    // Who presses once it is, and on what.
    pub who: usize,
    pub input: Input,
    // The frames its button is down before it comes out.
    pub held: i32,
    // Pressed before that, the input would have given a press.
    pub takes_early: bool,
    // The wait's own, once it has started.
    pub row: Option<usize>,
}
impl fmt::Display for Reason {
    fn fmt(&self, to: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Reason::NoSwap => write!(to, "No-swap frames"),
            Reason::SwapCooldown => write!(to, "Swap cooldown"),
            Reason::Input => write!(to, "Input"),
            Reason::Cooldown(p) => write!(to, "{}'s cooldown", p.title),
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
    // With whose it is: the fight's, or a layer's.
    Change(&'static Change, usize),
    Qte,
    // Which hits it goes on with, by the nth of the press's questions.
    Pick(P, usize),
}
// Something set to happen at a frame of the real clock.
#[derive(Clone, Copy)]
pub struct Timed {
    pub due: i32,
    pub does: Due,
    pub who: usize,
    // The press it is a part of, where it isn't one of its own.
    pub row: Option<usize>,
    // Motion stops that started before then don't hold it.
    pub since: i32,
    // The effect whose hook asked for it.
    pub by: Option<E>,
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
    // Those of them that are its other ones: a bit for each.
    pub picked: u64,
    // Asked for by a hook, not written; and played beside the fight.
    pub queued: bool,
    pub triggered: bool,
    // Plays on behind whoever swapped in.
    pub behind: bool,
    // The next press came out of it, before or as it ended.
    pub cut: bool,
    // Has a change set for a frame of its own.
    pub later: bool,
}

#[derive(Clone)]
pub struct Member {
    pub resonator: &'static Resonator,
    pub moves: &'static Moves,
    pub(super) bars: Told<Bars>,
    // 0: none.
    pub caps: Bars,
    pub(super) cooldowns: Told<Vec<Spent>>,
    // Every Intro its rotation opens a chain on.
    pub intros: Vec<P>,
    pub visit: Option<&'static Chain>,
    // How many presses written for every other visit it came by.
    pub every_other: usize,
    pub last_press: Option<P>,
    pub chain_kept: Option<P>,
    pub position: Position,
    pub(super) height: f64,
    pub(super) speed: f64,
    // The press that still moves it.
    pub(super) moved_by: Option<Moving>,
    pub playing: Option<usize>,
    pub ends_at: i32,
    // Motion stops that started before then don't hold that press.
    pub since: i32,
    pub fades: bool,
    // The frame a swap back to them comes off cooldown.
    pub swap_ready_at: i32,
    // Its transform holds the field until then: nobody may come in.
    pub transform_until: i32,
    pub regen: Regen,
    // Its innate and its main echo's stats, which nothing in a fight changes.
    pub stats: Vec<StatLine>,
    // Those and what constant effects pay, by the tags of the hit.
    pub(super) constants: Vec<AsOf<Row>>,
    pub(super) steady: Vec<AsOf<Steady>>,
    // Everything its hits were ever paid, each once.
    pub paid: Vec<Paid>,
    // For each, its `Row::mark` and the last in `Fight::alike` that it paid.
    pub(super) marks: Vec<(f64, Option<usize>)>,
    // The ER of those and its effects that buffs come on top of.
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
        self.marks = emptied(last.marks);
    }
    pub fn new(resonator: &'static Resonator, moves: &'static Moves, stats: Vec<StatLine>) -> Member {
        Member {
            resonator,
            moves,
            bars: Told::new(Bars::of(&[(Kind::Energy, resonator.max_energy())])),
            caps: Bars::of(&[
                (Kind::Energy, resonator.max_energy()),
                (Kind::Concerto, FULL_CONCERTO),
                (Kind::Forte1, resonator.max_forte()[0]),
                (Kind::Forte2, resonator.max_forte()[1]),
                (Kind::Forte3, resonator.max_forte()[2]),
            ]),
            cooldowns: Told::default(),
            intros: Vec::new(),
            visit: None,
            every_other: 0,
            last_press: None,
            chain_kept: None,
            position: Position::Any,
            height: 0.0,
            speed: 0.0,
            moved_by: None,
            playing: None,
            ends_at: -NEVER,
            since: -NEVER,
            fades: false,
            swap_ready_at: -NEVER,
            transform_until: -NEVER,
            regen: Regen::default(),
            stats,
            constants: Vec::new(),
            steady: Vec::new(),
            paid: Vec::new(),
            marks: Vec::new(),
            worn_er: 0.0,
            echoes: Vec::new(),
            er: 0.0,
        }
    }
    pub(super) fn stance(&self) -> Stance {
        Stance { position: self.position, height: self.height, speed: self.speed }
    }
    pub(super) fn set_stance(&mut self, to: Stance) {
        (self.position, self.height, self.speed) = (to.position, to.height, to.speed);
    }
    pub(super) fn stance_at(&self, real: i32) -> Stance {
        self.moved_by.map_or(self.stance(), |by| by.stance(real - by.cast_at))
    }
    // The press as it goes from where she is, where touching the ground sets part of it off.
    pub(super) fn touching(&self, p: P) -> P {
        let Some(touches) = p.flight.touches else { return p };
        let lands = match self.position {
            Position::Midair => Some(self.moving(p, 0).lands).filter(|&at| at < NEVER || p.goes_over()),
            _ => p.comes_down(),
        };
        lands.filter(|&at| at != touches).map_or(p, |at| p.touching(at))
    }
    // What the press would do with her from where she is.
    pub(super) fn moving(&self, p: P, cast_at: i32) -> Moving {
        let flight = if p.flight.is_level() { self.resonator.flight(p) } else { &p.flight };
        Moving::new(p, cast_at, self.stance(), flight)
    }
    pub fn stands_at(&self, real: i32) -> bool {
        real < self.ends_at + if rules::FADE && self.fades { DESPAWN_TIME } else { 0 }
    }
}

#[derive(Clone)]
struct Count {
    effect: E,
    by: usize,
    n: i32,
    layer: usize,
}

#[derive(Clone, Default)]
pub struct Fight {
    pub members: Vec<Member>,
    // Each member's, then the team's, then the enemy's.
    pub(super) pools: Vec<Pool>,
    pub clock: Clock,
    pub plays_to: i32,
    pub wait_until: i32,
    pub(super) ticked_to: i32,
    pub next_expiry: i32,
    // Of what the fight itself holds.
    pub next_own_expiry: i32,
    // The next frame on which anybody may leave the ground or touch it.
    pub(super) next_stand: i32,
    // Whether any of them may have what goes as she lands, `everybodys::LANDED`.
    pub(super) lands_each: bool,
    pub timed: Vec<Timed>,
    pub steps: Steps,
    pub rows: Vec<Played>,
    pub(super) left: LeftBehind,
    // Those pressed after the frame the fight ends on.
    pub past_end: std::ops::Range<usize>,
    pub hits: Vec<Landed>,
    pub alike: Vec<Alike>,
    // What turns one of the running hit's stats into another.
    pub(super) converts: Converts,
    pub section: usize,
    pub(super) offtune: Told<f64>,
    pub stamina: Stamina,
    // On their way to who comes in next.
    handed: Told<Vec<(Holder, E, usize)>>,
    at_handoff: Vec<Timed>,
    // To play behind the next press, held by the motion stop that one makes.
    pub(super) behind: Vec<Timed>,
    // Why it can't be played on.
    pub stop: Option<String>,
    pub log: Option<Vec<String>>,
    pub trace: Option<Box<Trace>>,

    // Whose turn it is, who holds the field, who pressed last.
    pub active: usize,
    pub on_field: Option<usize>,
    pub presser: Option<usize>,
    // The frame up to which the press they are in has made up for being held.
    pub(super) stood_until: i32,
    pub last_actor: Option<usize>,
    pub last_own: Option<usize>,
    pub break_cut: bool,
    pub(super) watch: Option<Box<Watch>>,
    // Whose watch asked last, what that question has looked at, and what has changed since.
    pub(super) asker: usize,
    looked_at: Cell<Facts>,
    // Whether the watch asks: only then does it matter which effects are read.
    is_asking: bool,
    pub(super) changed: Changes,
    pub wait_cut: Option<Wait>,
    pub awaited: Option<Awaited>,
    pub neutral: bool,
    pub no_swap_until: i32,
    // Who comes in once whoever is active leaves.
    pub next: usize,
    // The chains they may open on where that is by an Outro.
    pub(super) next_chains: [Option<&'static Chains>; 3],
    // In the presses before the first visit.
    pub in_start: bool,
    pub placed: Placed,
    pub(super) course: Course,

    // What the running hook reads: its holder, its effect and stacks, the press and which part of it.
    pub who: usize,
    pub effect: E,
    pub stacks: i32,
    // Whose hook it is: the fight's own, or that of an effect it is played beside.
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
    pub(super) gone: Vec<(usize, Held)>,
    pub(super) ticked: Vec<Ticked>,
    pub(super) landing: Vec<Timed>,
    // What the running moment put up, and what it spent of the enemy's, below 0.
    counts: Vec<Count>,
    // How much each effect lets the enemy hold of another past its own cap.
    raises: Vec<(E, &'static str, i32)>,
    // The echoes each record a holder has counts as cast.
    echoes: Vec<(usize, E, &'static Action, usize)>,
    // Whether anything held sleeps by who is on the field, whose that was as it was last seen to, and the rows asked after.
    pub(super) asks_of_field: bool,
    pub(super) settled_for: Option<Option<usize>>,
    pub(super) asked_after: Vec<u64>,
    pub(super) asked_marks: u64,
}
const NOBODY: u8 = u8::MAX;
// What the running hook is: whose, of which effect with how many stacks, and in which layer.
#[derive(Clone, Copy)]
pub(super) struct Running {
    pub(super) who: usize,
    pub(super) effect: E,
    pub(super) stacks: i32,
    pub(super) layer: usize,
}
keeps_room!(
    Fight: clock, timed, rows, hits, alike, converts, handed, at_handoff, behind, layers, queued, hooks, gone, ticked, landing, counts, raises,
    echoes, asked_after, changed; each of pools
);

impl Fight {
    // `beside`: how many effects it is played beside.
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
            next_stand: NEVER,
            lands_each: false,
            on_field: Some(0),
            no_swap_until: -NEVER,
            stood_until: -NEVER,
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
    pub fn equip(&mut self, on: usize, effect: E) {
        self.who = if on < self.team() { on } else { 0 };
        self.trace_worn(on, effect);
        self.apply_on(on, effect, 1);
        self.layers.of[self.layer].source[effect.index()] = on as u8;
        self.effect = effect;
        effect.start(self);
        self.effect = &NOTHING;
        self.next_moment();
    }
    pub fn equip_beside(&mut self, layer: usize, on: usize, effect: E) {
        self.layer = layer;
        self.equip(on, effect);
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
        self.bullet.is_some() && self.bullet == self.press.nth_hit(n)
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
        let is_left =
            |t: &Timed| t.row == Some(self.row) && matches!(t.does, Due::Play(p, Part::Hit(n)) if !p.shots[n].is_bar);
        self.bullet.is_some()
            && (self.part == Part::Whole || self.rows[self.row].pending <= 1 || !self.timed.iter().any(is_left))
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
        self.capped(TOLD_BARS[bar])
    }
    // What runs over a cap is kept on the bar until it is spent, and is nothing that the game holds.
    fn capped(&self, bar: Kind) -> f64 {
        let (held, cap) = (self.bar(self.who, bar), self.members[self.who].caps[bar]);
        if cap > 0.0 { held.min(cap) } else { held }
    }
    // What a question reads of a fight goes through here: a part that no change is told of is `Facts::UNTOLD`.
    #[inline]
    pub(super) fn looks_at(&self, what: Facts) {
        self.looked_at.set(self.looked_at.get() | what);
    }
    // What this looks at, and nothing asked before it.
    pub(super) fn looking<T>(&mut self, ask: impl FnOnce(&mut Fight) -> T) -> (T, Facts) {
        self.looked_at.set(Facts::NONE);
        self.is_asking = true;
        let answer = ask(self);
        self.is_asking = false;
        (answer, self.looked_at.get())
    }
    // To write a bar of theirs: only whoever asks is told of, as a question that looks at another's is `UNTOLD`.
    #[inline]
    pub(super) fn told(&self, who: usize, what: Facts) -> Facts {
        if who == self.asker { what } else { Facts::NONE }
    }
    pub fn set_bar(&mut self, bar: Kind, to: f64) {
        let told = self.told(self.who, Facts::bar(bar));
        self.members[self.who].bars.change(&mut self.changed, told)[bar] = to;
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
        self.set_bar(TOLD_BARS[bar], to);
        self.trace_loose(was);
    }

    // All that is held there, which a question is not told of as a whole: for one effect there is `held`.
    pub fn pool(&self, on: usize) -> &Pool {
        self.looks_at(Facts::UNTOLD);
        &self.pools[on]
    }
    #[inline(never)]
    fn looks_for(&self, effect: E) {
        self.looks_at(self.changed.fact_of(effect));
    }
    #[inline]
    fn seen(&self, on: usize, effect: E) -> Option<&Held> {
        if self.is_asking {
            self.looks_for(effect);
        }
        self.on(on, effect)
    }
    #[inline]
    fn on(&self, on: usize, effect: E) -> Option<&Held> {
        let (own, is_beside) = self.pools[on].own(effect);
        if is_beside { self.seen_beside(on, effect) } else { own }
    }
    #[inline(never)]
    fn seen_beside(&self, on: usize, effect: E) -> Option<&Held> {
        if self.layers.is_asking {
            self.layers.asked.borrow_mut().extend(self.pools[on].beside(effect));
            return self.pools[on].find_with(effect, &self.layers.with);
        }
        self.meet_holders(on, effect);
        self.pools[on].find(effect, self.layer)
    }
    // Whether the running hook may change it: what the fight itself holds, no effect beside it can.
    fn may_change(&self, on: usize, effect: E) -> bool {
        self.layer == FIGHT || !self.pools[on].has(effect) || !self.is_beside()
    }
    pub fn stacks_on(&self, on: usize, effect: E) -> i32 {
        self.seen(on, effect).map_or(0, |h| h.stacks)
    }
    pub fn stacks_of(&self, effect: E) -> i32 {
        self.stacks_on(self.who, effect)
    }
    pub fn is_held(&self, effect: E) -> bool {
        self.works_on(self.who, effect)
    }
    // Held there and awake, for whoever acts.
    pub fn works_on(&self, on: usize, effect: E) -> bool {
        self.seen(on, effect).is_some_and(|h| h.works(self.who))
    }

    // On them, the team or the enemy.
    pub fn holds(&self, who: usize, effect: E) -> bool {
        self.any_works(who, effect, |stacks| stacks > 0)
    }
    // Whether the stacks of it that work for them are so anywhere they can be held.
    #[inline]
    pub(super) fn any_works(&self, who: usize, effect: E, is: impl Fn(i32) -> bool) -> bool {
        if self.is_asking {
            self.looks_for(effect);
        }
        let is_on = |on| is(self.on(on, effect).filter(|h| h.works(who)).map_or(0, |h| h.stacks));
        is_on(who) || is_on(self.team()) || is_on(self.enemy())
    }
    pub fn held(&self, on: usize, effect: E) -> Option<Held> {
        self.seen(on, effect).copied()
    }
    // Until it runs out, on the game's clock.
    pub fn left(&self, on: usize, effect: E) -> Time {
        self.looks_at(Facts::UNTOLD);
        self.held(on, effect).map_or(Time::NONE, |h| self.left_of(&h))
    }
    pub(super) fn left_of(&self, h: &Held) -> Time {
        if h.expires < Time::NEVER { h.expires - Time::frames(self.clock.game) } else { Time::NONE }
    }

    pub fn source_of(&self, effect: E) -> Option<usize> {
        self.source_in(self.layer, effect)
    }
    pub(super) fn source_in(&self, layer: usize, effect: E) -> Option<usize> {
        let by = |layer: usize| self.layers.of[layer].source.get(effect.index()).filter(|&&who| who != NOBODY);
        by(layer).or_else(|| by(FIGHT)).map(|&who| who as usize)
    }
    // What an effect puts up is its source's, not its holder's.
    fn attribute(&mut self, effect: E) {
        let by = self.source_of(self.effect).unwrap_or(self.who);
        effect.register();
        let (k, source) = (effect.index(), &mut self.layers.of[self.layer].source);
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
    pub fn applied(&self, effect: E) -> i32 {
        self.counted(|c| c.n > 0 && std::ptr::eq(c.effect, effect))
    }
    pub fn applied_by(&self, effect: E, who: usize) -> i32 {
        self.counted(|c| c.n > 0 && c.by == who && std::ptr::eq(c.effect, effect))
    }
    pub(super) fn put_up(&self) -> impl Iterator<Item = E> {
        self.counts.iter().filter(|c| c.n > 0).map(|c| c.effect)
    }
    pub fn consumed_any(&self) -> i32 {
        -self.counted(|c| c.n < 0)
    }
    pub fn consumed_by(&self, effect: E, who: usize) -> i32 {
        -self.counted(|c| c.n < 0 && c.by == who && std::ptr::eq(c.effect, effect))
    }
    pub(super) fn has_counts(&self) -> bool {
        !self.counts.is_empty()
    }
    pub(super) fn next_moment(&mut self) {
        self.counts.clear();
    }

    fn raiser(&self) -> &'static str {
        let own = std::ptr::eq(self.effect, self.press.effect);
        if own { &self.press.name } else { self.effect.name }
    }
    // Each effect once, by its name.
    pub fn raise_max(&mut self, effect: E, n: i32) {
        if self.is_beside() {
            return;
        }
        let by = self.raiser();
        if !self.raises.iter().any(|(of, who, _)| std::ptr::eq(*of, effect) && *who == by) {
            self.raises.push((effect, by, n));
        }
    }
    pub fn drop_max(&mut self, effect: E) {
        if self.is_beside() {
            return;
        }
        let by = self.raiser();
        self.raises.retain(|(of, who, _)| !(std::ptr::eq(*of, effect) && *who == by));
        let over = self.enemy_stacks(effect) - self.enemy_max(effect);
        if over > 0 {
            self.remove_on(self.enemy(), effect, over);
            self.spill(self.enemy(), effect, over);
        }
    }
    // What an effect does as something befalls it, whatever runs meanwhile.
    #[cold]
    pub(super) fn change_as(&mut self, on: usize, effect: E, changes: &'static [Change]) {
        let who = if on < self.members.len() { on } else { self.who };
        self.as_running(Running { who, effect, ..self.running() }, |f| f.change(changes));
    }
    // It is of who laid the one that spills, whoever ends its cap.
    fn spill(&mut self, on: usize, effect: E, over: i32) {
        let Some(to) = effect.spills else { return };
        self.as_running(Running { effect, ..self.running() }, |f| f.apply_on(on, to, over));
    }
    pub fn enemy_max(&self, effect: E) -> i32 {
        effect.max_stacks
            + self.raises.iter().filter(|(of, ..)| std::ptr::eq(*of, effect)).map(|(.., n)| n).sum::<i32>()
    }
    pub fn enemy_stacks(&self, effect: E) -> i32 {
        self.stacks_on(self.enemy(), effect)
    }
    pub fn team_stacks(&self, effect: E) -> i32 {
        self.stacks_on(self.team(), effect)
    }
    // Spends the enemy's.
    pub fn consume(&mut self, effect: E, n: i32) {
        let n = n.min(self.enemy_stacks(effect));
        if n > 0 && self.may_change(self.enemy(), effect) {
            self.counts.push(Count { effect, by: self.who, n: -n, layer: self.layer });
            self.remove_on(self.enemy(), effect, n);
        }
    }

    // Counted as applied ahead of any cap: putting up what is already full still inflicts it.
    fn put(&mut self, on: usize, effect: E, n: i32) {
        if !self.may_change(on, effect) {
            return;
        }
        if n > 0 {
            let by = self.source_of(effect).unwrap_or(usize::MAX);
            self.counts.push(Count { effect, by, n, layer: self.layer });
        }
        let held = self.stacks_on(on, effect);
        let max = if on == self.enemy() { self.enemy_max(effect) } else { effect.max_stacks };
        let stacks = (held + n).min(max);
        if held > 0 && matches!(effect.duration, Duration::Kept(_)) {
            self.set_on(on, effect, stacks, None);
        } else {
            self.hold_from(on, effect, stacks, self.clock.game);
        }
        if held + n > max && held > 0 {
            self.spill(on, effect, held + n - max);
            if held >= max && !effect.at_full.is_empty() {
                self.change_as(on, effect, effect.at_full);
            }
        }
    }
    fn set_on(&mut self, on: usize, effect: E, stacks: i32, expires: Option<Time>) {
        let clock_from = Time::frames(self.ticks_ran_to());
        let is_new = self.pools[on].set(effect, stacks, expires, clock_from, self.layer, &mut self.changed);
        if is_new && effect.phases() & phase::SLEEPS != 0 {
            self.lay_down(on, effect);
        }
        if is_new && !self.asked_after.is_empty() {
            self.stir_by(effect);
        }
    }
    // Its time starting on game frame `from`.
    #[inline(always)]
    pub(super) fn hold_from(&mut self, on: usize, effect: E, stacks: i32, from: i32) {
        let lasts = match effect.duration {
            Duration::Frames(frames) => Time::frames(frames),
            Duration::Time(time) | Duration::Kept(time) | Duration::Pausing(time) => time,
            Duration::By(time) => time(self, stacks),
        };
        let expires = lasts.is_some().then(|| Time::frames(from) + lasts);
        self.set_on(on, effect, stacks, expires);
        self.note_expiry(expires.unwrap_or(Time::NEVER), self.layer);
    }
    pub fn apply_on(&mut self, on: usize, effect: E, n: i32) {
        if on == self.enemy() {
            if effect.barred_by.is_some_and(|by| self.stacks_on(on, by) > 0) {
                return;
            }
            if !effect.replaces.is_empty() {
                self.replace_with(effect);
            }
        }
        self.attribute(effect);
        self.put(on, effect, n);
    }
    pub fn apply(&mut self, effect: E, n: i32) {
        self.apply_on(self.who, effect, n);
    }
    // Sets the holder's to a number of stacks, whatever they held.
    pub fn hold(&mut self, effect: E, n: i32) {
        self.hold_on(self.who, effect, n);
    }
    pub fn hold_on(&mut self, on: usize, effect: E, n: i32) {
        let held = self.stacks_on(on, effect);
        if n <= 0 {
            self.revoke_on(on, effect);
        } else if n >= held {
            self.apply_on(on, effect, n - held);
        } else if self.may_change(on, effect) {
            self.attribute(effect);
            self.hold_from(on, effect, n, self.clock.game);
        }
    }
    pub fn extend(&mut self, effect: E, by: Time) {
        if self.stacks_of(effect) > 0 && self.may_change(self.who, effect) {
            self.pools[self.who].extend(effect, by, self.layer, &mut self.changed);
        }
    }
    #[inline(never)]
    pub fn revoke_on(&mut self, on: usize, effect: E) {
        if self.lose(on, effect) && !effect.at_loss.is_empty() {
            self.change_as(on, effect, effect.at_loss);
        }
    }
    // Whether it was there to lose.
    #[inline(always)]
    pub(super) fn lose(&mut self, on: usize, effect: E) -> bool {
        if self.seen(on, effect).is_none() || !self.may_change(on, effect) {
            return false;
        }
        self.pools[on].remove(effect, self.layer, &mut self.changed);
        if !self.asked_after.is_empty() {
            self.stir_by(effect);
        }
        for lost in effect.lost_with_it {
            self.revoke_on(on, lost);
        }
        true
    }
    pub fn revoke(&mut self, effect: E) {
        self.revoke_on(self.who, effect);
    }
    // Whether the running echo is not in that record of theirs yet: it is from here on, while they hold the record.
    pub fn first_echo_on(&mut self, on: usize, record: E) -> bool {
        if self.stacks_on(on, record) == 0 {
            let layer = self.layer;
            self.echoes.retain(|e| e.0 != on || !std::ptr::eq(e.1, record) || e.3 != layer);
            self.apply_on(on, record, 1);
        }
        // Every press of a multi-press echo is that one echo, and a kit's own counts by its press.
        let cast = self.press.root;
        let same = |of: &'static Action| match (of.mainslot, cast.mainslot) {
            (Some(of), Some(cast)) => std::ptr::eq(of, cast),
            _ => std::ptr::eq(of, cast),
        };
        let known = |e: &&(usize, E, &'static Action, usize)| e.0 == on && std::ptr::eq(e.1, record) && same(e.2);
        let first = !self.echoes.iter().filter(known).any(|e| e.3 == FIGHT || e.3 == self.layer);
        if first {
            self.echoes.push((on, record, cast, self.layer));
        }
        first
    }
    pub fn first_echo(&mut self, record: E) -> bool {
        self.first_echo_on(self.who, record)
    }
    pub fn remove_on(&mut self, on: usize, effect: E, n: i32) {
        let left = self.stacks_on(on, effect) - n;
        if left <= 0 {
            self.revoke_on(on, effect);
        } else if self.may_change(on, effect) {
            self.set_on(on, effect, left, None);
        }
    }
    pub fn remove(&mut self, effect: E, n: i32) {
        self.remove_on(self.who, effect, n);
    }

    #[inline]
    pub fn change(&mut self, changes: &'static [Change]) {
        if !changes.is_empty() {
            self.change_each(changes);
        }
    }
    fn change_each(&mut self, changes: &'static [Change]) {
        for c in changes {
            self.change_where(&c.when, |f| f.change_by(c));
        }
    }
    pub(super) fn change_given(&mut self, changes: &'static [Change]) {
        for c in changes.iter().filter(|c| c.when.inflicts()) {
            self.change(std::slice::from_ref(c));
        }
    }
    #[inline(always)]
    fn change_where(&mut self, when: &Trigger, change: impl Fn(&mut Fight)) {
        let (here, beside) = self.layers_where(when);
        if here {
            change(self);
        }
        for layer in beside {
            self.layer = layer;
            change(self);
            self.layer = FIGHT;
        }
    }
    fn change_by(&mut self, c: &'static Change) {
        if c.at == 0 { self.make(c) } else { self.lay(c) }
    }
    #[cold]
    fn lay(&mut self, c: &'static Change) {
        let does = Due::Change(c, self.layer);
        if c.at == HANDOFF {
            return self.at_handoff.push(self.timed(NEVER, does, self.who));
        }
        self.rows[self.row].later = true;
        let timed = self.timed_by_press(c.at, does);
        self.insert(Timed { row: Some(self.row), ..timed });
    }
    #[cold]
    pub(super) fn make_laid(&mut self, c: &'static Change, layer: usize, by: Option<E>) {
        if self.layers.is_out(layer) {
            return;
        }
        let effect = by.unwrap_or(&NOTHING);
        self.as_running(Running { effect, layer, ..self.running() }, |f| match c.then {
            Trigger::Always => f.make(c),
            _ => f.change_where(&c.then, |f| f.make(c)),
        });
    }
    #[cold]
    fn move_bars(&mut self, moves: &[BarMove]) {
        for &moved in moves {
            let (bar, n) = match moved {
                BarMove::Each(bar, n, of) => (bar, n * self.capped(of)),
                BarMove::Set(bar, to) => (bar, to - self.capped(bar)),
            };
            if n != 0.0 {
                self.gain(&[(bar, n)]);
            }
        }
    }
    #[inline(always)]
    fn make(&mut self, c: &Change) {
        let mut taken = 0;
        let is_counted = !c.takes.is_empty() && c.gives.iter().any(Stacks::is_each);
        for &Stacks { effect, n, on } in c.takes {
            let on = self.holder(on);
            if is_counted {
                let held = self.stacks_on(on, effect);
                taken += if n == 0 { held } else { held.min(n) };
                if c.keeps {
                    continue;
                }
            }
            // What is turned into another is no consumption: the game names nobody for it.
            if on == self.enemy() && !is_counted && NEGATIVE_STATUSES.iter().any(|&of| std::ptr::eq(of, effect)) {
                self.consume(effect, if n == 0 { i32::MAX } else { n });
            } else if n == 0 {
                self.revoke_on(on, effect)
            } else {
                self.remove_on(on, effect, n)
            }
        }
        for given @ &Stacks { effect, on, .. } in c.gives {
            let n = given.given(&c.when, taken, self);
            if n == 0 {
                continue;
            }
            match on {
                Holder::Next | Holder::Qte | Holder::QteTeam => {
                    self.attribute(effect);
                    let handed = self.handed.change(&mut self.changed, Facts::HANDED);
                    handed.extend((0..n).map(|_| (on, effect, self.layer)));
                }
                Holder::Each => self.give_each(effect, n),
                _ => self.apply_on(self.holder(on), effect, n),
            }
        }
        if !c.gains.is_empty() {
            self.gain(c.gains);
        }
        if !c.moves.is_empty() {
            self.move_bars(c.moves);
        }
        for action in c.plays {
            self.queue(action);
        }
    }
    #[cold]
    fn give_each(&mut self, effect: E, n: i32) {
        self.lands_each = true;
        (0..self.team()).for_each(|on| self.apply_on(on, effect, n));
    }
    fn holder(&self, on: Holder) -> usize {
        match on {
            Holder::Own => self.who,
            Holder::Team => self.team(),
            Holder::Enemy => self.enemy(),
            Holder::Actor => self.active,
            _ => unreachable!("a buff on its way to the next resonator, or one of each, can't be taken"),
        }
    }
    pub(super) fn hand_over(&mut self, qte: bool) {
        let handed = self.handed.change(&mut self.changed, Facts::HANDED);
        let handed: Vec<_> = handed.extract_if(.., |(on, ..)| (*on != Holder::Next) == qte).collect();
        for (on, effect, layer) in handed {
            let on = if on == Holder::QteTeam { self.team() } else { self.who };
            self.as_running(Running { layer, ..self.running() }, |f| f.put(on, effect, 1));
        }
        if qte {
            let now = self.clock.real;
            self.queued.extend(self.at_handoff.drain(..).map(|t| Timed { due: now, ..t }));
        }
    }
    pub fn is_handed(&self, on: Holder, effect: E) -> bool {
        self.looks_at(Facts::HANDED);
        let coming = self.handed.iter().filter(|(to, g, _)| *to == on && std::ptr::eq(*g, effect));
        let seen = |&(.., layer): &(Holder, E, usize)| {
            let own = layer == FIGHT || layer == self.layer;
            if !own {
                self.layers.meet(self.layer, layer);
            }
            own
        };
        coming.filter(|&handed| seen(handed)).count() > 0
    }
    pub fn to_next(&mut self, effect: E) {
        self.attribute(effect);
        self.handed.change(&mut self.changed, Facts::HANDED).push((Holder::Next, effect, self.layer));
    }

    // Plays beside the fight, on whoever holds the effect that asks.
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
        let does = Due::Play(action.press(), Part::Whole);
        self.insert(match self.tick_at {
            Some(at) => self.timed(at + frames, does, self.who),
            None => self.timed_by_press(frames, does),
        });
    }
    // On whoever holds the field once the last press is done.
    pub fn queue_on_field(&mut self, action: &'static Action) {
        if self.is_beside() {
            return;
        }
        self.changed |= Facts::ALWAYS;
        self.steps.put_back(Step { effect: Some(self.effect), ..action.step() });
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
    pub(super) fn running(&self) -> Running {
        Running { who: self.who, effect: self.effect, stacks: self.stacks, layer: self.layer }
    }
    fn set_running(&mut self, Running { who, effect, stacks, layer }: Running) {
        (self.who, self.effect, self.stacks, self.layer) = (who, effect, stacks, layer);
    }
    // Runs as that hook: a caller names what is another's, and has all of it back after.
    #[inline(always)]
    pub(super) fn as_running<T>(&mut self, is: Running, run: impl FnOnce(&mut Fight) -> T) -> T {
        let was = self.running();
        self.set_running(is);
        let out = run(self);
        self.set_running(was);
        out
    }
    pub fn as_member<T>(&mut self, who: usize, run: impl FnOnce(&mut Fight) -> T) -> T {
        self.as_running(Running { who, ..self.running() }, run)
    }
    // What it puts up is this effect's.
    pub fn as_gear<T>(&mut self, effect: E, run: impl FnOnce(&mut Fight) -> T) -> T {
        self.as_running(Running { effect, stacks: self.stacks_of(effect), ..self.running() }, run)
    }
    // Whatever of these presses is still to land never does.
    pub fn cancel(&mut self, presses: &[&'static Action]) {
        if self.is_beside() {
            return;
        }
        let cut =
            |t: &mut Timed| matches!(t.does, Due::Play(p, _) | Due::Pick(p, _) if presses.iter().any(|a| p.is(a)));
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
                self.as_member(other, |f| f.as_gear(&r.effect, hook));
            }
        }
    }

    pub(super) fn schedule(&mut self, due: i32, does: Due, who: usize) {
        self.insert(self.timed(due, does, who));
    }
    fn timed(&self, due: i32, does: Due, who: usize) -> Timed {
        let since = self.held_since(who);
        Timed { due: self.held_to(who, since, due), does, who, row: None, since, by: Some(self.effect) }
    }
    // On a frame of the running press: held with it.
    fn timed_by_press(&self, frame: i32, does: Due) -> Timed {
        let (due, who) = (self.cast_at + frame, self.who);
        if !rules::HELD_SWAP_IN || Some(who) != self.presser {
            return self.timed(due, does, who);
        }
        let since = self.members[who].since;
        Timed { due: self.held_to(who, since, due), does, who, row: None, since, by: Some(self.effect) }
    }
    // A stop holds what was out as it started, and nothing of whoever holds the field.
    pub(super) fn held_since(&self, who: usize) -> i32 {
        let now = self.tick_at.unwrap_or(self.clock.real);
        if Some(who) == self.presser { self.clock.past_motion(who).max(now) } else { now }
    }
    // The frame that something of theirs due then comes out on, held by the motion stops put up yet.
    #[inline]
    pub(super) fn held_to(&self, who: usize, since: i32, due: i32) -> i32 {
        if self.clock.has_motion_stops() { self.clock.held(who, since, due) } else { due }
    }
    pub(super) fn insert(&mut self, timed: Timed) {
        let at = self.timed.partition_point(|t| t.due <= timed.due);
        self.timed.insert(at, timed);
    }
    pub fn member_of(&self, resonator: &'static Resonator) -> usize {
        self.members.iter().position(|m| std::ptr::eq(m.resonator, resonator)).expect("a teammate")
    }

    // A moment of its own, outside any press: what is held answers it as if cast.
    pub fn moment(&mut self, action: &'static Action, effect: E) {
        if self.is_beside() {
            return;
        }
        let was = std::mem::replace(&mut self.press, action.press());
        let counts = std::mem::take(&mut self.counts);
        self.apply(effect, 1);
        let from = self.collect(&[self.who], phase::CAST | phase::INFLICT);
        self.as_running(self.running(), |f| {
            for i in from..f.hooks.len() {
                let h = f.hooks[i];
                f.take_up(&h);
                if f.is_held(h.effect) {
                    h.effect.grant(f, false);
                    h.effect.grant(f, true);
                }
            }
        });
        self.hooks.truncate(from);
        (self.press, self.counts) = (was, counts);
    }
}
