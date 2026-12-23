use crate::echoes::jinzhou::{NM_MEPHIS, NM_MEPHIS_MAINSLOT, VOID_THUNDER};
use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::matrix_stats;
use crate::solve::loadout::{LOADOUT, Loadout, five};
use crate::weapons::battlepass::{AETHER_STRIKE, STONARD};
use crate::weapons::gauntlet::{IUNO_SIG, VERITYS_HANDLE};
use crate::weapons::standard::{ABYSS_SURGES, PULSATION_BRACER};

const XLY_ACTION: Action = Action { element: ELECTRO, scaling: Scaling::Atk, ..ACTION };
const BASIC_ATTACK: Action = Action { cast: Cast::Basic, input_priority: 1, ..XLY_ACTION };

static INTUITION: Gear =
    Gear { name: "Xiangli Yao: Intuition", max_stacks: 3, duration: Duration::Frames(60 * 24), ..BUFF };

static BA1: Action = Action {
    label: "Probe 1",
    plays: &[play(M1305, "1305001 AM_Attack01")],
    cast_position: Grounded,
    lacks: &[&INTUITION],
    input_priority: 0,
    ..BASIC_ATTACK
};
static BA2: Action =
    Action { label: "Probe 2", plays: &[play(M1305, "1305002 AM_Attack02")], after: &[&BA1], ..BASIC_ATTACK };
static BA2_SWAP_IN: Action = Action { cast_position: Grounded, lacks: &[&INTUITION], ..on_input(&BA2, Input::SwapIn) };
static BA3: Action =
    Action { label: "Probe 3", plays: &[play(M1305, "1305003 AM_Attack03")], after: &[&BA2], ..BASIC_ATTACK };
static BA4: Action =
    Action { label: "Probe 4", plays: &[play(M1305, "1305004 AM_Attack04")], after: &[&BA3], ..BASIC_ATTACK };
static BA5: Action =
    Action { label: "Probe 5", plays: &[play(M1305, "1305005 AM_Attack05")], after: &[&BA4], ..BASIC_ATTACK };
static HA: Action =
    Action { label: "Probe", cast: Cast::Heavy, plays: &[play(M1305, "1305021 AM_Attack11")], ..XLY_ACTION };
const MA_DEF: Action = Action {
    label: "Probe Plunge",
    cast: Cast::Basic,
    plays: &[play(M1305, "1305043 AM_AirAttack_End midair")],
    cast_position: Midair,
    end_position: Grounded,
    ..XLY_ACTION
};
static MA: Action = MA_DEF;
static MA_SWAP_IN: Action = Action { input: Input::SwapIn, form_of: Some(&MA), ..MA_DEF };
static DC: Action = Action {
    label: "Probe",
    cast: Cast::DodgeCounter,
    plays: &[play(M1305, "1305020 AM_Attack05_LimitDodge")],
    ..XLY_ACTION
};
static DEDUCTION: Action =
    Action { label: "Deduction", cast: Cast::Skill, plays: &[play(M1305, "1305051 AM_Skill01_Ground")], ..XLY_ACTION };
static DECIPHER: Action = Action {
    label: "Decipher",
    cast: Cast::Skill,
    node: Node::Forte,
    plays: &[play(M1305, "1305052 AM_Skill02_Air")],
    needs: &[Need::Least(Forte1, 100.0)],
    end_position: Midair,
    ..XLY_ACTION
};

static COGITATION_MODEL: Action = Action {
    label: "Cogitation Model",
    cast: Cast::Liberation,
    plays: &[play(M1305, "1305061 AM_Burst01")],
    gear: Gear { on_cast: Some(|f| f.hold(&INTUITION, 3)), ..BUFF },
    ..XLY_ACTION
};
const PIVOT: Action = Action { node: Node::Liberation, holds: &[&INTUITION], ..BASIC_ATTACK };
const PIVOT1_DEF: Action = Action {
    label: "Pivot: Impale 1",
    plays: &[play(M1305, "1305011 AM_Attack03_Pro")],
    bullets: &[Bullet { at: At::Hit(1), gives: &[(Forte2, 1.0)], ..BULLET }],
    cast_position: Grounded,
    input_priority: 0,
    ..PIVOT
};
static PIVOT1: Action = PIVOT1_DEF;
static PIVOT1_SWAP_IN: Action = Action { input: Input::SwapIn, form_of: Some(&PIVOT1), ..PIVOT1_DEF };
static PIVOT2: Action =
    Action { label: "Pivot: Impale 2", plays: &[play(M1305, "1305012 AM_Attack04_Pro")], after: &[&PIVOT1], ..PIVOT };
