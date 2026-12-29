use crate::buffs;
use crate::buffs::B1206;
use crate::echoes::jinzhou::{MOLTEN_RIFT, NM_INFERNO_RIDER, NM_INFERNO_RIDER_MAINSLOT};
use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::rinascita::{DRAGON_OF_DIRGE, DRAGON_OF_DIRGE_MAINSLOT, TIDEBREAKING};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::matrix_stats;
use crate::solve::loadout::{LOADOUT, Loadout, five};
use crate::weapons::battlepass::LUMINGLOSS;
use crate::weapons::standard::{BLOODPACTS_PLEDGE_R5, EMERALD_OF_GENESIS, LASER_SHEARER};
use crate::weapons::sword::UNFLICKERING_VALOR;

const BASIC_ATTACK: Action = Action { input_priority: 1, ..ACTION };

static INTERLUDE_APPLAUSE: Effect = Effect {
    name: "Brant: Interlude Applause",
    rows: rows(&[buff(1206008001), buff(1206008002)]),
    lost_on_swap: true,
    ..BUFF
};
static APPLAUD_FOR_ME: Action = Action {
    label: "Applaud for Me!",
    plays: &[play(M1206, "1206400 AM_SkillQTE_F")],
    end_position: Midair,
    casts: &[(Forte1, 0.0)],
    bullets: &[Bullet { at: At::Hit(1), at_hit: &[Change { gives: &[own(&HEALS)], ..CHANGE }], ..BULLET }],
    effect: Effect { at_cast: &[Change { gives: &[own(&INTERLUDE_APPLAUSE)], ..CHANGE }], ..BUFF },
    ..ACTION
};
static THE_COURSE_IS_SET: Action = Action {
    label: "The Course is Set!",
    input: Input::SwapOut,
    cast: Cast::Outro,
    effect: Effect { at_cast: &[Change { gives: &[qte(&OUTRO_BUFF)], ..CHANGE }], ..BUFF },
    ..ACTION
};

static ANCHORS_AWEIGH: Action = Action {
    label: "Anchors Aweigh!",
    plays: &[play(M1206, "1206201 AM_Skill01")],
    cast_position: Grounded,
    end_position: Midair,
    ..ACTION
};
static TO_THE_HORIZON: Action = Action {
    label: "To the Horizon",
    plays: &[play(M1206, "1206300 AM_Burst_Fall")],
    end_position: Midair,
    effect: Effect { at_end: &[Change { gives: &[own(&AFLAME), own(&MY_MOMENT)], ..CHANGE }], ..BUFF },
    ..ACTION
};
static RETURNED_FROM_ASHES: Action = Action {
    label: "Returned from Ashes",
    node: Node::Forte,
    plays: &[play(M1206, "1206203 AM_Skill_DS01_Start"), play(M1206, "1206203 AM_Skill_DS01_End")],
    input_priority: 1,
    needs: &[Need::Least(Forte1, 10000.0)],
    end_position: Grounded,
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
    effect: Effect {
        on_cast: Some(|f| {
            if f.is_held(&S6) {
                f.queue(&ASHES_BLAST);
            }
        }),
        ..BUFF
    },
    ..ACTION
};
static HA: Action = Action {
    label: "Captain's Rhapsody",
    plays: &[play(M1206, "1206100 AM_Attack10_N")],
    cast_position: Grounded,
    ..ACTION
};
static DC: Action = Action { label: "Captain's Rhapsody", plays: &[play(M1206, "1206501 AM_LimitAttack01")], ..ACTION };
static PLUNGE: Action = Action {
    label: "Plunging Attack",
    input: Input::Skill,
    plays: &[play(M1206, "1206200 AM_Skill_DS00_End midair")],
    cast_position: Midair,
    end_position: Grounded,
    ..ACTION
};

