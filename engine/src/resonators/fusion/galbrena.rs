use crate::buffs;
use crate::buffs::B1208;
use crate::cooldowns::{K1208, P1208};
use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::septimont::{CLAWPRINT, CORROSAURUS, CORROSAURUS_MAINSLOT, FLAMEWING_SHADOW};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::solve::loadout::{LOADOUT, Loadout, NO_SET, mixed};
use crate::weapons::pistol::LUX_UMBRA;
use crate::weapons::standard::{PHASIC_HOMOGENIZER, STATIC_MIST};

const GALBRENA_ACTION: Action = Action { renames: &[(Forte3, Forte2)], ..ACTION };
const IN_DEMON: Action = Action { node: Node::Forte, holds: &[&DEMON_HYPOSTASIS], ..GALBRENA_ACTION };
const EXECUTION: Action = Action { input_priority: 3, ..IN_DEMON };
const VERDICT: Action = Action { input_priority: 1, ..IN_DEMON };

static DEMON_HYPOSTASIS: Effect = Effect {
    name: "Galbrena: Demon Hypostasis",
    rows: rows(&[buff(1208001001), buff(1208001031)]),
    duration: B1208.lasts(1208001001),
    on_after_hit: Some(|f| {
        let spends = f.hit().is_some_and(|hit| hit.gives[Forte2] < 0.0) || f.runs(&RAVAGE);
        if f.forte(2) <= 0.0 && spends {
            f.revoke_on(f.team(), &AFTERFLAME);
            f.revoke(&DEMON_HYPOSTASIS);
        }
    }),
    lost_with_it: &[&AFTERFLAME_ECHOES],
    ..BUFF
};

static BA1: Action = Action {
    plays: &[play(M1208, "1208001 AM_Attack01_N_S")],
    cast_position: Grounded,
    lacks: &[&DEMON_HYPOSTASIS],
    ..GALBRENA_ACTION
};
static BA2: Action = Action {
    plays: &[play(M1208, "1208002 AM_Attack02_N")],
    input_priority: 1,
    after: &[
        &BA1,
        &BA4,
        &VOLLEY_OF_DEATH1,
        &HELLFIRE_ABSOLUTION,
        &HELLFLARE_OVERLOAD,
        &DEMON_INTRO,
        &FLAMEWING_VERDICT1,
    ],
    ..GALBRENA_ACTION
};
static BA2_SWAP_IN: Action = Action { cast_position: Grounded, ..on_input(&BA2, Input::SwapIn) };
static BA3: Action = Action {
    plays: &[play(M1208, "1208003 AM_Attack03_N")],
    input_priority: 1,
    after: &[
        &BA2,
        &VOLLEY_OF_DEATH2,
        &VOLLEY_OF_DEATH3,
        &ASHFALL_BARRAGE_PLUNGE,
        &FLAMEWING_VERDICT2,
        &FLAMEWING_VERDICT3,
        &HELLSENT_BARRAGE_PLUNGE_BARRAGE,
    ],
    ..GALBRENA_ACTION
};
static BA4: Action = Action {
    plays: &[play(M1208, "1208004 AM_Attack04_N")],
    input_priority: 1,
    after: &[&BA3, &BLOOD_FOR_BLOOD_DC],
    ..GALBRENA_ACTION
};
static BLOOD_FOR_BLOOD_DC: Action = Action { plays: &[play(M1208, "1208005 AM_Attack03_N_Child")], ..GALBRENA_ACTION };
const ASHFALL_BARRAGE_PLUNGE_DEF: Action = Action {
    name: noted("Plunge"),
    plays: &[play(M1208, "1208008 AM_AirAttack_End midair")],
    cast_position: Midair,
    end_position: Grounded,
    ..GALBRENA_ACTION
};
static ASHFALL_BARRAGE_PLUNGE: Action = Action { also: &[Input::SwapIn], ..ASHFALL_BARRAGE_PLUNGE_DEF };
static ASHFALL_BARRAGE_SUSTAINED_FIRE: Action = Action {
    name: noted("Sustained Fire"),
    input: Input::BasicHold,
    plays: &[play(M1208, "1208008 AM_AirAttack_Loop1")],
    cast_position: Midair,
    lacks: &[&DEMON_HYPOSTASIS],
    ..GALBRENA_ACTION
};
static ASHFALL_BARRAGE_PLUNGE_RELEASE: Action = Action {
    input_priority: 1,
    after: &[&ASHFALL_BARRAGE_SUSTAINED_FIRE],
    casts: &[(Stamina, 0.0)],
    cast_position: Position::Any,
    form_of: Some(&ASHFALL_BARRAGE_PLUNGE),
    ..ASHFALL_BARRAGE_PLUNGE_DEF
};
static VOLLEY_OF_DEATH1: Action = Action {
    plays: &[play(M1208, "1208016 AM_HeavyAttack_Human01")],
    cast_position: Grounded,
    after: &[
        &BA1,
        &BA2,
        &BA3,
        &BA4,
        &BLOOD_FOR_BLOOD_DC,
        &ASHFALL_BARRAGE_PLUNGE,
        &ASHFALL_BARRAGE_SUSTAINED_FIRE,
        &VOLLEY_OF_DEATH3,
        &ENCROACH,
        &ASCENT_OF_MALICE,
        &HELLFIRE_ABSOLUTION,
        &RAVAGE,
        &PURGATORY_SCOURGE_DC,
        &HELLSENT_BARRAGE_PLUNGE_BARRAGE,
        &SERAPHIC_EXECUTION1,
        &SERAPHIC_EXECUTION2,
        &SERAPHIC_EXECUTION3,
        &SERAPHIC_EXECUTION4,
        &SERAPHIC_EXECUTION5,
        &FLAMEWING_VERDICT3,
    ],
    ..GALBRENA_ACTION
};
static VOLLEY_OF_DEATH2: Action = Action {
    plays: &[play(M1208, "1208017 AM_HeavyAttack_Human02")],
    after: &[&VOLLEY_OF_DEATH1, &HELLFLARE_OVERLOAD, &DEMON_INTRO, &FLAMEWING_VERDICT1],
    ..GALBRENA_ACTION
};
static VOLLEY_OF_DEATH3: Action = Action {
    plays: &[play(M1208, "1208018 AM_HeavyAttack_Human03")],
    after: &[&VOLLEY_OF_DEATH2, &FLAMEWING_VERDICT2],
    ..GALBRENA_ACTION
};

