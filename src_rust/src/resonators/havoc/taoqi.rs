use crate::echoes::jinzhou::{HERON, HERON_MAINSLOT, MOONLIT_CLOUDS};
use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::solve::loadout::{LOADOUT, Loadout, five};
use crate::weapons::standard::{DISCORD, LUSTROUS_RAZOR};

const TAOQI_ACTION: Action = Action { element: HAVOC, scaling: Scaling::Atk, ..ACTION };
const BASIC_ATTACK: Action = Action { cast: Cast::Basic, input_priority: Some(1), ..TAOQI_ACTION };

static BA1: Action = Action {
    label: "Concealed Edge 1",
    plays: &[play(M1601, "1601001 AM_Attack01")],
    cast_position: Some(Position::Grounded),
    input_priority: None,
    ..BASIC_ATTACK
};
static BA2: Action =
    Action { label: "Concealed Edge 2", plays: &[play(M1601, "1601002 AM_Attack02")], after: &[&BA1], ..BASIC_ATTACK };
static BA2_SWAP_IN: Action = Action { cast_position: Some(Position::Grounded), ..on_input(&BA2, Input::SwapIn) };
static BA3: Action =
    Action { label: "Concealed Edge 3", plays: &[play(M1601, "1601003 AM_Attack03")], after: &[&BA2], ..BASIC_ATTACK };
static BA4: Action = Action {
    label: "Concealed Edge 4",
    plays: &[play(M1601, "1601004 AM_Attack04")],
    after: &[&BA3],
    bullets: &[Bullet { at: At::Hit(1), on_hit: Some(convert_shields), ..BULLET }],
    ..BASIC_ATTACK
};
const MA_DEF: Action = Action {
    label: "Concealed Edge",
    cast: Cast::Basic,
    plays: &[play(M1601, "1601005 AM_AirAttack_End midair")],
    cast_position: Some(Position::Midair),
    end_position: Some(Position::Grounded),
    ..TAOQI_ACTION
};
static MA: Action = MA_DEF;
static MA_SWAP_IN: Action = Action { input: Some(Input::SwapIn), form_of: Some(&MA), ..MA_DEF };
static DC: Action = Action {
    label: "Concealed Edge",
    cast: Cast::DodgeCounter,
    plays: &[play(M1601, "1601022 AM_LimitAttack")],
    ..TAOQI_ACTION
};
static HA: Action = Action {
    label: "Concealed Edge",
    cast: Cast::Heavy,
    plays: &[play(M1601, "1601011 AM_Skill01_End")],
    casts: &[(Kind::Stamina, -3000.0)],
    ..TAOQI_ACTION
};
// Never valid: it answers an enemy attack, and none is modelled.
// static PARRY: Action = Action {
//     label: "Heavy - Strategic Parry",
//     input: Some(Input::BasicHold),
//     end_skill: Some(61),
//     anim_priority: Some(&[(0, 5), (30, 2)]),
//     cast_priority: Some(5),
//     node: Node::Normal,
//     cast: Cast::Heavy,
//     kind: Some(BASIC),
//     bullets: &[Bullet {
//         at: At::Frame(4),
//         mv: Some(7870.0),
//         gives: &[(Kind::Energy, 346.0), (Kind::Concerto, 500.0)],
//         at_hit: &[Change {
//             when: Trigger::All(&[Trigger::Held(&S4), Trigger::Not(&Trigger::Held(&HEAVYLIFTING_COOLDOWN))]),
//             gives: &[own(&HEAVYLIFTING), own(&HEAVYLIFTING_COOLDOWN)],
//             ..CHANGE
//         }],
//         ..BULLET
//     }],
//     ..TAOQI_ACTION
// };
// static HEAVYLIFTING: Gear = Gear {
//     name: "Taoqi S4: Heavylifting Duty",
//     duration: Duration::Frames(60 * 5),
//     stats: &[(BonusDef, 50.0, ANY)],
//     ..BUFF
// };
// static HEAVYLIFTING_COOLDOWN: Gear = Gear { duration: Duration::Frames(60 * 15), ..BUFF };