const MIDAIR_ATTACK: Action = Action { cast_position: Midair, ..BASIC_ATTACK };
const FLIP: Action = Action { input_priority: 0, ..MIDAIR_ATTACK };
static MA1: Action = Action {
    label: "Captain's Rhapsody 1",
    plays: &[play(M1206, "1206010 AM_SwAttack01_Pre_Sec01 midair"), play(M1206, "1206010 AM_SwAttack01_Pre_Sec02")],
    input_priority: 0,
    ..MIDAIR_ATTACK
};
static MA1_SWAP_IN: Action = Action { cast_position: Midair, ..on_input(&MA1, Input::SwapIn) };
// Never valid: the missed-Grapple branch
// static MA_SLASH: Action = Action {
//     label: "Captain's Rhapsody 1 Slash",
//     node: Node::Normal,
//     cast_priority: 2,
//     bullets: &[
//         Bullet { mv: Some(2817.0), gives: SLASH_GIVES, ..BULLET },
//         Bullet { mv: Some(2817.0), gives: SLASH_GIVES, ..BULLET },
//         Bullet { mv: Some(2817.0), gives: SLASH_GIVES, ..BULLET },
//     ],
//     ..MIDAIR_ATTACK
// };
// const SLASH_GIVES: &[(Kind, f64)] = &[(Energy, 42.0), (Concerto, 84.0), (Offtune, 1333.0)];
static MA1_CHARGED: Action = Action {
    label: "Captain's Rhapsody 1 (Charged)",
    plays: &[
        play(M1206, "1206010 AM_SwAttack01_Pre_Sec01 midair"),
        play(M1206, "1206010 AM_SwAttack01_Pre_Sec02"),
        play(M1206, "1206010 AM_SwAttack01_R"),
    ],
    input: Input::BasicHold,
    input_priority: 0,
    ..MIDAIR_ATTACK
};
static MA1_FLIP: Action = Action {
    label: "Captain's Rhapsody 1 (Flip)",
    input: Input::Auto,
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
    input: Input::BasicHold,
    after: &[&MA1_FLIP],
    ..MIDAIR_ATTACK
};
static MA2_FLIP: Action = Action {
    label: "Captain's Rhapsody 2 (Flip)",
    input: Input::Auto,
    plays: &[play(M1206, "1206020 AM_SwAttack02_F").alone()],
    after: &[&MA2, &MA2_CHARGED],
    ..FLIP
};
static MA3: Action = Action {
    label: "Captain's Rhapsody 3",
    plays: &[play(M1206, "1206030 AM_SwAttack03_Pre")],
    after: &[&MA2_FLIP],
    ..MIDAIR_ATTACK
};
static MA3_FLIP: Action = Action {
    label: "Captain's Rhapsody 3 (Flip)",
    input: Input::Auto,
    plays: &[play(M1206, "1206030 AM_SwAttack03_F midair").alone()],
    after: &[&MA3],
    ..FLIP
};
static MA4: Action = Action {
    label: "Captain's Rhapsody 4",
    plays: &[play(M1206, "1206040 AM_SwAttack_DS01_Start")],
    after: &[&MA3_FLIP],
    end_position: Grounded,
    ..MIDAIR_ATTACK
};

static BA1: Action = Action {
    label: "Captain's Rhapsody 1",
    plays: &[play(M1206, "1206001 AM_Attack01")],
    cast_position: Grounded,
    input_priority: 0,
    ..BASIC_ATTACK
};
static BA1_SWAP_IN: Action = Action { cast_position: Grounded, ..on_input(&BA1, Input::SwapIn) };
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
    after: &[&BA3, &DC],
    ..BASIC_ATTACK
};
static RHAPSODIC_RIFF: Action = Action {
    label: "Rhapsodic Riff",
    input: Input::BasicHold,
    plays: &[play(M1206, "1206101 AM_Attack10_L")],
    input_priority: 1,
    after: &[&BA2, &BA4],
    cast_position: Grounded,
    ..ACTION
};
static RHAPSODIC_RIFF_AFTER_MIDAIR: Action =
    Action { after: &[&MA4], cast_position: Grounded, ..on_input(&RHAPSODIC_RIFF, Input::Basic) };
static BREAK: Action = Action { end_position: Midair, ..tune_break(90, 70, SWORD_BREAK) };

