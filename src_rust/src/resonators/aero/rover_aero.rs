use std::slice::from_ref;

use crate::echoes::jinzhou::{
    BELL_BORNE_GEOCHELONE, BELL_BORNE_GEOCHELONE_MAINSLOT, FALLACY, FALLACY_MAINSLOT, HERON, HERON_MAINSLOT,
    MOONLIT_CLOUDS, REJUVENATING_GLOW,
};
use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::rinascita::{FLEURDELYS, FLEURDELYS_MAINSLOT, WINDWARD};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::solve::loadout::{LOADOUT, Loadout, five};
use crate::weapons::battlepass::FEATHER_EDGE;
use crate::weapons::standard::{BLOODPACT_AERO_AMP, BLOODPACTS_PLEDGE};

const ROVER_ACTION: Action = Action { element: AERO, scaling: Scaling::Atk, ..ACTION };
const BASIC_ATTACK: Action = Action { cast: Cast::Basic, input_priority: Some(1), ..ROVER_ACTION };
const GROUNDED: Option<Position> = Some(Position::Grounded);
const MIDAIR: Option<Position> = Some(Position::Midair);
const MARK: Bullet = Bullet { element: Some(ANY), kind: Some(ANY), ..BULLET };
const HEAL_MARK: Bullet = Bullet { at_hit: &[Change { gives: &[own(&HEALS)], ..CHANGE }], ..MARK };

static BA1: Action = Action {
    label: "Wind Cutter 1",
    plays: &[play(M1408, "1408001 AM_W_Attack01")],
    cast_position: GROUNDED,
    input_priority: None,
    ..BASIC_ATTACK
};
static BA2: Action =
    Action { label: "Wind Cutter 2", plays: &[play(M1408, "1408002 AM_W_Attack02")], after: &[&BA1], ..BASIC_ATTACK };
static BA2_SWAP_IN: Action = Action { cast_position: GROUNDED, ..on_input(&BA2, Input::SwapIn) };
static HA: Action =
    Action { label: "Wind Cutter", cast: Cast::Heavy, plays: &[play(M1408, "1408101 AM_W_Attack10")], ..ROVER_ACTION };
static BA3: Action = Action {
    label: "Wind Cutter 3",
    plays: &[play(M1408, "1408003 AM_W_Attack03")],
    after: &[&BA2, &HA],
    ..BASIC_ATTACK
};
static MA: Action = Action {
    label: "Wind Cutter Plunge",
    plays: &[play(M1408, "1408007 AM_AirAttack_End02 midair")],
    cast_position: MIDAIR,
    end_position: GROUNDED,
    also: &[Input::SwapIn],
    input_priority: None,
    ..BASIC_ATTACK
};
static BA4: Action = Action {
    label: "Wind Cutter 4",
    plays: &[play(M1408, "1408004 AM_W_Attack04")],
    after: &[&BA3, &MA],
    ..BASIC_ATTACK
};
static DC: Action = Action {
    label: "Wind Cutter",
    cast: Cast::DodgeCounter,
    plays: &[play(M1408, "1408010 AM_W_Attack03_Child")],
    ..ROVER_ACTION
};
static RAZOR_WIND: Action = Action {
    label: "Razor Wind",
    cast: Cast::Heavy,
    plays: &[play(M1408, "1408103 AM_W_Attack04_1")],
    after: &[&BA3, &DC, &HA],
    end_position: MIDAIR,
    ..ROVER_ACTION
};

