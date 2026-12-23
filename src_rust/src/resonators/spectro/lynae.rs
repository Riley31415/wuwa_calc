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

const LYNAE_ACTION: Action = Action {
    element: SPECTRO,
    scaling: Scaling::Atk,
    renames: &[(Kind::Forte1, Some(Kind::Forte2)), (Kind::Forte2, Some(Kind::Forte1)), (Kind::Forte3, None)],
    ..ACTION
};
const GROUNDED: Option<Position> = Some(Position::Grounded);
const MIDAIR: Option<Position> = Some(Position::Midair);
const OVERFLOW: &[Bullet] = &[Bullet { at: At::Effect(Kind::Forte2), ..BULLET }];

static KALEIDOSCOPIC_PARADE: Gear = Gear { name: "Lynae: Kaleidoscopic Parade", ..BUFF };
static VIVID_TOMORROW_READY: Gear = Gear { name: "Lynae: To a Vivid Tomorrow! Ready", ..BUFF };

const BASIC_ATTACK: Action = Action { cast: Cast::Basic, ..LYNAE_ACTION };
const BA1_DEF: Action = Action {
    label: "Chroma Drift 1",
    plays: &[play(M1509, "1509001 AM_Attack01")],
    cast_position: GROUNDED,
    lacks: &[&KALEIDOSCOPIC_PARADE],
    bullets: OVERFLOW,
    ..BASIC_ATTACK
};
static BA1: Action = BA1_DEF;
static BA1_SWAP_IN: Action = Action { input: Some(Input::SwapIn), form_of: Some(&BA1), ..BA1_DEF };
static BA2: Action = Action {
    label: "Chroma Drift 2",
    plays: &[play(M1509, "1509002 AM_Attack02")],
    input_priority: Some(1),
    after: &[&BA1, &LYNAE_STYLE_PALETTES],
    ..BASIC_ATTACK
};
static BA3: Action = Action {
    label: "Chroma Drift 3",
    plays: &[play(M1509, "1509003 AM_Attack03")],
    input_priority: Some(1),
    after: &[&BA2],
    bullets: OVERFLOW,
    ..BASIC_ATTACK
};
static DC: Action = Action {
    label: "Chroma Drift",
    cast: Cast::DodgeCounter,
    plays: &[play(M1509, "1509006 AM_Attack03_SF")],
    bullets: OVERFLOW,
    ..LYNAE_ACTION
};
const MA_DEF: Action = Action {
    label: "Chroma Drift Plunge",
    plays: &[play(M1509, "1509007 AM_AirAttack_Start"), play(M1509, "1509007 AM_AirAttack_End midair")],
    cast_position: MIDAIR,
    end_position: GROUNDED,
    bullets: OVERFLOW,
    ..BASIC_ATTACK
};
static MA: Action = MA_DEF;
static MA_SWAP_IN: Action = Action { input: Some(Input::SwapIn), form_of: Some(&MA), ..MA_DEF };

const SPARK_LV3: Bullet = Bullet {
    mv: Some(27778.0),
    gives: &[(Kind::Energy, 411.0), (Kind::Concerto, 1480.0), (Kind::Offtune, 13150.0)],
    ..BULLET
};
static SPARK_COLLISION: Action = Action {
    label: "Spark Collision Lv. 3",
    cast: Cast::Heavy,
    kind: Some(BASIC),
    plays: &[play(M1509, "1509023 AM_Skill02_End")],
    lacks: &[&KALEIDOSCOPIC_PARADE],
    needs: &[Need::Least(Bar::Forte1, 120.0)],
    casts: &[(Kind::Forte1, -120.0), (Kind::Forte2, 12000.0)],
    cast_priority: Some(4),
    anim_priority: Some(&[(0, 4), (84, 5), (156, 1)]),
    blocks: Blocks { swap: Some(84), ..BLOCKS },
    bullets: &[Bullet { at: At::Hit(1), ..SPARK_LV3 }, Bullet { at: At::Hit(2), ..SPARK_LV3 }],
    gear: Gear { at_cast: &[Change { gives: &[own(&KALEIDOSCOPIC_PARADE)], ..CHANGE }], ..BUFF },
    ..LYNAE_ACTION
};