static PIVOT3: Action = Action {
    label: "Pivot: Impale 3",
    plays: &[play(M1305, "1305013 AM_Attack05_Pro")],
    bullets: &[Bullet { at: At::Hit(2), gives: &[(Forte2, 2.0)], ..BULLET }],
    after: &[&PIVOT2],
    ..PIVOT
};
static DIVERGENCE: Action = Action {
    label: "Divergence",
    cast: Cast::Skill,
    plays: &[play(M1305, "1305031 AM_Attack12")],
    end_position: Midair,
    ..PIVOT
};
static UNFATHOMED: Action = Action {
    label: "Unfathomed",
    cast: Cast::DodgeCounter,
    node: Node::Liberation,
    plays: &[play(M1305, "1305020 AM_Attack12_LimitDodge")],
    bullets: &[Bullet { at: At::Hit(3), gives: &[(Forte2, 2.0)], ..BULLET }],
    input_priority: 11,
    holds: &[&INTUITION],
    ..XLY_ACTION
};
static LAW_OF_REIGNS: Action = Action {
    label: "Law of Reigns",
    cast: Cast::Skill,
    node: Node::Forte,
    plays: &[play(M1305, "1305053 AM_Skill02_Ground_Spec")],
    input_priority: 2,
    needs: &[Need::Least(Forte2, 5.0)],
    holds: &[&INTUITION],
    gear: Gear { at_cast: &[Change { takes: &[own(&INTUITION).n(1)], ..CHANGE }], ..BUFF },
    ..XLY_ACTION
};
static REVAMP: Action = Action {
    label: "Revamp",
    node: Node::Forte,
    plays: &[play(M1305, "1305044 AM_AirAttack_Start_Pro"), play(M1305, "1305044 AM_AirAttack_End_Pro midair")],
    bullets: &[Bullet { at: At::Hit(6), gives: &[(Forte2, 3.0)], ..BULLET }],
    after: &[&DECIPHER, &DIVERGENCE],
    cast_position: Midair,
    end_position: Grounded,
    ..BASIC_ATTACK
};
const LAW_S1_PLAY: Play = play(M1305, "1305053 AM_Skill02_Ground_Spec 共鸣1");
const MATRIX_HITS: &[Hit] = LAW_S1_PLAY.hits;
const MATRICES_PLAY: Play = Play {
    hits: &[MATRIX_HITS[4], MATRIX_HITS[5], MATRIX_HITS[7], MATRIX_HITS[8], MATRIX_HITS[9], MATRIX_HITS[10]],
    ..LAW_S1_PLAY
};
static CONVOLUTION_MATRICES: Action = Action {
    label: "Forte Skill - Convolution Matrices (S1)",
    node: Node::Forte,
    plays: &[MATRICES_PLAY.apart()],
    ..XLY_ACTION
};

static PRINCIPLE: Action =
    Action { label: "Principle", cast: Cast::Intro, plays: &[play(M1305, "1305081 AM_SkillQTE")], ..XLY_ACTION };
static CHAIN_RULE: Action = Action {
    label: "Chain Rule",
    cast: Cast::Outro,
    gear: Gear { at_cast: &[Change { gives: &[qte(&XLY_OUTRO).n(3)], ..CHANGE }], ..BUFF },
    ..XLY_ACTION
};
const LASER: Action = Action { label: "Outro - Chain Rule (Laser)", field: true, ..XLY_ACTION };
static CHAIN_RULE_LASER: Action = Action { plays: &[play(M1305, "bullet 1305090002").apart()], ..LASER };
static CHAIN_RULE_LASER_S5: Action = Action { plays: &[play(M1305, "bullet 1305090012").apart()], ..LASER };
static LASER_GAP: Gear = Gear { duration: Duration::Frames(60 * 2), ..BUFF };
static XLY_OUTRO: Gear = Gear {
    name: "Xiangli Yao: Outro",
    max_stacks: 3,
    duration: Duration::Frames(60 * 8),
    on_dealt: Some(|f| {
        if f.casting(Cast::Basic) && !f.is_held(&LASER_GAP) {
            let xiangli_yao = f.member_of(&XIANGLI_YAO_RESONATOR);
            f.queue_on(xiangli_yao, if f.holds(xiangli_yao, &S5) { &CHAIN_RULE_LASER_S5 } else { &CHAIN_RULE_LASER });
            f.apply(&LASER_GAP, 1);
            f.remove(&XLY_OUTRO, 1);
        }
    }),
    ..BUFF
};

static KNOWING: Gear = Gear {
    name: "Inherent: Knowing",
    max_stacks: 4,
    duration: Duration::Frames(60 * 8),
    stats: &[(DmgBonus, 5.0, ELECTRO)],
    per_stack: true,
    ..BUFF
};
static INHERENT_1: Gear = Gear {
    name: "Inherent: Knowing",
    grants: &[Change { when: Trigger::Cast(&[Cast::Skill]), gives: &[own(&KNOWING)], ..CHANGE }],
    ..PIECE
};
static INHERENT_2: Gear = Gear { name: "Inherent: Focus", ..PIECE };

