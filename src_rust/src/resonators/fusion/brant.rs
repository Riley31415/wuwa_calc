use std::slice::from_ref;

use crate::echoes::jinzhou::{MOLTEN_RIFT, NM_INFERNO_RIDER, NM_INFERNO_RIDER_MAINSLOT};
use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::rinascita::{DRAGON_OF_DIRGE, DRAGON_OF_DIRGE_MAINSLOT, TIDEBREAKING};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::matrix_stats;
use crate::solve::loadout::{LOADOUT, Loadout, five};
use crate::weapons::battlepass::LUMINGLOSS;
use crate::weapons::standard::{BLOODPACTS_PLEDGE, EMERALD_OF_GENESIS, LASER_SHEARER};
use crate::weapons::sword::UNFLICKERING_VALOR;

const BRANT_ACTION: Action = Action { element: FUSION, scaling: Scaling::Atk, ..ACTION };
const NORMAL_ATTACK: Action = BRANT_ACTION;
const BASIC_ATTACK: Action = Action { cast: Cast::Basic, input_priority: Some(1), ..NORMAL_ATTACK };
const GROUNDED: Option<Position> = Some(Position::Grounded);
const MIDAIR: Option<Position> = Some(Position::Midair);

static INTERLUDE_APPLAUSE: Gear = Gear { name: "Brant: Interlude Applause", lost_on_swap: true, ..BUFF };
static APPLAUD_FOR_ME: Action = Action {
    label: "Applaud for Me!",
    cast: Cast::Intro,
    plays: &[play(M1206, "1206400 AM_SkillQTE_F")],
    end_position: MIDAIR,
    casts: &[(Kind::Forte1, 0.0)],
    bullets: &[Bullet { at: At::Hit(1), at_hit: &[Change { gives: &[own(&HEALS)], ..CHANGE }], ..BULLET }],
    gear: Gear { at_cast: &[Change { gives: &[own(&INTERLUDE_APPLAUSE)], ..CHANGE }], ..BUFF },
    ..BRANT_ACTION
};
static THE_COURSE_IS_SET: Action = Action {
    label: "The Course is Set!",
    cast: Cast::Outro,
    gear: Gear { at_cast: &[Change { gives: &[qte(&OUTRO_BUFF)], ..CHANGE }], ..BUFF },
    ..BRANT_ACTION
};

static ANCHORS_AWEIGH: Action = Action {
    label: "Anchors Aweigh!",
    cast: Cast::Skill,
    plays: &[play(M1206, "1206201 AM_Skill01")],
    cast_position: GROUNDED,
    end_position: MIDAIR,
    ..BRANT_ACTION
};
static TO_THE_HORIZON: Action = Action {
    label: "To the Horizon",
    cast: Cast::Liberation,
    plays: &[play(M1206, "1206300 AM_Burst_Fall")],
    end_position: MIDAIR,
    gear: Gear {
        at_end: &[Change { takes: &[own(&THEATRICAL_MOMENT)], gives: &[own(&AFLAME), own(&MY_MOMENT)], ..CHANGE }],
        ..BUFF
    },
    ..BRANT_ACTION
};
static RETURNED_FROM_ASHES: Action = Action {
    label: "Returned from Ashes",
    cast: Cast::Skill,
    kind: Some(BASIC),
    node: Node::Forte,
    plays: &[play(M1206, "1206203 AM_Skill_DS01_Start"), play(M1206, "1206203 AM_Skill_DS01_End")],
    input_priority: Some(1),
    needs: &[Need::Least(Bar::Forte1, 10000.0)],
    end_position: GROUNDED,
    bullets: &[Bullet {
        at: At::Hit(1),
        on_hit: Some(|f| {
            gain_shield(f);
            if f.is_held(&S4) {
                f.apply(&HEALS, 1);
            }
        }),
        ..BULLET
    }],
    gear: Gear {
        on_cast: Some(|f| {
            if f.is_held(&S6) {
                f.queue_after(&ASHES_BLAST, 158);
            }
        }),
        at_end: &[Change { takes: &[own(&AFLAME), own(&MY_MOMENT)], gives: &[own(&THEATRICAL_MOMENT)], ..CHANGE }],
        ..BUFF
    },
    ..BRANT_ACTION
};
static HA: Action = Action {
    label: "Captain's Rhapsody",
    cast: Cast::Heavy,
    plays: &[play(M1206, "1206100 AM_Attack10_N")],
    cast_position: GROUNDED,
    ..NORMAL_ATTACK
};
static DC: Action = Action {
    label: "Captain's Rhapsody",
    cast: Cast::DodgeCounter,
    plays: &[play(M1206, "1206501 AM_LimitAttack01")],
    ..NORMAL_ATTACK
};
static PLUNGE: Action = Action {
    label: "Plunging Attack",
    cast: Cast::Skill,
    kind: Some(BASIC),
    plays: &[play(M1206, "1206200 AM_Skill_DS00_End midair")],
    cast_position: MIDAIR,
    end_position: GROUNDED,
    ..BRANT_ACTION
};

