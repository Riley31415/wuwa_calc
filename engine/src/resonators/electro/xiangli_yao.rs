use crate::buffs::B1305;
use crate::echoes::jinzhou::{NM_MEPHIS, NM_MEPHIS_MAINSLOT, VOID_THUNDER};
use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::matrix_stats;
use crate::solve::loadout::{LOADOUT, Loadout, five};
use crate::weapons::battlepass::{AETHER_STRIKE, STONARD};
use crate::weapons::gauntlet::{IUNO_SIG, VERITYS_HANDLE};
use crate::weapons::standard::{ABYSS_SURGES, PULSATION_BRACER};

const BASIC_ATTACK: Action = Action { input_priority: 1, ..ACTION };

static INTUITION: Effect = Effect {
    name: "Xiangli Yao: Intuition",
    rows: rows(&[buff(1305003001), buff(1305061100), buff(1305061200)]),
    max_stacks: 3,
    duration: B1305.lasts(1305003001),
    at_cast: &[Change { when: Trigger::Action(&[&LAW_OF_REIGNS]), takes: &[own(&INTUITION).n(1)], ..CHANGE }],
    ..BUFF
};

static BA1: Action = Action {
    label: "Probe 1",
    plays: &[play(M1305, "1305001 AM_Attack01")],
    cast_position: Grounded,
    lacks: &[&INTUITION],
    input_priority: 0,
    ..BASIC_ATTACK
};
static BA2: Action = Action {
    label: "Probe 2",
    plays: &[play(M1305, "1305002 AM_Attack02")],
    after: &[&BA1, &HA, &PRINCIPLE],
    ..BASIC_ATTACK
};
static BA2_SWAP_IN: Action = Action { cast_position: Grounded, lacks: &[&INTUITION], ..on_input(&BA2, Input::SwapIn) };
static BA3: Action =
    Action { label: "Probe 3", plays: &[play(M1305, "1305003 AM_Attack03")], after: &[&BA2], ..BASIC_ATTACK };
static BA4: Action = Action {
    label: "Probe 4",
    plays: &[play(M1305, "1305004 AM_Attack04")],
    after: &[&BA3],
    in_window: true,
    ..BASIC_ATTACK
};
static BA5: Action =
    Action { label: "Probe 5", plays: &[play(M1305, "1305005 AM_Attack05")], after: &[&BA4], ..BASIC_ATTACK };
static HA: Action = Action {
    label: "Probe",
    plays: &[play(M1305, "1305021 AM_Attack11")],
    cast_position: Grounded,
    lacks: &[&INTUITION],
    ..ACTION
};
static MA: Action = Action {
    label: "Probe Plunge",
    plays: &[play(M1305, "1305043 AM_AirAttack_End midair")],
    cast_position: Midair,
    end_position: Grounded,
    also: &[Input::SwapIn],
    ..ACTION
};
static DC: Action = Action { label: "Probe", plays: &[play(M1305, "1305020 AM_Attack05_LimitDodge")], ..ACTION };
static DEDUCTION: Action = Action {
    label: "Deduction",
    plays: &[play(M1305, "1305051 AM_Skill01_Ground")],
    lacks: &[&INTUITION],
    cast_position: Grounded,
    ..ACTION
};
static DECIPHER: Action = Action {
    label: "Decipher",
    node: Node::Forte,
    plays: &[play(M1305, "1305052 AM_Skill02_Air")],
    input_priority: 1,
    lacks: &[&INTUITION],
    needs: &[Need::Least(Forte1, 100.0)],
    end_position: Midair,
    cast_position: Grounded,
    ..ACTION
};

