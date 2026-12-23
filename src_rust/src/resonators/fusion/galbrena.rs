use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::septimont::{CLAWPRINT, CORROSAURUS, CORROSAURUS_MAINSLOT, FLAMEWING_SHADOW};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::solve::loadout::{LOADOUT, Loadout, NO_SET, mixed};
use crate::weapons::pistol::LUX_UMBRA;
use crate::weapons::standard::{PHASIC_HOMOGENIZER, STATIC_MIST};

const GALBRENA_ACTION: Action =
    Action { element: FUSION, scaling: Scaling::Atk, renames: &[(Kind::Forte3, Some(Kind::Forte2))], ..ACTION };
const HUMAN_BASIC: Action = Action { cast: Cast::Basic, kind: Some(HEAVY), ..GALBRENA_ACTION };
const IN_DEMON: Action = Action { node: Node::Forte, holds: &[&DEMON_HYPOSTASIS], ..GALBRENA_ACTION };
const EXECUTION: Action = Action { cast: Cast::Basic, kind: Some(HEAVY), input_priority: Some(3), ..IN_DEMON };
const VERDICT: Action = Action { cast: Cast::Heavy, input_priority: Some(1), ..IN_DEMON };
const GROUNDED: Option<Position> = Some(Position::Grounded);
const MIDAIR: Option<Position> = Some(Position::Midair);

static DEMON_HYPOSTASIS: Gear = Gear {
    name: "Galbrena: Demon Hypostasis",
    duration: Duration::Frames(60 * 50),
    on_dealt: Some(|f| {
        let spends = f.hit().is_some_and(|hit| hit.gives[3] < 0.0) || f.runs(&RAVAGE);
        if f.forte(2) <= 0.0 && spends {
            f.revoke_on(f.team(), &AFTERFLAME);
            f.revoke(&DEMON_HYPOSTASIS);
        }
    }),
    lost_with_it: &[&AFTERFLAME_ECHOES, &HELLFIRE_WINDOW],
    ..BUFF
};

