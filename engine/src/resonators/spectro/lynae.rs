use crate::buffs::B1509;
use crate::cooldowns::K1509;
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

const LYNAE_ACTION: Action = Action { renames: &[(Forte1, Forte2), (Forte2, Forte1), (Forte3, Kind::None)], ..ACTION };
const OVERFLOW: &[Bullet] = &[Bullet { at: At::Effect(Forte2), ..BULLET }];

static KALEIDOSCOPIC_PARADE: Effect = Effect {
    name: "Lynae: Kaleidoscopic Parade",
    rows: rows(&[buff(15090000111)]),
    lost_at_cast: Trigger::Any(&[
        Trigger::Action(&[&LYNAE_STYLE_PALETTES_HOLD]),
        Trigger::All(&[Trigger::Action(&[&LETS_HIT_THE_ROAD]), Trigger::Not(&Trigger::Held(&S6))]),
    ]),
    ..BUFF
};
static VIVID_TOMORROW_READY: Effect = Effect {
    name: "Lynae: To a Vivid Tomorrow! Ready",
    rows: rows(&[skill(1509005)]),
    lost_at_cast: Trigger::Action(&[&VIVID_TOMORROW]),
    ..BUFF
};

static BA1: Action = Action {
    label: "Chroma Drift 1",
    plays: &[play(M1509, "1509001 AM_Attack01")],
    cast_position: Grounded,
    lacks: &[&KALEIDOSCOPIC_PARADE],
    bullets: OVERFLOW,
    also: &[Input::SwapIn],
    ..LYNAE_ACTION
};
static BA2: Action = Action {
    label: "Chroma Drift 2",
    plays: &[play(M1509, "1509002 AM_Attack02")],
    input_priority: 1,
    after: &[&BA1, &LYNAE_STYLE_PALETTES],
    ..LYNAE_ACTION
};
static BA3: Action = Action {
    label: "Chroma Drift 3",
    plays: &[play(M1509, "1509003 AM_Attack03")],
    input_priority: 1,
    after: &[&BA2],
    bullets: OVERFLOW,
    ..LYNAE_ACTION
};
static DC: Action = Action {
    label: "Chroma Drift",
    plays: &[play(M1509, "1509006 AM_Attack03_SF")],
    lacks: &[&KALEIDOSCOPIC_PARADE],
    bullets: OVERFLOW,
    ..LYNAE_ACTION
};
static MA: Action = Action {
    label: "Chroma Drift Plunge",
    plays: &[play(M1509, "1509007 AM_AirAttack_Start"), play(M1509, "1509007 AM_AirAttack_End midair")],
    cast_position: Midair,
    end_position: Grounded,
    lacks: &[&KALEIDOSCOPIC_PARADE],
    bullets: OVERFLOW,
    also: &[Input::SwapIn],
    ..LYNAE_ACTION
};

