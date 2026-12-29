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

const CARLOTTA_ACTION: Action = Action { renames: &[(Forte1, Forte2)], ..ACTION };

static CHROMATIC_SPLENDOR_READY: Effect = Effect {
    name: "Carlotta: Chromatic Splendor Ready",
    rows: rows(&[buff(11070510001)]),
    duration: B1107.lasts(11070510001),
    lost_at_cast: Trigger::Action(&[&CHROMATIC_SPLENDOR]),
    lost_on_swap: true,
    ..BUFF
};
static CUSTOMARY_GREETINGS_READY: Effect = Effect {
    name: "Carlotta: Customary Greetings Ready",
    rows: rows(&[tag(-730755823)]),
    lost_at_cast: Trigger::Not(&Trigger::Action(&[&MA1])),
    ..BUFF
};
static TWILIGHT_TANGO: Effect = Effect {
    name: "Carlotta: Twilight Tango",
    rows: rows(&[buff(11070910004), buff(11070910003)]),
    duration: B1107.lasts(11070910004),
    lost_with_it: &[&FINAL_BOW],
    at_cast: &[Change {
        when: Trigger::All(&[Trigger::Action(&[&DEATH_KNELL, &DEATH_KNELL_S6]), Trigger::If(|f| f.forte(3) >= 4.0)]),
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

static BA1: Action = Action {
    label: "Silent Execution 1",
    plays: &[play(M1107, "1107001 AM_Attack01")],
    cast_position: Grounded,
    needs: &[Need::Most(Forte1, 0.0)],
    lacks: &[&TWILIGHT_TANGO],
    ..CARLOTTA_ACTION
};
static BA2: Action = Action {
    label: "Silent Execution 2",
    plays: &[play(M1107, "1107002 AM_Attack02")],
    input_priority: 1,
    after: &[&BA1, &SWAP_IN_BASIC],
    lacks: &[&TWILIGHT_TANGO],
    bullets: &[Bullet { at: At::Hit(1), at_hit: &[GAIN_CRYSTALS], ..BULLET }],
    ..CARLOTTA_ACTION
};
static SWAP_IN_BASIC: Action = Action {
    label: "Silent Execution (Swap-In)",
    plays: &[play(M1107, "1107000 AM_Attack03_Sp")],
    input: Input::SwapIn,
    cast_position: Grounded,
    ..CARLOTTA_ACTION
};
static MA1: Action = Action {
    label: "Silent Execution Plunge",
    plays: &[play(M1107, "1107021 AM_AirAttack_End midair")],
    cast_position: Midair,
    end_position: Grounded,
    bullets: &[Bullet {
        at: At::Hit(1),
        at_hit: &[Change { gives: &[own(&CUSTOMARY_GREETINGS_READY)], ..CHANGE }],
        ..BULLET
    }],
    ..CARLOTTA_ACTION
};
static MA1_SWAP_IN: Action = Action { cast_position: Midair, ..on_input(&MA1, Input::SwapIn) };
static MA2: Action = Action {
    label: "Silent Execution: Customary Greetings",
    plays: &[play(M1107, "1107003 AM_Attack03")],
    input_priority: 1,
    after: &[&MA1],
    holds: &[&CUSTOMARY_GREETINGS_READY],
    effect: Effect { at_cast: &[GAIN_CRYSTALS], ..BUFF },
    ..CARLOTTA_ACTION
};
static DC: Action = Action {
    label: "Silent Execution",
    plays: &[play(M1107, "1107004 AM_LimitAttack")],
    cast_position: Grounded,
    bullets: &[SPEND_CRYSTAL],
    ..CARLOTTA_ACTION
};

const NECESSARY_MEASURES: Action = Action {
    input_priority: 3,
    needs: &[Need::Least(Forte1, 1.0)],
    lacks: &[&TWILIGHT_TANGO],
    bullets: &[SPEND_CRYSTAL],
    ..CARLOTTA_ACTION
};
static NM1: Action = Action {
    label: "Silent Execution: Necessary Measures 1",
    plays: &[play(M1107, "1107011 AM_Attack01_Pro")],
    input_priority: 2,
    cast_position: Grounded,
    ..NECESSARY_MEASURES
};
static NM2: Action = Action {
    label: "Silent Execution: Necessary Measures 2",
    plays: &[play(M1107, "1107012 AM_Attack02_Pro")],
    after: &[&NM1, &DC],
    ..NECESSARY_MEASURES
};
static NM3: Action = Action {
    label: "Silent Execution: Necessary Measures 3",
    plays: &[play(M1107, "1107013 AM_Attack03_Pro")],
    after: &[&NM2],
    bullets: &[
        Bullet { at: At::Frame(46), gives: &[(Forte1, -1.0)], ..NO_HIT },
        Bullet { at: At::Effect(Forte1), ..BULLET },
    ],
    ..NECESSARY_MEASURES
};

const SHORTEN_ART_OF_VIOLENCE: Effect =
    Effect { on_cast: Some(|f| f.reduce_cooldown(&ART_OF_VIOLENCE, Time::frames(60 * 6))), ..BUFF };
static HA: Action = Action {
    label: "Silent Execution",
    plays: &[play(M1107, "1107060 AM_Attack09_B")],
    lacks: &[&TWILIGHT_TANGO],
    effect: Effect { at_cast: &[GAIN_CRYSTALS], ..BUFF },
    cast_position: Grounded,
    ..CARLOTTA_ACTION
};
static CONTAINMENT_TACTICS: Action = Action {
    label: "Silent Execution: Containment Tactics",
    plays: &[play(M1107, "1107061 AM_Attack09_SP")],
    lacks: &[&TWILIGHT_TANGO],
    input_priority: 1,
    needs: &[Need::Least(Forte2, 120.0)],
    effect: SHORTEN_ART_OF_VIOLENCE,
    cast_position: Grounded,
    ..CARLOTTA_ACTION
};
static IMMINENT_OBLIVION: Action = Action {
    label: "Imminent Oblivion",
    node: Node::Forte,
    plays: &[play(M1107, "1107061 AM_Attack10")],
    lacks: &[&TWILIGHT_TANGO],
    input_priority: 2,
    needs: &[Need::Least(Forte2, 120.0)],
    cooldown: Some(B1107.time(11070690001)),
    bullets: &[Bullet { at: At::Hit(6), ..DECONSTRUCT }],
    effect: SHORTEN_ART_OF_VIOLENCE,
    cast_position: Grounded,
    ..CARLOTTA_ACTION
};

static ART_OF_VIOLENCE: Action = Action {
    label: "Art of Violence",
    plays: &[play(M1107, "1107051 AM_Skill01")],
    bullets: &[DISPERSE, Bullet { at: At::Hit(2), ..DISPERSE }],
    effect: Effect { at_cast: &[Change { gives: &[own(&CHROMATIC_SPLENDOR_READY)], ..CHANGE }, GAIN_CRYSTALS], ..BUFF },
    cast_position: Grounded,
    ..CARLOTTA_ACTION
};
static CHROMATIC_SPLENDOR: Action = Action {
    label: "Chromatic Splendor",
    plays: &[play(M1107, "1107052 AM_Attack07")],
    input_priority: 1,
    holds: &[&CHROMATIC_SPLENDOR_READY],
    end_position: Midair,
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
    cast_position: Grounded,
    ..CARLOTTA_ACTION
};

static ERA_OF_NEW_WAVE: Action = Action {
    label: "Era of New Wave",
    plays: &[play(M1107, "1107091 AM_Burst01")],
    empties: &[Forte3],
    bullets: &[DECONSTRUCT],
    effect: Effect { at_cast: &[Change { gives: &[own(&TWILIGHT_TANGO)], ..CHANGE }], ..BUFF },
    ..CARLOTTA_ACTION
};
const DEATH_KNELL_DEF: Action = Action {
    label: "Death Knell",
    input: Input::Liberation,
    plays: &[play(M1107, "1107031 AM_AttackBurst_01_B 大招普攻记层")],
    also: &[Input::Basic, Input::BasicHold],
    cast_position: Grounded,
    input_priority: 1,
    holds: &[&TWILIGHT_TANGO],
    lacks: &[&S6],
    casts: &[(Forte3, 1.0)],
    bullets: &[DECONSTRUCT],
    ..CARLOTTA_ACTION
};
static DEATH_KNELL: Action = DEATH_KNELL_DEF;
static DEATH_KNELL_S6: Action = Action {
    label: "Death Knell (S6)",
    plays: &[play(M1107, "1107031 AM_AttackBurst_01_B 共鸣6")],
    holds: &[&TWILIGHT_TANGO, &S6],
    lacks: &[],
    ..DEATH_KNELL_DEF
};
static DEATH_KNELL_RESOLVER: Action = Action {
    label: "Death Knell Resolver",
    resolve: Some(|f, _| Some(if f.is_held(&S6) { &DEATH_KNELL_S6 } else { &DEATH_KNELL })),
    ..ACTION
};
const FATAL_FINALE_DEF: Action = Action {
    label: "Fatal Finale",
    input: Input::Liberation,
    plays: &[play(M1107, "1107092 AM_Burst02")],
    also: &[Input::Basic, Input::BasicHold],
    cast_position: Grounded,
    input_priority: 2,
    needs: &[Need::Least(Forte3, 4.0)],
    holds: &[&TWILIGHT_TANGO],
    lacks: &[&S2],
    casts: &[(Forte3, -4.0)],
    empties: &[Forte2],
    bullets: &[Bullet { at: At::Hit(1), at_hit: &[Change { takes: &[own(&TWILIGHT_TANGO)], ..CHANGE }], ..BULLET }],
    ..CARLOTTA_ACTION
};
static FATAL_FINALE: Action = FATAL_FINALE_DEF;
static FATAL_FINALE_S2: Action = Action {
    label: "Fatal Finale (S2)",
    plays: &[play(M1107, "1107092 AM_Burst02 共鸣2")],
    holds: &[&TWILIGHT_TANGO, &S2],
    lacks: &[],
    ..FATAL_FINALE_DEF
};
static FATAL_FINALE_RESOLVER: Action = Action {
    label: "Fatal Finale Resolver",
    resolve: Some(|f, _| Some(if f.is_held(&S2) { &FATAL_FINALE_S2 } else { &FATAL_FINALE })),
    ..ACTION
};

static WINTERTIME_ARIA: Action = Action {
    label: "Wintertime Aria",
    plays: &[play(M1107, "1107081 AM_SkillQTE")],
    bullets: &[
        DECONSTRUCT,
        Bullet { at: At::Hit(2), ..DECONSTRUCT },
        Bullet { at: At::Hit(3), ..DECONSTRUCT },
        CRYSTALS_ON_CAST,
    ],
    ..CARLOTTA_ACTION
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
    label: "Forward",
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
    label: "Closing Remark",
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
    label: "Outro - Kaleidoscope Sparks",
    end_skill: Some(0),
    plays: &[play(M1107, "bullet 110708502").apart()],
    ..CARLOTTA_ACTION
};

static INHERENT_1: Effect = Effect { name: "Inherent: Flawless Purity", ..PIECE };
static INHERENT_2: Effect = Effect { name: "Inherent: Ars Gratia Artis", ..PIECE };
static FINAL_BOW: Effect = Effect {
    name: "Carlotta: Final Bow",
    rows: rows(&[buff(11070620020)]),
    stats: &[(MulMv, 80.0, ANY)],
    when: Trigger::Action(&[&ERA_OF_NEW_WAVE, &DEATH_KNELL, &DEATH_KNELL_S6, &FATAL_FINALE, &FATAL_FINALE_S2]),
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
static S3: Effect = Effect {
    name: "Carlotta S3: Adelante, Cortado, Spinning in Grace",
    when: Trigger::Action(&[&ART_OF_VIOLENCE, &CHROMATIC_SPLENDOR]),
    ..B1107.buff(sequence(3)).worn()
};
static FINEST_WINE: Effect = Effect {
    name: "Carlotta S4: Yesterday's Raindrops Make Finest Wine",
    rows: rows(&[buff(11072000301)]),
    duration: B1107.lasts(11072000301),
    stats: &[B1107.line(11072000301)],
    ..BUFF
};
static S4: Effect = Effect {
    name: "Carlotta S4: Yesterday's Raindrops Make Finest Wine",
    rows: rows(&[buff(11072000300)]),
    at_cast: &[Change {
        when: Trigger::Action(&[&HA, &CONTAINMENT_TACTICS, &IMMINENT_OBLIVION]),
        gives: &[team(&FINEST_WINE)],
        ..CHANGE
    }],
    ..PIECE
};
static S5: Effect = Effect {
    name: "Carlotta S5: Toast to Past, Today, and Every Day to Come",
    when: Trigger::Action(&[&IMMINENT_OBLIVION]),
    ..B1107.buff(sequence(5)).worn()
};
static S6: Effect = Effect { name: "Carlotta S6: As the Curtain Falls, I Remain What I Am", ..PIECE };

static MATRIX: Effect =
    Effect { name: "Carlotta: Matrix Buff", rows: rows(&[buff(9102000101)]), stats: matrix_stats!(25.0), ..PIECE };
pub static CARLOTTA_RESONATOR: Resonator = Resonator {
    effect: Effect {
        name: "Carlotta",
        on_cast: Some(|f| {
            if f.forte(2) >= 120.0 {
                f.apply(&FINAL_BOW, 1);
            }
        }),
        ..PIECE
    },
    matrix: Some(&MATRIX),
    max_forte: Some([6.0, 120.0, 4.0]),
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
            MA1,
            IMMINENT_OBLIVION,
            ERA_OF_NEW_WAVE,
            DEATH_KNELL_RESOLVER,
            DEATH_KNELL_RESOLVER,
            DEATH_KNELL_RESOLVER,
            DEATH_KNELL_RESOLVER,
            FATAL_FINALE_RESOLVER,
            ART_OF_VIOLENCE,
        ];
        let echo = rotation![CHROMATIC_SPLENDOR, SENTRY_CONSTRUCT.insta(), CLOSING_REMARK];
        let fast = rotation![CHROMATIC_SPLENDOR.insta(), CLOSING_REMARK];
        vec![[main.clone(), echo].concat(), [main, fast].concat()]
    },
    ..LOADOUT
};