const DRIVE: Effect = Effect { at_cast: &[Change { gives: &[own(&BURNING_DRIVE)], ..CHANGE }], ..BUFF };
static HELLSTRIDE: Action = Action {
    name: named("Hellstride"),
    element: FUSION,
    kind: BASIC,
    scaling: Scaling::Fixed,
    plays: &[play(M1208, "1208601 AM_Charge")],
    bullets: &[Bullet { at: At::Frame(4), mv: Some(66600.0), ..BULLET }],
    cast_position: Grounded,
    lacks: GROUND.lacks,
    keeps_chain: true,
    effect: Effect { at_cast: DRIVE.at_cast, ..GROUND.effect },
    ..GALBRENA_ACTION
};
static ENCROACH_COOLDOWN: Cooldown = K1208.cooldown(1208007);
static ENCROACH: Action = Action {
    plays: &[play(M1208, "1208007 AM_Attack_Jump_start"), play(M1208, "1208007 AM_Attack_Jump_next")],
    end_position: Midair,
    shared_cooldown: Some(&ENCROACH_COOLDOWN),
    effect: DRIVE,
    cast_position: Grounded,
    ..GALBRENA_ACTION
};
static ASCENT_OF_MALICE: Action = Action {
    plays: &[play(M1208, "1208101 AM_Skill01")],
    input_priority: 1,
    needs: &[Need::Least(Forte1, 100.0)],
    casts: &[(Forte2, 100.0)],
    empties: &[Forte2],
    effect: Effect { at_cast: &[Change { gives: &[own(&BURNING_DRIVE), own(&DEMON_HYPOSTASIS)], ..CHANGE }], ..BUFF },
    cast_position: Grounded,
    ..GALBRENA_ACTION
};
static RAVAGE: Action = Action {
    plays: &[play(M1208, "1208007 AM_Attack_Jump_start 0c77b016"), play(M1208, "1208007 AM_Attack_Jump_next 0c77b016")],
    bullets: &[
        Bullet { at: At::Hit(1), gives: &[(Forte1, 0.0)], ..BULLET },
        Bullet { at: At::Hit(2), gives: &[(Forte1, 0.0)], ..BULLET },
    ],
    input_priority: 2,
    end_position: Midair,
    shared_cooldown: Some(&ENCROACH_COOLDOWN),
    effect: DRIVE,
    cast_position: Grounded,
    ..IN_DEMON
};

static SERAPHIC_EXECUTION1: Action =
    Action { plays: &[play(M1208, "1208011 AM_Attack01_EX")], input_priority: 2, cast_position: Grounded, ..EXECUTION };
