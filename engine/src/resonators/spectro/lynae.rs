use crate::buffs::B1509;
use crate::echoes::jinzhou::{HERON, HERON_MAINSLOT, MOONLIT_CLOUDS, STONEWALL_BRACER_1, STONEWALL_BRACER_MAINSLOT};
use crate::echoes::lahairoi::{HYVATIA, HYVATIA_MAINSLOT, NEONLIGHT_LEAP, REEL, VOIDWING_MOTH, VOIDWING_MOTH_MAINSLOT};
use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::resonators::aero::qingxiao::QINGXIAO_RESONATOR;
use crate::resonators::fusion::aemeath::AEMEATH_RESONATOR;
use crate::resonators::fusion::jingran::JINGRAN_RESONATOR;
use crate::resonators::spectro::luuk::LUUK_RESONATOR;
use crate::solve::loadout::{EchoSet, LOADOUT, Loadout, five};
use crate::weapons::pistol::SPECTRUM_BLASTER;
use crate::weapons::standard::{PHASIC_HOMOGENIZER, STATIC_MIST};

const LYNAE_ACTION: Action = Action { renames: &[(Forte1, Forte2), (Forte2, Forte1)], ..ACTION };

static KALEIDOSCOPIC_PARADE: Effect = Effect {
    name: "Lynae: Kaleidoscopic Parade",
    rows: rows(&[buff(15090000111)]),
    lost_at_cast: Trigger::Any(&[
        Trigger::Action(&[&LYNAE_STYLE_PALETTES_HOLD]),
        Trigger::All(&[Trigger::Action(&[&LETS_HIT_THE_ROAD]), Trigger::Not(&Trigger::Held(&S6))]),
    ]),
    ..BUFF
};

presses!(
    1509,
    tag(958328631): never,
    tag(-263237713): never,
    tag(-922579053): never,
    unread("长按攻击中"): never,
    unread("连续重击"): never,
    unread("长按跳跃时长<=0.3"): never,
    ..LYNAE_ACTION
);
const SPARK_HIT: Hit = play(M1509, "damage 15090230012").hits[0];
const SPARK_LV3: Bullet = Bullet { mv: Some(SPARK_HIT.mv), gives: SPARK_HIT.gives, ..BULLET };
static SPARK_COLLISION_LV3: Action = Action {
    name: named("Spark Collision Lv.").stage(3),
    input: Input::BasicHold,
    cast: Cast::Heavy,
    plays: &[play(M1509, "1509023 AM_Skill02_End")],
    cast_position: Grounded,
    input_priority: 5,
    lacks: &[&KALEIDOSCOPIC_PARADE],
    needs: &[Need::Least(Forte1, 120.0)],
    casts: &[(Forte1, -120.0), (Forte2, 12000.0)],
    cast_priority: 4,
    anim_priority: &[(0, 4), (84, 5), (156, 1)],
    blocks: Blocks { swap: Some(84), ..BLOCKS },
    bullets: &[Bullet { at: At::Hit(1), ..SPARK_LV3 }, Bullet { at: At::Hit(2), ..SPARK_LV3 }],
    effect: Effect { at_cast: &[Change { gives: &[own(&KALEIDOSCOPIC_PARADE)], ..CHANGE }], ..BUFF },
    ..LYNAE_ACTION
};

const LEAPS: &[&Action] = &[&POLYCHROME_LEAP1, &POLYCHROME_LEAP2, &POLYCHROME_LEAP3];
const TRUE_COLORS: Trigger = Trigger::Action(&[&IRIDESCENT_SPLASH, &VISUAL_IMPACT]);

static CHROMA_DRIFT_PLUNGE: Action =
    Action { name: named("Chroma Drift Plunge"), ..presses::KALEIDOSCOPIC_PARADE_PLUNGE };
