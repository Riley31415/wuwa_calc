use crate::buffs::B1107;
use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::rinascita::{FROSTY_RESOLVE, SENTRY_CONSTRUCT, SENTRY_CONSTRUCT_MAINSLOT};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::matrix_stats;
use crate::solve::loadout::{LOADOUT, Loadout, five};
use crate::weapons::battlepass::THUNDERBOLT;
use crate::weapons::pistol::THE_LAST_DANCE;
use crate::weapons::standard::{PHASIC_HOMOGENIZER, STATIC_MIST};

presses!(
    1107,
    ..CARLOTTA_ACTION,
    above(1000): never,
    tag(-248361655): Need::Least(Forte1, 1.0),
    tag(-377514436): Need::Least(Forte3, 4.0),
    tag(-223706274): S2,
    tag(-156595798): S6,
    tag(-206928655): never,
    tag(-173373417): never,
    tag(-730755823): own,
    skill(1107022): skill(1107021),
);
pieces!(1107);

const CARLOTTA_ACTION: Action = Action { renames: &[(Forte1, Forte2)], ..ACTION };

static CHROMATIC_SPLENDOR_READY: Effect = Effect {
    name: "Carlotta: Chromatic Splendor Ready",
    rows: rows(&[skill(1107051), buff(11070510001)]),
    duration: B1107.lasts(11070510001),
    lost_at_cast: Trigger::Action(&[&CHROMATIC_SPLENDOR]),
    lost_on_swap: true,
    ..BUFF
};
static TWILIGHT_TANGO: Effect = Effect {
    name: "Carlotta: Twilight Tango",
    rows: rows(&[buff(11070910004), buff(11070910003)]),
    duration: B1107.lasts(11070910004),
    lost_with_it: &[&FINAL_BOW],
    at_cast: &[Change {
        when: Trigger::All(&[Trigger::Action(DEATH_KNELLS), Trigger::If(|f| f.forte(3) >= 4.0)]),
        gives: &[own(&TWILIGHT_TANGO)],
        ..CHANGE
    }],
    ..BUFF
};
static DECONSTRUCTION: Effect = Effect {
    name: "Carlotta: Deconstruction",
    rows: rows(&[buff(11071000000), buff(11071000001)]),
    duration: B1107.lasts(11071000000),
    stats: &[B1107.line(11071000000)],
    when: Trigger::Held(&CARLOTTA_RESONATOR.effect),
    ..BUFF
};
static DISPERSION: Effect = Effect {
    name: "Carlotta: Dispersion",
    rows: rows(&[buff(11070510003)]),
    duration: B1107.lasts(11070510003),
    ..BUFF
};
const DECONSTRUCT: Bullet =
    Bullet { at: At::Hit(1), at_hit: &[Change { gives: &[enemy(&DECONSTRUCTION)], ..CHANGE }], ..BULLET };
const DISPERSE: Bullet =
    Bullet { at: At::Hit(1), at_hit: &[Change { gives: &[enemy(&DISPERSION)], ..CHANGE }], ..BULLET };
const NO_HIT: Bullet = Bullet { element: NONE, kind: NONE, subtype: NONE, ..BULLET };
const SPEND_CRYSTAL: Bullet = Bullet { at: At::Hit(1), gives: &[(Forte1, -1.0)], ..BULLET };
const GAIN_CRYSTALS: Change =
    Change { when: Trigger::Not(&Trigger::Held(&TWILIGHT_TANGO)), gains: &[(Forte1, 3.0)], ..CHANGE };
const CRYSTALS_ON_CAST: Bullet = Bullet { at_hit: &[GAIN_CRYSTALS], ..NO_HIT };

static BA2: Action =
    Action { bullets: &[Bullet { at: At::Frame(20), at_hit: &[GAIN_CRYSTALS], ..NO_HIT }], ..presses::BA2 };
static CUSTOMARY_GREETINGS: Action =
    Action { effect: Effect { at_cast: &[GAIN_CRYSTALS], ..BUFF }, ..presses::CUSTOMARY_GREETINGS };
static DC: Action = Action { bullets: &[SPEND_CRYSTAL], ..presses::DC };

static NECESSARY_MEASURES1: Action = Action { bullets: &[SPEND_CRYSTAL], ..presses::NECESSARY_MEASURES1 };
static NECESSARY_MEASURES2: Action = Action { bullets: &[SPEND_CRYSTAL], ..presses::NECESSARY_MEASURES2 };
static NECESSARY_MEASURES3: Action = Action {
    bullets: &[
        Bullet { at: At::Frame(46), gives: &[(Forte1, -1.0)], ..NO_HIT },
        Bullet { at: At::Effect(Forte1), ..BULLET },
    ],
    ..presses::NECESSARY_MEASURES3
};

const SHORTEN_ART_OF_VIOLENCE: Effect =
    Effect { on_cast: Some(|f| f.reduce_cooldown(&ART_OF_VIOLENCE, Time::frames(60 * 6))), ..BUFF };
