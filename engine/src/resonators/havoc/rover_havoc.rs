use crate::buffs::B1604;
use crate::bullets::F1604;
use crate::cooldowns::K1604;
use crate::echoes::jinzhou::{HAVOC_ECLIPSE, NM_CROWNLESS, NM_CROWNLESS_MAINSLOT};
use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::solve::loadout::{LOADOUT, Loadout, five};
use crate::weapons::battlepass::LUMINGLOSS;
use crate::weapons::standard::EMERALD_OF_GENESIS;
use crate::weapons::sword::{BLAZING_BRILLIANCE, RED_SPRING};

const BASIC_ATTACK: Action = Action { input_priority: 1, ..ACTION };

static DARK_SURGE: Effect = Effect {
    name: "Havoc Rover: Dark Surge",
    rows: rows(&[buff(1604001004), buff(1604001013)]),
    duration: B1604.lasts(1604001004),
    tick: Some(Tick {
        fire: Fire::Now(|f| {
            f.gain(&[(Forte1, -2.0)]);
            if f.forte(1) <= 0.0 {
                f.revoke(&DARK_SURGE);
            }
        }),
        ..B1604.ticks(1604001004)
    }),
    ..BUFF
};

static BA1: Action = Action {
    label: "Tuneslayer 1",
    plays: &[play(M1604, "1604001 AM_Attack01")],
    cast_position: Grounded,
    lacks: &[&DARK_SURGE],
    input_priority: 0,
    ..BASIC_ATTACK
};
static BA2: Action =
    Action { label: "Tuneslayer 2", plays: &[play(M1604, "1604002 AM_Attack02")], after: &[&BA1], ..BASIC_ATTACK };
static BA2_SWAP_IN: Action = Action { cast_position: Grounded, lacks: &[&DARK_SURGE], ..on_input(&BA2, Input::SwapIn) };
static BA3: Action =
    Action { label: "Tuneslayer 3", plays: &[play(M1604, "1604003 AM_Attack03")], after: &[&BA2], ..BASIC_ATTACK };
static BA4: Action = Action {
    label: "Tuneslayer 4",
    plays: &[play(M1604, "1604021 AM_Attack05")],
    after: &[&BA3, &HA, &DC],
    in_window: true,
    ..BASIC_ATTACK
};
static BA5: Action =
    Action { label: "Tuneslayer 5", plays: &[play(M1604, "1604022 AM_Attack04")], after: &[&BA4], ..BASIC_ATTACK };
static MA: Action = Action {
    label: "Plunging Attack",
    plays: &[play(M1604, "1604103 AM_AirAttack_End midair")],
    cast_position: Midair,
    lacks: &[&DARK_SURGE],
    end_position: Grounded,
    input_priority: 0,
    ..BASIC_ATTACK
};
static MA_SWAP_IN: Action = Action { cast_position: Midair, lacks: &[&DARK_SURGE], ..on_input(&MA, Input::SwapIn) };
static DC: Action = Action { label: "Tuneslayer", plays: &[play(M1604, "1604501 AM_LimitAttack01")], ..ACTION };
static HA: Action =
    Action { label: "Attack", plays: &[play(M1604, "1604114 AM_Skill01")], cast_position: Grounded, ..ACTION };

static DEVASTATION: Action = Action {
    label: "Devastation",
    node: Node::Forte,
    plays: &[play(M1604, "1604106 AM_Ex_Skill01_01")],
    input_priority: 1,
    lacks: &[&DARK_SURGE],
    needs: &[Need::Least(Forte1, 100.0)],
    effect: Effect { at_cast: &[Change { gives: &[own(&DARK_SURGE)], ..CHANGE }], ..BUFF },
    cast_position: Grounded,
    ..ACTION
};

const UMBRA: Action = Action { node: Node::Forte, holds: &[&DARK_SURGE], ..ACTION };
const UMBRA_BASIC: Action = Action { input_priority: 1, ..UMBRA };
static EBA1: Action = Action {
    label: "Umbra 1",
    plays: &[play(M1604, "1604006 AM_Ex_Attack01")],
    cast_position: Grounded,
    input_priority: 0,
    ..UMBRA_BASIC
};
static EBA2: Action =
    Action { label: "Umbra 2", plays: &[play(M1604, "1604007 AM_Ex_Attack02")], after: &[&EBA1], ..UMBRA_BASIC };
static EBA2_SWAP_IN: Action =
    Action { cast_position: Grounded, holds: &[&DARK_SURGE], ..on_input(&EBA2, Input::SwapIn) };
static EBA3: Action = Action {
    label: "Umbra 3",
    plays: &[play(M1604, "1604008 AM_Ex_Attack03")],
    after: &[&EBA2, &THWACKBLADE],
    ..UMBRA_BASIC
};
static EBA4: Action =
    Action { label: "Umbra 4", plays: &[play(M1604, "1604009 AM_Ex_Attack04")], after: &[&EBA3, &EDC], ..UMBRA_BASIC };