static S1: Gear = Gear {
    name: "Xiangli Yao S1: Prodigy of Protégés",
    at_cast: &[Change { when: Trigger::Action(&[&LAW_OF_REIGNS]), plays: &[&CONVOLUTION_MATRICES], ..CHANGE }],
    ..PIECE
};
static S2: Gear = Gear {
    name: "Xiangli Yao S2: Traces of Predecessors",
    at_cast: &[Change {
        when: Trigger::Any(&[Trigger::Cast(&[Cast::Skill]), Trigger::Action(&[&COGITATION_MODEL])]),
        gives: &[own(&TRACES_OF_PREDECESSORS)],
        ..CHANGE
    }],
    ..PIECE
};
static TRACES_OF_PREDECESSORS: Gear = Gear {
    name: "Xiangli Yao S2: Traces of Predecessors",
    duration: Duration::Frames(60 * 8),
    stats: &[(CritDmg, 30.0, ANY)],
    ..BUFF
};
static S3: Gear = Gear {
    name: "Xiangli Yao S3: Ruins of Ancient",
    grants: &[Change { when: Trigger::Action(&[&COGITATION_MODEL]), gives: &[own(&RUINS_OF_ANCIENT).n(5)], ..CHANGE }],
    ..PIECE
};
const RUINS_PAYS: Trigger = Trigger::Action(&[&DECIPHER, &DEDUCTION, &DIVERGENCE, &LAW_OF_REIGNS]);
static RUINS_OF_ANCIENT: Gear = Gear {
    name: "Xiangli Yao S3: Ruins of Ancient",
    max_stacks: 5,
    duration: Duration::Frames(60 * 24),
    stats: &[(DmgBonus, 63.0, ANY)],
    when: RUINS_PAYS,
    at_end: &[Change { when: RUINS_PAYS, takes: &[own(&RUINS_OF_ANCIENT).n(1)], ..CHANGE }],
    ..BUFF
};
static S4: Gear = Gear {
    name: "Xiangli Yao S4: Vessel of Rebirth",
    grants: &[Change { when: Trigger::Action(&[&COGITATION_MODEL]), gives: &[team(&VESSEL_OF_REBIRTH)], ..CHANGE }],
    ..PIECE
};
static VESSEL_OF_REBIRTH: Gear = Gear {
    name: "Xiangli Yao S4: Vessel of Rebirth",
    duration: Duration::Frames(60 * 30),
    stats: &[(DmgBonus, 25.0, LIBERATION)],
    ..BUFF
};
static S5: Gear = Gear {
    name: "Xiangli Yao S5: End of Stars",
    stats: &[(MulMv, 100.0, ANY)],
    when: Trigger::Action(&[&COGITATION_MODEL]),
    ..PIECE
};
static S6: Gear = Gear {
    name: "Xiangli Yao S6: Solace of the Ordinary",
    stats: &[(MulMv, 76.0, ANY)],
    when: Trigger::Action(&[&LAW_OF_REIGNS, &CONVOLUTION_MATRICES]),
    ..PIECE
};

static MATRIX: Gear = Gear { name: "Xiangli Yao: Matrix Buff", stats: matrix_stats!(25.0), ..PIECE };
pub static XIANGLI_YAO_RESONATOR: Resonator = Resonator {
    id: 1305,
    name: "Xiangli Yao",
    gear: Gear { name: "Xiangli Yao", ..PIECE },
    matrix: Some(&MATRIX),
    inherents: [&INHERENT_1, &INHERENT_2],
    actions: &[
        &BA1,
        &BA2,
        &BA2_SWAP_IN,
        &BA3,
        &BA4,
        &BA5,
        &HA,
        &MA,
        &MA_SWAP_IN,
        &DC,
        &DEDUCTION,
        &DECIPHER,
        &COGITATION_MODEL,
        &PIVOT1,
        &PIVOT1_SWAP_IN,
        &PIVOT2,
        &PIVOT3,
        &UNFATHOMED,
        &DIVERGENCE,
        &LAW_OF_REIGNS,
        &REVAMP,
        &PRINCIPLE,
        &CHAIN_RULE,
    ],
    ..RESONATOR
};

pub static XIANGLI_YAO: Loadout = Loadout {
    id: 13051,
    resonator: &XIANGLI_YAO_RESONATOR,
    weapons: &[&IUNO_SIG, &PULSATION_BRACER, &VERITYS_HANDLE, &ABYSS_SURGES, &STONARD, &AETHER_STRIKE],
    sets: &[five(&NM_MEPHIS_MAINSLOT, &VOID_THUNDER)],
    mainstats: || main_options(&[Main::CR4, Main::CD4, Main::ATK3, Main::Electro3, Main::ATK1]),
    substats: || substats([Sub::CritDmg, Sub::CritRate, Sub::AtkPct, Sub::Liberation, Sub::FlatAtk, Sub::Skill]),
    high_substats: || {
        high_subs([Sub::CritRate, Sub::CritDmg, Sub::AtkPct, Sub::Liberation, Sub::FlatAtk, Sub::Skill, Sub::Basic])
    },
    rotations: |_| {
        vec![rotation![
            PRINCIPLE,
            COGITATION_MODEL,
            DIVERGENCE,
            REVAMP,
            LAW_OF_REIGNS,
            PIVOT1,
            PIVOT2,
            PIVOT3,
            LAW_OF_REIGNS,
            DIVERGENCE,
            REVAMP,
            LAW_OF_REIGNS,
            NM_MEPHIS.insta(),
            CHAIN_RULE,
        ]]
    },
    sequences: &[&S1, &S2, &S3, &S4, &S5, &S6],
    ..LOADOUT
};