static BA1: Action = Action {
    label: "Slayer's Trigger 1",
    plays: &[play(M1208, "1208001 AM_Attack01_N_S")],
    cast_position: GROUNDED,
    lacks: &[&DEMON_HYPOSTASIS],
    ..HUMAN_BASIC
};
static BA2: Action = Action {
    label: "Slayer's Trigger 2",
    plays: &[play(M1208, "1208002 AM_Attack02_N")],
    input_priority: Some(1),
    after: &[&BA1, &BA4, &HA1, &HELLFIRE_ABSOLUTION, &HELLFLARE_OVERLOAD],
    ..HUMAN_BASIC
};
static BA2_SWAP_IN: Action = Action { cast_position: GROUNDED, ..on_input(&BA2, Input::SwapIn) };
static BA3: Action = Action {
    label: "Slayer's Trigger 3",
    plays: &[play(M1208, "1208003 AM_Attack03_N")],
    input_priority: Some(1),
    after: &[&BA2, &HA2, &HA3, &MA],
    ..HUMAN_BASIC
};
static BA4: Action = Action {
    label: "Slayer's Trigger 4",
    kind: Some(ECHO),
    plays: &[play(M1208, "1208004 AM_Attack04_N")],
    input_priority: Some(1),
    after: &[&BA3, &DC],
    ..HUMAN_BASIC
};
static DC: Action = Action {
    label: "Blood for Blood",
    cast: Cast::DodgeCounter,
    plays: &[play(M1208, "1208005 AM_Attack03_N_Child")],
    ..HUMAN_BASIC
};
const MA_DEF: Action = Action {
    label: "Ashfall Barrage (Plunge)",
    plays: &[play(M1208, "1208008 AM_AirAttack_End midair")],
    cast_position: MIDAIR,
    end_position: GROUNDED,
    ..HUMAN_BASIC
};
static MA: Action = MA_DEF;
static MA_SWAP_IN: Action = Action { input: Some(Input::SwapIn), form_of: Some(&MA), ..MA_DEF };
static MA_SUSTAINED: Action = Action {
    label: "Ashfall Barrage (Sustained Fire)",
    input: Some(Input::BasicHold),
    casts: &[(Kind::Stamina, -3000.0)],
    stamina_rate: &[Rate { from: 0, to: NEVER, per_second: -2000.0, midair: false }],
    cast_position: MIDAIR,
    cast_priority: Some(2),
    end_skill: Some(1),
    bullets: &[Bullet {
        at: At::Frame(1),
        mv: Some(2684.0),
        gives: &[(Kind::Energy, 38.0), (Kind::Concerto, 53.0), (Kind::Offtune, 1200.0)],
        ..BULLET
    }],
    ..HUMAN_BASIC
};
static MA_RELEASE: Action = Action {
    input_priority: Some(1),
    after: &[&MA_SUSTAINED],
    casts: &[(Kind::Stamina, 0.0)],
    cast_position: None,
    form_of: Some(&MA),
    ..MA_DEF
};
static HA1: Action = Action {
    label: "Volley of Death 1",
    cast: Cast::Heavy,
    plays: &[play(M1208, "1208016 AM_HeavyAttack_Human01")],
    cast_position: GROUNDED,
    after: &[
        &BA1,
        &BA2,
        &BA3,
        &BA4,
        &DC,
        &MA,
        &MA_SUSTAINED,
        &HA3,
        &ENCROACH,
        &ASCENT_OF_MALICE,
        &HELLFIRE_ABSOLUTION,
        &RAVAGE,
        &PURGATORY_SCOURGE,
        &HELLSENT_BARRAGE,
        &SERAPHIC_EXECUTION1,
        &SERAPHIC_EXECUTION2,
        &SERAPHIC_EXECUTION3,
        &SERAPHIC_EXECUTION4,
        &SERAPHIC_EXECUTION5,
        &FLAMEWING_VERDICT1,
        &FLAMEWING_VERDICT2,
        &FLAMEWING_VERDICT3,
        &DEMON_INTRO,
    ],
    ..GALBRENA_ACTION
};
static HA2: Action = Action {
    label: "Volley of Death 2",
    cast: Cast::Heavy,
    plays: &[play(M1208, "1208017 AM_HeavyAttack_Human02")],
    after: &[&HA1, &HELLFLARE_OVERLOAD],
    ..GALBRENA_ACTION
};
static HA3: Action = Action {
    label: "Volley of Death 3",
    cast: Cast::Heavy,
    kind: Some(ECHO),
    plays: &[play(M1208, "1208018 AM_HeavyAttack_Human03")],
    after: &[&HA2],
    ..GALBRENA_ACTION
};

const DRIVE: Gear = Gear { at_cast: &[Change { gives: &[own(&BURNING_DRIVE)], ..CHANGE }], ..BUFF };
static HELLSTRIDE: Action = Action {
    label: "Hellstride",
    cast: Cast::GroundDodge,
    kind: Some(BASIC),
    scaling: Scaling::Fixed,
    plays: &[play(M1208, "1208601 AM_Charge")],
    bullets: &[Bullet { at: At::Frame(4), mv: Some(66600.0), ..BULLET }],
    cast_position: GROUNDED,
    lacks: GROUND.lacks,
    keeps_chain: true,
    gear: Gear { at_cast: DRIVE.at_cast, ..GROUND.gear },
    ..GALBRENA_ACTION
};
static ENCROACH_COOLDOWN: Cooldown = Cooldown { frames: 60 * 5, ..COOLDOWN };
static ENCROACH: Action = Action {
    label: "Encroach",
    cast: Cast::Skill,
    kind: Some(HEAVY),
    plays: &[play(M1208, "1208007 AM_Attack_Jump_start"), play(M1208, "1208007 AM_Attack_Jump_next")],
    end_position: MIDAIR,
    shared_cooldown: Some(&ENCROACH_COOLDOWN),
    gear: DRIVE,
    ..GALBRENA_ACTION
};
static RAVAGE: Action = Action {
    label: "Ravage",
    cast: Cast::Skill,
    kind: Some(HEAVY),
    plays: &[play(M1208, "1208007 AM_Attack_Jump_start 0c77b016"), play(M1208, "1208007 AM_Attack_Jump_next 0c77b016")],
    bullets: &[
        Bullet { at: At::Hit(1), gives: &[(Kind::Forte1, 0.0)], ..BULLET },
        Bullet { at: At::Hit(2), gives: &[(Kind::Forte1, 0.0)], ..BULLET },
    ],
    input_priority: Some(1),
    end_position: MIDAIR,
    shared_cooldown: Some(&ENCROACH_COOLDOWN),
    gear: DRIVE,
    ..IN_DEMON
};
static ASCENT_OF_MALICE: Action = Action {
    label: "Ascent of Malice",
    cast: Cast::Skill,
    kind: Some(HEAVY),
    plays: &[play(M1208, "1208101 AM_Skill01")],
    input_priority: Some(1),
    needs: &[Need::Least(Bar::Forte1, 100.0)],
    casts: &[(Kind::Forte2, 100.0)],
    empties: [false, true, false],
    gear: Gear { at_cast: &[Change { gives: &[own(&BURNING_DRIVE), own(&DEMON_HYPOSTASIS)], ..CHANGE }], ..BUFF },
    ..GALBRENA_ACTION
};