const MIDAIR_ATTACK: Action = Action { cast_position: MIDAIR, ..BASIC_ATTACK };
const FLIP: Action = Action { input: Some(Input::Auto), input_priority: None, ..MIDAIR_ATTACK };
static MA1: Action = Action {
    label: "Captain's Rhapsody 1",
    plays: &[play(M1206, "1206010 AM_SwAttack01_Pre_Sec01 midair"), play(M1206, "1206010 AM_SwAttack01_Pre_Sec02")],
    input_priority: None,
    ..MIDAIR_ATTACK
};
static MA1_SWAP_IN: Action = Action { cast_position: MIDAIR, ..on_input(&MA1, Input::SwapIn) };
// Never valid: the missed-Grapple branch
// static MA_SLASH: Action = Action {
//     label: "Captain's Rhapsody 1 Slash",
//     node: Node::Normal,
//     cast_priority: Some(2),
//     bullets: &[
//         Bullet { mv: Some(2817.0), gives: SLASH_GIVES, ..BULLET },
//         Bullet { mv: Some(2817.0), gives: SLASH_GIVES, ..BULLET },
//         Bullet { mv: Some(2817.0), gives: SLASH_GIVES, ..BULLET },
//     ],
//     ..MIDAIR_ATTACK
// };
// const SLASH_GIVES: &[(Kind, f64)] = &[(Kind::Energy, 42.0), (Kind::Concerto, 84.0), (Kind::Offtune, 1333.0)];
static MA1_CHARGED: Action = Action {
    label: "Captain's Rhapsody 1 (Charged)",
    plays: &[
        play(M1206, "1206010 AM_SwAttack01_Pre_Sec01 midair"),
        play(M1206, "1206010 AM_SwAttack01_Pre_Sec02"),
        play(M1206, "1206010 AM_SwAttack01_R"),
    ],
    input: Some(Input::BasicHold),
    input_priority: None,
    ..MIDAIR_ATTACK
};
static MA1_FLIP: Action = Action {
    label: "Captain's Rhapsody 1 (Flip)",
    plays: &[play(M1206, "1206010 AM_SwAttack01_F").alone()],
    after: &[&MA1, &MA1_CHARGED],
    ..FLIP
};
static MA2: Action = Action {
    label: "Captain's Rhapsody 2",
    plays: &[play(M1206, "1206020 AM_SwAttack02_Pre_Sec02")],
    after: &[&MA1_FLIP],
    ..MIDAIR_ATTACK
};
static MA2_CHARGED: Action = Action {
    label: "Captain's Rhapsody 2 (Charged)",
    plays: &[play(M1206, "1206020 AM_SwAttack02_Pre_Sec02"), play(M1206, "1206020 AM_SwAttack02_R")],
    input: Some(Input::BasicHold),
    after: &[&MA1_FLIP],
    ..MIDAIR_ATTACK
};
static MA2_FLIP: Action = Action {
    label: "Captain's Rhapsody 2 (Flip)",
    plays: &[play(M1206, "1206020 AM_SwAttack02_F").alone()],
    after: &[&MA2, &MA2_CHARGED],
    ..FLIP
};
static MA3: Action = Action {
    label: "Captain's Rhapsody 3",
    plays: &[play(M1206, "1206030 AM_SwAttack03_Pre")],
    after: &[&MA2_FLIP],
    after_casts: &[Cast::GroundDodge, Cast::AirDodge, Cast::PerfectDodge],
    ..MIDAIR_ATTACK
};
static MA3_FLIP: Action = Action {
    label: "Captain's Rhapsody 3 (Flip)",
    plays: &[play(M1206, "1206030 AM_SwAttack03_F midair").alone()],
    after: &[&MA3],
    ..FLIP
};
static MA4: Action = Action {
    label: "Captain's Rhapsody 4",
    plays: &[play(M1206, "1206040 AM_SwAttack_DS01_Start")],
    after: &[&MA3_FLIP],
    end_position: GROUNDED,
    ..MIDAIR_ATTACK
};

