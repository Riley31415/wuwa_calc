use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::rinascita::{FROSTY_RESOLVE, SENTRY_CONSTRUCT, SENTRY_CONSTRUCT_MAINSLOT};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::matrix_stats;
use crate::solve::loadout::{LOADOUT, Loadout, five};
use crate::weapons::battlepass::THUNDERBOLT;
use crate::weapons::pistol::THE_LAST_DANCE;
use crate::weapons::standard::{PHASIC_HOMOGENIZER, STATIC_MIST};

const CARLOTTA_ACTION: Action =
    Action { element: GLACIO, scaling: Scaling::Atk, renames: &[(Kind::Forte1, Some(Kind::Forte2))], ..ACTION };
const GROUNDED: Option<Position> = Some(Position::Grounded);

static CHROMATIC_SPLENDOR_READY: Gear =
    Gear { name: "Carlotta: Chromatic Splendor Ready", duration: Duration::Frames(60 * 7), lost_on_swap: true, ..BUFF };
static CUSTOMARY_GREETINGS_READY: Gear = Gear {
    name: "Carlotta: Customary Greetings Ready",
    lost_on: Some(Trigger::Not(&Trigger::Action(&[&MA1]))),
    ..BUFF
};
static TWILIGHT_TANGO: Gear = Gear {
    name: "Carlotta: Twilight Tango",
    duration: Duration::Frames(60 * 10),
    lost_after: Some(Trigger::Action(&[&FATAL_FINALE, &FATAL_FINALE_S2])),
    ..BUFF
};
static MOLDABLE_CRYSTALS: Gear = Gear { name: "Carlotta: Moldable Crystals", ..BUFF };
static DECONSTRUCTION: Gear = Gear {
    name: "Carlotta: Deconstruction",
    duration: Duration::Frames(60 * 4),
    stats: &[(DefPen, 18.0, ANY)],
    when: Trigger::Held(&CARLOTTA_RESONATOR.gear),
    ..BUFF
};
static DISPERSION: Gear = Gear { name: "Carlotta: Dispersion", duration: Duration::Frames(90), ..BUFF };
const DECONSTRUCT: Bullet =
    Bullet { at: At::Hit(1), at_hit: &[Change { gives: &[enemy(&DECONSTRUCTION)], ..CHANGE }], ..BULLET };
const DISPERSE: Bullet =
    Bullet { at: At::Hit(1), at_hit: &[Change { gives: &[enemy(&DISPERSION)], ..CHANGE }], ..BULLET };
const NO_HIT: Bullet = Bullet { element: Some(ANY), kind: Some(ANY), subtype: Some(ANY), ..BULLET };
const SPEND_CRYSTAL: Bullet = Bullet { at: At::Hit(1), gives: &[(Kind::Forte1, -1.0)], ..BULLET };
const GAIN_CRYSTALS: &[(Kind, f64)] = &[(Kind::Forte1, 3.0)];

const SILENT_EXECUTION: Action = Action { cast: Cast::Basic, ..CARLOTTA_ACTION };
static BA1: Action = Action {
    label: "Silent Execution 1",
    plays: &[play(M1107, "1107001 AM_Attack01")],
    cast_position: GROUNDED,
    needs: &[Need::Most(Bar::Forte1, 0.0)],
    lacks: &[&TWILIGHT_TANGO],
    ..SILENT_EXECUTION
};
static BA2: Action = Action {
    label: "Silent Execution 2",
    plays: &[play(M1107, "1107002 AM_Attack02")],
    input_priority: Some(1),
    after: &[&BA1],
    lacks: &[&TWILIGHT_TANGO],
    bullets: &[Bullet { at: At::Hit(1), gives: GAIN_CRYSTALS, ..BULLET }],
    ..SILENT_EXECUTION
};
static SWAP_IN_BASIC: Action = Action {
    label: "Silent Execution (Swap-In)",
    plays: &[play(M1107, "1107000 AM_Attack03_Sp")],
    input: Some(Input::SwapIn),
    cast_position: GROUNDED,
    ..SILENT_EXECUTION
};
static MA1: Action = Action {
    label: "Silent Execution Plunge",
    plays: &[play(M1107, "1107021 AM_AirAttack_End midair")],
    cast_position: Some(Position::Midair),
    end_position: GROUNDED,
    bullets: &[Bullet {
        at: At::Hit(1),
        at_hit: &[Change { gives: &[own(&CUSTOMARY_GREETINGS_READY)], ..CHANGE }],
        ..BULLET
    }],
    ..SILENT_EXECUTION
};
static MA1_SWAP_IN: Action = Action { cast_position: Some(Position::Midair), ..on_input(&MA1, Input::SwapIn) };
static MA2: Action = Action {
    label: "Silent Execution: Customary Greetings",
    plays: &[play(M1107, "1107003 AM_Attack03")],
    input_priority: Some(1),
    after: &[&MA1],
    holds: &[&CUSTOMARY_GREETINGS_READY],
    casts: GAIN_CRYSTALS,
    gear: Gear { at_cast: &[Change { takes: &[own(&CUSTOMARY_GREETINGS_READY)], ..CHANGE }], ..BUFF },
    ..SILENT_EXECUTION
};
static DC: Action = Action {
    label: "Silent Execution",
    cast: Cast::DodgeCounter,
    plays: &[play(M1107, "1107004 AM_LimitAttack")],
    needs: &[Need::Least(Bar::Forte1, 1.0)],
    bullets: &[SPEND_CRYSTAL],
    ..CARLOTTA_ACTION
};