static SERAPHIC_EXECUTION1: Action = Action {
    label: "Seraphic Execution 1",
    plays: &[play(M1208, "1208011 AM_Attack01_EX")],
    input_priority: Some(2),
    cast_position: GROUNDED,
    ..EXECUTION
};
static SERAPHIC_EXECUTION2: Action = Action {
    label: "Seraphic Execution 2",
    plays: &[play(M1208, "1208012 AM_Attack02_EX")],
    after: &[&SERAPHIC_EXECUTION1, &ASCENT_OF_MALICE, &FLAMEWING_VERDICT1, &HELLFIRE_ABSOLUTION, &DEMON_INTRO],
    ..EXECUTION
};
static SERAPHIC_EXECUTION2_SWAP_IN: Action =
    Action { cast_position: GROUNDED, holds: &[&DEMON_HYPOSTASIS], ..on_input(&SERAPHIC_EXECUTION2, Input::SwapIn) };
static SERAPHIC_EXECUTION3: Action = Action {
    label: "Seraphic Execution 3",
    plays: &[play(M1208, "1208013 AM_Attack03_EX")],
    after: &[&SERAPHIC_EXECUTION2, &SERAPHIC_EXECUTION5, &FLAMEWING_VERDICT2, &FLAMEWING_VERDICT3, &HELLSENT_BARRAGE],
    ..EXECUTION
};
static SERAPHIC_EXECUTION4: Action = Action {
    label: "Seraphic Execution 4",
    kind: Some(ECHO),
    plays: &[play(M1208, "1208009 AM_Attack04_EXH")],
    after: &[&SERAPHIC_EXECUTION3, &PURGATORY_SCOURGE],
    gear: DRIVE,
    ..EXECUTION
};
static SERAPHIC_EXECUTION5: Action = Action {
    label: "Seraphic Execution 5",
    kind: Some(ECHO),
    plays: &[play(M1208, "1208006 AM_Attack05_1_N")],
    after: &[&SERAPHIC_EXECUTION4],
    ..EXECUTION
};
static FLAMEWING_VERDICT1: Action =
    Action { label: "Flamewing Verdict 1", plays: &[play(M1208, "1208020 AM_HeavyAttack_evil01")], ..VERDICT };
