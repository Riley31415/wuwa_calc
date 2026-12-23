use crate::echoes::jinzhou::{HAVOC_ECLIPSE, NM_CROWNLESS, NM_CROWNLESS_MAINSLOT};
use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::solve::loadout::{LOADOUT, Loadout, five};
use crate::weapons::battlepass::LUMINGLOSS;
use crate::weapons::standard::EMERALD_OF_GENESIS;
use crate::weapons::sword::{BLAZING_BRILLIANCE, RED_SPRING};

const ROVER_ACTION: Action = Action { element: HAVOC, scaling: Scaling::Atk, ..ACTION };
const BASIC_ATTACK: Action = Action { cast: Cast::Basic, input_priority: Some(1), ..ROVER_ACTION };
const GROUNDED: Option<Position> = Some(Position::Grounded);
const MIDAIR: Option<Position> = Some(Position::Midair);

static DARK_SURGE: Gear = Gear {
    name: "Havoc Rover: Dark Surge",
    duration: Duration::Frames(60 * 50),
    tick: Some(Tick {
        every: Every::Frames(12),
        first: Some(2.0),
        fire: Fire::Now(|f| {
            f.add_gain(&Gain { forte: [-2.0, 0.0, 0.0], ..GAIN });
            if f.forte(1) <= 0.0 {
                f.revoke(&DARK_SURGE);
            }
        }),
        ..TICK
    }),
    ..BUFF
};

static BA1: Action = Action {
    label: "Tuneslayer 1",
    plays: &[play(M1604, "1604001 AM_Attack01")],
    cast_position: GROUNDED,
    lacks: &[&DARK_SURGE],
    input_priority: None,
    ..BASIC_ATTACK
};
static BA2: Action =
    Action { label: "Tuneslayer 2", plays: &[play(M1604, "1604002 AM_Attack02")], after: &[&BA1], ..BASIC_ATTACK };
static BA2_SWAP_IN: Action = Action { cast_position: GROUNDED, lacks: &[&DARK_SURGE], ..on_input(&BA2, Input::SwapIn) };
static BA3: Action =
    Action { label: "Tuneslayer 3", plays: &[play(M1604, "1604003 AM_Attack03")], after: &[&BA2], ..BASIC_ATTACK };
static BA4: Action =
    Action { label: "Tuneslayer 4", plays: &[play(M1604, "1604021 AM_Attack05")], after: &[&BA3, &HA], ..BASIC_ATTACK };
static BA5: Action =
    Action { label: "Tuneslayer 5", plays: &[play(M1604, "1604022 AM_Attack04")], after: &[&BA4], ..BASIC_ATTACK };
static MA: Action = Action {
    label: "Plunging Attack",
    plays: &[play(M1604, "1604103 AM_AirAttack_End midair")],
    cast_position: MIDAIR,
    lacks: &[&DARK_SURGE],
    end_position: GROUNDED,
    input_priority: None,
    ..BASIC_ATTACK
};
static MA_SWAP_IN: Action = Action { cast_position: MIDAIR, lacks: &[&DARK_SURGE], ..on_input(&MA, Input::SwapIn) };
static DC: Action = Action {
    label: "Tuneslayer",
    cast: Cast::DodgeCounter,
    plays: &[play(M1604, "1604501 AM_LimitAttack01")],
    ..ROVER_ACTION
};
static HA: Action =
    Action { label: "Attack", cast: Cast::Heavy, plays: &[play(M1604, "1604114 AM_Skill01")], ..ROVER_ACTION };

static DEVASTATION: Action = Action {
    label: "Devastation",
    cast: Cast::Heavy,
    node: Node::Forte,
    plays: &[play(M1604, "1604106 AM_Ex_Skill01_01")],
    input_priority: Some(1),
    lacks: &[&DARK_SURGE],
    needs: &[Need::Least(Bar::Forte1, 100.0)],
    gear: Gear {
        at_cast: &[Change { gives: &[own(&DARK_SURGE)], ..CHANGE }],
        on_cast: Some(|f| {
            if f.is_held(&S2) {
                f.reset_cooldown(&WINGBLADE, i32::MAX / 2);
            }
        }),
        ..BUFF
    },
    ..ROVER_ACTION
};