const MIDAIR_ATTACKS: &[&Action] =
    &[&MA1, &MA1_CHARGED, &MA2, &MA2_CHARGED, &MA3, &MA1_FLIP, &MA2_FLIP, &MA3_FLIP, &MA4];

static AFLAME: Effect = Effect {
    name: "Brant: Aflame",
    rows: rows(&[buff(1206000300)]),
    duration: B1206.lasts(1206000300),
    on_hit: Some(|f| {
        if let (Node::Normal | Node::Skill, Some(hit)) = (f.press.action.node(), f.hit()) {
            f.gain(&[(Forte1, hit.gives[Forte1])]);
        }
    }),
    lost_at_end: Trigger::Action(&[&RETURNED_FROM_ASHES]),
    lost_with_it: &[&MY_MOMENT],
    ..BUFF
};
static THEATRICAL_MOMENT: Effect = Effect {
    name: "Brant: Theatrical Moment",
    rows: rows(&[buff(1206000400)]),
    converts: &[Convert {
        when: Trigger::Not(&Trigger::Held(&AFLAME)),
        over: 150.0,
        per: 12.0,
        most: 1560.0,
        to: (FlatAtk, ANY),
        ..CONVERT
    }],
    ..BUFF
};
static MY_MOMENT: Effect = Effect {
    name: "Brant: \"My\" Moment",
    rows: rows(&[buff(1206000401)]),
    converts: &[Convert { over: 150.0, per: 20.0, most: 2600.0, to: (FlatAtk, ANY), ..CONVERT }],
    ..BUFF
};
static OUTRO_BUFF: Effect = Effect { name: "Brant: Outro", ..buffs!(B1206, 2002202811, 2002202812) };

static INHERENT_1: Effect = Effect { name: "Inherent: Trial by Fire and Tide", ..B1206.buff(1206000700).worn() };
static INHERENT_2: Effect = Effect {
    name: "Inherent: Voyager's Blaze",
    rows: rows(&[buff(1206990010), buff(1206000111), buff(1206000112), buff(1206000113), buff(1206000114)]),
    stats: &[(HealingBonus, 20.0, ANY)],
    ..PIECE
};

static BY_CURRENTS_AND_WINDS: Effect = Effect { name: "Brant S1: By Currents and Winds", ..B1206.buff(1206999013) };
static S1: Effect = Effect {
    name: "Brant S1: By Currents and Winds",
    rows: rows(&[buff(1206999010)]),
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
    plays: &[play(M1206, "bullet 2002202815").apart()],
    ..ACTION
};
static COURSE_BLAST_GAP: Effect =
    Effect { rows: rows(&[buff(2002202814)]), duration: Duration::Time(B1206.cooldown(2002202814)), ..BUFF };
static COURSE_BLASTS: Effect = Effect {
    name: "Brant S2: The Course is Set!",
    rows: rows(&[buff(2002202814)]),
    max_stacks: 2,
    duration: B1206.lasts(2002202814),
    on_after_hit: Some(|f| {
        if f.casting(Cast::Skill) && !f.is_held(&COURSE_BLAST_GAP) {
            let brant = f.member_of(&BRANT_RESONATOR);
            f.queue_on(brant, &COURSE_BLAST);
            f.apply(&COURSE_BLAST_GAP, 1);
            f.remove(&COURSE_BLASTS, 1);
        }
    }),
    ..BUFF
};
static S2: Effect = Effect {
    name: "Brant S2: For Smiles and Cheers",
    when: Trigger::Any(&[Trigger::Action(MIDAIR_ATTACKS), Trigger::Action(&[&RETURNED_FROM_ASHES])]),
    at_cast: &[Change {
        when: Trigger::Action(&[&THE_COURSE_IS_SET]),
        gives: &[next(&COURSE_BLASTS), next(&COURSE_BLASTS)],
        ..CHANGE
    }],
    ..B1206.buff(1206999021).worn()
};
static S3: Effect = Effect {
    name: "Brant S3: Through Storms I Sail",
    when: Trigger::Action(&[&RETURNED_FROM_ASHES]),
    ..B1206.buff(sequence(3)).worn()
};
static S4: Effect = Effect { name: "Brant S4: To Freedom I Sing", ..PIECE };
static ACTORS_STAGE: Effect = Effect { name: "Brant S5: All the World's an Actor's Stage", ..B1206.buff(1206999052) };
static S5: Effect = Effect {
    name: "Brant S5: All the World's an Actor's Stage",
    rows: rows(&[buff(1206999051)]),
    after_hit: &[Change { when: Trigger::Type(&[BASIC]), gives: &[own(&ACTORS_STAGE)], ..CHANGE }],
    ..PIECE
};
const ASHES_S6_PLAY: Play = play(M1206, "1206203 AM_Skill_DS01_End 共鸣6");
const ASHES_BLAST_PLAY: Play = Play { hits: &[ASHES_S6_PLAY.hits[3]], ..ASHES_S6_PLAY };
static ASHES_BLAST: Action = Action {
    label: "Forte - Returned from Ashes (S6 Blast)",
    node: Node::Forte,
    plays: &[ASHES_BLAST_PLAY.apart()],
    ..ACTION
};
static S6: Effect = Effect {
    name: "Brant S6: All the World's a Captain's Carnevale",
    when: Trigger::Action(MIDAIR_ATTACKS),
    ..B1206.buff(sequence(6)).worn()
};