static FLAMEWING_VERDICT2: Action = Action {
    label: "Flamewing Verdict 2",
    plays: &[play(M1208, "1208021 AM_HeavyAttack_evil02")],
    after: &[&FLAMEWING_VERDICT1, &DEMON_INTRO],
    ..VERDICT
};
static FLAMEWING_VERDICT3: Action = Action {
    label: "Flamewing Verdict 3",
    kind: Some(ECHO),
    plays: &[play(M1208, "1208022 AM_HeavyAttack_evil03")],
    after: &[&FLAMEWING_VERDICT2],
    ..VERDICT
};
static PURGATORY_SCOURGE: Action = Action {
    label: "Purgatory Scourge",
    cast: Cast::DodgeCounter,
    plays: &[play(M1208, "1208019 AM_Attack03_EX_Lim")],
    input_priority: Some(11),
    ..EXECUTION
};
const HELLSENT_BARRAGE_DEF: Action = Action {
    label: "Hellsent Barrage (Plunge)",
    plays: &[play(M1208, "1208008 AM_AirAttack_End 0c77b016")],
    input_priority: Some(2),
    cast_position: MIDAIR,
    end_position: GROUNDED,
    ..EXECUTION
};
static HELLSENT_BARRAGE: Action = HELLSENT_BARRAGE_DEF;
static HELLSENT_BARRAGE_SWAP_IN: Action =
    Action { input: Some(Input::SwapIn), form_of: Some(&HELLSENT_BARRAGE), ..HELLSENT_BARRAGE_DEF };

static HELLFIRE_ABSOLUTION: Action = Action {
    label: "Hellfire Absolution",
    cast: Cast::Liberation,
    kind: Some(ECHO),
    plays: &[play(M1208, "1208301 AM_Burst")],
    gear: Gear { at_cast: &[Change { gives: &[own(&HELLFIRE_WINDOW)], ..CHANGE }], ..BUFF },
    ..GALBRENA_ACTION
};
const INTRO_DEF: Action =
    Action { cast: Cast::Intro, plays: &[play(M1208, "1208401 AM_QTE")], gear: DRIVE, ..GALBRENA_ACTION };
static HELLFLARE_OVERLOAD: Action = Action { label: "Hellflare Overload", lacks: &[&DEMON_HYPOSTASIS], ..INTRO_DEF };
static DEMON_INTRO: Action = Action {
    label: "Hellflare Overload (Demon Hypostasis)",
    bullets: &[Bullet { at: At::Hit(1), gives: &[(Kind::Forte1, 0.0)], ..BULLET }],
    holds: &[&DEMON_HYPOSTASIS],
    ..INTRO_DEF
};
const PURSUIT_SHOT: Bullet = Bullet { commit: Some(0), mv: Some(7950.0), ..BULLET };
static ASHEN_PURSUIT: Action = Action {
    label: "Ashen Pursuit",
    cast: Cast::Outro,
    kind: Some(OUTRO),
    bullets: &[
        PURSUIT_SHOT,
        Bullet { at: At::Frame(9), ..PURSUIT_SHOT },
        Bullet { at: At::Frame(19), ..PURSUIT_SHOT },
        Bullet { at: At::Frame(34), mv: Some(55650.0), ..PURSUIT_SHOT },
    ],
    ..GALBRENA_ACTION
};

const DEMON_FORM: &[&Action] = &[
    &SERAPHIC_EXECUTION1,
    &SERAPHIC_EXECUTION2,
    &SERAPHIC_EXECUTION3,
    &SERAPHIC_EXECUTION4,
    &SERAPHIC_EXECUTION5,
    &FLAMEWING_VERDICT1,
    &FLAMEWING_VERDICT2,
    &FLAMEWING_VERDICT3,
    &HELLSENT_BARRAGE,
    &PURGATORY_SCOURGE,
];