static BA1_HOLD_OTHERWISE: Action = Action {
    after: &[&BA3, &TO_A_VIVID_TOMORROW],
    input_priority: 3,
    cast_position: Grounded,
    lacks: &[&KALEIDOSCOPIC_PARADE],
    hold: 15,
    ..on_input(&BA1, Input::BasicHold)
};
static KALEIDOSCOPIC_PARADE1: Action = presses::KALEIDOSCOPIC_PARADE1;
static POLYCHROME_LEAP2: Action =
    Action { cast_position: Midair, after: &[&POLYCHROME_LEAP1], ..presses::POLYCHROME_LEAP2 };
static POLYCHROME_LEAP3: Action =
    Action { cast_position: Midair, after: &[&POLYCHROME_LEAP2], ..presses::POLYCHROME_LEAP3 };
static LYNAE_STYLE_PALETTES: Action =
    Action { plays: &[play(M1509, "1509008 AM_Skill01")], ..presses::LYNAE_STYLE_PALETTES };
static LYNAE_STYLE_PALETTES_HOLD: Action = Action {
    name: noted("Hold"),
    plays: &[play(M1509, "1509024 AM_Skill01_Skating")],
    cast_position: Grounded,
    holds: &[&KALEIDOSCOPIC_PARADE],
    hold: 18,
    shared_cooldown: Some(&COOLDOWN_1001),
    ..LYNAE_ACTION
};
static ADDITIVE_COLOR: Action = Action {
    bullets: &[],
    plays: &[play(M1509, "1509008 AM_Skill02_EndE")],
    input_priority: 1,
    holds: &[&KALEIDOSCOPIC_PARADE],
    lacks: &[],
    ..presses::LYNAE_STYLE_PALETTES
};
const TRUE_COLOR: &[Need] = &[Need::Least(Forte3, 3.0)];
static VISUAL_IMPACT: Action = Action {
    needs: TRUE_COLOR,
    also: &[Input::Skill],
    input_priority: 2,
    effect: Effect { at_cast: &[Change { gives: &[team(&SPECTRAL_ANALYSIS_TBB)], ..CHANGE }], ..BUFF },
    ..presses::VISUAL_IMPACT
};
static IRIDESCENT_SPLASH: Action = Action {
    node: Node::Forte,
    plays: &[play(M1509, "1509055 AM_AirAttack_EndE midair")],
    input_priority: 1,
    cast_position: Midair,
    end_position: Grounded,
    holds: &[&KALEIDOSCOPIC_PARADE],
    needs: TRUE_COLOR,
    also: &[Input::Skill],
    ..LYNAE_ACTION
};
static PRISMATIC_OVERBLAST_CAST: Action = Action {
    effect: Effect { at_cast: &[Change { gives: &[team(&PRISMATIC_OVERBLAST)], ..CHANGE }], ..BUFF },
    ..presses::PRISMATIC_OVERBLAST
};
static LETS_HIT_THE_ROAD: Action = Action {
    name: named("Let's Hit the Road!"),
    input: Input::SwapOut,
    cast: Cast::Outro,
    plays: &[play(M1509, "1509038 AM_SkillQte02")],
    effect: Effect { at_cast: &[Change { gives: &[qte(&LYNAE_OUTRO)], ..CHANGE }], ..BUFF },
    ..LYNAE_ACTION
};
static SPECTRAL_ANALYSIS: Action = Action {
    name: named("Spectral Analysis"),
    input: Input::None,
    cast: Cast::RuptureResponse,
    node: Node::Forte,
    scaling: Scaling::Tune,
    end_skill: Some(0),
    plays: &[play(M1509, "bullet 1509056001").apart()],
    ..LYNAE_ACTION
};

