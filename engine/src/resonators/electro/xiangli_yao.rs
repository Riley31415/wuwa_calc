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

presses!(
    1305,
    tag(1955985684): INTUITION,
    tag(-1290889463): never,
    tag(-1223778987): never,
    tag(-1274111844): never,
);

static INTUITION: Effect = Effect {
    name: "Xiangli Yao: Intuition",
    rows: rows(&[buff(1305003001), buff(1305061100), buff(1305061200)]),
    max_stacks: 3,
    duration: B1305.lasts(1305003001),
    at_cast: &[Change { when: Trigger::Action(&[&LAW_OF_REIGNS]), takes: &[own(&INTUITION).n(1)], ..CHANGE }],
    ..BUFF
};

// Said for Divergence on its cooldown, when the button gives nothing.
static DEDUCTION: Action = Action { lacks: &[&INTUITION], ..presses::DEDUCTION };
static DECIPHER: Action = Action { lacks: &[&INTUITION], ..presses::DECIPHER };

static COGITATION_MODEL: Action =
    Action { effect: Effect { on_cast: Some(|f| f.hold(&INTUITION, 3)), ..BUFF }, ..presses::COGITATION_MODEL };
static IMPALE1: Action =
    Action { bullets: &[Bullet { at: At::Hit(1), gives: &[(Forte2, 1.0)], ..BULLET }], ..presses::IMPALE1 };
static IMPALE3: Action =
    Action { bullets: &[Bullet { at: At::Hit(2), gives: &[(Forte2, 2.0)], ..BULLET }], ..presses::IMPALE3 };
const UNFATHOMED_PLAY: Play = play(M1305, "1305020 AM_Attack12_LimitDodge");
static UNFATHOMED: Action = Action {
    node: Node::Liberation,
    plays: &[UNFATHOMED_PLAY],
    form_of: Some(&DC),
    input_priority: 13,
    holds: &[&INTUITION],
    ..ACTION
};
const LAW_S1_PLAY: Play = play(M1305, "1305053 AM_Skill02_Ground_Spec 共鸣1");
const MATRIX_HITS: &[Hit] = LAW_S1_PLAY.hits;
const MATRICES_PLAY: Play = Play {
    hits: &[MATRIX_HITS[4], MATRIX_HITS[5], MATRIX_HITS[7], MATRIX_HITS[8], MATRIX_HITS[9], MATRIX_HITS[10]],
    ..LAW_S1_PLAY
};
static CONVOLUTION_MATRICES: Action = Action {
    name: named("Forte Skill - Convolution Matrices").note("S1"),
    node: Node::Forte,
    plays: &[MATRICES_PLAY.apart()],
    ..ACTION
};

static CHAIN_RULE: Action = Action {
    name: named("Chain Rule"),
    input: Input::SwapOut,
    cast: Cast::Outro,
    effect: Effect { at_cast: &[Change { gives: &[qte(&XLY_OUTRO).n(3)], ..CHANGE }], ..BUFF },
    ..ACTION
};
const LASER: Action = Action { name: named("Outro - Chain Rule").note("Laser"), field: true, ..ACTION };
static CHAIN_RULE_LASER: Action = Action { plays: &[play(M1305, "bullet 1305090002").apart()], ..LASER };
static CHAIN_RULE_LASER_S5: Action = Action { plays: &[play(M1305, "bullet 1305090012").apart()], ..LASER };
static LASER_GAP: Effect = Effect { rows: rows(&[buff(2002202211)]), duration: B1305.cooldown(2002202211), ..BUFF };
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
            REVAMP_WITH_INTUITION,
            LAW_OF_REIGNS,
            IMPALE1,
            IMPALE2,
            IMPALE3,
            LAW_OF_REIGNS,
            DIVERGENCE,
            REVAMP_WITH_INTUITION,
            LAW_OF_REIGNS,
            NM_MEPHIS.insta(),
            CHAIN_RULE,
        ]]
    },
    ..LOADOUT
};