static HA: Action = Action { effect: Effect { at_cast: &[GAIN_CRYSTALS], ..BUFF }, ..presses::HA };
static CONTAINMENT_TACTICS: Action = Action {
    node: Node::None,
    plays: &[play(M1107, "1107061 AM_Attack09_SP")],
    effect: SHORTEN_ART_OF_VIOLENCE,
    ..presses::IMMINENT_OBLIVION
};
static OBLIVION_SPENT: Effect = Effect {
    name: "Carlotta: Imminent Oblivion Cooldown",
    rows: rows(&[buff(11070690001)]),
    duration: B1107.lasts(11070690001),
    ..BUFF
};
static IMMINENT_OBLIVION: Action = Action {
    input_priority: 2,
    lacks: &[&OBLIVION_SPENT],
    bullets: &[Bullet { at: At::Hit(6), ..DECONSTRUCT }],
    effect: Effect { at_cast: &[Change { gives: &[own(&OBLIVION_SPENT)], ..CHANGE }], ..SHORTEN_ART_OF_VIOLENCE },
    ..presses::IMMINENT_OBLIVION
};

static ART_OF_VIOLENCE: Action = Action {
    bullets: &[DISPERSE, Bullet { at: At::Hit(2), ..DISPERSE }],
    effect: Effect { at_cast: &[Change { gives: &[own(&CHROMATIC_SPLENDOR_READY)], ..CHANGE }, GAIN_CRYSTALS], ..BUFF },
    ..presses::ART_OF_VIOLENCE
};
static CHROMATIC_SPLENDOR: Action = Action {
    bullets: &[
        Bullet { at: At::Hit(3), ..DECONSTRUCT },
        Bullet {
            at: At::Frame(70),
            on_hit: Some(|f| {
                let crystals = f.forte(1).min(6.0);
                f.gain(&[(Forte1, -crystals), (Forte2, 10.0 * crystals)]);
            }),
            ..NO_HIT
        },
    ],
    ..presses::CHROMATIC_SPLENDOR
};

static ERA_OF_NEW_WAVE: Action = Action {
    empties: &[Forte3],
    bullets: &[DECONSTRUCT],
    effect: Effect { at_cast: &[Change { gives: &[own(&TWILIGHT_TANGO)], ..CHANGE }], ..BUFF },
    ..presses::ERA_OF_NEW_WAVE
};
const DEATH_KNELLS: &[&Action] = &[&DEATH_KNELL, &DEATH_KNELL_1107032, &DEATH_KNELL_1107033, &DEATH_KNELL_1107034];

const LEAVES_TANGO: &[Bullet] = &[
    Bullet { at: At::Hit(1), at_hit: &[Change { takes: &[own(&TWILIGHT_TANGO)], ..CHANGE }], ..BULLET },
    Bullet { at: At::Effect(Forte1), ..BULLET },
];
static FATAL_FINALE: Action = Action { casts: &[(Forte3, -4.0)], bullets: LEAVES_TANGO, ..presses::FATAL_FINALE };
static FATAL_FINALE_WITH_S2: Action =
    Action { casts: &[(Forte3, -4.0)], bullets: LEAVES_TANGO, ..presses::FATAL_FINALE_WITH_S2 };

static WINTERTIME_ARIA: Action = Action {
    bullets: &[
        DECONSTRUCT,
        Bullet { at: At::Hit(2), ..DECONSTRUCT },
        Bullet { at: At::Hit(3), ..DECONSTRUCT },
        Bullet { at: At::Frame(29), ..CRYSTALS_ON_CAST },
    ],
    ..presses::WINTERTIME_ARIA
};
static DODGED: Action = Action {
    input_priority: 0,
    chain_frame: Some(32),
    end_skill: Some(47),
    anim_priority: &[(0, 8), (32, 2)],
    blocks: Blocks { dodge: Some(23), ..BLOCKS },
    casts: &[(Stamina, -2000.0)],
    bullets: &[CRYSTALS_ON_CAST],
    ..PERFECT
};
static DODGED_FORWARD: Action = Action {
    name: named("Forward"),
    form_of: Some(&DODGED),
    input_priority: 0,
    chain_frame: Some(31),
    end_skill: Some(52),
    anim_priority: &[(0, 8), (31, 2)],
    blocks: Blocks { dodge: Some(22), ..BLOCKS },
    casts: &[(Stamina, -2000.0)],
    bullets: &[CRYSTALS_ON_CAST],
    ..PERFECT
};
static CLOSING_REMARK: Action = Action {
    name: named("Closing Remark"),
    input: Input::SwapOut,
    cast: Cast::Outro,
    plays: &[play(M1107, "bullet 110708501").apart()],
    end_skill: Some(0),
    bullets: &[Bullet {
        at: At::Frame(9),
        commit: Some(0),
        at_hit: &[Change { when: Trigger::Held(&S3), plays: &[&KALEIDOSCOPE_SPARKS], ..CHANGE }],
        ..NO_HIT
    }],
    ..CARLOTTA_ACTION
};
static KALEIDOSCOPE_SPARKS: Action = Action {
    name: named("Outro - Kaleidoscope Sparks"),
    end_skill: Some(0),
    plays: &[play(M1107, "bullet 110708502").apart()],
    ..CARLOTTA_ACTION
};