static COGITATION_MODEL: Action = Action {
    label: "Cogitation Model",
    plays: &[play(M1305, "1305061 AM_Burst01")],
    effect: Effect { on_cast: Some(|f| f.hold(&INTUITION, 3)), ..BUFF },
    cast_position: Grounded,
    ..ACTION
};
const PIVOT: Action = Action { node: Node::Liberation, holds: &[&INTUITION], ..BASIC_ATTACK };
static PIVOT1: Action = Action {
    label: "Pivot: Impale 1",
    plays: &[play(M1305, "1305011 AM_Attack03_Pro")],
    bullets: &[Bullet { at: At::Hit(1), gives: &[(Forte2, 1.0)], ..BULLET }],
    cast_position: Grounded,
    input_priority: 0,
    also: &[Input::SwapIn],
    ..PIVOT
};
static PIVOT2: Action = Action {
    label: "Pivot: Impale 2",
    plays: &[play(M1305, "1305012 AM_Attack04_Pro")],
    after: &[&PIVOT1, &UNFATHOMED],
    ..PIVOT
};
static PIVOT3: Action = Action {
    label: "Pivot: Impale 3",
    plays: &[play(M1305, "1305013 AM_Attack05_Pro")],
    bullets: &[Bullet { at: At::Hit(2), gives: &[(Forte2, 2.0)], ..BULLET }],
    after: &[&PIVOT2],
    ..PIVOT
};
static DIVERGENCE: Action = Action {
    label: "Divergence",
    plays: &[play(M1305, "1305031 AM_Attack12")],
    end_position: Midair,
    cast_position: Grounded,
    ..PIVOT
};
static UNFATHOMED: Action = Action {
    label: "Unfathomed",
    node: Node::Liberation,
    plays: &[play(M1305, "1305020 AM_Attack12_LimitDodge")],
    bullets: &[Bullet { at: At::Hit(3), gives: &[(Forte2, 2.0)], ..BULLET }],
    input_priority: 11,
    holds: &[&INTUITION],
    ..ACTION
};
static LAW_OF_REIGNS: Action = Action {
    label: "Law of Reigns",
    node: Node::Forte,
    plays: &[play(M1305, "1305053 AM_Skill02_Ground_Spec")],
    input_priority: 2,
    needs: &[Need::Least(Forte2, 5.0)],
    holds: &[&INTUITION],
    cast_position: Grounded,
    ..ACTION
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
    ..ACTION
};

static PRINCIPLE: Action = Action { label: "Principle", plays: &[play(M1305, "1305081 AM_SkillQTE")], ..ACTION };
static CHAIN_RULE: Action = Action {
    label: "Chain Rule",
    input: Input::SwapOut,
    cast: Cast::Outro,
    effect: Effect { at_cast: &[Change { gives: &[qte(&XLY_OUTRO).n(3)], ..CHANGE }], ..BUFF },
    ..ACTION
};
const LASER: Action = Action { label: "Outro - Chain Rule (Laser)", field: true, ..ACTION };
static CHAIN_RULE_LASER: Action = Action { plays: &[play(M1305, "bullet 1305090002").apart()], ..LASER };
static CHAIN_RULE_LASER_S5: Action = Action { plays: &[play(M1305, "bullet 1305090012").apart()], ..LASER };
static LASER_GAP: Effect =
    Effect { rows: rows(&[buff(2002202211)]), duration: Duration::Time(B1305.cooldown(2002202211)), ..BUFF };
static XLY_OUTRO: Effect = Effect {
    name: "Xiangli Yao: Outro",
    rows: rows(&[buff(2002202211)]),
    max_stacks: 3,
    duration: B1305.lasts(2002202211),
    on_after_hit: Some(|f| {
        if f.is_type(BASIC) && !f.is_held(&LASER_GAP) {
            let xiangli_yao = f.member_of(&XIANGLI_YAO_RESONATOR);
            f.queue_on(xiangli_yao, if f.holds(xiangli_yao, &S5) { &CHAIN_RULE_LASER_S5 } else { &CHAIN_RULE_LASER });
            f.apply(&LASER_GAP, 1);
            f.remove(&XLY_OUTRO, 1);
        }
    }),
    ..BUFF
};

