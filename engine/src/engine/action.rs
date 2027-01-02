use super::effect::{BUFF, Change, E, Effect, Hook};
use super::fight::{Fight, Wait};
use super::frames::{Hit, Kind, Moved, Play};
use super::gauges::Bars;
use super::height::{Flight, lands};
use super::picks::Near;
use super::stamina::Rate;
use super::stats::*;
use super::time::Time;
use super::title::{Title, UNNAMED};
use super::valid::View;
use std::collections::HashMap;
use std::ptr;
use std::sync::atomic::{AtomicPtr, Ordering};
use std::sync::{LazyLock, RwLock};

pub type P = &'static Press;

// Where a rotation cuts a press: at its nth commit or hit (0 the last, -1 the one before), or as it starts.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Timing {
    Commit(i32),
    Hit(i32),
    Instant,
    // Unwritten: at its last commit.
    Implied,
}
// How a press takes the clock: a summon plays to its end uncut, a background one beside the fight.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pace {
    Pressed,
    Summon,
    Background,
    // As its cast and input have it.
    Any,
}

pub const INPUT_PRECISION: i32 = 10;
// How long a button is down that is only tapped.
pub const TAP: i32 = INPUT_PRECISION / 2;
pub const HOLD_BUFFER: i32 = 12;
// As long as its resonator's blueprint has for the button.
pub const OWN_HOLD: i32 = -1;
pub const NEVER: i32 = i32::MAX / 4;

#[derive(Clone, Copy)]
pub enum At {
    Frame(i32),
    // One of the data's hits, 1 the first and -1 the last: what is written goes on it.
    Hit(i32),
    // The next frame of a kind in the data's effects, with its amount: a bullet that deals nothing.
    Effect(Kind),
    // One this many frames behind every other bullet, committed with it.
    BehindEach(i32),
}
#[derive(Clone, Copy)]
pub struct Bullet {
    pub at: At,
    pub commit: Option<i32>,
    pub mv: Option<f64>,
    pub gives: &'static [(Kind, f64)],
    pub element: Tag,
    pub kind: Tag,
    pub subtype: Tag,
    pub at_hit: &'static [Change],
    pub on_hit: Option<Hook>,
    pub every_hit: Option<Hook>,
}
pub const BULLET: Bullet = Bullet {
    at: At::Frame(0),
    commit: None,
    mv: None,
    gives: &[],
    element: ANY,
    kind: ANY,
    subtype: ANY,
    at_hit: &[],
    on_hit: None,
    every_hit: None,
};