static BA1: Action = Action {
    label: "Captain's Rhapsody 1",
    plays: &[play(M1206, "1206001 AM_Attack01")],
    cast_position: GROUNDED,
    input_priority: None,
    ..BASIC_ATTACK
};
static BA1_SWAP_IN: Action = Action { cast_position: GROUNDED, ..on_input(&BA1, Input::SwapIn) };
static BA2: Action = Action {
    label: "Captain's Rhapsody 2",
    plays: &[play(M1206, "1206002 AM_Attack02")],
    after: &[&BA1],
    ..BASIC_ATTACK
};
static BA3: Action = Action {
    label: "Captain's Rhapsody 3",
    plays: &[play(M1206, "1206003 AM_Attack03")],
    after: &[&BA2],
    ..BASIC_ATTACK
};
static BA4: Action = Action {
    label: "Captain's Rhapsody 4",
    plays: &[play(M1206, "1206004 AM_Attack04")],
    after: &[&BA3],
    ..BASIC_ATTACK
};
static RHAPSODIC_RIFF: Action = Action {
    label: "Rhapsodic Riff",
    cast: Cast::Heavy,
    plays: &[play(M1206, "1206101 AM_Attack10_L")],
    input_priority: Some(1),
    after: &[&BA2, &BA4, &MA4],
    cast_position: GROUNDED,
    ..NORMAL_ATTACK
};
static BREAK: Action = Action { end_position: MIDAIR, ..tune_break(90, 70, SWORD_BREAK) };

const MIDAIR_ATTACKS: &[&Action] =
    &[&MA1, &MA1_CHARGED, &MA2, &MA2_CHARGED, &MA3, &MA1_FLIP, &MA2_FLIP, &MA3_FLIP, &MA4, &PLUNGE];

static AFLAME: Gear = Gear {
    name: "Brant: Aflame",
    duration: Duration::Frames(60 * 12),
    on_hit: Some(|f| {
        if let (Node::Normal | Node::Skill, Some(hit)) = (f.press.action.node(), f.hit()) {
            f.add_gain(&Gain { forte: [hit.gives[2], 0.0, 0.0], ..GAIN });
        }
    }),
    ..BUFF
};
static THEATRICAL_MOMENT: Gear = Gear {
    name: "Brant: Theatrical Moment",
    convert: Some(|_, row| row.add(FlatAtk, (12.0 * (row.get(ER) - 150.0).max(0.0)).min(1560.0), ANY)),
    ..BUFF
};
static MY_MOMENT: Gear = Gear {
    name: "Brant: \"My\" Moment",
    convert: Some(|_, row| row.add(FlatAtk, (20.0 * (row.get(ER) - 150.0).max(0.0)).min(2600.0), ANY)),
    ..BUFF
};
static OUTRO_BUFF: Gear = Gear {
    name: "Brant: Outro",
    duration: Duration::Frames(60 * 14),
    stats: &[(Amp, 20.0, FUSION), (Amp, 25.0, SKILL)],
    lost_on_swap: true,
    ..BUFF
};

static INHERENT_1: Gear =
    Gear { name: "Inherent: Trial by Fire and Tide", stats: &[(DmgBonus, 15.0, FUSION)], ..PIECE };
static INHERENT_2: Gear = Gear { name: "Inherent: Voyager's Blaze", stats: &[(HealingBonus, 20.0, ANY)], ..PIECE };