const NECESSARY_MEASURES: Action = Action {
    input_priority: Some(3),
    holds: &[&MOLDABLE_CRYSTALS],
    lacks: &[&TWILIGHT_TANGO],
    bullets: &[SPEND_CRYSTAL],
    ..SILENT_EXECUTION
};
static NM1: Action = Action {
    label: "Silent Execution: Necessary Measures 1",
    plays: &[play(M1107, "1107011 AM_Attack01_Pro")],
    input_priority: Some(2),
    cast_position: GROUNDED,
    needs: &[Need::Least(Bar::Forte1, 1.0)],
    ..NECESSARY_MEASURES
};
static NM2: Action = Action {
    label: "Silent Execution: Necessary Measures 2",
    plays: &[play(M1107, "1107012 AM_Attack02_Pro")],
    after: &[&NM1],
    ..NECESSARY_MEASURES
};
static NM3: Action = Action {
    label: "Silent Execution: Necessary Measures 3",
    plays: &[play(M1107, "1107013 AM_Attack03_Pro")],
    after: &[&NM2],
    bullets: &[
        Bullet { at: At::Frame(46), gives: &[(Kind::Forte1, -1.0)], ..NO_HIT },
        Bullet { at: At::Effect(Kind::Forte1), ..BULLET },
    ],
    ..NECESSARY_MEASURES
};

const HEAVY_ATTACK: Action = Action { cast: Cast::Heavy, ..CARLOTTA_ACTION };
const SHORTEN_ART_OF_VIOLENCE: Gear = Gear { on_cast: Some(|f| f.reduce_cooldown(&ART_OF_VIOLENCE, 60 * 6)), ..BUFF };
static HA: Action = Action {
    label: "Silent Execution",
    plays: &[play(M1107, "1107060 AM_Attack09_B")],
    casts: GAIN_CRYSTALS,
    ..HEAVY_ATTACK
};
static CONTAINMENT_TACTICS: Action = Action {
    label: "Silent Execution: Containment Tactics",
    plays: &[play(M1107, "1107061 AM_Attack09_SP")],
    input_priority: Some(1),
    needs: &[Need::Least(Bar::Forte2, 120.0)],
    gear: SHORTEN_ART_OF_VIOLENCE,
    ..HEAVY_ATTACK
};
static IMMINENT_OBLIVION: Action = Action {
    label: "Imminent Oblivion",
    kind: Some(SKILL),
    node: Node::Forte,
    plays: &[play(M1107, "1107061 AM_Attack10")],
    input_priority: Some(2),
    needs: &[Need::Least(Bar::Forte2, 120.0)],
    cooldown: Some(60 * 22),
    bullets: &[Bullet { at: At::Hit(6), ..DECONSTRUCT }],
    gear: SHORTEN_ART_OF_VIOLENCE,
    ..HEAVY_ATTACK
};

static ART_OF_VIOLENCE: Action = Action {
    label: "Art of Violence",
    cast: Cast::Skill,
    plays: &[play(M1107, "1107051 AM_Skill01")],
    casts: GAIN_CRYSTALS,
    bullets: &[DISPERSE, Bullet { at: At::Hit(2), ..DISPERSE }],
    gear: Gear { at_cast: &[Change { gives: &[own(&CHROMATIC_SPLENDOR_READY)], ..CHANGE }], ..BUFF },
    ..CARLOTTA_ACTION
};
static CHROMATIC_SPLENDOR: Action = Action {
    label: "Chromatic Splendor",
    cast: Cast::Skill,
    plays: &[play(M1107, "1107052 AM_Attack07")],
    input_priority: Some(1),
    holds: &[&CHROMATIC_SPLENDOR_READY],
    end_position: Some(Position::Midair),
    cooldown: Some(0),
    bullets: &[
        Bullet { at: At::Hit(3), ..DECONSTRUCT },
        Bullet {
            at: At::Frame(70),
            on_hit: Some(|f| {
                let crystals = f.forte(1).min(6.0);
                f.add_gain(&Gain { forte: [-crystals, 10.0 * crystals, 0.0], ..GAIN });
            }),
            ..NO_HIT
        },
    ],
    gear: Gear { at_cast: &[Change { takes: &[own(&CHROMATIC_SPLENDOR_READY)], ..CHANGE }], ..BUFF },
    ..CARLOTTA_ACTION
};