const IN_PARADE: Action = Action { holds: &[&KALEIDOSCOPIC_PARADE], input_priority: Some(3), ..BASIC_ATTACK };
const KBA1_DEF: Action = Action {
    label: "Kaleidoscopic Parade 1",
    plays: &[play(M1509, "1509031 AM_Attack06")],
    input_priority: Some(2),
    cast_position: GROUNDED,
    ..IN_PARADE
};
static KBA1: Action = KBA1_DEF;
static KBA1_SWAP_IN: Action = Action { input: Some(Input::SwapIn), form_of: Some(&KBA1), ..KBA1_DEF };
static KBA2: Action = Action {
    label: "Kaleidoscopic Parade 2",
    plays: &[play(M1509, "1509032 AM_Attack07")],
    after: &[&KBA1, &ADDITIVE_COLOR, &VIVID_TOMORROW, &POLYCHROME_LEAP1, &IRIDESCENT_SPLASH, &VISUAL_IMPACT],
    cast_position: GROUNDED,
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
    cast: Cast::Heavy,
    kind: Some(BASIC),
    plays: &[play(M1509, "1509040 AM_AttackL02_F"), play(M1509, "1509040 AM_AttackL02_End")],
    input_priority: Some(1),
    cast_position: GROUNDED,
    ..IN_PARADE
};