static BY_CURRENTS_AND_WINDS: Gear = Gear {
    name: "Brant S1: By Currents and Winds",
    max_stacks: 3,
    duration: Duration::Frames(60 * 5),
    stats: &[(DmgBonus, 20.0, ANY)],
    per_stack: true,
    ..BUFF
};
static S1: Gear = Gear {
    name: "Brant S1: By Currents and Winds",
    at_cast: &[Change {
        when: Trigger::Action(&[&MA1_FLIP, &MA2_FLIP, &MA3_FLIP]),
        gives: &[own(&BY_CURRENTS_AND_WINDS)],
        ..CHANGE
    }],
    at_end: &[Change { when: Trigger::Action(&[&APPLAUD_FOR_ME]), gives: &[own(&BY_CURRENTS_AND_WINDS)], ..CHANGE }],
    ..PIECE
};
static COURSE_BLAST: Action = Action {
    label: "Outro - The Course is Set! (S2 Blast)",
    kind: Some(BASIC),
    bullets: &[Bullet { at: At::Frame(3), commit: Some(0), mv: Some(44000.0), ..BULLET }],
    ..NORMAL_ATTACK
};
static COURSE_BLASTS: Gear = Gear {
    name: "Brant S2: The Course is Set!",
    max_stacks: 2,
    duration: Duration::Frames(60 * 20),
    on_cast: Some(|f| {
        if f.takes_time() && f.casting(Cast::Skill) {
            let brant = f.member_of(&BRANT_RESONATOR);
            f.queue_on(brant, &COURSE_BLAST);
            f.remove(&COURSE_BLASTS, 1);
        }
    }),
    ..BUFF
};
static S2: Gear = Gear {
    name: "Brant S2: For Smiles and Cheers",
    stats: &[(CritRate, 30.0, ANY)],
    when: Trigger::Any(&[Trigger::Action(MIDAIR_ATTACKS), Trigger::Action(&[&RETURNED_FROM_ASHES])]),
    at_cast: &[Change {
        when: Trigger::Action(&[&THE_COURSE_IS_SET]),
        gives: &[next(&COURSE_BLASTS), next(&COURSE_BLASTS)],
        ..CHANGE
    }],
    ..PIECE
};
static S3: Gear = Gear {
    name: "Brant S3: Through Storms I Sail",
    stats: &[(MulMv, 42.0, ANY)],
    when: Trigger::Action(&[&RETURNED_FROM_ASHES, &ASHES_BLAST]),
    ..PIECE
};
static S4: Gear = Gear { name: "Brant S4: To Freedom I Sing", ..PIECE };
static ACTORS_STAGE: Gear = Gear {
    name: "Brant S5: All the World's an Actor's Stage",
    duration: Duration::Frames(60 * 10),
    stats: &[(DmgBonus, 15.0, BASIC)],
    ..BUFF
};
static S5: Gear = Gear {
    name: "Brant S5: All the World's an Actor's Stage",
    after_hit: &[Change { when: Trigger::Type(&[BASIC]), gives: &[own(&ACTORS_STAGE)], ..CHANGE }],
    ..PIECE
};
static ASHES_BLAST: Action = Action {
    label: "Forte - Returned from Ashes (S6 Blast)",
    kind: Some(BASIC),
    node: Node::Forte,
    bullets: &[Bullet { mv: Some(56661.0), ..BULLET }],
    ..BRANT_ACTION
};
static S6: Gear = Gear {
    name: "Brant S6: All the World's a Captain's Carnevale",
    stats: &[(MulMv, 30.0, ANY)],
    when: Trigger::Action(MIDAIR_ATTACKS),
    ..PIECE
};

static MATRIX: Gear = Gear { name: "Brant: Matrix Buff", stats: matrix_stats!(25.0), ..PIECE };
static TALENTS: Gear =
    Gear { name: "Brant: Talents", stats: &[(CritRate, 8.0, ANY), (BonusAtk, 11.9999997, ANY)], ..PIECE };