static AWAKENING_GALE: Action = Action {
    label: "Awakening Gale",
    cast: Cast::Skill,
    plays: &[play(M1408, "1408201 AM_Skill01")],
    cast_position: GROUNDED,
    end_position: MIDAIR,
    ..ROVER_ACTION
};
const CONVERTS_TO_EROSION: Bullet = Bullet {
    on_hit: Some(|f| {
        let mut removed = 0;
        for status in [&FRAZZLE, &HAVOC_BANE, &BURST, &CHAFE, &FLARE] {
            removed += f.enemy_stacks(status);
            f.revoke_on(f.enemy(), status);
        }
        if removed > 0 {
            f.apply_on(f.enemy(), &EROSION, removed);
        }
    }),
    ..BULLET
};
static SKYFALL_SEVERANCE: Action = Action {
    label: "Skyfall Severance",
    cast: Cast::Skill,
    plays: &[play(M1408, "1408204 AM_W_Attack11")],
    cast_position: MIDAIR,
    bullets: &[
        Bullet { at: At::Hit(1), ..CONVERTS_TO_EROSION },
        Bullet { at: At::Hit(2), ..CONVERTS_TO_EROSION },
        Bullet { at: At::Hit(3), ..CONVERTS_TO_EROSION },
        Bullet { at: At::Hit(4), ..CONVERTS_TO_EROSION },
    ],
    ..ROVER_ACTION
};

static UNBOUND_SWAP_WINDOW: Gear = Gear {
    name: "Aero Rover: Unbound Flow Swap Window",
    duration: Duration::Frames(25),
    at_cast: &[Change {
        when: Trigger::All(&[Trigger::SwapOut, Trigger::If(|f| f.forte(1) >= 60.0)]),
        takes: &[own(&UNBOUND_SWAP_WINDOW)],
        gives: &[own(&UNBOUND_SWAP_QUEUED)],
        ..CHANGE
    }],
    ..BUFF
};
static UNBOUND_SWAP_QUEUED: Gear = Gear { name: "Aero Rover: Unbound Flow 2 Queued", ..BUFF };
static UNBOUND_FLOW1: Action = Action {
    label: "Unbound Flow 1",
    cast: Cast::Skill,
    node: Node::Forte,
    plays: &[play(M1408, "1408202 AM_Skill02")],
    input_priority: Some(1),
    needs: &[Need::Least(Bar::Forte1, 120.0)],
    bullets: &[
        Bullet {
            on_hit: Some(|f| {
                if f.is_held(&S2) {
                    let team = f.team();
                    f.apply(&HEALS, 1);
                    f.revoke_on(team, &S2_HEALS);
                    f.apply_on(team, &S2_HEALS, S2_HEALS.max_stacks);
                }
            }),
            ..MARK
        },
        Bullet { at: At::Frame(3), at_hit: &[Change { gives: &[own(&UNBOUND_SWAP_WINDOW)], ..CHANGE }], ..MARK },
    ],
    gear: Gear {
        at_end: &[
            Change { takes: &[own(&UNBOUND_SWAP_WINDOW)], ..CHANGE },
            Change {
                when: Trigger::Held(&UNBOUND_SWAP_QUEUED),
                takes: &[own(&UNBOUND_SWAP_QUEUED)],
                plays: &[&UNBOUND_FLOW2_SWAP],
                ..CHANGE
            },
        ],
        ..BUFF
    },
    ..ROVER_ACTION
};
const UNBOUND_FLOW2_DEF: Action = Action {
    label: "Unbound Flow 2",
    cast: Cast::Skill,
    node: Node::Forte,
    plays: &[play(M1408, "1408203 AM_Skill03")],
    input_priority: Some(2),
    after: &[&UNBOUND_FLOW1],
    ..ROVER_ACTION
};
static UNBOUND_FLOW2: Action = UNBOUND_FLOW2_DEF;
static UNBOUND_FLOW2_SWAP: Action =
    Action { input: Some(Input::None), form_of: Some(&UNBOUND_FLOW2), ..UNBOUND_FLOW2_DEF };

static OMEGA_STORM: Action = Action {
    label: "Omega Storm",
    cast: Cast::Liberation,
    plays: &[play(M1408, "1408301 AM_Burst01")],
    bullets: &[Bullet { at: At::Frame(151), ..HEAL_MARK }],
    ..ROVER_ACTION
};
static RELENTLESS_SQUALL: Action = Action {
    label: "Relentless Squall",
    cast: Cast::Intro,
    plays: &[play(M1408, "1408401 AM_SkillQTE")],
    end_position: MIDAIR,
    ..ROVER_ACTION
};
const CLOUDBURST_DANCE: Action =
    Action { kind: Some(SKILL), node: Node::Forte, cast_position: MIDAIR, bullets: &[HEAL_MARK], ..BASIC_ATTACK };