const UMBRA: Action = Action { node: Node::Forte, holds: &[&DARK_SURGE], ..ROVER_ACTION };
const UMBRA_BASIC: Action = Action { cast: Cast::Basic, input_priority: Some(1), ..UMBRA };
static EBA1: Action = Action {
    label: "Umbra 1",
    plays: &[play(M1604, "1604006 AM_Ex_Attack01")],
    cast_position: GROUNDED,
    input_priority: None,
    ..UMBRA_BASIC
};
static EBA2: Action =
    Action { label: "Umbra 2", plays: &[play(M1604, "1604007 AM_Ex_Attack02")], after: &[&EBA1], ..UMBRA_BASIC };
static EBA2_SWAP_IN: Action =
    Action { cast_position: GROUNDED, holds: &[&DARK_SURGE], ..on_input(&EBA2, Input::SwapIn) };
static EBA3: Action = Action {
    label: "Umbra 3",
    plays: &[play(M1604, "1604008 AM_Ex_Attack03")],
    after: &[&EBA2, &THWACKBLADE],
    ..UMBRA_BASIC
};
static EBA4: Action =
    Action { label: "Umbra 4", plays: &[play(M1604, "1604009 AM_Ex_Attack04")], after: &[&EBA3], ..UMBRA_BASIC };
static EBA5: Action = Action {
    label: "Umbra 5",
    plays: &[play(M1604, "1604011 AM_Ex_Attack05")],
    after: &[&EBA4],
    bullets: &[Bullet { at: At::Hit(1), at_hit: &[Change { gives: &[own(&HEALS)], ..CHANGE }], ..BULLET }],
    ..UMBRA_BASIC
};
static EMA: Action = Action {
    label: "Umbra Plunge",
    plays: &[play(M1604, "1604107 AM_Ex_AirAttack_End midair")],
    cast_position: MIDAIR,
    end_position: GROUNDED,
    input_priority: None,
    ..UMBRA_BASIC
};
static EMA_SWAP_IN: Action = Action { cast_position: MIDAIR, holds: &[&DARK_SURGE], ..on_input(&EMA, Input::SwapIn) };
static EDC: Action =
    Action { label: "Umbra", cast: Cast::DodgeCounter, plays: &[play(M1604, "1604502 AM_LimitAttack02")], ..UMBRA };
static EHA: Action = Action {
    label: "Umbra",
    cast: Cast::Heavy,
    plays: &[play(M1604, "1604123 AM_Skill01")],
    input_priority: Some(2),
    ..UMBRA
};
static THWACKBLADE: Action = Action {
    label: "Umbra: Thwackblade",
    cast: Cast::Heavy,
    plays: &[play(M1604, "1604124 AM_Ex_Skill01_02 命中")],
    input: Some(Input::BasicHold),
    also: &[Input::Basic],
    input_priority: Some(10),
    after: &[&EHA],
    ..UMBRA
};

static SKILL_COOLDOWN: Cooldown = Cooldown { frames: 60 * 12, ..COOLDOWN };
static WINGBLADE: Action = Action {
    label: "Wingblade",
    cast: Cast::Skill,
    plays: &[play(M1604, "1604101 AM_Skill02")],
    shared_cooldown: Some(&SKILL_COOLDOWN),
    ..ROVER_ACTION
};
static LIFETAKER: Action = Action {
    label: "Umbra: Lifetaker",
    cast: Cast::Skill,
    plays: &[play(M1604, "1604122 AM_Ex_Skill02 命中")],
    input_priority: Some(1),
    shared_cooldown: Some(&SKILL_COOLDOWN),
    ..UMBRA
};
static DEADENING_ABYSS: Action = Action {
    label: "Deadening Abyss",
    cast: Cast::Liberation,
    plays: &[play(M1604, "1604301 AM_Burst01")],
    ..ROVER_ACTION
};
static INSTANT_OF_ANNIHILATION: Action = Action {
    label: "Instant of Annihilation",
    cast: Cast::Intro,
    plays: &[play(M1604, "1604302 AM_SkillQte")],
    end_position: MIDAIR,
    ..ROVER_ACTION
};
static SOUNDWEAVER: Action = Action {
    label: "Soundweaver",
    cast: Cast::Outro,
    kind: Some(OUTRO),
    bullets: &[Bullet { mv: Some(42990.0), ..BULLET }],
    ..ROVER_ACTION
};

static INHERENT_1: Gear =
    Gear { name: "Inherent: Metamorph", stats: &[(DmgBonus, 20.0, HAVOC)], when: Trigger::Held(&DARK_SURGE), ..PIECE };