const EBA5_DEF: Action = Action { label: "Umbra 5", after: &[&EBA4], in_window: true, ..UMBRA_BASIC };
static EBA5: Action = Action { plays: &[play(M1604, "1604011 AM_Ex_Attack05")], lacks: &[&S5], ..EBA5_DEF };
static EBA5_S5: Action = Action {
    label: "Umbra 5 (S5)",
    plays: &[play(M1604, "1604012 AM_Ex_Attack05_UP")],
    holds: &[&DARK_SURGE, &S5],
    form_of: Some(&EBA5),
    ..EBA5_DEF
};
static EMA: Action = Action {
    label: "Umbra Plunge",
    plays: &[play(M1604, "1604107 AM_Ex_AirAttack_End midair")],
    cast_position: Midair,
    end_position: Grounded,
    input_priority: 0,
    ..UMBRA_BASIC
};
static EMA_SWAP_IN: Action = Action { cast_position: Midair, holds: &[&DARK_SURGE], ..on_input(&EMA, Input::SwapIn) };
static EDC: Action =
    Action { label: "Umbra", plays: &[play(M1604, "1604502 AM_LimitAttack02")], input_priority: 11, ..UMBRA };
static EHA: Action = Action {
    label: "Umbra",
    plays: &[play(M1604, "1604123 AM_Skill01")],
    input_priority: 2,
    cast_position: Grounded,
    ..UMBRA
};
static THWACKBLADE: Action = Action {
    label: "Umbra: Thwackblade",
    plays: &[play(M1604, "1604124 AM_Ex_Skill01_02 命中")],
    input: Input::BasicHold,
    also: &[Input::Basic],
    input_priority: 10,
    after: &[&EHA],
    ..UMBRA
};

static SKILL_COOLDOWN: Cooldown = K1604.cooldown(1604101);
static WINGBLADE: Action = Action {
    label: "Wingblade",
    plays: &[play(M1604, "1604101 AM_Skill02")],
    shared_cooldown: Some(&SKILL_COOLDOWN),
    cast_position: Grounded,
    ..ACTION
};
static LIFETAKER: Action = Action {
    label: "Umbra: Lifetaker",
    plays: &[play(M1604, "1604122 AM_Ex_Skill02 命中")],
    input_priority: 1,
    shared_cooldown: Some(&SKILL_COOLDOWN),
    cast_position: Grounded,
    ..UMBRA
};
static DEADENING_ABYSS: Action =
    Action { label: "Deadening Abyss", plays: &[play(M1604, "1604301 AM_Burst01")], cast_position: Grounded, ..ACTION };
static INSTANT_OF_ANNIHILATION: Action = Action {
    label: "Instant of Annihilation",
    plays: &[play(M1604, "1604302 AM_SkillQte")],
    end_position: Midair,
    ..ACTION
};
const FIELD_HIT: Hit = play(M1604, "bullet 1604009010").hits[0];
const FIELD_TICK: Bullet = Bullet { commit: Some(0), mv: Some(FIELD_HIT.mv), ..BULLET };
const FIELD_TICKS_APART: i32 = F1604.every(1604009009, 1604009010);
static SOUNDWEAVER: Action = Action {
    label: "Soundweaver",
    input: Input::SwapOut,
    element: HAVOC,
    scaling: Scaling::Atk,
    cast: Cast::Outro,
    kind: OUTRO,
    bullets: &[
        FIELD_TICK,
        Bullet { at: At::Frame(FIELD_TICKS_APART), ..FIELD_TICK },
        Bullet { at: At::Frame(2 * FIELD_TICKS_APART), ..FIELD_TICK },
        Bullet { at: At::Frame(3 * FIELD_TICKS_APART), ..FIELD_TICK },
    ],
    ..ACTION
};

static INHERENT_1: Effect =
    Effect { name: "Inherent: Metamorph", when: Trigger::Held(&DARK_SURGE), ..B1604.buff(1604002001).worn() };
static BLEAK_CRESCENDO_COOLDOWN: Effect =
    Effect { rows: rows(&[buff(1604003000)]), duration: B1604.cooldown(1604003000), ..BUFF };
const BASIC_LANDS: Trigger =
    Trigger::All(&[Trigger::Cast(&[Cast::Basic]), Trigger::Not(&Trigger::Held(&BLEAK_CRESCENDO_COOLDOWN))]);
static INHERENT_2: Effect = Effect {
    name: "Inherent: Bleak Crescendo",
    rows: rows(&[buff(1604003000), buff(1604003001)]),
    after_hit: &[
        Change { when: Trigger::All(&[BASIC_LANDS, Trigger::Held(&DARK_SURGE)]), gains: &[(Energy, 100.0)], ..CHANGE },
        Change { when: BASIC_LANDS, gives: &[own(&BLEAK_CRESCENDO_COOLDOWN)], ..CHANGE },
    ],
    ..PIECE
};