const TIMED_COUNTER: Action = Action {
    node: Node::Forte,
    needs: &[Need::Least(Bar::Forte1, 1.0)],
    bullets: &[Bullet {
        at: At::Hit(1),
        on_hit: Some(|f| {
            gain_shield(f);
            if f.is_held(&S5) {
                f.add_gain(&Gain { energy: 2000.0, ..GAIN });
            }
        }),
        ..BULLET
    }],
    ..BASIC_ATTACK
};
static TC1: Action = Action {
    label: "Timed Counters 1",
    plays: &[play(M1601, "1601025 AM_Skill04_1")],
    after: &[&DEFENSE_FORMATION],
    ..TIMED_COUNTER
};
static TC2: Action = Action {
    label: "Timed Counters 2",
    plays: &[play(M1601, "1601026 AM_Skill04_2")],
    after: &[&TC1],
    ..TIMED_COUNTER
};
static TC3: Action = Action {
    label: "Timed Counters 3",
    plays: &[play(M1601, "1601027 AM_Skill04_3")],
    after: &[&TC2],
    ..TIMED_COUNTER
};

static FORTIFIED_DEFENSE: Action = Action {
    label: "Fortified Defense",
    cast: Cast::Skill,
    plays: &[play(M1601, "1601030 AM_Skill02")],
    bullets: &[Bullet { at: At::Hit(1), at_hit: &[Change { gives: &[own(&HEALS)], ..CHANGE }], ..BULLET }],
    gear: Gear { at_cast: &[Change { gives: &[own(&ROCKSTEADY).n(3)], ..CHANGE }], ..BUFF },
    ..TAOQI_ACTION
};
static UNMOVABLE: Action = Action {
    label: "Unmovable",
    cast: Cast::Liberation,
    plays: &[play(M1601, "1601040 AM_Burst01")],
    scaling: Scaling::Def,
    ..TAOQI_ACTION
};
static DEFENSE_FORMATION: Action = Action {
    label: "Defense Formation",
    cast: Cast::Intro,
    plays: &[play(M1601, "1601061 AM_SkillQte")],
    ..TAOQI_ACTION
};
static IRON_WILL: Action = Action {
    label: "Iron Will",
    cast: Cast::Outro,
    end_skill: Some(0),
    gear: Gear { at_cast: &[Change { gives: &[qte(&TAOQI_OUTRO)], ..CHANGE }], ..BUFF },
    ..TAOQI_ACTION
};

fn shield_life(f: &Fight) -> i32 {
    if f.is_held(&S3) { 60 * 30 } else { 60 * 12 }
}
static ROCKSTEADY: Gear = Gear {
    name: "Taoqi: Rocksteady Shield",
    max_stacks: 3,
    duration: Duration::By(|f, _| shield_life(f)),
    // A frame early: once the duration runs out there are no shields left to convert.
    tick: Some(Tick {
        every: Every::By(|f| shield_life(f) - 1),
        fire: Fire::Now(|f| {
            if f.tick_nth == 1 {
                convert_shields(f);
            }
        }),
        ..TICK
    }),
    ..BUFF
};
fn convert_shields(f: &mut Fight) {
    let shields = f.stacks_of(&ROCKSTEADY);
    if shields > 0 {
        f.add_gain(&Gain { forte: [shields as f64, 0.0, 0.0], ..GAIN });
        f.revoke(&ROCKSTEADY);
    }
}
static TAOQI_OUTRO: Gear = Gear {
    name: "Taoqi: Outro",
    duration: Duration::Frames(60 * 14),
    stats: &[(Amp, 38.0, SKILL)],
    lost_on_swap: true,
    ..BUFF
};

static INHERENT_1: Gear = Gear {
    name: "Inherent: Steadfast Protection",
    stats: &[(BonusDef, 15.0, ANY)],
    when: Trigger::Held(&ROCKSTEADY),
    ..PIECE
};
static INHERENT_2: Gear = Gear { name: "Inherent: Unyielding", ..PIECE };