const SPARK_HIT: Hit = play(M1509, "damage 15090230012").hits[0];
const SPARK_LV3: Bullet = Bullet { mv: Some(SPARK_HIT.mv), gives: SPARK_HIT.gives, ..BULLET };
static SPARK_COLLISION: Action = Action {
    label: "Spark Collision Lv. 3",
    input: Input::BasicHold,
    cast: Cast::Heavy,
    plays: &[play(M1509, "1509023 AM_Skill02_End")],
    cast_position: Grounded,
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

const IN_PARADE: Action = Action { holds: &[&KALEIDOSCOPIC_PARADE], input_priority: 3, ..LYNAE_ACTION };
static KBA1: Action = Action {
    label: "Kaleidoscopic Parade 1",
    plays: &[play(M1509, "1509031 AM_Attack06")],
    input_priority: 2,
    cast_position: Grounded,
    also: &[Input::SwapIn],
    ..IN_PARADE
};
static KDC: Action = Action {
    label: "Kaleidoscopic Parade",
    plays: &[play(M1509, "1509036 AM_Attack6_sf")],
    input_priority: 11,
    cast_position: Grounded,
    ..IN_PARADE
};
static KBA2: Action = Action {
    label: "Kaleidoscopic Parade 2",
    plays: &[play(M1509, "1509032 AM_Attack07")],
    after: &[&KBA1, &KDC, &ADDITIVE_COLOR, &VIVID_TOMORROW, &POLYCHROME_LEAP1, &IRIDESCENT_SPLASH, &VISUAL_IMPACT],
    cast_position: Grounded,
    ..IN_PARADE
};
static KBA3: Action = Action {
    label: "Kaleidoscopic Parade 3",
    plays: &[play(M1509, "1509033 AM_Attack08")],
    after: &[&KBA2],
    ..IN_PARADE
};
static KBA4: Action = Action {
    label: "Kaleidoscopic Parade 4",
    plays: &[play(M1509, "1509034 AM_Attack09")],
    after: &[&KBA3],
    ..IN_PARADE
};
static KBA5: Action = Action {
    label: "Kaleidoscopic Parade 5",
    plays: &[play(M1509, "1509035 AM_Attack10")],
    after: &[&KBA4],
    ..IN_PARADE
};
static KHA: Action = Action {
    label: "Kaleidoscopic Parade (Ground)",
    plays: &[play(M1509, "1509040 AM_AttackL02_F"), play(M1509, "1509040 AM_AttackL02_End")],
    input_priority: 1,
    cast_position: Grounded,
    ..IN_PARADE
};

static KMA: Action = Action {
    label: "Kaleidoscopic Parade Plunge",
    plays: &[play(M1509, "1509054 AM_AirAttack_Start1"), play(M1509, "1509054 AM_AirAttack_End1 midair")],
    input_priority: 0,
    cast_position: Midair,
    end_position: Grounded,
    also: &[Input::SwapIn],
    ..IN_PARADE
};

const LEAP: Action = Action {
    node: Node::Forte,
    input_priority: 1,
    cast_position: Midair,
    needs: &[Need::Least(Forte2, 4000.0)],
    ..IN_PARADE
};
static POLYCHROME_LEAP1: Action = Action {
    label: "Polychrome Leap 1",
    plays: &[play(M1509, "1509025 AM_Skill08")],
    input_priority: 0,
    cast_position: Position::Any,
    end_position: Midair,
    ..LEAP
};
static POLYCHROME_LEAP2: Action = Action {
    label: "Polychrome Leap 2",
    plays: &[play(M1509, "1509026 AM_Skill09")],
    after: &[&POLYCHROME_LEAP1],
    ..LEAP
};
static POLYCHROME_LEAP3: Action = Action {
    label: "Polychrome Leap 3",
    plays: &[play(M1509, "1509027 AM_Skill10")],
    after: &[&POLYCHROME_LEAP2],
    ..LEAP
};
// Both need 3 True Color, which isn't modelled: following Leap 3 stands in for it.
const TRUE_COLOR: Action =
    Action { needs: &[], after: &[&POLYCHROME_LEAP3], end_position: Grounded, also: &[Input::Skill], ..LEAP };
static IRIDESCENT_SPLASH: Action =
    Action { label: "Iridescent Splash", plays: &[play(M1509, "1509055 AM_AirAttack_EndE midair")], ..TRUE_COLOR };
static VISUAL_IMPACT: Action = Action {
    label: "Visual Impact",
    plays: &[play(M1509, "1509037 AM_Skill06_End midair")],
    input_priority: 2,
    effect: Effect { at_cast: &[Change { gives: &[team(&SPECTRAL_ANALYSIS_TBB)], ..CHANGE }], ..BUFF },
    ..TRUE_COLOR
};
const LEAPS: &[&Action] = &[&POLYCHROME_LEAP1, &POLYCHROME_LEAP2, &POLYCHROME_LEAP3];
const TRUE_COLORS: Trigger = Trigger::Action(&[&IRIDESCENT_SPLASH, &VISUAL_IMPACT]);

static SKILL_COOLDOWN: Cooldown = K1509.cooldown(1509008);
const PALETTES_DEF: Action = Action {
    label: "Lynae-Style Palettes",
    plays: &[play(M1509, "1509008 AM_Skill01")],
    cast_position: Grounded,
    shared_cooldown: Some(&SKILL_COOLDOWN),
    bullets: OVERFLOW,
    ..LYNAE_ACTION
};
static LYNAE_STYLE_PALETTES: Action = PALETTES_DEF;
static LYNAE_STYLE_PALETTES_HOLD: Action = Action {
    label: "Lynae-Style Palettes (Hold)",
    input: Input::SkillHold,
    holds: &[&KALEIDOSCOPIC_PARADE],
    ..PALETTES_DEF
};
static ADDITIVE_COLOR: Action = Action {
    label: "Additive Color",
    plays: &[play(M1509, "1509008 AM_Skill02_EndE")],
    input_priority: 1,
    cast_position: Grounded,
    shared_cooldown: Some(&SKILL_COOLDOWN),
    ..IN_PARADE
};

static PRISMATIC_OVERBLAST_CAST: Action = Action {
    label: "Prismatic Overblast",
    plays: &[play(M1509, "1509005 AM_Burst01")],
    effect: Effect {
        at_cast: &[Change { gives: &[team(&PRISMATIC_OVERBLAST), own(&VIVID_TOMORROW_READY)], ..CHANGE }],
        ..BUFF
    },
    cast_position: Grounded,
    ..LYNAE_ACTION
};
static VIVID_TOMORROW: Action = Action {
    label: "To a Vivid Tomorrow!",
    plays: &[play(M1509, "1509063 AM_SkillQte02")],
    input_priority: 3,
    after: &[&PRISMATIC_OVERBLAST_CAST],
    holds: &[&VIVID_TOMORROW_READY],
    ..LYNAE_ACTION
};
static TIME_TO_SHOW_SOME_COLORS: Action =
    Action { label: "Time to Show Some Colors!", plays: &[play(M1509, "1509044 AM_SkillQte01")], ..LYNAE_ACTION };
static LETS_HIT_THE_ROAD: Action = Action {
    label: "Let's Hit the Road!",
    input: Input::SwapOut,
    cast: Cast::Outro,
    plays: &[play(M1509, "1509038 AM_SkillQte02")],
    effect: Effect { at_cast: &[Change { gives: &[qte(&LYNAE_OUTRO)], ..CHANGE }], ..BUFF },
    ..LYNAE_ACTION
};
static SPECTRAL_ANALYSIS: Action = Action {
    label: "Spectral Analysis",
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
        Change { when: Trigger::Action(&[&KHA]), gives: &[own(&COLOR_OF_SOUL)], ..CHANGE },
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
    max_forte: Some([120.0, 12000.0, 0.0]),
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
        let play = |v: usize| {
        let mut leaps_on = rotation![
            Group(LEAPS),
            VISUAL_IMPACT,
            PRISMATIC_OVERBLAST_CAST,
            VOIDWING_MOTH.insta(),
            HYVATIA,
            HERON.insta(),
            STONEWALL_BRACER_1.insta(),
            LETS_HIT_THE_ROAD,
        ];
        if v == 1 { let e = leaps_on.remove(4); leaps_on.insert(2, e); }
        if v == 2 { let e = leaps_on.remove(4); leaps_on.insert(1, e); }
        let first = rotation![LYNAE_STYLE_PALETTES, SPARK_COLLISION];
        if sequence < 6 {
            return [rotation![TIME_TO_SHOW_SOME_COLORS], first, leaps_on].concat();
        }
        let opener = rotation![TIME_TO_SHOW_SOME_COLORS.first_intro()];
        let parade = rotation![TIME_TO_SHOW_SOME_COLORS, KBA1, KBA2, KHA, ADDITIVE_COLOR];
        [opener, first, leaps_on.clone(), parade, leaps_on].concat()
        };
        vec![play(0), play(1), play(2)]
    },
    ..LOADOUT
};
pub static LYNAE_RUPTURE: Loadout = Loadout { id: 15091, mode: Some(&MODE_RUPTURE), ..LYNAE };
pub static LYNAE_STRAIN: Loadout = Loadout { id: 15092, mode: Some(&MODE_STRAIN), ..LYNAE };