static S1: Effect = Effect { name: "Havoc Rover S1: Cryptic Insight", ..B1604.buff(1604004000).worn() };
static S2: Effect = Effect {
    name: "Havoc Rover S2: Waning Crescent",
    rows: rows(&[buff(1604005000), buff(1604005001)]),
    on_cast: Some(|f| {
        if f.runs(&DEVASTATION) {
            f.reset_cooldown(&WINGBLADE, i32::MAX / 2);
        }
    }),
    ..PIECE
};
static S3: Effect = Effect {
    name: "Havoc Rover S3: Surging Resonance",
    rows: rows(&[buff(1604006000), buff(1604006001)]),
    at_hit: &[Change { when: Trigger::Bullet(&EBA5, -1), gives: &[own(&HEALS)], ..CHANGE }],
    ..PIECE
};
static ANNIHILATED_SILENCE: Effect = Effect { name: "Havoc Rover S4: Annihilated Silence", ..B1604.buff(1604007001) };
static S4: Effect = Effect {
    name: "Havoc Rover S4: Annihilated Silence",
    rows: rows(&[buff(1604007000)]),
    after_hit: &[Change {
        when: Trigger::Action(&[&DEVASTATION, &DEADENING_ABYSS]),
        gives: &[enemy(&ANNIHILATED_SILENCE)],
        ..CHANGE
    }],
    ..PIECE
};
static S5: Effect = Effect { name: "Havoc Rover S5: Aeon Symphony", rows: rows(&[buff(1604008000)]), ..PIECE };
static S6: Effect = Effect {
    name: "Havoc Rover S6: Ebbing Undercurrent",
    when: Trigger::Held(&DARK_SURGE),
    ..B1604.buff(1604009001).worn()
};

pub static ROVER_HAVOC_RESONATOR: Resonator = Resonator { tier: Rarity::FreeS6, ..resonator!(1604, "Havoc Rover") };

static OUTRO_OR_SWAP: Action = Action {
    label: "Outro Or Swap Resolver",
    input: Input::SwapOut,
    cast: Cast::Outro,
    resolve: Some(|f, view| f.pick(f.active, Input::SwapOut, view).map(|p| p.action)),
    ..ACTION
};

const ROVER_LOADOUT: Loadout = Loadout {
    resonator: &ROVER_HAVOC_RESONATOR,
    sets: &[five(&NM_CROWNLESS_MAINSLOT, &HAVOC_ECLIPSE)],
    mainstats: || main_options(&[Main::CR4, Main::CD4, Main::ATK3, Main::Havoc3, Main::ATK1]),
    substats: || substats([Sub::CritRate, Sub::CritDmg, Sub::Basic, Sub::AtkPct, Sub::FlatAtk, Sub::Skill]),
    high_substats: || {
        high_subs([Sub::CritRate, Sub::CritDmg, Sub::Basic, Sub::AtkPct, Sub::FlatAtk, Sub::Skill, Sub::Heavy])
    },
    rotations: |sequence| {
        if sequence < 6 {
            return vec![];
        }
        let umbra = || rotation![EBA1, EBA2, EBA3, EBA4];
        let all = || rotation![EBA5_S5];
        let cut = || rotation![EBA5_S5.commit(-1)];
        let with = |first: Vec<Word>, last: Vec<Word>| {
            [
                rotation![START, BA2.insta(), DEADENING_ABYSS, WINGBLADE.insta(), SWAP],
                rotation![SWAP_IN, BA2, BA3, JUMP, INSTANT_OF_ANNIHILATION, MA, WINGBLADE],
                rotation![NM_CROWNLESS.commit(0), DODGE, BA1, BA2, BA3, BA4, DEVASTATION],
                rotation![NM_CROWNLESS.commit(0), DODGE],
                umbra(),
                first,
                rotation![LIFETAKER, DEADENING_ABYSS],
                umbra(),
                last,
                rotation![OUTRO_OR_SWAP],
            ]
            .concat()
        };
        vec![with(all(), all()), with(all(), cut()), with(cut(), cut())]
    },
    ..LOADOUT
};
pub static ROVER_HAVOC: Loadout = Loadout {
    id: 16041,
    weapons: &[&RED_SPRING, &EMERALD_OF_GENESIS, &BLAZING_BRILLIANCE, &LUMINGLOSS],
    ..ROVER_LOADOUT
};
pub static ROVER_HAVOC_SUB: Loadout = Loadout {
    id: 16042,
    weapons: &[&EMERALD_OF_GENESIS, &RED_SPRING, &BLAZING_BRILLIANCE, &LUMINGLOSS],
    ..ROVER_LOADOUT
};