static CLOUDBURST_DANCE1: Action = Action {
    label: "Cloudburst Dance 1",
    plays: &[play(M1408, "1408005 AM_W_Attack05")],
    after: &[&AWAKENING_GALE, &RELENTLESS_SQUALL, &RAZOR_WIND],
    ..CLOUDBURST_DANCE
};
static CLOUDBURST_DANCE2: Action = Action {
    label: "Cloudburst Dance 2",
    plays: &[play(M1408, "1408006 AM_W_Attack06")],
    input_priority: Some(2),
    after: &[&CLOUDBURST_DANCE1],
    ..CLOUDBURST_DANCE
};
static STORMS_ECHO: Action = Action {
    label: "Storm's Echo",
    cast: Cast::Outro,
    gear: Gear { at_cast: &[Change { gives: &[team(&AEOLIAN_REALM)], ..CHANGE }], ..BUFF },
    ..ROVER_ACTION
};
static TUNE_BREAK: Action = Action { timestop: Some((0, 91)), ..tune_break(90, 70, SWORD_BREAK) };

static SAND_IN_THE_STORM: Gear = Gear {
    name: "Inherent: Sand in the Storm",
    duration: Duration::Frames(60 * 10),
    stats: &[(BonusAtk, 20.0, ANY)],
    ..BUFF
};
static INHERENT_1: Gear = Gear {
    name: "Inherent: Sand in the Storm",
    grants: &[Change { when: Trigger::Action(&[&RELENTLESS_SQUALL]), gives: &[own(&SAND_IN_THE_STORM)], ..CHANGE }],
    ..PIECE
};
static INHERENT_2: Gear = Gear { name: "Inherent: Boundless Winds", ..PIECE };
static AEOLIAN_REALM: Gear = Gear {
    name: "Aero Rover: Aeolian Realm",
    duration: Duration::Frames(60 * 30),
    on_hit: Some(|f| f.raise_max(&EROSION, 3)),
    ..BUFF
};

static S1: Gear = Gear { name: "Aero Rover S1: Storm Subsides in the Void", ..PIECE };
static S2_HEALS: Gear = coordinated(
    "Aero Rover S2: Glimmers Fade into the Dark (heals)",
    10,
    60 * 3,
    &ROVER_AERO_RESONATOR,
    Fire::Do(heal),
);
static S2: Gear = Gear { name: "Aero Rover S2: Glimmers Fade into the Dark", ..PIECE };
static S3: Gear =
    Gear { name: "Aero Rover S3: Illusions Collapse in a Grip", stats: &[(DmgBonus, 15.0, AERO)], ..PIECE };
static S4: Gear = Gear {
    name: "Aero Rover S4: Boundaries Shatter in an Instant",
    at_cast: &[Change {
        when: Trigger::Action(&[&CLOUDBURST_DANCE1, &CLOUDBURST_DANCE2]),
        gives: &[own(&S4_SKILL_BONUS)],
        ..CHANGE
    }],
    ..PIECE
};
static S4_SKILL_BONUS: Gear = Gear {
    name: "Aero Rover S4: Boundaries Shatter in an Instant",
    duration: Duration::Frames(60 * 5),
    stats: &[(DmgBonus, 15.0, SKILL)],
    ..BUFF
};
static S5: Gear = Gear {
    name: "Aero Rover S5: Life and Death Intertwine",
    stats: &[(MulMv, 20.0, ANY)],
    when: Trigger::Action(&[&OMEGA_STORM]),
    ..PIECE
};
static S6: Gear = Gear {
    name: "Aero Rover S6: All Crumble in the Wind",
    stats: &[(MulMv, 30.0, ANY)],
    when: Trigger::Action(UNBOUND_FLOW),
    ..PIECE
};
const UNBOUND_FLOW: &[&Action] = &[&UNBOUND_FLOW1, &UNBOUND_FLOW2];