static SERAPHIC_EXECUTION2: Action = Action {
    plays: &[play(M1208, "1208012 AM_Attack02_EX")],
    after: &[&SERAPHIC_EXECUTION1, &ASCENT_OF_MALICE, &FLAMEWING_VERDICT1, &HELLFIRE_ABSOLUTION, &DEMON_INTRO],
    ..EXECUTION
};
static SERAPHIC_EXECUTION2_SWAP_IN: Action =
    Action { cast_position: Grounded, holds: &[&DEMON_HYPOSTASIS], ..on_input(&SERAPHIC_EXECUTION2, Input::SwapIn) };
static SERAPHIC_EXECUTION3: Action = Action {
    plays: &[play(M1208, "1208013 AM_Attack03_EX")],
    after: &[
        &SERAPHIC_EXECUTION2,
        &SERAPHIC_EXECUTION5,
        &FLAMEWING_VERDICT2,
        &FLAMEWING_VERDICT3,
        &HELLSENT_BARRAGE_PLUNGE_BARRAGE,
    ],
    ..EXECUTION
};
static SERAPHIC_EXECUTION4: Action = Action {
    plays: &[play(M1208, "1208009 AM_Attack04_EXH")],
    after: &[&SERAPHIC_EXECUTION3, &PURGATORY_SCOURGE_DC],
    effect: DRIVE,
    ..EXECUTION
};
static SERAPHIC_EXECUTION5: Action =
    Action { plays: &[play(M1208, "1208006 AM_Attack05_1_N")], after: &[&SERAPHIC_EXECUTION4], ..EXECUTION };
static FLAMEWING_VERDICT1: Action =
    Action { plays: &[play(M1208, "1208020 AM_HeavyAttack_evil01")], cast_position: Grounded, ..VERDICT };
static FLAMEWING_VERDICT2: Action = Action {
    plays: &[play(M1208, "1208021 AM_HeavyAttack_evil02")],
    input_priority: 2,
    after: &[&FLAMEWING_VERDICT1, &DEMON_INTRO],
    ..VERDICT
};
static FLAMEWING_VERDICT3: Action = Action {
    plays: &[play(M1208, "1208022 AM_HeavyAttack_evil03")],
    input_priority: 2,
    after: &[&FLAMEWING_VERDICT2],
    ..VERDICT
};
static PURGATORY_SCOURGE_DC: Action =
    Action { plays: &[play(M1208, "1208019 AM_Attack03_EX_Lim")], input_priority: 11, ..EXECUTION };
const HELLSENT_BARRAGE_PLUNGE_DEF: Action = Action {
    name: noted("Plunge"),
    plays: &[play(M1208, "1208008 AM_AirAttack_End 0c77b016")],
    cast_position: Midair,
    end_position: Grounded,
    ..EXECUTION
};
static HELLSENT_BARRAGE_PLUNGE_BARRAGE: Action =
    Action { input_priority: 2, also: &[Input::SwapIn], ..HELLSENT_BARRAGE_PLUNGE_DEF };
static HELLSENT_BARRAGE_SUSTAINED_FIRE: Action = Action {
    name: noted("Sustained Fire"),
    input: Input::BasicHold,
    plays: &[play(M1208, "1208008 AM_AirAttack_Loop1 0c77b016")],
    cast_position: Midair,
    ..EXECUTION
};
static HELLSENT_RELEASE: Action = Action {
    after: &[&HELLSENT_BARRAGE_SUSTAINED_FIRE],
    casts: &[(Stamina, 0.0)],
    cast_position: Position::Any,
    form_of: Some(&HELLSENT_BARRAGE_PLUNGE_BARRAGE),
    ..HELLSENT_BARRAGE_PLUNGE_DEF
};

static HELLFIRE_ABSOLUTION: Action = Action {
    plays: &[play(M1208, "1208301 AM_Burst")],
    effect: Effect { at_cast: &[Change { gives: &[own(&HELLFIRE_WINDOW)], ..CHANGE }], ..BUFF },
    ..GALBRENA_ACTION
};
const HELLFLARE_OVERLOAD_DEF: Action =
    Action { plays: &[play(M1208, "1208401 AM_QTE")], effect: DRIVE, ..GALBRENA_ACTION };