static INHERENT_2: Effect = pieces::INHERENT_2;
static FINAL_BOW: Effect = Effect {
    name: "Carlotta: Final Bow",
    rows: rows(&[buff(11070620020)]),
    stats: &[(MulMv, 80.0, ANY)],
    when: Trigger::Any(&[Trigger::Action(&[&ERA_OF_NEW_WAVE, &FATAL_FINALE]), Trigger::Action(DEATH_KNELLS)]),
    lost_at_cast: Trigger::All(&[Trigger::Held(&TWILIGHT_TANGO), Trigger::SwapOut]),
    ..BUFF
};

static S1: Effect = Effect {
    name: "Carlotta S1: Beauty Blazes Brightest Before It Fades",
    rows: rows(&[buff(11072000001), buff(11072000002)]),
    stats: &[B1107.line(11072000001)],
    when: Trigger::Enemy(&DECONSTRUCTION),
    at_hit: &[Change {
        when: Trigger::All(&[Trigger::Bullet(&CHROMATIC_SPLENDOR, 0), Trigger::Enemy(&DISPERSION)]),
        gains: &[(Forte2, 30.0)],
        ..CHANGE
    }],
    ..PIECE
};
static S2: Effect = Effect { name: "Carlotta S2: Fallen Petals Give Life to New Blooms", ..PIECE };

static MATRIX: Effect = Effect {
    name: "Carlotta: Matrix Buff",
    rows: rows(&[buff(9102000101)]),
    stats: matrix_stats!(B1107.line(9102000101).1),
    ..PIECE
};
static S6: Effect = pieces::S6;
pub static CARLOTTA_RESONATOR: Resonator = Resonator {
    effect: Effect {
        name: "Carlotta",
        on_cast: Some(|f| {
            if f.forte(2) >= 120.0 {
                f.apply(&FINAL_BOW, 1);
            }
        }),
        at_cast: &[Change { when: Trigger::Action(DEATH_KNELLS), gains: &[(Forte3, 1.0)], ..CHANGE }],
        at_hit: &[Change { when: Trigger::Action(DEATH_KNELLS), gives: &[enemy(&DECONSTRUCTION)], ..CHANGE }],
        ..PIECE
    },
    matrix: Some(&MATRIX),
    max_forte: Some([6.0, 120.0, 4.0]),
    by_table: true,
    ..resonator!(1107, "Carlotta")
};

pub static CARLOTTA: Loadout = Loadout {
    id: 11071,
    resonator: &CARLOTTA_RESONATOR,
    weapons: &[&THE_LAST_DANCE, &PHASIC_HOMOGENIZER, &STATIC_MIST, &THUNDERBOLT],
    sets: &[five(&SENTRY_CONSTRUCT_MAINSLOT, &FROSTY_RESOLVE)],
    mainstats: || main_options(&[Main::CR4, Main::CD4, Main::ATK3, Main::Glacio3, Main::ATK1]),
    substats: || substats([Sub::CritRate, Sub::CritDmg, Sub::Skill, Sub::AtkPct, Sub::FlatAtk, Sub::Basic]),
    high_substats: || {
        high_subs([Sub::CritRate, Sub::CritDmg, Sub::AtkPct, Sub::Skill, Sub::FlatAtk, Sub::Basic, Sub::Heavy])
    },
    rotations: |_| {
        let main = rotation![
            START,
            BA1.insta(),
            ART_OF_VIOLENCE,
            CHROMATIC_SPLENDOR.insta(),
            SWAP,
            WINTERTIME_ARIA,
            ART_OF_VIOLENCE,
            CHROMATIC_SPLENDOR,
            PLUNGE,
            IMMINENT_OBLIVION.wait_for(gone(&OBLIVION_SPENT)),
            ERA_OF_NEW_WAVE,
            DEATH_KNELL,
            DEATH_KNELL_1107032,
            DEATH_KNELL_1107033,
            DEATH_KNELL_1107034,
            FATAL_FINALE,
            ART_OF_VIOLENCE,
        ];
        let echo = rotation![CHROMATIC_SPLENDOR, SENTRY_CONSTRUCT.insta(), CLOSING_REMARK];
        let fast = rotation![CHROMATIC_SPLENDOR.insta(), CLOSING_REMARK];
        vec![[main.clone(), echo].concat(), [main, fast].concat()]
    },
    ..LOADOUT
};