const SKILL_LIBERATION: Action = Action { cast: Cast::Liberation, kind: Some(SKILL), ..CARLOTTA_ACTION };
static ERA_OF_NEW_WAVE: Action = Action {
    label: "Era of New Wave",
    plays: &[play(M1107, "1107091 AM_Burst01")],
    empties: [false, false, true],
    bullets: &[DECONSTRUCT],
    gear: Gear { at_cast: &[Change { gives: &[own(&TWILIGHT_TANGO)], ..CHANGE }], ..BUFF },
    ..SKILL_LIBERATION
};
const DEATH_KNELL_DEF: Action = Action {
    label: "Death Knell",
    plays: &[play(M1107, "1107031 AM_AttackBurst_01_B 大招普攻记层")],
    input_priority: Some(1),
    holds: &[&TWILIGHT_TANGO],
    lacks: &[&S6],
    casts: &[(Kind::Forte3, 1.0)],
    bullets: &[DECONSTRUCT],
    ..SKILL_LIBERATION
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
    plays: &[play(M1107, "1107092 AM_Burst02")],
    input_priority: Some(2),
    needs: &[Need::Least(Bar::Forte3, 4.0)],
    holds: &[&TWILIGHT_TANGO],
    lacks: &[&S2],
    casts: &[(Kind::Forte3, -4.0)],
    empties: [false, true, false],
    ..SKILL_LIBERATION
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
    cast: Cast::Intro,
    plays: &[play(M1107, "1107081 AM_SkillQTE")],
    bullets: &[
        DECONSTRUCT,
        Bullet { at: At::Hit(2), ..DECONSTRUCT },
        Bullet { at: At::Hit(3), ..DECONSTRUCT },
        Bullet { gives: GAIN_CRYSTALS, ..NO_HIT },
    ],
    ..CARLOTTA_ACTION
};
static DODGED: Action = Action {
    input_priority: Some(0),
    chain_frame: Some(32),
    end_skill: Some(47),
    anim_priority: Some(&[(0, 8), (32, 2)]),
    blocks: Blocks { dodge: Some(23), ..BLOCKS },
    casts: &[(Kind::Stamina, -2000.0), (Kind::Forte1, 3.0)],
    ..PERFECT
};
static DODGED_FORWARD: Action = Action {
    label: "Forward",
    form_of: Some(&DODGED),
    input_priority: Some(0),
    chain_frame: Some(31),
    end_skill: Some(52),
    anim_priority: Some(&[(0, 8), (31, 2)]),
    blocks: Blocks { dodge: Some(22), ..BLOCKS },
    casts: &[(Kind::Stamina, -2000.0), (Kind::Forte1, 3.0)],
    ..PERFECT
};
static CLOSING_REMARK: Action = Action {
    label: "Closing Remark",
    cast: Cast::Outro,
    kind: Some(OUTRO),
    end_skill: Some(0),
    bullets: &[
        Bullet { mv: Some(79420.0), ..BULLET },
        Bullet {
            at: At::Frame(9),
            commit: Some(0),
            at_hit: &[Change { when: Trigger::Held(&S3), plays: &[&KALEIDOSCOPE_SPARKS], ..CHANGE }],
            ..NO_HIT
        },
    ],
    ..CARLOTTA_ACTION
};
static KALEIDOSCOPE_SPARKS: Action = Action {
    label: "Outro - Kaleidoscope Sparks",
    kind: Some(OUTRO),
    end_skill: Some(0),
    bullets: &[Bullet { mv: Some(103218.0), ..BULLET }],
    ..CARLOTTA_ACTION
};

static INHERENT_1: Gear = Gear { name: "Inherent: Flawless Purity", ..PIECE };
static INHERENT_2: Gear = Gear { name: "Inherent: Ars Gratia Artis", ..PIECE };
static FINAL_BOW: Gear = Gear {
    name: "Carlotta: Final Bow",
    stats: &[(MulMv, 80.0, ANY)],
    when: Trigger::Action(&[&ERA_OF_NEW_WAVE, &DEATH_KNELL, &DEATH_KNELL_S6, &FATAL_FINALE, &FATAL_FINALE_S2]),
    lost_on: Some(Trigger::All(&[Trigger::Held(&TWILIGHT_TANGO), Trigger::SwapOut])),
    ..BUFF
};