// What refuses presses while the one before holds it: a tag of the game's, by what the class that asks for it does, or the
// camera of its cutscene. `build.rs` has the tags by their names.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Block {
    // `CooperationController.TryCooperate`
    Swap,
    // `InputFunctionCommon.CanResponseInput`
    Common,
    // The same and `CharacterMoveComponent.cannotResponseInputTag`.
    Stunned,
    // `CharacterInputComponent.AddBlockEvents`, of the button whose press this is.
    Key(Input),
    // `BaseSkillComponent.IsSkillGenreForbidden`
    Genre(Cast),
    // `CharacterMoveComponent.JumpCheck`
    GroundJump,
    // `CharacterMoveComponent.TrySetGlide`
    Glide,
    // `BlockInputDistribute`
    Camera,
    // A transform's, and the same seen from the team, which keeps nobody's own press.
    Morph,
    Arrival,
}
// A press's own, and how long each stands: none at frame 0.
pub type Blocks = [(Block, i32); 3];
pub const BLOCKS: Blocks = [(Block::Swap, 0); 3];
pub const fn no_swap(until: i32) -> Blocks {
    [(Block::Swap, until), BLOCKS[1], BLOCKS[2]]
}
impl Block {
    fn refuses(self, next: &Press) -> bool {
        use Input::{
            Basic, BasicHold, Dodge, Echo, Jump, Liberation, LiberationHold, None, PerfectDodge, Skill, SkillHold,
            TuneBreak,
        };
        let input = next.input;
        let is_common =
            matches!(input, Basic | BasicHold | Skill | SkillHold | Liberation | LiberationHold | Echo | TuneBreak);
        let is_glide = input == Jump && next.action.cast_position == Position::Midair;
        match self {
            Block::Swap => next.cast == Cast::Outro,
            Block::Common => is_common,
            Block::Stunned => is_common || input.dodges() || input == Jump,
            Block::Key(key) => input.button() == key,
            Block::Genre(cast) => next.genre == cast,
            Block::GroundJump => input == Jump && !is_glide,
            Block::Glide => is_glide,
            Block::Camera => next.cast == Cast::Outro || input.dodges() || matches!(input, Jump | Echo),
            Block::Morph => !next.swap_out && !matches!(input, None | Dodge | PerfectDodge | Echo),
            Block::Arrival => false,
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Need {
    Least(Kind, f64),
    Most(Kind, f64),
}
impl Need {
    pub fn bar(self) -> Kind {
        match self {
            Need::Least(bar, _) | Need::Most(bar, _) => bar,
        }
    }
    pub fn is_met(self, has: f64) -> bool {
        match self {
            Need::Least(_, n) => has >= n,
            Need::Most(_, n) => has <= n,
        }
    }
    // The most and the least a bar has to have for either answer.
    pub fn sides(self) -> (f64, f64) {
        match self {
            Need::Least(_, n) => (n.next_down(), n),
            Need::Most(_, n) => (n, n.next_up()),
        }
    }
}

// So many stacks of an effect, both inclusive, on whom `holds` finds it.
#[derive(Clone, Copy)]
pub enum StackNeed {
    Least(E, i32),
    Most(E, i32),
    // One of it, or to be over so many cm above the ground.
    OrOver(E, i32),
}

// Presses that name one spend it together. `upgrade`: while this is held, this time and these charges instead.
pub struct Cooldown {
    pub time: Time,
    pub charges: i32,
    pub upgrade: Option<(E, Time, i32)>,
}
pub const COOLDOWN: Cooldown = Cooldown { time: Time::NONE, charges: 1, upgrade: None };
// A press's, by what it is shared by.
#[derive(Clone, Copy)]
pub struct Recharge {
    pub key: usize,
    pub time: Time,
    pub charges: i32,
    pub upgrade: Option<(E, Time, i32)>,
}

// The frame of the press before on which that begins this one by itself.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Begun {
    No,
    AtEnd,
    At(i32),
    // As its button is let go or tapped, from this frame on: the rotation's timing says when.
    LetGo(i32),
}
impl Begun {
    pub fn at(self, let_go: i32, end: i32) -> i32 {
        match self {
            Begun::No | Begun::AtEnd => end,
            Begun::At(at) => at,
            Begun::LetGo(from) => from.max(let_go),
        }
    }
}

// Everything unset (`None`, `Any`, empty) is as the game's data in `plays` has it: what is written is the exception.
#[derive(Clone)]
pub struct Action {
    // The game's for what it plays last, where the kit gives none or a note alone.
    pub name: Title,
    pub cast: Cast,
    pub subcast: Cast,
    pub element: Tag,
    pub kind: Tag,
    pub subtype: Tag,
    pub scaling: Scaling,
    pub node: Node,
    // A field left on the ground plays it.
    pub field: bool,
    // Several where one press runs through several montages.
    pub plays: &'static [Play],
    pub bullets: &'static [Bullet],
    pub chain_frame: Option<i32>,
    pub end_skill: Option<i32>,
    pub field_frames: Option<i32>,
    pub anim_priority: &'static [(i32, i32)],
    // 0: none of its own.
    pub cast_priority: i32,
    // In place of the data's of the same kind, each to the frame it stands to.
    pub blocks: Blocks,
    pub timestop: Option<(i32, i32)>,
    pub motion_stop: Option<(i32, i32)>,
    pub casts: &'static [(Kind, f64)],
    pub stamina_gains: &'static [(i32, f64)],
    pub stamina_rate: &'static [Rate],
    // The cast empties these Forte bars before it gives.
    pub empties: &'static [Kind],
    // What its data gives one Forte bar goes on another, or on none.
    pub renames: &'static [(Kind, Kind)],
    pub cooldown: Option<Time>,
    pub charges: i32,
    // Its own length counts where it writes both.
    pub shared_cooldown: Option<&'static Cooldown>,
    pub input: Input,
    // Listed on these as well.
    pub also: &'static [Input],
    pub input_priority: i32,
    pub after: &'static [&'static Action],
    // Any press of one of these casts does for `after`.
    pub after_casts: &'static [Cast],
    pub cast_position: Position,
    pub holds: &'static [E],
    pub lacks: &'static [E],
    pub needs: &'static [Need],
    pub stacks: &'static [StackNeed],
    // On a held input: the frames the button is down at the least before it comes out.
    pub hold: i32,
    // Taken only in the chaining window of the press it comes out of or past its end, whatever their priorities.
    pub in_window: bool,
    pub end_position: Position,
    pub keeps_chain: bool,
    pub pace: Pace,
    // The echo this is the cast of: skipped where another is worn.
    pub mainslot: Option<E>,
    // The press this is the same move as, on another input or frames.
    pub form_of: Option<&'static Action>,
    // A form that is its original in all but its input, its conditions, and the plays, gifts and end it says itself.
    pub inherits: bool,
    // The same skill's other ways to come out on this input: a rotation that names this one casts whichever is valid.
    pub ways: &'static [&'static Action],
    // The press it stands for where it is written, or none, and what rides on it goes too.
    pub resolve: Option<fn(&Fight, View) -> Option<&'static Action>>,
    pub begun: Begun,
    // Holds the clock this long, asked as it is cast.
    pub waits: Option<fn(&Fight) -> Wait>,
    pub effect: Effect,
    pub gifts: Gifts,
    pub press: Made<Press>,
}
pub const ACTION: Action = Action {
    name: UNNAMED,
    cast: Cast::Any,
    subcast: Cast::None,
    element: ANY,
    kind: ANY,
    subtype: ANY,
    scaling: Scaling::None,
    node: Node::None,
    field: false,
    plays: &[],
    bullets: &[],
    chain_frame: None,
    end_skill: None,
    field_frames: None,
    anim_priority: &[],
    cast_priority: 0,
    blocks: BLOCKS,
    timestop: None,
    motion_stop: None,
    casts: &[],
    stamina_gains: &[],
    stamina_rate: &[],
    empties: &[],
    renames: &[],
    cooldown: None,
    charges: 1,
    shared_cooldown: None,
    input: Input::Any,
    also: &[],
    input_priority: 0,
    after: &[],
    after_casts: &[],
    cast_position: Position::Any,
    holds: &[],
    lacks: &[],
    needs: &[],
    stacks: &[],
    hold: OWN_HOLD,
    in_window: false,
    end_position: Position::Any,
    keeps_chain: false,
    pace: Pace::Any,
    mainslot: None,
    form_of: None,
    inherits: false,
    ways: &[],
    resolve: None,
    begun: Begun::No,
    waits: None,
    effect: BUFF,
    gifts: GIFTS,
    press: Made::new(),
};
// What its plays give in the game's data, beside what its `effect` and `bullets` do.
#[derive(Clone, Copy)]
pub struct Gifts {
    pub at_cast: &'static [Change],
    pub at_end: &'static [Change],
    // By the hit, from 1.
    pub at_hit: &'static [(usize, &'static [Change])],
    // The gains of its plays that only come in a state, which those changes give instead: by the frame, 0 the cast.
    pub instead: &'static [(i32, Kind, f64)],
}
pub const GIFTS: Gifts = Gifts { at_cast: &[], at_end: &[], at_hit: &[], instead: &[] };
impl Gifts {
    fn is_empty(&self) -> bool {
        self.at_cast.is_empty() && self.at_end.is_empty() && self.at_hit.is_empty() && self.instead.is_empty()
    }
    fn left(&self, at: i32, kind: Kind, amount: f64) -> f64 {
        amount - self.instead.iter().filter(|of| (of.0, of.1) == (at, kind)).map(|of| of.2).sum::<f64>()
    }
}
fn beside(own: &'static [Change], given: &'static [Change]) -> &'static [Change] {
    if given.is_empty() { own } else { [own, given].concat().leak() }
}
// The same press on another input, its conditions written anew.
pub const fn on_input(of: &'static Action, input: Input) -> Action {
    Action { input_priority: of.input_priority, ..form_on(of, input) }
}
// Its priority written anew too: a const can be built on it, which can't read a static.
pub const fn form_on(of: &'static Action, input: Input) -> Action {
    Action { form_of: Some(of), inherits: true, input, ..ACTION }
}
impl Action {
    // The same press on another input, on the same conditions.
    pub fn also_on(&'static self, input: Input) -> &'static Action {
        Box::leak(Box::new(Action { form_of: Some(self), input, ..self.settled().clone() }))
    }
    fn settled(&'static self) -> &'static Action {
        if !self.inherits {
            return self;
        }
        let of = self.form_of.unwrap().settled().clone();
        Box::leak(Box::new(Action {
            form_of: Some(self),
            input: self.input,
            input_priority: self.input_priority,
            after: self.after,
            after_casts: self.after_casts,
            cast_position: self.cast_position,
            holds: self.holds,
            lacks: self.lacks,
            needs: self.needs,
            stacks: self.stacks,
            hold: self.hold,
            in_window: self.in_window,
            ways: self.ways,
            begun: self.begun,
            plays: if self.plays.is_empty() { of.plays } else { self.plays },
            gifts: if self.gifts.is_empty() { of.gifts } else { self.gifts },
            end_position: if self.end_position == Position::Any { of.end_position } else { self.end_position },
            ..of
        }))
    }
    pub fn press(&'static self) -> P {
        self.press.get_or(|| Press::new(self.settled()))
    }
    pub fn name(&self) -> Title {
        self.name.or(self.plays.iter().rfind(|p| !p.is_apart()).map_or(UNNAMED, |p| p.name))
    }
    fn renamed(&self, kind: Kind) -> Kind {
        self.renames.iter().find(|(from, _)| *from == kind).map_or(kind, |(_, to)| *to)
    }
    fn renamed_gives(&self, of: &[(Kind, f64)]) -> Bars {
        let mut out = Bars::NONE;
        of.iter().for_each(|&(kind, n)| out[self.renamed(kind)] += n);
        out
    }
    // The talent it levels with: its cast's, unless the kit names another.
    pub fn node(&'static self) -> Node {
        match (self.node, self.press().cast) {
            (Node::None, Cast::Basic | Cast::Heavy | Cast::DodgeCounter) => Node::Normal,
            (Node::None, Cast::Skill) => Node::Skill,
            (Node::None, Cast::Liberation) => Node::Liberation,
            (Node::None, Cast::Intro) => Node::Intro,
            (node, _) => node,
        }
    }
    pub fn root(&'static self) -> &'static Action {
        let mut a = self;
        while let Some(of) = a.form_of {
            a = of;
        }
        a
    }
    // One of 64, by its address.
    fn bit(&'static self) -> u64 {
        1 << (std::ptr::from_ref(self).addr() / align_of::<Action>() % 64)
    }
    // Whether this press is `other` or a form of it.
    pub fn is(&'static self, other: &'static Action) -> bool {
        let mut a = Some(self);
        while let Some(this) = a {
            if std::ptr::eq(this, other) {
                return true;
            }
            a = this.form_of;
        }
        false
    }
}

#[derive(Default)]
pub struct Shot {
    pub at: i32,
    pub commit: i32,
    pub asked: i32,
    pub mv: f64,
    // The game's row its damage is by; 0 for one the kit made.
    pub damage: u64,
    pub gives: Bars,
    // Of those, what it takes of a bar down to empty.
    pub empties: Vec<(Kind, f64)>,
    // What a frame of its play does to the bars, and no hit.
    pub is_bar: bool,
    pub word: u32,
    pub scaling: Scaling,
    pub at_hit: &'static [Change],
    pub on_hit: Option<Hook>,
    pub every_hit: Option<Hook>,
}

impl Shot {
    fn moves(&mut self, a: &Action, kind: Kind, by: Moved) {
        let (bar, amount) = (a.renamed(kind), a.gifts.left(by.at, kind, by.amount));
        self.gives[bar] += amount;
        if by.empties {
            self.empties.push((bar, -amount));
        }
    }
}

impl PartialEq for Action {
    fn eq(&self, other: &Action) -> bool {
        std::ptr::eq(self, other)
    }
}
impl PartialEq for Press {
    fn eq(&self, other: &Press) -> bool {
        std::ptr::eq(self, other)
    }
}
// The same press with its other hits, and by the frame each question is asked on, the hits it picks: a bit for each.
pub struct Picked {
    pub need: Need,
    pub other: P,
    pub asks: Vec<(i32, u64)>,
}
// An action worked out for the fight: the data, and the kit's words over it.
pub struct Press {
    pub near: Near,
    pub action: &'static Action,
    pub root: &'static Action,
    // The bits of its action and of all that is a form of, which pass over most of what it is not.
    forms: u64,
    // The action's own, with what its plays give.
    pub effect: E,
    // Its title after its cast.
    pub name: String,
    pub title: Title,
    pub prefix: String,
    // Those its own effects have something to run in.
    pub phases: u32,
    pub cast: Cast,
    pub shots: Vec<Shot>,
    pub picked: Option<Picked>,
    // The last commit: a cut from here on loses no bullet.
    pub cut_frame: i32,
    // In order.
    pub commits: Vec<i32>,
    pub hits: Vec<i32>,
    pub last_hit: i32,
    pub chain_frame: i32,
    pub break_point: i32,
    pub end_skill: i32,
    pub field_frames: i32,
    pub anim_priority: Vec<(i32, i32)>,
    // 0: weighed against nothing.
    pub cast_priority: i32,
    pub blocks: Vec<(Block, i32)>,
    // The genre of its skill in the data, which a kit's `cast` may differ from.
    pub genre: Cast,
    pub tune_break: i32,
    pub qte_frames: i32,
    pub clears_break: Option<i32>,
    // From and length.
    pub timestop: (i32, i32),
    pub motion_stop: (i32, i32),
    pub stamina_gains: Vec<(i32, f64)>,
    pub stamina_rate: Vec<Rate>,
    pub gives: Bars,
    pub empties: Vec<Kind>,
    pub cooldown: Option<Recharge>,
    pub input: Input,
    pub input_priority: i32,
    pub needs: Vec<Need>,
    pub hold: i32,
    pub after_casts: &'static [Cast],
    pub conditions: bool,
    pub chained: bool,
    pub in_window: bool,
    // Where its kit says it ends, whenever it is cut. Else `Moving::stance` says it by the frame.
    pub end_position: Position,
    pub(super) air: Vec<(i32, i32)>,
    pub(super) lands: i32,
    pub grounds_arriver: bool,
    pub flight: Flight,
    pub pace: Pace,
    pub swap_out: bool,
    pub plain_swap: bool,
}

fn joined(stops: impl Iterator<Item = (i32, i32)>) -> Option<(i32, i32)> {
    stops.reduce(|a, b| (a.0, b.1))
}
fn sorted(frames: impl Iterator<Item = i32>) -> Vec<i32> {
    let mut frames: Vec<i32> = frames.collect();
    frames.sort_unstable();
    frames
}

impl Press {
    // The frames its button is down before it comes out.
    pub fn held_for(&self) -> i32 {
        if self.input.held() { self.hold } else { 0 }
    }
    fn new(a: &'static Action) -> Press {
        Press::landing(a, None)
    }
    fn landing(a: &'static Action, at: Option<i32>) -> Press {
        let press = Press::of(a, Play::all_settled(a.plays, at));
        let Some(need) = a.plays.iter().find_map(Play::picked_by) else { return press };
        let others: Vec<Play> = a.plays.iter().map(|play| play.with_other_hits()).collect();
        let other: P = Box::leak(Box::new(Press::of(a, Play::all_settled(&others, at))));
        let is_alike = a.plays.iter().filter_map(Play::picked_by).all(|of| of == need)
            && press.shots.len() <= u64::BITS as usize
            && press.shots.iter().map(|s| (s.at, s.commit)).eq(other.shots.iter().map(|s| (s.at, s.commit)));
        assert!(is_alike, "{}: a bar picks between hits that do not pair", press.name);
        let mut asks: Vec<(i32, u64)> = Vec::new();
        for (n, (own, other)) in press.shots.iter().zip(&other.shots).enumerate() {
            if own.damage == other.damage {
                continue;
            }
            match asks.iter_mut().find(|(at, _)| *at == own.asked) {
                Some((_, hits)) => *hits |= 1 << n,
                None => asks.push((own.asked, 1 << n)),
            }
        }
        Press { picked: Some(Picked { need, other, asks }), ..press }
    }
    // The same where she touches the ground on that frame and not on the data's, with all that sets off.
    pub fn touching(&'static self, at: i32) -> P {
        static MADE: LazyLock<RwLock<HashMap<(usize, i32), P>>> = LazyLock::new(Default::default);
        let key = (std::ptr::from_ref(self) as usize, at);
        if let Some(made) = MADE.read().unwrap().get(&key) {
            return made;
        }
        let a = self.action;
        let make = || &*Box::leak(Box::new(Press::landing(a, Some(at))));
        MADE.write().unwrap().entry(key).or_insert_with(make)
    }
    pub fn goes_over(&self) -> bool {
        self.action.plays.iter().any(Play::goes_over)
    }
    // The frame she touches the ground on, pressed there, where that is when she goes over to another play.
    pub fn comes_down(&self) -> Option<i32> {
        self.air.last().filter(|_| self.goes_over()).map(|&(_, to)| to.saturating_add(1))
    }
    fn of(a: &'static Action, all: Vec<Play>) -> Press {
        // What another body deals gives its hits alone.
        let plays: Vec<Play> = all.iter().copied().filter(|p| !p.is_apart()).collect();
        let (first, last) = (plays.first(), plays.last());
        let cast = a.cast.or(first.map_or(Cast::Any, |p| p.cast)).or(Cast::None);
        let input = a.input.or(first.map_or(Input::Any, |p| p.button));
        assert!(input != Input::Any || cast == Cast::None, "{}: neither the data nor its kit has its input", a.name());
        let input = input.or(Input::None);
        let end_skill = a.end_skill.or(last.map(|p| p.end_skill)).unwrap_or(0);
        let anim_priority = if a.anim_priority.is_empty() { Self::levels(&plays) } else { a.anim_priority.to_vec() };
        let shots = Self::shots(a, &all);
        let title = a.name();
        let prefix = Self::prefix(a, cast, title);

        let mut casts = Bars::NONE;
        let mut empties = a.empties.to_vec();
        let data = first.into_iter().flat_map(|p| p.on_cast.iter().copied());
        let data = data.map(|(kind, n)| (a.renamed(kind), n.map(|n| a.gifts.left(0, kind, n))));
        for (kind, amount) in data.chain(a.casts.iter().map(|&(kind, n)| (kind, Some(n)))) {
            match amount {
                Some(n) if kind == Kind::Offtune => casts[Kind::DirectOfftune] = n,
                Some(n) => casts[kind] = n,
                None => empties.push(kind),
            }
        }
        if cast == Cast::Outro && !a.casts.iter().any(|&(kind, _)| kind == Kind::Concerto) {
            casts[Kind::Concerto] = -FULL_CONCERTO;
        }

        let span = |stop: Option<(i32, i32)>| stop.map_or((0, 0), |(from, to)| (from, to - from));
        let timestop = span(a.timestop.or_else(|| joined(plays.iter().filter_map(|p| p.timestop))));
        let motion_stop = span(a.motion_stop.or_else(|| joined(plays.iter().filter_map(|p| p.motion_stop))));
        let mut blocks: Vec<(Block, i32)> = a.blocks.into_iter().filter(|(_, until)| *until > 0).collect();
        for &(block, until) in plays.iter().rev().flat_map(|p| p.blocks) {
            if !blocks.iter().any(|(known, _)| *known == block) {
                blocks.push((block, until));
            }
        }
        let morph = until(&blocks, Block::Morph);
        let hides_break = matches!(cast, Cast::Liberation | Cast::Intro);
        let default_clears = if timestop.1 > 0 { Some(timestop.0) } else { (morph > 0).then_some(0) };

        let mut needs = a.needs.to_vec();
        if casts[Kind::Stamina] < 0.0 {
            needs.push(Need::Least(Kind::Stamina, 2.0));
        }
        if cast == Cast::Outro {
            needs.push(Need::Least(Kind::Concerto, -casts[Kind::Concerto]));
        }
        let after_dodge = cast == Cast::DodgeCounter;
        let after_casts = if after_dodge && a.after.is_empty() && a.after_casts.is_empty() {
            &[Cast::PerfectDodge]
        } else {
            a.after_casts
        };
        let chained = !a.after.is_empty() || !after_casts.is_empty();
        let swap_out = cast == Cast::Outro || input == Input::SwapOut;
        let recharge = a.cooldown.or(first.and_then(|p| p.cooldown)).filter(|of| of.is_some()).map(|time| Recharge {
            key: a.root() as *const Action as usize,
            time,
            charges: a.charges,
            upgrade: None,
        });
        let shared = a.shared_cooldown.map(|cd| Recharge {
            key: cd as *const Cooldown as usize,
            time: a.cooldown.filter(|own| own.is_some()).unwrap_or(cd.time),
            charges: cd.charges,
            upgrade: cd.upgrade,
        });
        let background = swap_out && cast == Cast::None
            || cast == Cast::Outro
            || input == Input::None && (cast != Cast::None || !shots.is_empty());
        let Gifts { at_cast, at_end, .. } = a.gifts;
        let effect = if at_cast.is_empty() && at_end.is_empty() {
            &a.effect
        } else {
            Box::leak(Box::new(Effect {
                at_cast: beside(a.effect.at_cast, at_cast),
                at_end: beside(a.effect.at_end, at_end),
                ..a.effect.clone()
            }))
        };
        Press {
            near: Near::default(),
            action: a,
            root: a.root(),
            forms: std::iter::successors(Some(a), |of| of.form_of).fold(0, |all, of| all | of.bit()),
            effect,
            phases: effect.phases_used(),
            name: format!("{prefix}{title}"),
            title,
            prefix,
            cast,
            cut_frame: shots.iter().map(|s| s.commit).fold(0, i32::max),
            commits: sorted(shots.iter().map(|s| s.commit)),
            hits: sorted(shots.iter().filter(|s| s.mv > 0.0).map(|s| s.at)),
            last_hit: shots.iter().map(|s| s.at).fold(0, i32::max),
            shots,
            picked: None,
            chain_frame: a.chain_frame.or(Self::window(&plays)).unwrap_or(NEVER),
            break_point: plays.iter().find_map(|p| p.break_point).unwrap_or(NEVER),
            end_skill,
            field_frames: a.field_frames.or(last.and_then(|p| p.field_frames)).unwrap_or(end_skill),
            anim_priority,
            cast_priority: if a.cast_priority != 0 { a.cast_priority } else { first.map_or(0, |p| p.cast_priority) },
            blocks,
            genre: first.map_or(cast, |p| p.cast),
            tune_break: if hides_break { end_skill } else { 0 },
            qte_frames: first.and_then(|p| p.qte_frames).unwrap_or(0),
            clears_break: last.and_then(|p| p.clears_break).unwrap_or(default_clears),
            timestop,
            motion_stop,
            stamina_gains: plays.iter().flat_map(|p| p.stamina).chain(a.stamina_gains).copied().collect(),
            stamina_rate: plays.iter().flat_map(|p| p.stamina_rate).chain(a.stamina_rate).copied().collect(),
            gives: casts,
            empties,
            cooldown: shared.or(recharge),
            input,
            input_priority: if after_dodge && a.input_priority == 0 { 10 } else { a.input_priority },
            conditions: chained
                || a.cast_position != Position::Any
                || !needs.is_empty()
                || !a.holds.is_empty()
                || !a.lacks.is_empty()
                || !a.stacks.is_empty(),
            needs,
            hold: if a.hold == OWN_HOLD { Self::own_hold(input, &all) } else { a.hold },
            after_casts,
            chained,
            in_window: a.in_window,
            end_position: a.end_position,
            air: Self::air(&plays),
            flight: Flight::joined(plays.iter().map(|p| (p.flight, p.begins() > 0))),
            lands: last.and_then(|p| p.lands).unwrap_or(NEVER),
            grounds_arriver: plays.iter().any(|p| p.grounds_arriver),
            pace: match a.pace {
                Pace::Any if background => Pace::Background,
                Pace::Any => Pace::Pressed,
                own => own,
            },
            swap_out,
            plain_swap: swap_out && cast != Cast::Outro,
        }
    }
    // What is in the air to the end of the skill falls from there.
    fn air(plays: &[Play]) -> Vec<(i32, i32)> {
        let Some(last) = plays.last() else { return Vec::new() };
        let falls = || last.flight.rise.last().and_then(|knot| lands(std::slice::from_ref(knot), 0.0, 0.0));
        let down = |to: i32| if to >= last.end_skill { falls().map_or(NEVER, |at| at - 1) } else { to };
        plays.iter().flat_map(|p| p.air).map(|&(from, to)| (from, down(to))).collect()
    }
    pub fn moves_from(&self, from: Position) -> bool {
        self.end_position != Position::Any
            || if from == Position::Midair {
                self.lands < NEVER || !self.flight.fall.is_empty()
            } else {
                !self.air.is_empty()
            }
    }
    fn own_hold(input: Input, plays: &[Play]) -> i32 {
        let button = [Input::BasicHold, Input::SkillHold, Input::LiberationHold].iter().position(|of| *of == input);
        let hold = |play: &Play| play.holds[button?].into();
        plays.first().and_then(hold).unwrap_or(HOLD_BUFFER)
    }
    fn prefix(a: &Action, cast: Cast, title: Title) -> String {
        let midair_basic = cast == Cast::Basic && a.cast_position == Position::Midair;
        let kind = if midair_basic { "Mid-air" } else { cast.name() };
        let forte = if a.node == Node::Forte && !kind.is_empty() { "Forte " } else { "" };
        let dash = if kind.is_empty() || title == UNNAMED { "" } else { " - " };
        format!("{forte}{kind}{dash}")
    }
    // The first window to open before its play goes on into the next.
    fn window(plays: &[Play]) -> Option<i32> {
        let goes_on =
            |n: usize| plays.get(n + 1).and_then(|next| next.anim_priority.first()).map_or(NEVER, |&(at, _)| at);
        plays.iter().enumerate().find_map(|(n, p)| p.chain_frame.filter(|&at| at < goes_on(n)))
    }
    // A later part's levels stand over the earlier ones' from its first frame on.
    fn levels(plays: &[Play]) -> Vec<(i32, i32)> {
        let mut out: Vec<(i32, i32)> = Vec::new();
        for part in plays {
            if let Some(&(from, _)) = part.anim_priority.first() {
                out.retain(|&(frame, _)| frame < from);
            }
            out.extend(part.anim_priority);
        }
        out
    }
    fn shots(a: &Action, plays: &[Play]) -> Vec<Shot> {
        let word = |element: Tag, kind: Tag, subtype: Tag| {
            Tag::word(element.or(a.element), kind.or(a.kind), subtype.or(a.subtype))
        };
        let shot = |at, commit, mv, gives, word| Shot {
            at,
            commit,
            asked: commit,
            mv,
            gives,
            word,
            scaling: a.scaling,
            ..Shot::default()
        };
        // What is written on the hit, else on its action, else what the data has.
        let tags = |b: &Bullet, h: &Hit| {
            let of = |hit: Tag, action: Tag, data: Tag| hit.or(action).or(data);
            Tag::word(
                of(b.element, a.element, h.element),
                of(b.kind, a.kind, h.kind),
                of(b.subtype, a.subtype, h.subtype),
            )
        };
        let hits: Vec<_> = plays.iter().flat_map(|p| p.hits).collect();
        let mut shots: Vec<Shot> = hits
            .iter()
            .map(|h| Shot {
                scaling: a.scaling.or(h.scaling),
                damage: h.damage,
                asked: h.asked,
                ..shot(h.at, h.commit, h.mv, a.renamed_gives(h.gives), tags(&BULLET, h))
            })
            .collect();
        let placed = |kind: Kind| a.bullets.iter().any(|b| matches!(b.at, At::Effect(k) if k == kind));
        let effects = || plays.iter().flat_map(|p| p.effects);
        for &(kind, rows) in effects().filter(|(kind, _)| !placed(*kind)) {
            for &of in rows {
                if let Some(s) = shots.iter_mut().find(|s| s.at == of.at) {
                    s.moves(a, kind, of);
                }
            }
        }
        let data = shots.len();
        let mut used: Vec<Kind> = Vec::new();
        for b in a.bullets {
            let own = match b.at {
                At::BehindEach(_) => continue,
                At::Hit(n) => {
                    let nth = if n > 0 { n as usize - 1 } else { (data as i32 + n) as usize };
                    shots[nth].word = tags(b, hits[nth]);
                    &mut shots[nth]
                }
                At::Frame(frame) => {
                    let word = word(b.element, b.kind, b.subtype);
                    shots.push(shot(frame, b.commit.unwrap_or(frame), 0.0, Bars::NONE, word));
                    shots.last_mut().unwrap()
                }
                At::Effect(kind) => {
                    let nth = used.iter().filter(|&&k| k == kind).count();
                    used.push(kind);
                    let rows = effects().filter(|(k, _)| *k == kind).flat_map(|(_, rows)| rows.iter());
                    let &of = rows.clone().nth(nth).expect("the data has no such effect left");
                    let mut made = Shot { is_bar: true, ..shot(of.at, of.at, 0.0, Bars::NONE, 0) };
                    made.moves(a, kind, of);
                    shots.push(made);
                    shots.last_mut().unwrap()
                }
            };
            own.commit = b.commit.unwrap_or(own.commit);
            own.mv = b.mv.unwrap_or(own.mv);
            for &(kind, n) in b.gives {
                own.gives[kind] = n;
                own.empties.retain(|of| of.0 != kind);
            }
            (own.at_hit, own.on_hit, own.every_hit) = (b.at_hit, b.on_hit, b.every_hit);
        }
        for &(nth, given) in a.gifts.at_hit.iter().filter(|(nth, _)| *nth <= data) {
            shots[nth - 1].at_hit = beside(shots[nth - 1].at_hit, given);
        }
        shots.sort_by_key(|s| s.at);
        assert!(
            shots.iter().all(|s| if Tag::is_whole(s.word) { s.scaling != Scaling::None } else { s.mv == 0.0 }),
            "{}: neither the data nor its kit has a hit's element, type and scaling",
            a.name()
        );
        for b in a.bullets {
            let At::BehindEach(frames) = b.at else { continue };
            let word = word(b.element, b.kind, b.subtype);
            let behind = |s: &Shot| Shot {
                at_hit: b.at_hit,
                on_hit: b.on_hit,
                every_hit: b.every_hit,
                ..shot(s.at + frames, s.commit, b.mv.unwrap_or(0.0), Bars::of(b.gives), word)
            };
            shots = shots.into_iter().flat_map(|s| [behind(&s), s].into_iter().rev()).collect();
            shots.sort_by_key(|s| s.at);
        }
        // One for all of its hits.
        let scaling = shots.iter().map(|s| s.scaling).find(|&s| s != Scaling::None).unwrap_or_default();
        shots.iter_mut().for_each(|s| s.word |= scaling.hit());
        shots
    }

    pub fn is(&self, action: &'static Action) -> bool {
        self.forms & action.bit() != 0 && self.action.is(action)
    }
    // One for all of its hits.
    pub fn scaling(&self) -> Scaling {
        self.shots.iter().map(|s| s.scaling).find(|&s| s != Scaling::None).unwrap_or(Scaling::None)
    }
    pub fn casts(&self, cast: Cast) -> bool {
        self.cast == cast || self.action.subcast == cast
    }
    // Neither a wait nor a swap: something its owner does.
    pub fn acts(&self) -> bool {
        self.cast != Cast::None || !self.shots.is_empty()
    }
    pub fn casts_instantly(&self) -> bool {
        self.pace == Pace::Background || self.input == Input::Auto
    }
    pub fn priority_at(&self, frame: i32) -> i32 {
        let level = self.anim_priority.iter().take_while(|(from, _)| *from <= frame).last();
        level.map_or(self.cast_priority, |(_, tier)| *tier)
    }
    // The next frame it may give way to something else from.
    pub fn level_ends(&self, frame: i32) -> i32 {
        let next = |first: i32, at: i32| if at > frame && at < first { at } else { first };
        let levels = self.anim_priority.iter().fold(NEVER, |first, &(from, _)| next(first, from));
        next(next(levels, self.chain_frame), self.end_skill)
    }
    pub fn blocked_until(&self, next: &Press) -> i32 {
        let refused = self.blocks.iter().filter(|(block, _)| block.refuses(next)).map(|&(_, until)| until);
        let hidden = if next.input == Input::TuneBreak { self.tune_break } else { 0 };
        refused.fold(hidden, i32::max)
    }
    // The frame that one of its blocks stands to.
    pub fn holds_to(&self, block: Block) -> i32 {
        until(&self.blocks, block)
    }
    pub fn no_swap_to(&self) -> i32 {
        self.holds_to(Block::Swap).max(self.holds_to(Block::Camera))
    }
    // That her team sees.
    pub fn arrival(&self) -> i32 {
        self.holds_to(Block::Arrival).max(0)
    }
    pub fn opens_to(&self, next: &Press, frame: i32) -> bool {
        frame >= self.blocked_until(next) && self.gives_way_to(next, frame)
    }
    pub fn gives_way_to(&self, next: &Press, frame: i32) -> bool {
        if next.in_window && frame < self.chain_frame.min(self.end_skill) {
            return false;
        }
        let cuts = next.input != Input::None && !next.swap_out;
        let cast = next.cast_priority;
        if !cuts || cast == 0 {
            return true;
        }
        if self.end_skill != 0 && frame >= self.end_skill {
            return true;
        }
        let level = self.priority_at(frame);
        level < cast || level == cast && frame >= self.chain_frame
    }
    // The first frame a press as strong as this one comes out: the window, a drop to 0, or the end.
    pub fn opens_at(&self) -> i32 {
        let drop = self.anim_priority.iter().find(|(frame, tier)| *frame > 0 && *tier == 0).map_or(NEVER, |a| a.0);
        self.chain_frame.min(drop).min(self.end_skill)
    }
    // The game replays a buffered input as the chaining window opens, on a BreakPoint and as the skill ends, nowhere
    // else.
    pub fn replay_where(&self, open: impl Fn(i32) -> bool) -> i32 {
        let mut first = self.end_skill;
        for at in [self.chain_frame, self.break_point] {
            if at < first && open(at) {
                first = at;
            }
        }
        first
    }

    // The frames it takes when cut there: how many of its own, then how many past its end.
    pub fn cost(&self, timing: Timing) -> (i32, i32) {
        let (aim, delay) = match (self.pace, timing) {
            (Pace::Background, _) => (0, 0),
            (Pace::Summon, _) | (_, Timing::Implied) => (self.end_skill, 0),
            (_, Timing::Instant) => (0, INPUT_PRECISION),
            (_, t) => (self.target(t), INPUT_PRECISION),
        };
        let own = aim.min(self.end_skill);
        (own, aim - own + delay)
    }
    pub fn target(&self, timing: Timing) -> i32 {
        let (n, frames) = match timing {
            Timing::Hit(n) => (n, &self.hits),
            Timing::Commit(n) => (n, &self.commits),
            Timing::Implied => return self.cut_frame,
            Timing::Instant => return 0,
        };
        let at = if n > 0 { n - 1 } else { frames.len() as i32 - 1 + n };
        frames.get(at as usize).copied().unwrap_or(self.cut_frame)
    }
    // Its nth hit, or from the last one back.
    pub fn nth_hit(&self, n: i32) -> Option<usize> {
        let mut hits = self.shots.iter().enumerate().filter(|(_, s)| !s.is_bar).map(|(nth, _)| nth);
        if n < 0 { hits.rev().nth((-1 - n) as usize) } else { hits.nth(n as usize) }
    }
    pub fn splits(&self) -> bool {
        let takes_time = self.action.waits.is_some() || self.pace != Pace::Background && self.free_length() > 0;
        match self.shots.len() {
            0 => takes_time,
            1 => self.cast == Cast::Outro || self.shots[0].at > 0 || takes_time || self.picked.is_some(),
            _ => true,
        }
    }
    // What it takes of the game clock, its own timestop left out.
    pub fn free_length(&self) -> i32 {
        let (own, past) = self.cost(Timing::Implied);
        own - split_stop(self.timestop, own, own + past).0 + past
    }
}
pub const FULL_CONCERTO: f64 = 10000.0;

// How much of a stop its own press plays through, and how much runs on past it.
pub fn split_stop((from, len): (i32, i32), frames: i32, played: i32) -> (i32, i32) {
    if len == 0 || from > 0 && from >= played {
        return (0, 0);
    }
    let own = ((from + len).min(frames) - from).max(0);
    (own, len - own)
}

// Worked out on first use and kept for good. Unlike a `OnceLock` it has no destructor, so a const can hold one.
pub struct Made<T: 'static>(AtomicPtr<T>);
impl<T> Made<T> {
    pub const fn new() -> Made<T> {
        Made(AtomicPtr::new(ptr::null_mut()))
    }
    #[inline]
    pub fn get_or(&self, make: impl FnOnce() -> T) -> &'static T {
        let made = self.0.load(Ordering::Acquire);
        if made.is_null() { self.first(make) } else { unsafe { &*made } }
    }
    #[cold]
    #[inline(never)]
    fn first(&self, make: impl FnOnce() -> T) -> &'static T {
        let new = Box::into_raw(Box::new(make()));
        let set = self.0.compare_exchange(ptr::null_mut(), new, Ordering::AcqRel, Ordering::Acquire);
        unsafe { &*set.map_or_else(|other| other, |_| new) }
    }
}
impl<T> Default for Made<T> {
    fn default() -> Made<T> {
        Made::new()
    }
}
impl<T> Clone for Made<T> {
    fn clone(&self) -> Made<T> {
        Made::new()
    }
}

fn until(blocks: &[(Block, i32)], block: Block) -> i32 {
    blocks.iter().find(|(of, _)| *of == block).map_or(0, |&(_, until)| until)
}