const LAYS_FLUX: &[&Action] = &[
    &POLYCHROME_LEAP1,
    &POLYCHROME_LEAP2,
    &POLYCHROME_LEAP3,
    &IRIDESCENT_SPLASH,
    &VISUAL_IMPACT,
    &TIME_TO_SHOW_SOME_COLORS,
];
static MODE_RUPTURE: Effect = Effect {
    name: "Resonance Mode - Tune Rupture",
    rows: rows(&[buff(1001009001), buff(1509002301)]),
    at_start: &[Change { gives: &[enemy(&TUNE_SHIFTABLE)], ..CHANGE }],
    on_hit: Some(|f| {
        if f.runs_any(LAYS_FLUX) {
            lay_shifting(f, &RUPTURE_SHIFTING);
        }
    }),
    every_hit: Some(|f| {
        if broke_into(f, &RUPTURE_INTERFERED) {
            f.queue(&SPECTRAL_ANALYSIS);
        }
    }),
    ..PIECE
};
static LYNAE_STRAIN_PAYOUT: Effect = Effect { rows: rows(&[buff(1509002501)]), ..STRAIN_PAYOUT };
static MODE_STRAIN: Effect = Effect {
    name: "Resonance Mode - Tune Strain",
    rows: rows(&[buff(1001009002)]),
    on_start: Some(|f| f.raise_max(&STRAIN_INTERFERED, 1)),
    at_start: &[Change { gives: &[own(&LYNAE_STRAIN_PAYOUT), enemy(&TUNE_SHIFTABLE)], ..CHANGE }],
    on_hit: Some(|f| {
        if f.runs_any(LAYS_FLUX) {
            lay_shifting(f, &STRAIN_SHIFTING);
        }
    }),
    ..PIECE
};

static PRISMATIC_OVERBLAST: Effect = Effect { name: "Lynae: Prismatic Overblast", ..B1509.buff(1509002103) };
static LYNAE_OUTRO: Effect = Effect {
    name: "Lynae: Let's Hit the Road!",
    rows: rows(&[buff(2002203811), buff(2002203812), buff(2002203813)]),
    stats: &[B1509.line(2002203811), B1509.line(2002203812)],
    apply: Some(|f, row| {
        if f.stacks_on(f.member_of(&LYNAE_RESONATOR), &S2) > 0 {
            let (stat, amount, to) = const { B1509.line(2002203813) };
            row.credit(&S2, |row| row.add(stat, amount, to));
        }
    }),
    ..B1509.buff(2002203811)
};
static SPECTRAL_ANALYSIS_TBB: Effect = Effect { name: "Lynae: Visual Impact", ..B1509.buff(1509002003) };

static INHERENT_1: Effect = Effect { name: "Inherent: Colors Never Fade!", ..PIECE };
static ADAPTIVE_OPTICS: Effect = Effect { name: "Inherent: Adaptive Optics", ..B1509.buff(1509002401) };
static INHERENT_2: Effect = Effect {
    name: "Inherent: \"Adaptive Optics: Everyday Applications\"",
    rows: rows(&[buff(1509002402)]),
    at_cast: &[Change {
        when: Trigger::Action(&[&TIME_TO_SHOW_SOME_COLORS]),
        gives: &[own(&ADAPTIVE_OPTICS)],
        ..CHANGE
    }],
    ..PIECE
};

static S1: Effect = Effect {
    name: "Lynae S1: Days to be Painted Like a Canvas",
    when: Trigger::Action(LEAPS),
    ..B1509.buff(sequence(1)).worn()
};
static S2: Effect = Effect { name: "Lynae S2: Into Lights' Vanishing Point", ..B1509.buff(1509001201).worn() };
static S3: Effect =
    Effect { name: "Lynae S3: For One Brilliant Moment", when: TRUE_COLORS, ..B1509.buff(sequence(3)).worn() };