static MATRIX: Effect =
    Effect { name: "Brant: Matrix Buff", rows: rows(&[buff(9102000101)]), stats: matrix_stats!(25.0), ..PIECE };
static BRANT_RESONATOR: Resonator = Resonator {
    effect: Effect {
        name: "Brant",
        at_start: &[Change { gives: &[own(&THEATRICAL_MOMENT)], ..CHANGE }],
        on_cast: Some(|f| {
            let goes_on = f.runs_any(MIDAIR_ATTACKS) || f.runs_any(&[&PLUNGE, &RETURNED_FROM_ASHES]);
            if f.me().position == Midair && !goes_on {
                if [&MA1_FLIP, &MA2, &MA2_CHARGED].iter().any(|press| f.after(press)) {
                    f.chain_as(MA1_FLIP.press());
                } else if [&MA2_FLIP, &MA3].iter().any(|press| f.after(press)) {
                    f.chain_as(MA2_FLIP.press());
                } else if !f.runs(&TO_THE_HORIZON) && [&MA3_FLIP, &MA4].iter().any(|press| f.after(press)) {
                    f.chain_as(MA3_FLIP.press());
                }
            }
            if !f.is_held(&INTERLUDE_APPLAUSE) {
                return;
            }
            if f.runs_any(MIDAIR_ATTACKS) || f.runs(&PLUNGE) {
                f.revoke(&INTERLUDE_APPLAUSE);
            } else {
                f.chain_as(MA1_FLIP.press());
            }
        }),
        at_end: &[Change {
            when: Trigger::If(|f| f.me().position == Grounded),
            takes: &[own(&INTERLUDE_APPLAUSE)],
            ..CHANGE
        }],
        ..PIECE
    },
    matrix: Some(&MATRIX),
    ..resonator!(1206, "Brant")
};

const BRANT_BUILD: Loadout = Loadout {
    resonator: &BRANT_RESONATOR,
    weapons: &[&UNFLICKERING_VALOR, &EMERALD_OF_GENESIS, &LASER_SHEARER, &BLOODPACTS_PLEDGE_R5, &LUMINGLOSS],
    sets: &[five(&DRAGON_OF_DIRGE_MAINSLOT, &TIDEBREAKING), five(&NM_INFERNO_RIDER_MAINSLOT, &MOLTEN_RIFT)],
    mainstats: || main_options(&[Main::CR4, Main::CD4, Main::ER3, Main::Fusion3, Main::ATK1]),
    substats: || substats([Sub::CritDmg, Sub::CritRate, Sub::Er, Sub::Basic, Sub::AtkPct, Sub::FlatAtk]),
    high_substats: || {
        high_subs([Sub::CritRate, Sub::CritDmg, Sub::Er, Sub::Basic, Sub::AtkPct, Sub::FlatAtk, Sub::Liberation])
    },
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