static BRANT_RESONATOR: Resonator = Resonator {
    id: 1206,
    name: "Brant",
    element: FUSION,
    weapon: WeaponType::Sword,
    body: Body::MaleXL,
    stats: &[(BaseHp, 11675.0, ANY), (BaseAtk, 375.0, ANY), (BaseDef, 1307.7754, ANY)],
    gear: Gear {
        name: "Brant",
        at_start: &[Change { gives: &[own(&THEATRICAL_MOMENT)], ..CHANGE }],
        on_cast: Some(|f| {
            if !f.is_held(&INTERLUDE_APPLAUSE) {
                return;
            }
            if f.runs_any(MIDAIR_ATTACKS) {
                f.revoke(&INTERLUDE_APPLAUSE);
            } else {
                f.chain_as(MA1_FLIP.press());
            }
        }),
        at_end: &[Change {
            when: Trigger::If(|f| f.me().position == GROUNDED),
            takes: &[own(&INTERLUDE_APPLAUSE)],
            ..CHANGE
        }],
        ..PIECE
    },
    talent: &TALENTS,
    matrix: Some(&MATRIX),
    inherents: [&INHERENT_1, &INHERENT_2],
    max_energy: 17500.0,
    max_forte: [10000.0, 0.0, 0.0],
    actions: &[
        &APPLAUD_FOR_ME,
        &THE_COURSE_IS_SET,
        &ANCHORS_AWEIGH,
        &TO_THE_HORIZON,
        &RETURNED_FROM_ASHES,
        &BA1,
        &BA1_SWAP_IN,
        &BA2,
        &BA3,
        &BA4,
        &HA,
        &RHAPSODIC_RIFF,
        &DC,
        &PLUNGE,
        &MA1,
        &MA1_SWAP_IN,
        &MA1_CHARGED,
        &MA2,
        &MA2_CHARGED,
        &MA3,
        &MA4,
        &MA1_FLIP,
        &MA2_FLIP,
        &MA3_FLIP,
        &BREAK,
    ],
    ..RESONATOR
};

const BRANT_BUILD: Loadout = Loadout {
    resonator: &BRANT_RESONATOR,
    weapons: &[&UNFLICKERING_VALOR, &EMERALD_OF_GENESIS, &LASER_SHEARER, from_ref(&BLOODPACTS_PLEDGE[4]), &LUMINGLOSS],
    sets: &[five(&DRAGON_OF_DIRGE_MAINSLOT, &TIDEBREAKING), five(&NM_INFERNO_RIDER_MAINSLOT, &MOLTEN_RIFT)],
    mainstats: || main_options(&[Main::CR4, Main::CD4, Main::ER3, Main::Fusion3, Main::ATK1]),
    substats: || substats([Sub::CritDmg, Sub::CritRate, Sub::Er, Sub::Basic, Sub::AtkPct, Sub::FlatAtk]),
    high_substats: || {
        high_subs([Sub::CritRate, Sub::CritDmg, Sub::Er, Sub::Basic, Sub::AtkPct, Sub::FlatAtk, Sub::Liberation])
    },
    sequences: &[&S1, &S2, &S3, &S4, &S5, &S6],
    ..LOADOUT
};
pub static BRANT: Loadout = Loadout {
    id: 12061,
    rotations: |_| {
        vec![rotation![
            APPLAUD_FOR_ME,
            TO_THE_HORIZON,
            MA2_CHARGED,
            MA2_FLIP,
            MA3,
            MA3_FLIP,
            RETURNED_FROM_ASHES,
            THE_COURSE_IS_SET,
        ]]
    },
    ..BRANT_BUILD
};
pub static BRANT_MDPS: Loadout = Loadout {
    id: 12062,
    rotations: |_| {
        let main_dps = rotation![
            APPLAUD_FOR_ME,
            MA2.insta(),
            TO_THE_HORIZON,
            MA1_CHARGED,
            MA1_FLIP,
            MA2_CHARGED,
            MA2_FLIP,
            MA3,
            DRAGON_OF_DIRGE.insta().then(DODGE),
            NM_INFERNO_RIDER.insta().then(DODGE),
            MA3,
            MA3_FLIP,
            MA4,
            RETURNED_FROM_ASHES,
            THE_COURSE_IS_SET,
        ];
        let double_anchor = rotation![
            APPLAUD_FOR_ME.previsit(),
            MA2_CHARGED,
            MA2_FLIP,
            MA3.hit(1),
            DRAGON_OF_DIRGE.insta().then(DODGE),
            NM_INFERNO_RIDER.insta().then(DODGE),
            MA3,
            MA3_FLIP,
            MA4.commit(0),
            SWAP,
            APPLAUD_FOR_ME,
            MA2.insta(),
            RETURNED_FROM_ASHES,
            TO_THE_HORIZON,
            MA1,
            MA1_FLIP,
            MA2_CHARGED,
            MA2_FLIP,
            MA3,
            MA3_FLIP,
            MA4,
            RETURNED_FROM_ASHES,
            THE_COURSE_IS_SET,
        ];
        vec![main_dps, double_anchor]
    },
    ..BRANT_BUILD
};