static S4: Effect = Effect { name: "Lynae S4: Shadows of a Wind Racer", ..B1509.buff(1509001401).worn() };
static S5: Effect = Effect {
    name: "Lynae S5: Visions of a Future Unbound",
    when: Trigger::Action(&[&PRISMATIC_OVERBLAST_CAST]),
    ..B1509.buff(sequence(5)).worn()
};
static COLOR_OF_SOUL: Effect = Effect {
    name: "Lynae S6: Color of Soul",
    rows: rows(&[buff(1509001604)]),
    max_stacks: 3,
    stats: &[B1509.line(1509001604)],
    per_stack: true,
    when: TRUE_COLORS,
    lost_at_end: TRUE_COLORS,
    ..BUFF
};
static S6: Effect = Effect {
    name: "Lynae S6: Painted in My True Color",
    rows: rows(&[buff(1509001606), buff(1509001610)]),
    at_cast: &[
        Change {
            when: Trigger::Action(&[&KALEIDOSCOPIC_PARADE_HA, &KALEIDOSCOPIC_PARADE_HA_MID_AIR]),
            gives: &[own(&COLOR_OF_SOUL)],
            ..CHANGE
        },
        Change {
            when: Trigger::All(&[Trigger::Action(&[&TIME_TO_SHOW_SOME_COLORS]), Trigger::Held(&KALEIDOSCOPIC_PARADE)]),
            gains: &[(Forte2, 12000.0)],
            ..CHANGE
        },
    ],
    ..PIECE
};

pub static LYNAE_RESONATOR: Resonator = Resonator {
    effect: Effect {
        name: "Lynae",
        on_cast: Some(|f| {
            if f.press.cast == Cast::AirDodge
                && let Some(leap) = LEAPS.iter().find(|leap| f.after(leap))
            {
                f.chain_as(leap.press());
            }
        }),
        ..PIECE
    },
    max_forte: Some([120.0, 12000.0, 3.0]),
    ..resonator!(1509, "Lynae")
};

static SETS: [EchoSet; 4] = [
    five(&VOIDWING_MOTH_MAINSLOT, &REEL).requires(&[&AEMEATH_RESONATOR, &LUUK_RESONATOR, &QINGXIAO_RESONATOR]),
    five(&HYVATIA_MAINSLOT, &NEONLIGHT_LEAP),
    five(&HERON_MAINSLOT, &MOONLIT_CLOUDS),
    five(&STONEWALL_BRACER_MAINSLOT, &MOONLIT_CLOUDS).requires(&[&JINGRAN_RESONATOR]),
];
const LYNAE: Loadout = Loadout {
    resonator: &LYNAE_RESONATOR,
    weapons: &[&SPECTRUM_BLASTER, &PHASIC_HOMOGENIZER, &STATIC_MIST],
    sets: &SETS,
    mainstats: || main_options(&[Main::CR4, Main::CD4, Main::ATK3, Main::Spectro3, Main::ATK1]),
    substats: || substats([Sub::CritDmg, Sub::CritRate, Sub::AtkPct, Sub::Basic, Sub::FlatAtk, Sub::Liberation]),
    high_substats: || {
        high_subs([Sub::CritRate, Sub::CritDmg, Sub::AtkPct, Sub::Basic, Sub::FlatAtk, Sub::Liberation, Sub::Skill])
    },
    rotations: |sequence| {
        let leaps_on = rotation![
            Group(LEAPS),
            VISUAL_IMPACT,
            HYVATIA,
            PRISMATIC_OVERBLAST_CAST,
            VOIDWING_MOTH.insta(),
            HERON.insta(),
            STONEWALL_BRACER_1.insta(),
            LETS_HIT_THE_ROAD,
        ];
        let first = rotation![LYNAE_STYLE_PALETTES, SPARK_COLLISION_LV3];
        if sequence < 6 {
            return vec![[rotation![TIME_TO_SHOW_SOME_COLORS], first, leaps_on].concat()];
        }
        let opener = rotation![TIME_TO_SHOW_SOME_COLORS.first_intro()];
        let parade = rotation![
            TIME_TO_SHOW_SOME_COLORS,
            KALEIDOSCOPIC_PARADE1,
            KALEIDOSCOPIC_PARADE2,
            KALEIDOSCOPIC_PARADE_HA,
            ADDITIVE_COLOR
        ];
        vec![[opener, first, leaps_on.clone(), parade, leaps_on].concat()]
    },
    ..LOADOUT
};
pub static LYNAE_RUPTURE: Loadout = Loadout { id: 15091, mode: Some(&MODE_RUPTURE), ..LYNAE };
pub static LYNAE_STRAIN: Loadout = Loadout { id: 15092, mode: Some(&MODE_STRAIN), ..LYNAE };