static KNOWING: Effect = Effect { name: "Inherent: Knowing", ..B1305.buff(1305070003) };
static INHERENT_1: Effect = Effect {
    name: "Inherent: Knowing",
    rows: rows(&[buff(1305070001)]),
    at_cast: &[Change { when: Trigger::Cast(&[Cast::Skill]), gives: &[own(&KNOWING)], ..CHANGE }],
    ..PIECE
};
static INHERENT_2: Effect = Effect { name: "Inherent: Focus", ..PIECE };

static S1: Effect = Effect {
    name: "Xiangli Yao S1: Prodigy of Protégés",
    rows: rows(&[buff(1305071001)]),
    at_cast: &[Change { when: Trigger::Action(&[&LAW_OF_REIGNS]), plays: &[&CONVOLUTION_MATRICES], ..CHANGE }],
    ..PIECE
};
static S2: Effect = Effect {
    name: "Xiangli Yao S2: Traces of Predecessors",
    rows: rows(&[buff(1305072001)]),
    at_cast: &[Change {
        when: Trigger::Any(&[Trigger::Cast(&[Cast::Skill]), Trigger::Action(&[&COGITATION_MODEL])]),
        gives: &[own(&TRACES_OF_PREDECESSORS)],
        ..CHANGE
    }],
    ..PIECE
};
static TRACES_OF_PREDECESSORS: Effect =
    Effect { name: "Xiangli Yao S2: Traces of Predecessors", ..B1305.buff(1305072003) };
static S3: Effect = Effect {
    name: "Xiangli Yao S3: Ruins of Ancient",
    rows: rows(&[buff(1305073001)]),
    at_cast: &[Change { when: Trigger::Action(&[&COGITATION_MODEL]), gives: &[own(&RUINS_OF_ANCIENT).n(5)], ..CHANGE }],
    ..PIECE
};
const RUINS_PAYS: Trigger = Trigger::Action(&[&DECIPHER, &DEDUCTION, &DIVERGENCE, &LAW_OF_REIGNS]);
static RUINS_OF_ANCIENT: Effect = Effect {
    name: "Xiangli Yao S3: Ruins of Ancient",
    rows: rows(&[buff(1305073003)]),
    max_stacks: 5,
    duration: B1305.lasts(1305073003),
    at_cast: &[Change {
        when: RUINS_PAYS,
        takes: &[own(&RUINS_OF_ANCIENT).n(1)],
        gives: &[own(&RUINS_SPENT)],
        ..CHANGE
    }],
    ..BUFF
};
static RUINS_SPENT: Effect =
    Effect { name: "Xiangli Yao S3: Ruins of Ancient", pauses: true, when: RUINS_PAYS, ..B1305.buff(1305073002) };
static S4: Effect = Effect {
    name: "Xiangli Yao S4: Vessel of Rebirth",
    rows: rows(&[buff(1305074001)]),
    at_cast: &[Change { when: Trigger::Action(&[&COGITATION_MODEL]), gives: &[team(&VESSEL_OF_REBIRTH)], ..CHANGE }],
    ..PIECE
};
static VESSEL_OF_REBIRTH: Effect = Effect { name: "Xiangli Yao S4: Vessel of Rebirth", ..B1305.buff(1305074002) };
static S5: Effect = Effect {
    name: "Xiangli Yao S5: End of Stars",
    rows: rows(&[sequence(5), buff(1305075001)]),
    stats: &[B1305.line(sequence(5))],
    when: Trigger::Action(&[&COGITATION_MODEL]),
    ..PIECE
};
static S6: Effect = Effect {
    name: "Xiangli Yao S6: Solace of the Ordinary",
    rows: rows(&[sequence(6)]),
    stats: &[(MulMv, 76.0, ANY)],
    when: Trigger::Action(&[&LAW_OF_REIGNS, &CONVOLUTION_MATRICES]),
    ..PIECE
};

static MATRIX: Effect =
    Effect { name: "Xiangli Yao: Matrix Buff", rows: rows(&[buff(9102000101)]), stats: matrix_stats!(25.0), ..PIECE };
pub static XIANGLI_YAO_RESONATOR: Resonator = Resonator { matrix: Some(&MATRIX), ..resonator!(1305, "Xiangli Yao") };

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
    ..LOADOUT
};