static HELLFLARE_OVERLOAD: Action = Action { lacks: &[&DEMON_HYPOSTASIS], ..HELLFLARE_OVERLOAD_DEF };
static DEMON_INTRO: Action = Action {
    name: noted("Demon Hypostasis"),
    bullets: &[Bullet { at: At::Hit(1), gives: &[(Forte1, 0.0)], ..BULLET }],
    holds: &[&DEMON_HYPOSTASIS],
    ..HELLFLARE_OVERLOAD_DEF
};
static ASHEN_PURSUIT: Action = Action {
    name: named("Ashen Pursuit"),
    input: Input::SwapOut,
    cast: Cast::Outro,
    plays: &[play(M1208, "bullet 1208007003").apart()],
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
    &HELLSENT_BARRAGE_PLUNGE_BARRAGE,
    &HELLSENT_BARRAGE_SUSTAINED_FIRE,
    &PURGATORY_SCOURGE_DC,
];

const BURNING_DRIVE_S2: f64 = B1208.line(1208003423).1 - B1208.line(1208001009).1;
static BURNING_DRIVE: Effect = Effect {
    name: "Galbrena: Burning Drive",
    rows: rows(&[buff(1208001009), buff(1208003423)]),
    duration: B1208.lasts(1208001009),
    stats: &[B1208.line(1208001009)],
    pays: &[Pay { when: Trigger::Held(&S2), stats: &[(BonusAtk, BURNING_DRIVE_S2, ANY)], by: Some(&S2), ..PAY }],
    ..BUFF
};
const fn fated_end_gap(rows: Rows) -> Effect {
    Effect { rows, duration: P1208.cooldown_of(rows), ..BUFF }
}
static FATED_END_GAPS: [(&[&Action], Effect); 11] = [
    (&[&BA1, &BA2, &BA3, &BA4], fated_end_gap(rows(&[passive(1208003501)]))),
    (&[&ASCENT_OF_MALICE], fated_end_gap(rows(&[passive(1208003502)]))),
    (&[&ENCROACH, &RAVAGE], fated_end_gap(rows(&[passive(1208003503)]))),
    (&[&HELLFIRE_ABSOLUTION], fated_end_gap(rows(&[passive(1208003504)]))),
    (&[&VOLLEY_OF_DEATH1, &VOLLEY_OF_DEATH2, &VOLLEY_OF_DEATH3], fated_end_gap(rows(&[passive(1208003505)]))),
    (&[&FLAMEWING_VERDICT1, &FLAMEWING_VERDICT2, &FLAMEWING_VERDICT3], fated_end_gap(rows(&[passive(1208003506)]))),
    (
        &[&SERAPHIC_EXECUTION1, &SERAPHIC_EXECUTION2, &SERAPHIC_EXECUTION3, &SERAPHIC_EXECUTION4, &SERAPHIC_EXECUTION5],
        fated_end_gap(rows(&[passive(1208003507)])),
    ),
    (
        &[
            &ASHFALL_BARRAGE_PLUNGE,
            &ASHFALL_BARRAGE_SUSTAINED_FIRE,
            &ASHFALL_BARRAGE_PLUNGE_RELEASE,
            &HELLSENT_BARRAGE_PLUNGE_BARRAGE,
            &HELLSENT_BARRAGE_SUSTAINED_FIRE,
        ],
        fated_end_gap(rows(&[passive(1208003508)])),
    ),
    (&[&HELLSTRIDE], fated_end_gap(rows(&[passive(1208003509)]))),
    (&[&HELLFLARE_OVERLOAD, &DEMON_INTRO], fated_end_gap(rows(&[passive(1208003510)]))),
    (&[&BLOOD_FOR_BLOOD_DC, &PURGATORY_SCOURGE_DC], fated_end_gap(rows(&[passive(1208003516)]))),
];
fn fated_end_gap_of(f: &Fight) -> Option<E> {
    FATED_END_GAPS.iter().find(|(same_type, _)| f.runs_any(same_type)).map(|(_, gap)| gap)
}
static FATED_END: Effect = Effect {
    name: "Galbrena: Fated End",
    rows: rows(&[buff(1208003501)]),
    max_stacks: 4,
    duration: B1208.lasts(1208003501),
    stats: &[B1208.line(1208003501)],
    per_stack: true,
    when: Trigger::If(|f| fated_end_gap_of(f).is_some() || f.runs(&ASHEN_PURSUIT)),
    ..BUFF
};
static INHERENT_1: Effect = Effect {
    name: "Inherent: Oathbound Hunt",
    rows: rows(&[
        passive(1208003501),
        passive(1208003502),
        passive(1208003503),
        passive(1208003504),
        passive(1208003505),
        passive(1208003506),
        passive(1208003507),
        passive(1208003508),
        passive(1208003509),
        passive(1208003510),
        passive(1208003516),
    ]),
    on_after_hit: Some(|f| {
        if let Some(gap) = fated_end_gap_of(f)
            && !f.is_held(gap)
        {
            f.apply(gap, 1);
            f.apply(&FATED_END, 1);
        }
    }),
    ..PIECE
};
static INHERENT_2: Effect = Effect {
    name: "Inherent: Sin Feaster",
    rows: rows(&[buff(1208003201), buff(1208003202), passive(1208003201)]),
    on_cast: Some(|f| {
        if f.runs_any(&[&BA4, &SERAPHIC_EXECUTION5, &VOLLEY_OF_DEATH3, &FLAMEWING_VERDICT3]) {
            f.add_stamina(1000.0);
        }
    }),
    ..PIECE
};
static AFTERFLAME_ECHOES: Effect = Effect { rows: rows(&[passive(1208003101)]), ..BUFF };
const EIGHT_AFTERFLAME_AMP: [StatLine; 5] = [
    B1208.line(1208003481),
    B1208.line(1208003482),
    B1208.line(1208003483),
    B1208.line(1208003484),
    B1208.line(1208003485),
];
static AFTERFLAME: Effect = Effect {
    name: "Galbrena: Afterflame",
    rows: rows(&[buff(1208003100), passive(1208003101), buff(1208001011), buff(1208003414)]),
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
            let (stat, value, tag) = EIGHT_AFTERFLAME_AMP[f.stacks as usize / 8 - 1];
            row.credit(&S6, |row| row.add(stat, value, tag));
        }
    }),
    ..BUFF
};
static HELLFIRE_WINDOW: Effect = Effect {
    name: "Galbrena: Hellfire Absolution",
    rows: rows(&[buff(1208001091)]),
    duration: B1208.lasts(1208001091),
    stats: &[(MulMv, 85.0, ANY), (OfftuneMult, 145.2, ANY)],
    when: Trigger::Action(DEMON_FORM),
    ..BUFF
};