static INHERENT_2: Gear = Gear {
    name: "Inherent: Bleak Crescendo",
    at_hit: &[Change {
        when: Trigger::All(&[Trigger::Held(&DARK_SURGE), Trigger::Cast(&[Cast::Basic])]),
        gains: energy(100.0),
        ..CHANGE
    }],
    ..PIECE
};

static S1: Gear = Gear { name: "Havoc Rover S1: Cryptic Insight", stats: &[(DmgBonus, 30.0, SKILL)], ..PIECE };
static S2: Gear = Gear { name: "Havoc Rover S2: Waning Crescent", ..PIECE };
static S3: Gear = Gear { name: "Havoc Rover S3: Surging Resonance", ..PIECE };
static ANNIHILATED_SILENCE: Gear = Gear {
    name: "Havoc Rover S4: Annihilated Silence",
    duration: Duration::Frames(60 * 20),
    stats: &[(ResReduce, 10.0, HAVOC)],
    ..BUFF
};
static S4: Gear = Gear {
    name: "Havoc Rover S4: Annihilated Silence",
    at_end: &[Change {
        when: Trigger::Action(&[&DEVASTATION, &DEADENING_ABYSS]),
        gives: &[enemy(&ANNIHILATED_SILENCE)],
        ..CHANGE
    }],
    ..PIECE
};
static S5: Gear = Gear {
    name: "Havoc Rover S5: Aeon Symphony",
    stats: &[(MulMv, 50.0, ANY)],
    when: Trigger::Action(&[&EBA5]),
    ..PIECE
};
static S6: Gear = Gear {
    name: "Havoc Rover S6: Ebbing Undercurrent",
    stats: &[(CritRate, 25.0, ANY)],
    when: Trigger::Held(&DARK_SURGE),
    ..PIECE
};

static TALENTS: Gear =
    Gear { name: "Havoc Rover: Talents", stats: &[(BonusAtk, 11.9999997, ANY), (DmgBonus, 12.0, HAVOC)], ..PIECE };
pub static ROVER_HAVOC_RESONATOR: Resonator = Resonator {
    id: 1604,
    name: "Havoc Rover",
    element: HAVOC,
    weapon: WeaponType::Sword,
    body: Body::FemaleM,
    tier: Rarity::FreeS6,
    stats: &[(BaseHp, 10825.0, ANY), (BaseAtk, 412.5, ANY), (BaseDef, 1258.8866, ANY)],
    gear: Gear { name: "Havoc Rover", ..PIECE },
    talent: &TALENTS,
    inherents: [&INHERENT_1, &INHERENT_2],
    max_energy: 12500.0,
    max_forte: [100.0, 0.0, 0.0],
    actions: &[
        &BA1,
        &BA2,
        &BA2_SWAP_IN,
        &BA3,
        &BA4,
        &BA5,
        &MA,
        &MA_SWAP_IN,
        &DC,
        &HA,
        &DEVASTATION,
        &EBA1,
        &EBA2,
        &EBA2_SWAP_IN,
        &EBA3,
        &EBA4,
        &EBA5,
        &EMA,
        &EMA_SWAP_IN,
        &EDC,
        &EHA,
        &THWACKBLADE,
        &WINGBLADE,
        &LIFETAKER,
        &DEADENING_ABYSS,
        &INSTANT_OF_ANNIHILATION,
        &SOUNDWEAVER,
    ],
    ..RESONATOR
};

static OUTRO_OR_SWAP: Action = Action {
    label: "Outro Or Swap Resolver",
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
        vec![rotation![
            START,
            BA2.insta(),
            DEADENING_ABYSS,
            WINGBLADE.insta(),
            SWAP,
            SWAP_IN,
            BA2,
            BA3,
            JUMP,
            INSTANT_OF_ANNIHILATION,
            MA,
            WINGBLADE,
            NM_CROWNLESS.commit(0),
            DODGE,
            BA1,
            BA2,
            BA3,
            BA4,
            DEVASTATION,
            NM_CROWNLESS.commit(0),
            DODGE,
            EBA1,
            EBA2,
            EBA3,
            EBA4,
            EBA5,
            LIFETAKER,
            DEADENING_ABYSS,
            EBA1,
            EBA2,
            EBA3,
            EBA4,
            EBA5,
            OUTRO_OR_SWAP,
        ]]
    },
    sequences: &[&S1, &S2, &S3, &S4, &S5, &S6],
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