static BURNING_DRIVE: Gear = Gear {
    name: "Galbrena: Burning Drive",
    duration: Duration::Frames(60 * 4),
    stats: &[(BonusAtk, 20.0, ANY)],
    pays: &[Pay { when: Trigger::Held(&S2), stats: &[(BonusAtk, 70.0, ANY)], by: Some(&S2), ..PAY }],
    ..BUFF
};
static FATED_END: Gear = Gear {
    name: "Galbrena: Fated End",
    max_stacks: 4,
    duration: Duration::Frames(330),
    stats: &[(Amp, 5.0, ANY)],
    per_stack: true,
    ..BUFF
};
static INHERENT_1: Gear = Gear {
    name: "Inherent: Oathbound Hunt",
    after_hit: &[Change { when: Trigger::Not(&Trigger::Cast(&[Cast::Echo])), gives: &[own(&FATED_END)], ..CHANGE }],
    ..PIECE
};
static INHERENT_2: Gear = Gear {
    name: "Inherent: Sin Feaster",
    on_cast: Some(|f| {
        if f.runs_any(&[&BA4, &SERAPHIC_EXECUTION5, &HA3, &FLAMEWING_VERDICT3]) {
            f.add_stamina(1000.0);
        }
    }),
    ..PIECE
};
static AFTERFLAME_ECHOES: Gear = BUFF;
static AFTERFLAME: Gear = Gear {
    name: "Galbrena: Afterflame",
    max_stacks: 40,
    apply: Some(|f, row| {
        if !f.runs_any(DEMON_FORM) && !f.runs(&RAVAGE) {
            return;
        }
        let flame = f.stacks as f64;
        row.add(DamageReduce, -(1.5 * flame).min(60.0), ANY);
        if f.is_held(&S1) {
            row.credit(&S1, |row| row.add(CritDmg, (2.0 * flame).min(80.0), ANY));
        }
        if f.is_held(&S6) {
            row.credit(&S6, |row| row.add(Amp, (0.875 * flame).min(35.0), FUSION));
        }
    }),
    ..BUFF
};
static HELLFIRE_WINDOW: Gear = Gear {
    name: "Galbrena: Hellfire Absolution",
    duration: Duration::Frames(60 * 14),
    stats: &[(MulMv, 85.0, ANY), (OfftuneMult, 145.2, ANY)],
    when: Trigger::Action(DEMON_FORM),
    ..BUFF
};

static S1: Gear = Gear { name: "Galbrena S1: Heart of Defiance Ever Ablaze", ..PIECE };
static S2: Gear = Gear { name: "Galbrena S2: Hellbound Dive of Fire and Abyss", ..PIECE };
static S3: Gear = Gear {
    name: "Galbrena S3: Hunter's Blood Oath Rekindled",
    stats: &[(MulMv, 130.0, ANY)],
    when: Trigger::Action(&[&HELLFIRE_ABSOLUTION]),
    ..PIECE
};
static S4: Gear = Gear {
    name: "Galbrena S4: Carry Forth This Fading Spark",
    every_cast: Some(|f| {
        if f.casting(Cast::Echo) {
            f.apply_on(f.team(), &S4_TEAM, 1);
        }
    }),
    ..PIECE
};
static S4_TEAM: Gear = Gear {
    name: "Galbrena S4: Carry Forth This Fading Spark",
    duration: Duration::Frames(60 * 20),
    stats: &[(DmgBonus, 20.0, ANY)],
    ..BUFF
};
static S5: Gear = Gear {
    name: "Galbrena S5: Though Light Fades, Torment Consumes",
    stats: &[(MulMv, 150.0, ANY)],
    when: Trigger::Action(&[&ENCROACH, &ASCENT_OF_MALICE, &RAVAGE]),
    ..PIECE
};
// It multiplies over Hellfire Absolution's x1.85, but MulMv adds up, hence 60 * 1.85.
static S6: Gear = Gear {
    name: "Galbrena S6: I Remain Who I am, Eternal My Flame",
    apply: Some(|f, row| {
        if f.runs_any(DEMON_FORM) {
            row.add(MulMv, if f.is_held(&HELLFIRE_WINDOW) { 60.0 * 1.85 } else { 60.0 }, ANY);
        }
    }),
    ..PIECE
};

static TALENTS: Gear =
    Gear { name: "Galbrena: Talents", stats: &[(BonusAtk, 11.9999997, ANY), (CritDmg, 16.0, ANY)], ..PIECE };