static TALENTS: Gear =
    Gear { name: "Aero Rover: Talents", stats: &[(BonusAtk, 11.9999997, ANY), (HealingBonus, 12.0, ANY)], ..PIECE };
pub static ROVER_AERO_RESONATOR: Resonator = Resonator {
    id: 1406,
    name: "Aero Rover",
    element: AERO,
    weapon: WeaponType::Sword,
    body: Body::MaleM,
    tier: Rarity::FreeS6,
    stats: &[(BaseHp, 10775.0, ANY), (BaseAtk, 437.5, ANY), (BaseDef, 1136.6646, ANY)],
    gear: Gear {
        name: "Aero Rover",
        on_cast: Some(|f| {
            if !f.runs_any(UNBOUND_FLOW) {
                return;
            }
            if let Some(rank) = BLOODPACTS_PLEDGE.iter().position(|w| f.is_held(&w.gear)) {
                let amp = &BLOODPACT_AERO_AMP[rank];
                f.as_gear(&BLOODPACTS_PLEDGE[rank].gear, |f| f.apply_on(f.team(), amp, 1));
            }
        }),
        ..PIECE
    },
    talent: &TALENTS,
    inherents: [&INHERENT_1, &INHERENT_2],
    max_energy: 15000.0,
    max_forte: [120.0, 0.0, 0.0],
    actions: &[
        &BA1,
        &BA2,
        &BA2_SWAP_IN,
        &BA3,
        &BA4,
        &HA,
        &RAZOR_WIND,
        &MA,
        &DC,
        &AWAKENING_GALE,
        &SKYFALL_SEVERANCE,
        &CLOUDBURST_DANCE1,
        &CLOUDBURST_DANCE2,
        &UNBOUND_FLOW1,
        &UNBOUND_FLOW2,
        &OMEGA_STORM,
        &RELENTLESS_SQUALL,
        &STORMS_ECHO,
        &TUNE_BREAK,
    ],
    ..RESONATOR
};

pub static ROVER_AERO: Loadout = Loadout {
    id: 14061,
    resonator: &ROVER_AERO_RESONATOR,
    weapons: &[from_ref(&BLOODPACTS_PLEDGE[4]), &FEATHER_EDGE],
    sets: &[
        five(&FALLACY_MAINSLOT, &REJUVENATING_GLOW),
        five(&BELL_BORNE_GEOCHELONE_MAINSLOT, &REJUVENATING_GLOW),
        five(&HERON_MAINSLOT, &MOONLIT_CLOUDS),
        five(&BELL_BORNE_GEOCHELONE_MAINSLOT, &MOONLIT_CLOUDS),
        five(&FLEURDELYS_MAINSLOT, &WINDWARD),
    ],
    mainstats: || main_options(&[Main::CR4, Main::CD4, Main::ATK3, Main::Aero3, Main::ATK1]),
    substats: || substats([Sub::CritRate, Sub::CritDmg, Sub::Skill, Sub::AtkPct, Sub::FlatAtk, Sub::Liberation]),
    high_substats: || {
        high_subs([Sub::CritRate, Sub::CritDmg, Sub::Skill, Sub::AtkPct, Sub::FlatAtk, Sub::Liberation, Sub::Basic])
    },
    rotations: |_| {
        vec![rotation![
            SWAP_IN,
            BA2,
            AWAKENING_GALE,
            RELENTLESS_SQUALL,
            CLOUDBURST_DANCE1,
            CLOUDBURST_DANCE2,
            SKYFALL_SEVERANCE,
            MA,
            BA4,
            FALLACY,
            BELL_BORNE_GEOCHELONE,
            HERON.insta().then(DODGE),
            FLEURDELYS,
            OMEGA_STORM,
            AWAKENING_GALE,
            CLOUDBURST_DANCE1,
            CLOUDBURST_DANCE2,
            MA,
            BA4,
            UNBOUND_FLOW1.insta(),
            STORMS_ECHO,
        ]]
    },
    sequences: &[&S1, &S2, &S3, &S4, &S5, &S6],
    ..LOADOUT
};