static S1: Gear = Gear {
    name: "Carlotta S1: Beauty Blazes Brightest Before It Fades",
    stats: &[(CritRate, 12.5, ANY)],
    when: Trigger::Enemy(&DECONSTRUCTION),
    at_hit: &[Change {
        when: Trigger::All(&[Trigger::Bullet(&CHROMATIC_SPLENDOR, 0), Trigger::Enemy(&DISPERSION)]),
        gains: Some(Gain { forte: [0.0, 30.0, 0.0], ..GAIN }),
        ..CHANGE
    }],
    ..PIECE
};
static S2: Gear = Gear { name: "Carlotta S2: Fallen Petals Give Life to New Blooms", ..PIECE };
static S3: Gear = Gear {
    name: "Carlotta S3: Adelante, Cortado, Spinning in Grace",
    stats: &[(MulMv, 93.0, ANY)],
    when: Trigger::Action(&[&ART_OF_VIOLENCE, &CHROMATIC_SPLENDOR]),
    ..PIECE
};
static FINEST_WINE: Gear = Gear {
    name: "Carlotta S4: Yesterday's Raindrops Make Finest Wine",
    duration: Duration::Frames(60 * 30),
    stats: &[(DmgBonus, 25.0, SKILL)],
    ..BUFF
};
static S4: Gear = Gear {
    name: "Carlotta S4: Yesterday's Raindrops Make Finest Wine",
    at_cast: &[Change {
        when: Trigger::Action(&[&HA, &CONTAINMENT_TACTICS, &IMMINENT_OBLIVION]),
        gives: &[team(&FINEST_WINE)],
        ..CHANGE
    }],
    ..PIECE
};
static S5: Gear = Gear {
    name: "Carlotta S5: Toast to Past, Today, and Every Day to Come",
    stats: &[(MulMv, 47.0, ANY)],
    when: Trigger::Action(&[&IMMINENT_OBLIVION]),
    ..PIECE
};
static S6: Gear = Gear { name: "Carlotta S6: As the Curtain Falls, I Remain What I Am", ..PIECE };

fn mold_crystals(f: &mut Fight) {
    if f.forte(1) > 0.0 {
        f.apply(&MOLDABLE_CRYSTALS, 1);
    } else {
        f.revoke(&MOLDABLE_CRYSTALS);
    }
}
static TALENTS: Gear =
    Gear { name: "Carlotta: Talents", stats: &[(CritRate, 8.0, ANY), (BonusAtk, 11.9999997, ANY)], ..PIECE };
static MATRIX: Gear = Gear { name: "Carlotta: Matrix Buff", stats: matrix_stats!(25.0), ..PIECE };
pub static CARLOTTA_RESONATOR: Resonator = Resonator {
    id: 1107,
    name: "Carlotta",
    element: GLACIO,
    weapon: WeaponType::Pistols,
    body: Body::FemaleMS,
    stats: &[(BaseHp, 12450.0, ANY), (BaseAtk, 462.5, ANY), (BaseDef, 1197.7756, ANY)],
    gear: Gear {
        name: "Carlotta",
        on_end: Some(|f| {
            if f.forte(2) >= 120.0 {
                f.apply(&FINAL_BOW, 1);
            }
            mold_crystals(f);
        }),
        on_dealt: Some(mold_crystals),
        ..PIECE
    },
    talent: &TALENTS,
    matrix: Some(&MATRIX),
    inherents: [&INHERENT_1, &INHERENT_2],
    max_energy: 12500.0,
    max_forte: [6.0, 120.0, 4.0],
    actions: &[
        &BA1,
        &SWAP_IN_BASIC,
        &BA2,
        &MA1,
        &MA1_SWAP_IN,
        &MA2,
        &DC,
        &NM1,
        &NM2,
        &NM3,
        &HA,
        &CONTAINMENT_TACTICS,
        &ART_OF_VIOLENCE,
        &CHROMATIC_SPLENDOR,
        &IMMINENT_OBLIVION,
        &ERA_OF_NEW_WAVE,
        &DEATH_KNELL,
        &FATAL_FINALE,
        &WINTERTIME_ARIA,
        &DODGED,
        &DODGED_FORWARD,
        &CLOSING_REMARK,
        &DEATH_KNELL_S6,
        &FATAL_FINALE_S2,
    ],
    ..RESONATOR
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
            ART_OF_VIOLENCE,
            DEATH_KNELL_RESOLVER,
            FATAL_FINALE_RESOLVER,
        ];
        let echo = rotation![CHROMATIC_SPLENDOR, SENTRY_CONSTRUCT.insta(), CLOSING_REMARK];
        let fast = rotation![CHROMATIC_SPLENDOR.insta(), CLOSING_REMARK];
        vec![[main.clone(), echo].concat(), [main, fast].concat()]
    },
    sequences: &[&S1, &S2, &S3, &S4, &S5, &S6],
    ..LOADOUT
};