pub static GALBRENA_RESONATOR: Resonator = Resonator {
    id: 1208,
    name: "Galbrena",
    element: FUSION,
    weapon: WeaponType::Pistols,
    body: Body::FemaleXL,
    stats: &[(BaseHp, 10300.0, ANY), (BaseAtk, 462.5, ANY), (BaseDef, 1112.2202, ANY)],
    gear: Gear {
        name: "Galbrena",
        every_cast: Some(|f| {
            if f.casting(Cast::Echo) && !f.is_held(&DEMON_HYPOSTASIS) && f.first_echo(&AFTERFLAME_ECHOES) {
                f.apply_on(f.team(), &AFTERFLAME, 8);
            }
        }),
        ..PIECE
    },
    talent: &TALENTS,
    inherents: [&INHERENT_1, &INHERENT_2],
    max_energy: 12500.0,
    max_forte: [100.0, 100.0, 0.0],
    actions: &[
        &BA1,
        &BA2,
        &BA2_SWAP_IN,
        &BA3,
        &BA4,
        &DC,
        &MA,
        &MA_SWAP_IN,
        &MA_SUSTAINED,
        &MA_RELEASE,
        &HA1,
        &HA2,
        &HA3,
        &ENCROACH,
        &ASCENT_OF_MALICE,
        &SERAPHIC_EXECUTION1,
        &SERAPHIC_EXECUTION2,
        &SERAPHIC_EXECUTION2_SWAP_IN,
        &SERAPHIC_EXECUTION3,
        &SERAPHIC_EXECUTION4,
        &SERAPHIC_EXECUTION5,
        &FLAMEWING_VERDICT1,
        &FLAMEWING_VERDICT2,
        &FLAMEWING_VERDICT3,
        &RAVAGE,
        &PURGATORY_SCOURGE,
        &HELLSENT_BARRAGE,
        &HELLSENT_BARRAGE_SWAP_IN,
        &HELLFIRE_ABSOLUTION,
        &HELLFLARE_OVERLOAD,
        &ASHEN_PURSUIT,
        &HELLSTRIDE,
        &DEMON_INTRO,
    ],
    ..RESONATOR
};

pub static GALBRENA: Loadout = Loadout {
    id: 12081,
    resonator: &GALBRENA_RESONATOR,
    weapons: &[&LUX_UMBRA, &PHASIC_HOMOGENIZER, &STATIC_MIST],
    sets: &[mixed(&CORROSAURUS_MAINSLOT, [(&FLAMEWING_SHADOW, 3), (&CLAWPRINT, 2), NO_SET])],
    mainstats: || main_options(&[Main::CR4, Main::CD4, Main::ATK3, Main::Fusion3, Main::ATK1]),
    substats: || substats([Sub::CritRate, Sub::CritDmg, Sub::AtkPct, Sub::Heavy, Sub::FlatAtk, Sub::Skill]),
    high_substats: || {
        high_subs([Sub::CritRate, Sub::CritDmg, Sub::AtkPct, Sub::Heavy, Sub::FlatAtk, Sub::Skill, Sub::Basic])
    },
    rotations: |_| {
        let opening = rotation![
            HELLFLARE_OVERLOAD,
            HA2,
            HA3.commit(0),
            DODGE,
            BA3,
            ENCROACH,
            MA,
            BA3,
            ASCENT_OF_MALICE,
            CORROSAURUS,
            HELLFIRE_ABSOLUTION,
        ];
        vec![
            [
                opening.clone(),
                rotation![SERAPHIC_EXECUTION2, SERAPHIC_EXECUTION3, SERAPHIC_EXECUTION4],
                rotation![SERAPHIC_EXECUTION5.commit(0), DODGE],
                rotation![SERAPHIC_EXECUTION3, SERAPHIC_EXECUTION4, SERAPHIC_EXECUTION5, ASHEN_PURSUIT],
            ]
            .concat(),
            [
                opening,
                rotation![SERAPHIC_EXECUTION2.hit(1), DODGE, SERAPHIC_EXECUTION3.insta(), DODGE],
                rotation![SERAPHIC_EXECUTION4, SERAPHIC_EXECUTION5.commit(0), DODGE],
                rotation![SERAPHIC_EXECUTION3.hit(1), DODGE],
                rotation![SERAPHIC_EXECUTION4, SERAPHIC_EXECUTION5.commit(0), DODGE],
                rotation![SERAPHIC_EXECUTION3.insta(), DODGE],
                rotation![SERAPHIC_EXECUTION4, SERAPHIC_EXECUTION5, ASHEN_PURSUIT],
            ]
            .concat(),
        ]
    },
    sequences: &[&S1, &S2, &S3, &S4, &S5, &S6],
    ..LOADOUT
};