static S1: Effect = Effect { name: "Galbrena S1: Heart of Defiance Ever Ablaze", ..PIECE };
static S2: Effect = Effect { name: "Galbrena S2: Hellbound Dive of Fire and Abyss", ..PIECE };
static S3: Effect = Effect {
    name: "Galbrena S3: Hunter's Blood Oath Rekindled",
    when: Trigger::Action(&[&HELLFIRE_ABSOLUTION]),
    ..B1208.buff(sequence(3)).worn()
};
static S4: Effect = Effect {
    name: "Galbrena S4: Carry Forth This Fading Spark",
    rows: rows(&[buff(1208003441), passive(1208003441)]),
    every_cast: Some(|f| {
        if f.casting(Cast::Echo) {
            f.apply_on(f.team(), &S4_TEAM, 1);
        }
    }),
    ..PIECE
};
static S4_TEAM: Effect = Effect {
    name: "Galbrena S4: Carry Forth This Fading Spark",
    ..buffs!(B1208, 1208003442, 1208003443, 1208003444, 1208003445, 1208003446, 1208003447)
};
static S5: Effect = Effect {
    name: "Galbrena S5: Though Light Fades, Torment Consumes",
    when: Trigger::Action(&[&ENCROACH, &ASCENT_OF_MALICE, &RAVAGE]),
    ..B1208.buff(sequence(5)).worn()
};
// It multiplies over Hellfire Absolution's x1.85, but MulMv adds up, hence 60 * 1.85.
static S6: Effect = Effect {
    name: "Galbrena S6: I Remain Who I am, Eternal My Flame",
    rows: rows(&[sequence(6)]),
    apply: Some(|f, row| {
        if f.runs_any(DEMON_FORM) {
            let (stat, value, tag) = B1208.line(sequence(6));
            row.add(stat, if f.is_held(&HELLFIRE_WINDOW) { value * 1.85 } else { value }, tag);
        }
    }),
    ..PIECE
};

pub static GALBRENA_RESONATOR: Resonator = Resonator {
    effect: Effect {
        name: "Galbrena",
        every_cast: Some(|f| {
            if f.casting(Cast::Echo) && !f.is_held(&DEMON_HYPOSTASIS) && f.first_echo(&AFTERFLAME_ECHOES) {
                f.apply_on(f.team(), &AFTERFLAME, 8);
            }
        }),
        ..PIECE
    },
    max_forte: Some([100.0, 100.0, 0.0]),
    ..resonator!(1208, "Galbrena")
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
            VOLLEY_OF_DEATH2,
            VOLLEY_OF_DEATH3.commit(0),
            DODGE,
            BA3,
            ENCROACH,
            ASHFALL_BARRAGE_PLUNGE,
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
    ..LOADOUT
};