const LEAP: Action = Action {
    node: Node::Forte,
    input_priority: Some(1),
    cast_position: MIDAIR,
    needs: &[Need::Least(Bar::Forte2, 4000.0)],
    ..IN_PARADE
};
static POLYCHROME_LEAP1: Action = Action {
    label: "Polychrome Leap 1",
    plays: &[play(M1509, "1509025 AM_Skill08")],
    input: Some(Input::Jump),
    input_priority: None,
    cast_position: None,
    end_position: MIDAIR,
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
const TRUE_COLOR: Action = Action { needs: &[], after: &[&POLYCHROME_LEAP3], end_position: GROUNDED, ..LEAP };
static IRIDESCENT_SPLASH: Action =
    Action { label: "Iridescent Splash", plays: &[play(M1509, "1509055 AM_AirAttack_EndE midair")], ..TRUE_COLOR };
static VISUAL_IMPACT: Action = Action {
    label: "Visual Impact",
    plays: &[play(M1509, "1509037 AM_Skill06_End midair")],
    input_priority: Some(2),
    gear: Gear { at_cast: &[Change { gives: &[team(&SPECTRAL_ANALYSIS_TBB)], ..CHANGE }], ..BUFF },
    ..TRUE_COLOR
};
const LEAPS: &[&Action] = &[&POLYCHROME_LEAP1, &POLYCHROME_LEAP2, &POLYCHROME_LEAP3];
const TRUE_COLORS: Trigger = Trigger::Action(&[&IRIDESCENT_SPLASH, &VISUAL_IMPACT]);

static SKILL_COOLDOWN: Cooldown = Cooldown { frames: 60 * 6, ..COOLDOWN };
const PALETTES_DEF: Action = Action {
    label: "Lynae-Style Palettes",
    cast: Cast::Skill,
    plays: &[play(M1509, "1509008 AM_Skill01")],
    shared_cooldown: Some(&SKILL_COOLDOWN),
    bullets: OVERFLOW,
    ..LYNAE_ACTION
};
static LYNAE_STYLE_PALETTES: Action = PALETTES_DEF;
static LYNAE_STYLE_PALETTES_HOLD: Action = Action {
    label: "Lynae-Style Palettes (Hold)",
    input: Some(Input::SkillHold),
    holds: &[&KALEIDOSCOPIC_PARADE],
    gear: Gear { at_cast: &[Change { takes: &[own(&KALEIDOSCOPIC_PARADE)], ..CHANGE }], ..BUFF },
    ..PALETTES_DEF
};
static ADDITIVE_COLOR: Action = Action {
    label: "Additive Color",
    cast: Cast::Skill,
    plays: &[play(M1509, "1509008 AM_Skill02_EndE")],
    input_priority: Some(1),
    cast_position: GROUNDED,
    shared_cooldown: Some(&SKILL_COOLDOWN),
    ..IN_PARADE
};

static PRISMATIC_OVERBLAST_CAST: Action = Action {
    label: "Prismatic Overblast",
    cast: Cast::Liberation,
    plays: &[play(M1509, "1509005 AM_Burst01")],
    gear: Gear {
        at_cast: &[Change { gives: &[team(&PRISMATIC_OVERBLAST), own(&VIVID_TOMORROW_READY)], ..CHANGE }],
        ..BUFF
    },
    ..LYNAE_ACTION
};
static VIVID_TOMORROW: Action = Action {
    label: "To a Vivid Tomorrow!",
    plays: &[play(M1509, "1509063 AM_SkillQte02")],
    input_priority: Some(3),
    after: &[&PRISMATIC_OVERBLAST_CAST],
    holds: &[&VIVID_TOMORROW_READY],
    gear: Gear { at_cast: &[Change { takes: &[own(&VIVID_TOMORROW_READY)], ..CHANGE }], ..BUFF },
    ..BASIC_ATTACK
};
static TIME_TO_SHOW_SOME_COLORS: Action = Action {
    label: "Time to Show Some Colors!",
    cast: Cast::Intro,
    plays: &[play(M1509, "1509044 AM_SkillQte01")],
    ..LYNAE_ACTION
};
static LETS_HIT_THE_ROAD: Action = Action {
    label: "Let's Hit the Road!",
    cast: Cast::Outro,
    kind: Some(OUTRO),
    plays: &[play(M1509, "1509038 AM_SkillQte02")],
    gear: Gear {
        at_cast: &[
            Change { gives: &[qte(&LYNAE_OUTRO)], ..CHANGE },
            Change { when: Trigger::Not(&Trigger::Held(&S6)), takes: &[own(&KALEIDOSCOPIC_PARADE)], ..CHANGE },
        ],
        ..BUFF
    },
    ..LYNAE_ACTION
};
static SPECTRAL_ANALYSIS: Action = Action {
    label: "Spectral Analysis",
    cast: Cast::RuptureResponse,
    kind: Some(RUPTURE),
    node: Node::Forte,
    scaling: Scaling::Tune,
    end_skill: Some(0),
    bullets: &[Bullet { mv: Some(188075.0), ..BULLET }],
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
static MODE_RUPTURE: Gear = Gear {
    name: "Resonance Mode - Tune Rupture",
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
static LYNAE_STRAIN_PAYOUT: Gear = STRAIN_PAYOUT;
static MODE_STRAIN: Gear = Gear {
    name: "Resonance Mode - Tune Strain",
    on_start: Some(|f| f.raise_max(&STRAIN_INTERFERED, 1)),
    at_start: &[Change { gives: &[own(&LYNAE_STRAIN_PAYOUT), enemy(&TUNE_SHIFTABLE)], ..CHANGE }],
    on_hit: Some(|f| {
        if f.runs_any(LAYS_FLUX) {
            lay_shifting(f, &STRAIN_SHIFTING);
        }
    }),
    ..PIECE
};

static PRISMATIC_OVERBLAST: Gear = Gear {
    name: "Lynae: Prismatic Overblast",
    duration: Duration::Frames(60 * 30),
    stats: &[(DmgBonus, 24.0, ANY)],
    ..BUFF
};
static LYNAE_OUTRO: Gear = Gear {
    name: "Lynae: Let's Hit the Road!",
    duration: Duration::Frames(60 * 14),
    stats: &[(Amp, 15.0, ANY), (Amp, 25.0, LIBERATION)],
    apply: Some(|f, row| {
        if f.stacks_on(f.member_of(&LYNAE_RESONATOR), &S2) > 0 {
            row.credit(&S2, |row| row.add(Amp, 25.0, ANY));
        }
    }),
    lost_on_swap: true,
    ..BUFF
};
static SPECTRAL_ANALYSIS_TBB: Gear =
    Gear { name: "Lynae: Visual Impact", duration: Duration::Frames(60 * 30), stats: &[(TBB, 40.0, ANY)], ..BUFF };

static INHERENT_1: Gear = Gear { name: "Inherent: Colors Never Fade!", ..PIECE };
static ADAPTIVE_OPTICS: Gear = Gear {
    name: "Inherent: Adaptive Optics",
    duration: Duration::Frames(60 * 9),
    stats: &[(DmgBonus, 25.0, SPECTRO)],
    ..BUFF
};
static INHERENT_2: Gear = Gear {
    name: "Inherent: \"Adaptive Optics: Everyday Applications\"",
    grants: &[Change {
        when: Trigger::Action(&[&TIME_TO_SHOW_SOME_COLORS]),
        gives: &[own(&ADAPTIVE_OPTICS)],
        ..CHANGE
    }],
    ..PIECE
};

static S1: Gear = Gear {
    name: "Lynae S1: Days to be Painted Like a Canvas",
    stats: &[(MulMv, 120.0, ANY)],
    when: Trigger::Action(LEAPS),
    ..PIECE
};
static S2: Gear = Gear { name: "Lynae S2: Into Lights' Vanishing Point", stats: &[(Amp, 25.0, ANY)], ..PIECE };
static S3: Gear =
    Gear { name: "Lynae S3: For One Brilliant Moment", stats: &[(MulMv, 90.0, ANY)], when: TRUE_COLORS, ..PIECE };
static S4: Gear = Gear { name: "Lynae S4: Shadows of a Wind Racer", stats: &[(BonusAtk, 20.0, ANY)], ..PIECE };
static S5: Gear = Gear {
    name: "Lynae S5: Visions of a Future Unbound",
    stats: &[(MulMv, 70.0, ANY)],
    when: Trigger::Action(&[&PRISMATIC_OVERBLAST_CAST]),
    ..PIECE
};
static COLOR_OF_SOUL: Gear = Gear {
    name: "Lynae S6: Color of Soul",
    max_stacks: 3,
    stats: &[(DamageReduce, -30.0, ANY)],
    per_stack: true,
    when: TRUE_COLORS,
    lost_after: Some(TRUE_COLORS),
    ..BUFF
};
static S6: Gear = Gear {
    name: "Lynae S6: Painted in My True Color",
    at_cast: &[
        Change { when: Trigger::Action(&[&KHA]), gives: &[own(&COLOR_OF_SOUL)], ..CHANGE },
        Change {
            when: Trigger::All(&[Trigger::Action(&[&TIME_TO_SHOW_SOME_COLORS]), Trigger::Held(&KALEIDOSCOPIC_PARADE)]),
            gains: Some(Gain { forte: [0.0, 12000.0, 0.0], ..GAIN }),
            ..CHANGE
        },
    ],
    ..PIECE
};

static TALENTS: Gear =
    Gear { name: "Lynae: Talents", stats: &[(BonusAtk, 11.9999997, ANY), (CritRate, 8.0, ANY)], ..PIECE };
pub static LYNAE_RESONATOR: Resonator = Resonator {
    id: 1509,
    name: "Lynae",
    element: SPECTRO,
    weapon: WeaponType::Pistols,
    body: Body::FemaleM,
    stats: &[(BaseHp, 12237.5, ANY), (BaseAtk, 375.0, ANY), (BaseDef, 1197.7756, ANY), (TBB, 10.0, ANY)],
    gear: Gear { name: "Lynae", ..PIECE },
    talent: &TALENTS,
    inherents: [&INHERENT_1, &INHERENT_2],
    max_energy: 12500.0,
    max_forte: [120.0, 12000.0, 0.0],
    actions: &[
        &BA1,
        &BA1_SWAP_IN,
        &BA2,
        &BA3,
        &DC,
        &MA,
        &MA_SWAP_IN,
        &SPARK_COLLISION,
        &KBA1,
        &KBA1_SWAP_IN,
        &KBA2,
        &KBA3,
        &KBA4,
        &KBA5,
        &KHA,
        &POLYCHROME_LEAP1,
        &POLYCHROME_LEAP2,
        &POLYCHROME_LEAP3,
        &IRIDESCENT_SPLASH,
        &VISUAL_IMPACT,
        &LYNAE_STYLE_PALETTES,
        &LYNAE_STYLE_PALETTES_HOLD,
        &ADDITIVE_COLOR,
        &PRISMATIC_OVERBLAST_CAST,
        &VIVID_TOMORROW,
        &TIME_TO_SHOW_SOME_COLORS,
        &LETS_HIT_THE_ROAD,
    ],
    ..RESONATOR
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
            PRISMATIC_OVERBLAST_CAST,
            VOIDWING_MOTH.insta(),
            HYVATIA,
            HERON.insta(),
            STONEWALL_BRACER_1.insta(),
            LETS_HIT_THE_ROAD,
        ];
        let first = rotation![LYNAE_STYLE_PALETTES, SPARK_COLLISION];
        if sequence < 6 {
            return vec![[rotation![TIME_TO_SHOW_SOME_COLORS], first, leaps_on].concat()];
        }
        let opener = rotation![TIME_TO_SHOW_SOME_COLORS.first_intro()];
        let parade = rotation![TIME_TO_SHOW_SOME_COLORS, KBA1, KBA2, KHA, ADDITIVE_COLOR];
        vec![[opener, first, leaps_on.clone(), parade, leaps_on].concat()]
    },
    sequences: &[&S1, &S2, &S3, &S4, &S5, &S6],
    ..LOADOUT
};
pub static LYNAE_RUPTURE: Loadout = Loadout { id: 15091, mode: Some(&MODE_RUPTURE), ..LYNAE };
pub static LYNAE_STRAIN: Loadout = Loadout { id: 15092, mode: Some(&MODE_STRAIN), ..LYNAE };