static S1: Gear = Gear { name: "Taoqi S1: Essense of Tranquility", ..PIECE };
static S2: Gear = Gear {
    name: "Taoqi S2: Silent Strength",
    stats: &[(CritRate, 20.0, ANY), (CritDmg, 20.0, ANY)],
    when: Trigger::Action(&[&UNMOVABLE]),
    ..PIECE
};
static S3: Gear = Gear { name: "Taoqi S3: Keen-eyed Observer", ..PIECE };
static S4: Gear = Gear { name: "Taoqi S4: Heavylifting Duty", ..PIECE };
static S5: Gear = Gear {
    name: "Taoqi S5: Benevolent Guardian",
    stats: &[(DmgBonus, 50.0, ANY)],
    when: Trigger::Action(&[&TC1, &TC2, &TC3]),
    ..PIECE
};
static S6: Gear = Gear {
    name: "Taoqi S6: Defender of Peace",
    stats: &[(DmgBonus, 40.0, BASIC), (DmgBonus, 40.0, HEAVY)],
    when: Trigger::Held(&ROCKSTEADY),
    ..PIECE
};

static TALENTS: Gear =
    Gear { name: "Taoqi: Talents", stats: &[(DmgBonus, 12.0, HAVOC), (BonusDef, 15.2, ANY)], ..PIECE };
pub static TAOQI_RESONATOR: Resonator = Resonator {
    id: 1601,
    name: "Taoqi",
    element: HAVOC,
    weapon: WeaponType::Broadblade,
    body: Body::FemaleM,
    tier: Rarity::FreeS6,
    stats: &[(BaseHp, 8950.0, ANY), (BaseAtk, 225.0, ANY), (BaseDef, 1564.4416, ANY)],
    gear: Gear { name: "Taoqi", ..PIECE },
    talent: &TALENTS,
    inherents: [&INHERENT_1, &INHERENT_2],
    max_energy: 12500.0,
    max_forte: [3.0, 0.0, 0.0],
    actions: &[
        &BA1,
        &BA2,
        &BA2_SWAP_IN,
        &BA3,
        &BA4,
        &MA,
        &MA_SWAP_IN,
        &DC,
        &HA,
        &TC1,
        &TC2,
        &TC3,
        &FORTIFIED_DEFENSE,
        &UNMOVABLE,
        &DEFENSE_FORMATION,
        &IRON_WILL,
    ],
    ..RESONATOR
};

pub static TAOQI: Loadout = Loadout {
    id: 16011,
    resonator: &TAOQI_RESONATOR,
    weapons: &[&DISCORD, &LUSTROUS_RAZOR],
    sets: &[five(&HERON_MAINSLOT, &MOONLIT_CLOUDS)],
    mainstats: || main_options(&[Main::CR4, Main::CD4, Main::ATK3, Main::Havoc3, Main::ATK1]),
    substats: || substats([Sub::CritDmg, Sub::CritRate, Sub::AtkPct, Sub::Liberation, Sub::Basic, Sub::FlatAtk]),
    high_substats: || {
        high_subs([Sub::CritRate, Sub::CritDmg, Sub::AtkPct, Sub::Liberation, Sub::Basic, Sub::FlatAtk, Sub::Skill])
    },
    rotations: |_| {
        vec![rotation![
            SWAP_IN,
            FORTIFIED_DEFENSE,
            BA1,
            BA2,
            BA3,
            BA4,
            BA1,
            BA2,
            BA3,
            UNMOVABLE,
            BA1,
            BA2,
            BA3,
            BA4,
            HERON.insta(),
            IRON_WILL,
            DEFENSE_FORMATION,
            TC1,
            TC2,
            TC3,
            FORTIFIED_DEFENSE,
            BA1,
            BA2,
            BA3,
            BA4,
            UNMOVABLE,
            BA1,
            HERON.insta(),
            IRON_WILL,
        ]]
    },
    sequences: &[&S1, &S2, &S3, &S4, &S5, &S6],
    ..LOADOUT
};
